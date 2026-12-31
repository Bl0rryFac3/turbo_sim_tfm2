// Presentation only. Nothing here schedules a frame, owns a game clock or consumes RNG.
use std::sync::{atomic::{AtomicU8, Ordering}, OnceLock};
use std::time::Instant;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Mode {
    #[default]
    Full,
    Reduced,
    Off,
}
impl Mode {
    pub fn from_index(i: u8) -> Self {
        match i { 1 => Self::Reduced, 2 => Self::Off, _ => Self::Full }
    }
    pub fn parse(s: &str) -> Self {
        match s.trim_start_matches('\u{feff}').trim() {
            "reduced" => Self::Reduced, "off" => Self::Off, _ => Self::Full
        }
    }
    pub fn setting(self) -> &'static str {
        match self { Self::Full => "full\n", Self::Reduced => "reduced\n", Self::Off => "off\n" }
    }
}

static MODE: AtomicU8 = AtomicU8::new(Mode::Full as u8);
pub(crate) fn mode() -> Mode { Mode::from_index(MODE.load(Ordering::Relaxed)) }
pub(crate) fn set(value: Mode) { MODE.store(value as u8,Ordering::Relaxed); }

pub(crate) fn ms() -> u64 {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    EPOCH.get_or_init(Instant::now).elapsed().as_millis() as u64
}

// Sample on demand using the same monotonic edge times as the real timer.
// No background threads or frame counter. Hidden frames have no catch-up loop.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Frame {
    pub travel: u64,
    pub elapsed: u64,
    pub entry: f32,
    pub running: bool,
    pub active: bool,
    pub waiting: bool,
    pub returning: bool,
    pub advancing: bool,
}

pub(crate) fn ease(ms: u64, duration: u64) -> f32 {
    let f=(ms.min(duration) as f32)/(duration.max(1) as f32);
    f*f*(3.-2.*f)
}
impl Frame {
    pub fn sample(mode: Mode, clock: crate::calendar::Clock, now: Instant, wait: std::time::Duration, paused:bool) -> Self {
        let (start,returning)=match clock {
            crate::calendar::Clock::Running(t)=>(t,false),
            crate::calendar::Clock::Finished{at,..}=>(at,true),
            crate::calendar::Clock::Idle=>return Self{entry:1.,..Self::default()},
        };
        let age=now.saturating_duration_since(start);
        let elapsed=age.as_millis() as u64;
        let full=mode==Mode::Full;
        let travel=age.saturating_sub(wait).as_millis() as u64;
        let waiting=paused&&!returning;
        Self {
            travel: if !full {0} else if returning {elapsed.min(460)} else {travel},
            elapsed,
            entry:match mode { Mode::Full=>ease(elapsed,210),Mode::Reduced=>ease(elapsed,120),Mode::Off=>1. },
            running:full&&!returning&&!waiting,
            active:full&&!waiting&&(!returning||elapsed<460),
            waiting, returning, advancing: !returning,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::Clock;
    use std::time::Duration as D;
    #[test] fn settings_round_trip_and_migration() {
        for m in [Mode::Full,Mode::Reduced,Mode::Off]{
            assert_eq!(Mode::parse(m.setting()),m);
            assert_eq!(Mode::from_index(m as u8),m);
        }
        assert_eq!(Mode::parse("\u{feff}reduced\r\n"),Mode::Reduced);
        assert_eq!(Mode::parse("off "),Mode::Off);
        assert_eq!(Mode::parse(""),Mode::Full);
        assert_eq!(Mode::parse("invalid"),Mode::Full);
    }
    #[test] fn missed_frames_do_not_slow_the_pose_or_change_the_clock(){
        let t=Instant::now();let clock=Clock::Running(t);
        for step in [16,33,67,125,200,2700]{
            for ms in (0..4000).step_by(step){
                let _=Frame::sample(Mode::Full,clock,t+D::from_millis(ms),D::from_millis(0),false);
            }
            let now=t+D::from_secs(4);
            assert_eq!(Frame::sample(Mode::Full,clock,now,D::from_millis(600),false).travel,3400);
            assert_eq!(clock.display(now),Some((true,40)));
        }
    }
    #[test] fn reduced_and_off_cannot_scroll_or_move_the_mascot(){
        let t=Instant::now();
        for mode in [Mode::Off,Mode::Reduced] {
            let f=Frame::sample(mode,Clock::Running(t),t+D::from_millis(50),D::from_millis(0),false);
            assert!(!f.active&&!f.running);assert_eq!(f.travel,0);
            if mode==Mode::Off {assert_eq!(f.entry,1.)}else{assert!(f.entry>0.&&f.entry<1.)}
        }
    }
    #[test] fn pause_and_resume_preserve_distance(){
        let t=Instant::now();let c=Clock::Running(t);
        let a=Frame::sample(Mode::Full,c,t+D::from_millis(1050),D::from_millis(50),true);
        let b=Frame::sample(Mode::Full,c,t+D::from_secs(4),D::from_millis(3000),true);
        assert_eq!(a.travel,b.travel);assert!(a.waiting&&!a.active);
        let resumed=Frame::sample(Mode::Full,c,t+D::from_millis(4250),D::from_millis(3000),false);
        assert_eq!(resumed.travel,1250);assert!(resumed.active&&resumed.running);
    }
    #[test] fn mid_millisecond_wait_does_not_jitter() {
        let start = Instant::now();
        let pause = start + D::from_micros(17500);
        for us in [0, 500, 1000, 8500, 4000001] {
            let wait = D::from_micros(us);
            let frame = Frame::sample(Mode::Full, Clock::Running(start), pause + wait, wait, true);
            assert_eq!(frame.travel, 17);
        }
    }
    #[test] fn summary_and_pin_have_no_endless_loop(){
        let t=Instant::now();let clock=Clock::Finished{at:t,elapsed:D::from_secs(30)};
        let first=Frame::sample(Mode::Full,clock,t,D::from_millis(2500),false);
        let last=Frame::sample(Mode::Full,clock,t+D::from_millis(460),D::from_millis(2500),false);
        assert!(first.returning&&first.active&&!first.running);assert!(!last.active);
        assert_eq!(clock.display(t),Some((false,300)));
        assert!(!Frame::sample(Mode::Full,Clock::Idle,t,D::from_millis(0),false).active);
    }
}
