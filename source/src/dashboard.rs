use crate::adaptive::{Cap, Governor, Policy};
use crate::calendar::{self, Clock};
use std::time::{Duration, Instant};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum View {
    #[default]
    Off,
    Timer,
    Live,
    Guide,
}
impl View {
    pub fn parse(value: &str) -> Self {
        match value.trim_start_matches('\u{feff}').trim() {
            "on" => Self::Timer,
            "live" => Self::Live,
            "guide" => Self::Guide,
            _ => Self::Off,
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Timer,
            Self::Timer => Self::Live,
            Self::Live => Self::Guide,
            Self::Guide => Self::Off,
        }
    }
    pub fn setting(self) -> &'static str {
        match self {
            Self::Off => "off\n",
            Self::Timer => "on\n",
            Self::Live => "live\n",
            Self::Guide => "guide\n",
        }
    }
}

/// Experimental, client only. The weekly calendar has no explicit match-wait
/// signal. A stationary partial bar is evidence of a visual pause only.
/// Never use this for a game-time decision, or for a match completion count.
#[derive(Default)]
pub(crate) struct WeeklyBar {
    sample: Option<(u32, u32, Instant, Instant)>,
}
impl WeeklyBar {
    pub fn paused(&mut self, now: Instant, widths: Option<(f32, f32)>) -> bool {
        let prior = self.sample.take();
        let Some((part, total)) = widths.filter(|&(p, w)| {
            p.is_finite() && w.is_finite() && w >= 32.0 && p >= 1.0 && p <= w - 1.0
        }) else {
            return false;
        };
        let key = (part.to_bits(), total.to_bits());
        let start = match prior {
            Some((p, w, start, last))
                if (p, w) == key && now >= last && now - last <= Duration::from_millis(750) =>
            {
                start
            }
            _ => now,
        };
        self.sample = Some((key.0, key.1, start, now));
        now - start >= Duration::from_millis(1500)
    }
}

#[derive(Default)]
pub(crate) struct Dashboard {
    clock: Clock,
    // Latest observed panel time includes interrupted attempts. It never implies completion.
    pub last_interval: Option<u64>,
    date: crate::advance_time::AdvanceTime,
    results: crate::match_report::Report,
    governor: Governor,
    pub weekly_bar: WeeklyBar,
    guide: crate::guide::Guide,
    last_frame: Option<Instant>,
    deadline: Option<Instant>,
    wait: Duration,
    capped: Duration,
    limited: bool,
    first_count: u64,
    choices: u64,
    sampled: Option<Instant>,
    weekly: bool,
    pending: Option<u32>,
    // Last three observed live intervals, including stops, newest first.
    history: [Option<u64>; 3],
}
pub(crate) fn number(text: &str) -> Option<u32> {
    text.split(|c: char| !c.is_ascii_digit())
        .find(|s| !s.is_empty())?
        .parse()
        .ok()
}
fn time(t: u64) -> String {
    format!("{}:{:02}.{}", t / 600, t / 10 % 60, t % 10)
}
impl Dashboard {
    // A match or lineup is a temporary change of screen within one career.
    // Drop transient progress without recording a running timer as finished.
    pub fn leave_calendar(&mut self) {
        *self = Self {
            last_interval: self.last_interval,
            ..Self::default()
        };
    }

    pub fn observe_summary(
        &mut self,
        now: Instant,
        read: impl FnOnce() -> Option<crate::advance_time::Stamp>,
        status: impl FnMut(usize) -> Option<String>,
        capture: impl FnOnce(crate::advance_time::Stamp) -> Option<crate::match_report::Schedule>,
    ) {
        self.date.observe(self.clock, now, read);
        if matches!(self.clock, Clock::Idle) {
            self.results = Default::default();
        } else {
            if let Some(end) = self.date.end {
                if self.date.checked != Some(now) || self.results.waiting(end, status) {
                    return;
                }
            }
            self.results
                .observe(self.date.start, self.date.end, capture);
        }
    }
    pub fn observe_guide(
        &mut self,
        now: Instant,
        target: crate::guide::Target,
        ko: bool,
        agenda: impl FnOnce() -> Option<String>,
        panel: impl FnOnce() -> Option<(crate::guide::Reading, bool)>,
    ) {
        self.guide.observe(
            now,
            matches!(self.clock, Clock::Running(_)),
            self.date.start,
            self.date.end,
            target,
            ko,
            agenda,
            panel,
        );
    }
    pub fn slept(&mut self) {
        self.deadline = Some(Instant::now());
    }
    pub fn visible(&self) -> bool {
        !matches!(self.clock, Clock::Idle)
    }
    // Assign the whole interval to the previous visible phase. A false wait
    // immediately discards the frame deadline and load history.
    pub fn update(
        &mut self,
        now: Instant,
        advancing: bool,
        waiting: bool,
        policy: Policy,
        cpus: usize,
        measure: impl FnMut() -> Option<u64>,
        count: u64,
        sample: impl FnOnce() -> (bool, Option<u32>),
        live: bool,
    ) -> Duration {
        let running = matches!(self.clock, Clock::Running(_));
        if advancing && !running {
            *self = Self {
                history: self.history,
                last_interval: self.last_interval,
                first_count: count,
                ..Self::default()
            };
        }
        self.clock.observe(now, advancing);
        if running && !advancing {
            self.last_interval = self.clock.display(now).map(|(_, t)| t);
        }
        if let Some(last) = self.last_frame {
            self.wait += now.saturating_duration_since(last);
            if self.limited {
                self.capped += now.saturating_duration_since(last);
            }
        }
        if live && (advancing || running) {
            self.choices = count.saturating_sub(self.first_count);
            if !advancing {
                self.history.rotate_right(1);
                self.history[0] = self.clock.display(now).map(|(_, t)| t);
            } else if self.last_frame.is_some() != waiting
                || self.sampled.is_none_or(|last| {
                    now.saturating_duration_since(last) >= Duration::from_millis(250)
                })
            {
                (self.weekly, self.pending) = sample();
                self.sampled = Some(now);
            }
        }
        if !advancing || !waiting {
            self.last_frame = None;
            self.deadline = None;
            self.limited = false;
            self.governor = Governor::default();
            return Duration::ZERO;
        }
        let cap = match policy {
            Policy::Fixed => Cap::Strong,
            Policy::Default => Cap::Off,
            Policy::Adaptive | Policy::Weekly => {
                self.governor.tick(now, cpus, measure);
                self.governor.cap()
            }
        };
        self.limited = cap != Cap::Off;
        self.last_frame = Some(now);
        let previous = self.deadline.replace(now);
        let period = if matches!(policy, Policy::Adaptive | Policy::Weekly) && cap == Cap::Strong {
            Duration::from_millis(200)
        } else {
            cap.period()
        };
        calendar::refresh_delay(previous, now, period)
    }
}

// The overlay consumes a snapshot only. It cannot drive Stop, choose a
// simulation mode, change the refresh governor or update the calendar.
#[cfg(target_os = "windows")]
#[path = "hud.rs"]
mod ui;

// Bound return summaries to the sidebar. Reserve a gap below the last
// navigation row. Do not place a persistent result over an existing button.
#[cfg(any(target_os = "windows", test))]
fn side_slot(top: f32, bottom: f32, height: f32, near_top: bool) -> Option<f32> {
    if !top.is_finite()
        || !bottom.is_finite()
        || !height.is_finite()
        || top < 0.
        || bottom > 1080.
        || height <= 0.
        || bottom - top < height
    {
        return None;
    }
    Some(if near_top { top } else { bottom - height })
}

// A full Manager sidebar can leave the header as the only safe location.
// Keep the native clock and back button visible, including translated UI.
#[cfg(any(target_os = "windows", test))]
fn header_slot(clock_end: f32, back: f32) -> Option<(f32, f32)> {
    if !(550. ..=1920.).contains(&clock_end) || !(550. ..=1920.).contains(&back) {
        return None;
    }
    let room = back - clock_end - 16.;
    if room >= 296. {
        Some((1282_f32.clamp(clock_end + 8., back - 304.), 296.))
    } else if room >= 106. {
        let width = room.min(160.);
        Some(((clock_end + back - width) / 2., width))
    } else {
        None
    }
}

// Native text must fit even after the user leaves an advance running for
// many minutes. Time is always measured in tenths, never rounded up.
#[cfg(any(target_os = "windows", test))]
fn time_size(t: u64, normal: f32) -> f32 {
    let extra = (t / 600).checked_ilog10().unwrap_or(0) as f32;
    normal * 6. / (6. + extra)
}

// Keep dates, times and words together. The agenda can also contain a
// single long Korean name, which must wrap at a Unicode character boundary.
#[cfg(any(target_os = "windows", test))]
fn guide_lines(text: &str) -> Vec<String> {
    const WIDTH: usize = 21;
    let units = |c: char| if c.is_ascii() { 1usize } else { 2 };
    let mut lines = Vec::new();
    for part in text.split(['|', '·']) {
        let mut line = String::new();
        let mut width = 0;
        for word in part.split_whitespace() {
            if width > 0 && width + 1 + word.chars().map(units).sum::<usize>() > WIDTH {
                lines.push(std::mem::take(&mut line));
                width = 0;
            }
            if width > 0 {
                line.push(' ');
                width += 1;
            }
            for c in word.chars() {
                if width + units(c) > WIDTH {
                    lines.push(std::mem::take(&mut line));
                    width = 0;
                }
                line.push(c);
                width += units(c);
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compact_header_fits_actual_native_gaps() {
        assert_eq!(header_slot(1149., 1624.), Some((1282., 296.)));
        for clock in [1010., 1027.] {
            let (x, w) = header_slot(clock, 1152.91).unwrap();
            assert!(x >= clock + 7.99 && x + w <= 1152.91 - 7.99);
            assert!(w >= 106.);
        }
        assert_eq!(header_slot(1040., 1152.91), None);
        assert_eq!(header_slot(536., 1856.), None);
        assert_eq!(header_slot(f32::NAN, 1856.), None);
    }
    #[test]
    fn return_reminder_preserves_words_and_characters() {
        assert_eq!(
            guide_lines("Reminder   2026-02-04  23:50    |    Returned after target"),
            ["Reminder 2026-02-04", "23:50", "Returned after target"]
        );
        assert_eq!(guide_lines("현재 홈 일정   ·   일"), ["현재 홈 일정", "일"]);
        let long = "한".repeat(38);
        let lines = guide_lines(&long);
        assert_eq!(lines.len(), 4);
        assert_eq!(lines.concat(), long);
    }

    #[test]
    fn sidebar_never_covers_navigation() {
        assert_eq!(side_slot(549., 1050., 96., true), Some(549.));
        assert_eq!(side_slot(640., 1050., 96., false), Some(954.));
        assert_eq!(side_slot(954., 1050., 96., false), Some(954.));
        for y in [955., 2000., f32::NAN, -1.] {
            assert_eq!(side_slot(y, 1050., 96., true), None);
        }
        assert_eq!(side_slot(540., 1081., 90., false), None);
    }

    #[test]
    fn duration_stays_readable_past_one_hour() {
        assert_eq!(time(531), "0:53.1");
        assert_eq!(time(60_001), "100:00.1");
        assert_eq!(time_size(531, 42.), 42.);
        assert_eq!(time_size(36_000, 42.), 36.);
        assert!(time_size(60_000, 42.) < 36.);
    }

    #[test]
    fn weekly_requires_continuous_stillness_and_resets_on_progress() {
        let mut bar = WeeklyBar::default();
        let t = Instant::now();
        let mut step = |ms, n| bar.paused(t + Duration::from_millis(ms), Some((n, 1872.0)));
        for i in 0..6 {
            assert!(!step(i * 250, 1497.6001));
        }
        assert!(step(1500, 1497.6001));
        assert!(!step(1600, 1497.61));
        assert!(!step(2700, 1497.61));
        assert!(!step(3200, 1497.61));
        assert!(!step(3700, 1497.61));
        assert!(step(4200, 1497.61));
        assert!(!step(4300, 1872.0));
    }
    #[test]
    fn invalid_or_missing_weekly_progress_never_starts_a_wait() {
        let mut bar = WeeklyBar::default();
        let t = Instant::now();
        for invalid in [
            None,
            Some((0., 100.)),
            Some((100., 100.)),
            Some((103., 100.)),
            Some((f32::NAN, 100.)),
            Some((50., f32::INFINITY)),
            Some((1., 5.)),
        ] {
            for i in 0..10 {
                assert!(!bar.paused(t + Duration::from_millis(300 * i), invalid));
            }
        }
        for i in 0..10 {
            assert!(!bar.paused(
                t + Duration::from_millis(300 * i),
                Some((50., 100. + i as f32))
            ));
        }
    }
    #[test]
    fn weekly_releases_on_motion_even_at_high_load() {
        let mut d = Dashboard::default();
        let t = Instant::now();
        let mut delayed = false;
        for i in 0..=61 {
            let now = t + Duration::from_millis(50 * i);
            let part = if i < 60 { 120. } else { 121. };
            let paused = d.weekly_bar.paused(now, Some((part, 640.)));
            let delay = d.update(
                now,
                true,
                paused,
                Policy::Weekly.effective(true),
                4,
                || Some(i * 200_000),
                0,
                || (true, None),
                true,
            );
            if i >= 60 || i < 46 {
                assert_eq!(delay, Duration::ZERO);
                assert!(!d.limited);
            }
            delayed |= !delay.is_zero();
        }
        assert!(delayed);
    }
    #[test]
    fn view_and_counts() {
        for s in ["on", "live", "guide", "off"] {
            let v = View::parse(s);
            assert_eq!(v.setting().trim(), s);
            assert_eq!(v.next().next().next().next(), v);
        }
        assert_eq!(View::parse("corrupt"), View::Off);
        assert_eq!(number("2경기"), Some(2));
        assert_eq!(number("24 matches"), Some(24));
        assert_eq!(number("—"), None);
        assert_eq!(time(605), "1:00.5");
    }
    #[test]
    fn wait_and_history_reset() {
        let mut d = Dashboard::default();
        let t = Instant::now();
        let mut samples = 0;
        for (ms, advance, wait, delay) in [
            (0, true, false, 0),
            (5, true, true, 0),
            (40, true, true, 90),
            (150, true, false, 0),
            (158, true, true, 0),
            (258, false, false, 0),
        ] {
            let dt = d.update(
                t + Duration::from_millis(ms),
                advance,
                wait,
                Policy::Fixed,
                4,
                || panic!(),
                10 + ms,
                || {
                    samples += 1;
                    (false, Some(1))
                },
                true,
            );
            assert_eq!(dt.as_millis(), delay);
        }
        assert_eq!(samples, 4);
        assert_eq!(d.choices, 258);
        assert_eq!(d.history, [Some(2), None, None]);
        assert_eq!(d.wait, Duration::from_millis(245));
        assert_eq!(d.capped, d.wait);
        for i in 1..=4 {
            let now = t + Duration::from_secs(i * 10);
            for (at, advance) in [(now, true), (now + Duration::from_secs(i), false)] {
                d.update(
                    at,
                    advance,
                    false,
                    Policy::Adaptive,
                    4,
                    || panic!(),
                    3,
                    || (false, None),
                    true,
                );
            }
        }
        assert_eq!(d.history, [Some(40), Some(30), Some(20)]);
        assert_eq!(d.wait, Duration::ZERO);
        assert_eq!(d.choices, 0);
    }
}

#[test]
fn last_interval_is_independent_of_stats_and_clears_with_career() {
    for live in [false, true] {
        let start = Instant::now();
        let mut d = Dashboard::default();
        let tick = |d: &mut Dashboard, ms, running| {
            d.update(
                start + Duration::from_millis(ms),
                running,
                false,
                Policy::Default,
                1,
                || None,
                0,
                || (false, None),
                live,
            );
        };
        tick(&mut d, 0, false);
        assert_eq!(d.last_interval, None);
        tick(&mut d, 100, true);
        tick(&mut d, 53200, false);
        assert_eq!(d.last_interval, Some(531));
        tick(&mut d, 119000, false);
        assert!(!d.visible());
        assert_eq!(d.last_interval, Some(531));
        tick(&mut d, 120000, true);
        tick(&mut d, 120320, false);
        assert_eq!(d.last_interval, Some(3));
        d = Dashboard::default();
        assert_eq!(d.last_interval, None);
    }
}

#[test]
fn match_transition_preserves_only_the_previous_interval() {
    let mut d = Dashboard::default();
    d.last_interval = Some(431);
    d.clock.observe(Instant::now(), true);
    d.leave_calendar();
    assert_eq!(d.last_interval, Some(431));
    assert!(!d.visible());
    assert_eq!(Dashboard::default().last_interval, None);
}
