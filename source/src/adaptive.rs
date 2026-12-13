// Client-only pacing. Read the current process's CPU time at most once
// per sample interval. Never change the Windows scheduler or the game cap.
use std::time::{Duration, Instant};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Policy {
    #[default]
    Default = 0,
    Fixed = 1,
    Adaptive = 2,
    Weekly = 3,
}
impl Policy {
    pub fn parse(value: &str) -> Self {
        match value.trim_start_matches('\u{feff}').trim() {
            "8" => Self::Fixed,
            "auto" => Self::Adaptive,
            "weekly" => Self::Weekly,
            _ => Self::Default,
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Default => Self::Fixed,
            Self::Fixed => Self::Adaptive,
            Self::Adaptive => Self::Weekly,
            Self::Weekly => Self::Default,
        }
    }
    // Normalize the selected profile before sampling or drawing. Only
    // explicit opt-in extends the centered governor to the weekly strip.
    pub fn effective(self, weekly_panel: bool) -> Self {
        match (self, weekly_panel) {
            (Self::Weekly, _) => Self::Adaptive,
            (_, true) => Self::Default,
            (other, false) => other,
        }
    }
    pub fn setting(self) -> &'static str {
        match self {
            Self::Default => "off\n",
            Self::Fixed => "8\n",
            Self::Adaptive => "auto\n",
            Self::Weekly => "weekly\n",
        }
    }
}

#[cfg(target_os = "windows")]
pub(crate) fn cpu_time() -> Option<u64> {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetProcessTimes(
            process: *mut c_void,
            created: *mut u64,
            exit: *mut u64,
            kernel: *mut u64,
            user: *mut u64,
        ) -> i32;
    }
    let (mut created, mut exit, mut kernel, mut user) = (0, 0, 0, 0);
    // FILETIME consists of two little-endian u32 fields on Windows x64.
    let ok = unsafe {
        GetProcessTimes(
            crate::platform::GetCurrentProcess(),
            &mut created,
            &mut exit,
            &mut kernel,
            &mut user,
        )
    };
    (ok != 0).then(|| kernel.saturating_add(user) / 10)
}
/// Cap targets only apply while the client is waiting for other matches.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cap {
    #[default]
    Off,
    Gentle,
    Strong,
}
impl Cap {
    pub fn period(self) -> Duration {
        match self {
            Self::Off => Duration::ZERO,
            Self::Gentle => Duration::from_micros(83_334),
            Self::Strong => Duration::from_millis(125),
        }
    }
}

#[derive(Default)]
pub(crate) struct Governor {
    start: Option<Instant>,
    last_cpu: Option<u64>,
    frames: u32,
    quiet: u8,
    // A limited host may expose more logical CPUs than the game can use.
    // Remember CPU pressure only, never infer demand from our own sleep.
    hot_window: bool,
    fallback_windows: u8,
    cap: Cap,
    // CPU time as logical processors worth of work, independent of host size.
    pub cores_tenths: Option<u32>,
}
impl Governor {
    pub fn cap(&self) -> Cap {
        self.cap
    }
    pub fn tick(&mut self, now: Instant, cpus: usize, mut measure: impl FnMut() -> Option<u64>) {
        let Some(start) = self.start else {
            self.start = Some(now);
            self.last_cpu = measure();
            return;
        };
        if now < start || now - start > Duration::from_secs(4) {
            *self = Self::default();
            return;
        }
        self.frames = self.frames.saturating_add(1);
        let duration = now - start;
        if duration < Duration::from_millis(800) {
            return;
        }
        let current = measure();
        let used = current
            .zip(self.last_cpu)
            .and_then(|(a, b)| a.checked_sub(b));
        let wall = duration.as_micros() as u64;
        let mean_frame = wall / self.frames as u64;
        self.start = Some(now);
        self.last_cpu = current;
        self.frames = 0;
        let Some(used) = used else {
            self.cores_tenths = None;
            self.release();
            return;
        };
        self.cores_tenths = Some(
            (used.saturating_mul(10).saturating_add(wall / 2) / wall).min(u32::MAX as u64) as u32,
        );
        // If the available processor count is unknown, use only measured work
        // and the frame interval. Never treat an unknown machine as single-core.
        let busy = if cpus == 0 {
            0
        } else {
            used.saturating_mul(100) / wall / cpus as u64
        };
        let parallel = used >= 2 * wall;
        let hot = parallel && busy >= 75;
        let sustained = hot && self.hot_window;
        self.hot_window = hot;
        let strong = busy >= 90 || sustained;
        if self.cap == Cap::Off {
            // A slow first frame need not represent the entire wait. With
            // sustained pressure use the per-frame deadline. An already
            // late frame never sleeps, even with a cap active.
            if mean_frame >= 112_000 && !strong {
                return;
            }
            if busy >= 75 {
                self.cap = if strong || mean_frame >= 72_000 {
                    Cap::Strong
                } else {
                    Cap::Gentle
                };
            } else if parallel && mean_frame >= 55_000 {
                // Compatibility layers can report host cores rather than a CPU
                // quota. This fallback must periodically observe uncapped frames.
                self.cap = Cap::Strong;
                self.fallback_windows = 1;
            }
            return;
        }
        // Limited frame intervals include our own sleeps. Only use CPU time for
        // state changes until an uncapped observation is available again.
        if self.fallback_windows > 0 && busy < 75 {
            self.fallback_windows += 1;
            if self.fallback_windows > 6 || !parallel {
                self.release();
            }
            return;
        }
        self.fallback_windows = 0;
        if busy < 55 {
            self.quiet += 1;
            if self.quiet >= 2 {
                self.release();
            }
        } else {
            self.quiet = 0;
            if strong {
                self.cap = Cap::Strong;
            } else if busy < 70 {
                self.cap = Cap::Gentle;
            }
        }
    }
    fn release(&mut self) {
        self.cap = Cap::Off;
        self.hot_window = false;
        self.quiet = 0;
        self.fallback_windows = 0;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weekly_panel_needs_explicit_opt_in() {
        use Policy::*;
        for original in [Default, Fixed, Adaptive] {
            assert_eq!(original.effective(true), Default);
            assert_eq!(original.effective(false), original);
        }
        assert_eq!(Weekly.effective(true), Adaptive);
        assert_eq!(Weekly.effective(false), Adaptive);
    }

    #[test]
    fn cycle_and_files() {
        let mut p = Policy::Default;
        for text in ["off", "8", "auto", "weekly"] {
            assert_eq!(Policy::parse(text), p);
            assert_eq!(Policy::parse(p.setting()), p);
            p = p.next();
        }
        assert_eq!(p, Policy::Default);
        assert_eq!(Policy::parse("\u{feff}auto\r\n"), Policy::Adaptive);
        for bad in ["", "8.0", "adaptive", "AUTO", "0"] {
            assert_eq!(Policy::parse(bad), Policy::Default);
        }
    }

    /// Each tuple supplies a window's number of frames and CPU microseconds.
    fn exercise(cpus: usize, seq: &[(u64, Option<u64>, Cap)]) {
        let mut g = Governor::default();
        let mut now = Instant::now();
        let mut total = 0;
        g.tick(now, cpus, || Some(total));
        for &(frames, used, expected) in seq {
            total += used.unwrap_or(0);
            let mut reads = 0;
            for i in 1..=frames {
                g.tick(
                    now + Duration::from_micros(800_000 * i / frames),
                    cpus,
                    || {
                        reads += 1;
                        used.map(|_| total)
                    },
                );
            }
            assert_eq!(reads, 1);
            assert_eq!(g.cap(), expected);
            now += Duration::from_millis(800);
        }
    }
    #[test]
    fn progressive_and_quiet() {
        use Cap::*;
        exercise(
            4,
            &[
                (24, Some(2_500_000), Gentle),
                (10, Some(3_000_000), Strong),
                (6, Some(2_100_000), Gentle),
                (9, Some(900_000), Gentle),
                (9, Some(800_000), Off),
            ],
        );
        assert_eq!(Gentle.period().as_micros(), 83_334);
        assert_eq!(Strong.period().as_millis(), 125);
    }
    #[test]
    fn fallback_rechecks_uncapped_frames() {
        use Cap::*;
        for n in [0, 32] {
            let mut seq = vec![(13, Some(2_800_000), Strong)];
            seq.extend([(6, Some(2_600_000), Strong); 5]);
            seq.extend([(6, Some(2_600_000), Off), (22, Some(2_600_000), Off)]);
            exercise(n, &seq);
        }
    }
    #[test]
    fn slow_window_requires_extreme_or_sustained_pressure() {
        use Cap::*;
        exercise(
            4,
            &[
                (6, Some(2_700_000), Off),
                (7, Some(2_700_000), Strong),
                (6, Some(3_200_000), Strong),
            ],
        );
    }
    #[test]
    fn sustained_parallel_load_escalates_and_recovers() {
        use Cap::*;
        // Five reported CPUs, four cores worth of CPU time available.
        exercise(
            5,
            &[
                (24, Some(3_120_000), Gentle),
                (9, Some(3_120_000), Strong),
                (6, Some(2_900_000), Strong),
                (6, Some(2_600_000), Gentle),
                (9, Some(1_000_000), Gentle),
                (9, Some(1_000_000), Off),
                (24, Some(3_120_000), Gentle),
            ],
        );
    }
    #[test]
    fn a_quiet_or_missing_window_breaks_the_streak() {
        use Cap::*;
        exercise(
            5,
            &[
                (24, Some(3_180_000), Gentle),
                (9, Some(2_700_000), Gentle),
                (9, Some(3_180_000), Gentle),
                (9, None, Off),
                (24, Some(3_180_000), Off),
                (24, Some(3_180_000), Gentle),
            ],
        );
        // Ordinary single-core pressure on a small machine stays gentle.
        exercise(
            2,
            &[(24, Some(1_250_000), Gentle), (9, Some(1_250_000), Gentle)],
        );
    }
    #[test]
    fn missing_measurements_release_and_rearm() {
        use Cap::*;
        exercise(
            4,
            &[
                (22, Some(3_200_000), Strong),
                (6, None, Off),
                (15, Some(3_200_000), Off),
                (16, Some(3_200_000), Strong),
            ],
        );
    }
    #[test]
    fn idle_warmup_and_clock_rollback() {
        let t = Instant::now();
        let mut g = Governor::default();
        g.tick(t, 4, || Some(10));
        for i in 1..=15 {
            g.tick(t + Duration::from_millis(50 * i), 4, || panic!());
        }
        g.tick(t + Duration::from_millis(800), 4, || Some(2_560_010));
        assert_eq!(g.cores_tenths, Some(32));
        g.tick(t + Duration::from_millis(1600), 4, || Some(1));
        assert_eq!(g.cap(), Cap::Off);
        assert_eq!(g.cores_tenths, None);
        g.tick(t + Duration::from_secs(10), 4, || panic!());
        assert_eq!(g.cap(), Cap::Off);
    }
}
