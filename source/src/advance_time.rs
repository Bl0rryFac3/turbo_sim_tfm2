// Read the client's clock only at the two edges of a visible advance.
// A calendar stamp is descriptive. It never drives a command or a stop.
use crate::calendar::Clock;
use std::time::{Duration, Instant};
pub(crate) type Stamp = (i32, u32, u32, u32, u32);

pub(crate) fn valid(&(year, month, day, hour, minute): &Stamp) -> bool {
    if !(1..=9999).contains(&year) || hour >= 24 || minute >= 60 {
        return false;
    }
    // The SDK returned the epoch while switching scenes on the test builds.
    if (year, month, day, hour, minute) == (1970, 1, 1, 0, 0) {
        return false;
    }
    let max = match month {
        2 if year % 400 == 0 || (year % 4 == 0 && year % 100 != 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => return false,
    };
    (1..=max).contains(&day)
}

// Dashboard starts a fresh instance on each advance. Never substitute a busy
// client's frozen time for the result, or infer a target from queued text.
#[derive(Default)]
pub(crate) struct AdvanceTime {
    started: bool,
    pub(crate) start: Option<Stamp>,
    pub(crate) checked: Option<Instant>,
    previous: Option<Stamp>,
    pub(crate) end: Option<Stamp>,
}
impl AdvanceTime {
    pub(crate) fn observe(
        &mut self,
        clock: Clock,
        now: Instant,
        read: impl FnOnce() -> Option<Stamp>,
    ) {
        match clock {
            Clock::Idle => *self = Self::default(),
            Clock::Running(_) if !self.started => {
                self.started = true;
                self.start = read().filter(valid);
            }
            Clock::Finished { .. } => {
                let Some(start) = self.start else { return };
                if self
                    .checked
                    .is_some_and(|t| now.saturating_duration_since(t) < Duration::from_millis(250))
                {
                    return;
                }
                self.checked = Some(now);
                let stamp = read().filter(valid).filter(|&value| value > start);
                self.end = stamp.filter(|_| stamp == self.previous);
                self.previous = stamp;
            }
            _ => {}
        }
    }
    pub(crate) fn label(&self) -> Option<String> {
        let (year, month, day, hour, minute) = self.end?;
        Some(format!(
            "{year:04}-{month:02}-{day:02}  {hour:02}:{minute:02}"
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const START: Stamp = (2026, 2, 4, 9, 0);
    const STOP: Stamp = (2026, 2, 4, 17, 30);
    const LATER: Stamp = (2026, 2, 4, 23, 50);
    fn tick(a: &mut AdvanceTime, t: Instant, delta: u64, stamp: Option<Stamp>) {
        a.observe(
            Clock::Finished {
                at: t,
                elapsed: Duration::from_secs(7),
            },
            t + Duration::from_millis(delta),
            || stamp,
        );
    }
    #[test]
    fn no_polling_during_wait_and_no_single_read_result() {
        let t = Instant::now();
        let mut a = AdvanceTime::default();
        a.observe(Clock::Running(t), t, || Some(START));
        a.observe(Clock::Running(t), t + Duration::from_secs(1), || {
            panic!("poll while busy")
        });
        tick(&mut a, t, 1200, Some(LATER));
        assert_eq!(a.label(), None);
        a.observe(
            Clock::Finished {
                at: t,
                elapsed: Duration::from_secs(1),
            },
            t + Duration::from_millis(1449),
            || panic!("too soon"),
        );
        tick(&mut a, t, 1450, Some(LATER));
        assert_eq!(a.label().as_deref(), Some("2026-02-04  23:50"));
    }
    #[test]
    fn earlier_stop_shows_the_actual_clock_and_clears_on_change() {
        let mut a = AdvanceTime::default();
        let t = Instant::now();
        a.observe(Clock::Running(t), t, || Some(START));
        for (i, x) in [
            Some(START),
            None,
            Some(STOP),
            Some(STOP),
            Some(LATER),
            Some(LATER),
            None,
        ]
        .into_iter()
        .enumerate()
        {
            tick(&mut a, t, i as u64 * 250, x);
            assert_eq!(
                a.end,
                match i {
                    3 => Some(STOP),
                    5 => Some(LATER),
                    _ => None,
                }
            );
        }
    }
    #[test]
    fn stale_or_invalid_times_stay_hidden() {
        for invalid in [
            None,
            Some(START),
            Some((2026, 2, 3, 23, 50)),
            Some((1970, 1, 1, 0, 0)),
            Some((2026, 2, 29, 0, 0)),
            Some((2028, 2, 29, 24, 0)),
            Some((2026, 13, 1, 0, 0)),
            Some((2026, 3, 1, 0, 60)),
        ] {
            let mut a = AdvanceTime::default();
            let t = Instant::now();
            a.observe(Clock::Running(t), t, || Some(START));
            tick(&mut a, t, 200, invalid);
            tick(&mut a, t, 600, invalid);
            assert_eq!(a.end, None);
        }
        assert!(valid(&(2028, 2, 29, 0, 0)));
        assert!(!valid(&(2100, 2, 29, 0, 0)));
    }
    #[test]
    fn new_session_cannot_reuse_previous_end() {
        let t = Instant::now();
        let mut a = AdvanceTime::default();
        a.observe(Clock::Running(t), t, || Some(START));
        tick(&mut a, t, 0, Some(LATER));
        tick(&mut a, t, 300, Some(LATER));
        assert_eq!(a.end, Some(LATER));
        a.observe(Clock::Idle, t, || unreachable!());
        a.observe(Clock::Running(t), t, || Some((1970, 1, 1, 0, 0)));
        tick(&mut a, t, 600, Some(LATER));
        tick(&mut a, t, 1000, Some(LATER));
        assert_eq!(a.end, None);
    }
}
