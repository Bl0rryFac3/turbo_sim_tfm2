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
    // Last three completed live intervals in this game session, newest first.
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
                first_count: count,
                ..Self::default()
            };
        }
        self.clock.observe(now, advancing);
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

#[cfg(target_os = "windows")]
mod ui {
    use super::*;
    use mod_api_stable::{StableClient, TextAlignXV1, TextAlignYV1};
    const WHITE: u32 = 0xffffffff;
    const DIM: u32 = 0xd6e0f2ff;
    const MINT: u32 = 0x73ffdeff;
    fn label(
        ctx: &mut StableClient<'_>,
        text: &str,
        area: (f32, f32, f32, f32),
        size: f32,
        color: u32,
    ) {
        ctx.draw_text(
            "UI",
            text,
            "asset/base/font/set/bold",
            area,
            100002,
            size,
            color,
            TextAlignXV1::Center,
            TextAlignYV1::Center,
        );
    }
    impl Dashboard {
        pub fn draw(&self, ctx: &mut StableClient<'_>, ko: bool, view: View, policy: Policy) {
            let Some((running, t)) = self.clock.display(Instant::now()) else {
                return;
            };
            let tr = |en: &'static str, kr: &'static str| if ko { kr } else { en };
            let bar_check = self.weekly && policy == Policy::Weekly;
            let elapsed = time(t);
            let wait = time((self.wait.as_millis() / 100) as u64);
            let cap = time((self.capped.as_millis() / 100) as u64);
            if view == View::Guide {
                if let Some((text, warn)) = &self.guide.line {
                    // Keep native progress, Stop and Home actions clear.
                    let y = if !running {
                        951.
                    } else if self.weekly {
                        731.
                    } else {
                        256.
                    };
                    ctx.draw_rect("UI", 520., y, 880., 48., 100000, 9., 0x101a28ff);
                    label(
                        ctx,
                        text,
                        (530., y, 860., 48.),
                        21.,
                        if *warn { 0xffce78ff } else { WHITE },
                    );
                }
            }
            if !running || view == View::Timer {
                let title = if running {
                    tr("Advancing", "날짜 진행 중")
                } else {
                    tr("Last advance", "날짜 진행 소요 시간")
                };
                let (text, w) = if matches!(view, View::Live | View::Guide) {
                    if let Some(date) = self.date.label() {
                        let times = format!(
                            "{}  {elapsed}    /    {}  {wait}    /    {}  {cap}",
                            tr("Elapsed", "경과 시간"),
                            if bar_check {
                                tr("Bar pause", "진행 바 정지")
                            } else {
                                tr("Match wait", "경기 대기")
                            },
                            tr("FPS cap", "FPS 제한"),
                        );
                        if let Some(n) = self.results.count() {
                            let results = if ko {
                                format!("완료된 경기  {n}")
                            } else {
                                format!("Matches finished  {n}")
                            };
                            (format!("{date}   |   {results}   |   {times}"), 1104.)
                        } else {
                            (format!("{date}    |    {times}"), 960.)
                        }
                    } else {
                        (
                            format!(
                                "{title}   {elapsed}     /     {}   {wait}     /     {}   {cap}",
                                if bar_check {
                                    tr("Bar pause", "진행 바 정지")
                                } else {
                                    tr("Match wait", "경기 대기")
                                },
                                tr("FPS cap time", "FPS 제한 시간")
                            ),
                            900.,
                        )
                    }
                } else {
                    (format!("{title}    {elapsed}"), 368.)
                };
                let y = if running { 784. } else { 1008. };
                let x = 960. - w / 2.;
                ctx.draw_rect("UI", x, y, w, 48., 100000, 9., 0x141923fa);
                label(ctx, &text, (x, y, w, 48.), 21., MINT);
                return;
            }
            let waiting = self.last_frame.is_some();
            let phase = if self.weekly && waiting {
                tr("Weekly bar paused", "주간 진행 바 정지").to_owned()
            } else if waiting {
                let mut s = tr("Waiting for matches", "다른 경기 계산 중").to_owned();
                if let Some(n) = self.pending {
                    s += &format!("   ·   {n}{}", tr("", "경기"));
                }
                s
            } else {
                if self.weekly {
                    tr("Weekly advance", "주간 일정 진행 중")
                } else {
                    tr("Advancing", "날짜 진행 중")
                }
                .to_owned()
            };
            let policy = policy.effective(self.weekly);
            let mode = match (policy, self.limited, waiting) {
                (Policy::Adaptive, true, _) if self.governor.cap() == Cap::Gentle => {
                    tr("Adaptive   ·   12 FPS", "자동 조절   ·   12 FPS")
                }
                (Policy::Adaptive, true, _) => tr("Adaptive   ·   5 FPS", "자동 조절   ·   5 FPS"),
                (Policy::Adaptive, _, true) => {
                    tr("Adaptive   ·   Monitoring", "자동 조절   ·   측정 중")
                }
                (Policy::Adaptive, _, _) => tr("Adaptive   ·   Ready", "자동 조절   ·   대기 중"),
                (Policy::Fixed, true, _) => tr("Fixed   ·   8 FPS", "고정   ·   8 FPS"),
                (Policy::Fixed, _, _) => tr("Fixed   ·   Ready", "고정   ·   대기 중"),
                _ => tr("Default FPS", "기본 FPS"),
            };
            let y = 794.;
            ctx.draw_rect("UI", 520., y, 880., 165., 100000, 14., 0x0c121fff);
            ctx.draw_rect("UI", 542., y + 18., 5., 24., 100001, 2., MINT);
            label(ctx, "TURBO SIM", (552., y + 5., 142., 49.), 20., MINT);
            label(ctx, &phase, (690., y + 5., 397., 49.), 21., WHITE);
            label(
                ctx,
                mode,
                (1088., y + 5., 296., 49.),
                19.,
                if self.limited { MINT } else { DIM },
            );
            ctx.draw_rect("UI", 542., y + 57., 836., 1., 100001, 0., 0x3a485dff);
            for (i, (title, value)) in [
                (tr("Elapsed", "경과 시간"), elapsed),
                (
                    if bar_check {
                        tr("Bar pause", "진행 바 정지")
                    } else {
                        tr("Waiting", "경기 대기")
                    },
                    wait,
                ),
                (tr("FPS cap time", "FPS 제한 시간"), cap),
                (
                    tr("Fast picks/bans", "빠른 밴픽 횟수"),
                    self.choices.to_string(),
                ),
            ]
            .iter()
            .enumerate()
            {
                let x = 528. + 216. * i as f32;
                if i != 0 {
                    ctx.draw_rect("UI", x, y + 76., 1., 66., 100001, 0., 0x3a485dff);
                }
                label(ctx, title, (x, y + 68., 216., 30.), 18., DIM);
                label(
                    ctx,
                    value,
                    (x, y + 97., 216., 52.),
                    30.,
                    if i == 0 { MINT } else { WHITE },
                );
            }
            let cpu = if policy == Policy::Adaptive && waiting {
                self.governor.cores_tenths.map(|n| {
                    if ko {
                        format!("게임 CPU   {}.{}코어", n / 10, n % 10)
                    } else {
                        format!("Game CPU   {}.{} cores", n / 10, n % 10)
                    }
                })
            } else {
                None
            };
            if self.history[0].is_some() || cpu.is_some() {
                let times = self
                    .history
                    .iter()
                    .flatten()
                    .map(|&t| time(t))
                    .collect::<Vec<_>>()
                    .join("   /   ");
                let mut footer = cpu.unwrap_or_default();
                if !times.is_empty() {
                    if !footer.is_empty() {
                        footer.push_str("       |       ");
                    }
                    footer += &format!("{}   {times}", tr("Recent advances", "최근 진행 시간"));
                }
                ctx.draw_rect("UI", 520., y + 168., 880., 37., 100000, 8., 0x142033ff);
                label(ctx, &footer, (520., y + 168., 880., 37.), 18., DIM);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
