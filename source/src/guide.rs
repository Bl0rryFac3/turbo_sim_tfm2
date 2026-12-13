// A read-only reminder. The game controls advancement, all prompts and Stop.
// Only advance_time's settled return clock may classify the final result.
use crate::advance_time::{valid, Stamp};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Target {
    #[default]
    Home,
    Date(Stamp),
    Invalid,
}

fn digits(s: &str, min: usize, max: usize) -> Option<u32> {
    ((min..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit()))
        .then(|| s.parse().ok())
        .flatten()
}
fn time(s: &str) -> Option<(u32, u32)> {
    let (h, m) = s.split_once(':')?;
    Some((digits(h, 2, 2)?, digits(m, 2, 2)?))
}
fn stamp(y: &str, m: &str, d: &str, hm: &str) -> Option<Stamp> {
    let (h, minute) = time(hm)?;
    let result = (
        digits(y, 4, 4)? as i32,
        digits(m, 1, 2)?,
        digits(d, 1, 2)?,
        h,
        minute,
    );
    valid(&result).then_some(result)
}
impl Target {
    pub fn parse(input: &str) -> Self {
        let input = input.trim_start_matches('\u{feff}').trim();
        if input == "home" {
            return Self::Home;
        }
        let parse = || {
            if input.len() != 16 {
                return None;
            }
            let (date, hm) = input.split_once(' ')?;
            let (y, md) = date.split_once('-')?;
            let (m, d) = md.split_once('-')?;
            stamp(y, m, d, hm)
        };
        parse().map(Self::Date).unwrap_or(Self::Invalid)
    }
}

// Read both fields from the same centered popup. Never infer its month or
// year from the start of an interval, a team ID, or a schedule prediction.
pub(crate) fn popup(month: &str, day: &str) -> Option<Stamp> {
    let (m, y) = if let Some((year, month)) = month
        .trim()
        .strip_suffix('월')
        .and_then(|s| s.split_once('년'))
    {
        (month.trim(), year.trim())
    } else {
        month.trim().split_once('/')?
    };
    let mut parts = day.split_ascii_whitespace();
    let at = stamp(y, m, parts.next()?, parts.next()?)?;
    parts.next().is_none().then_some(at)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reading {
    Full(Stamp),
    // The 0.8.0 renderer resolves month and year internally. The SDK
    // exposes only a resource key, the number/time and the weekday key.
    Partial {
        weekday: usize,
        day: u32,
        hour: u32,
        minute: u32,
    },
}
impl Reading {
    pub fn parse(
        month: &str,
        line: &str,
        weekday: impl FnOnce() -> Option<String>,
    ) -> Option<Self> {
        if let Some(at) = popup(month, line) {
            return Some(Self::Full(at));
        }
        if month != "#asset/base/text/ui?loading.year_month" {
            return None;
        }
        let key = weekday()?;
        let tag = key.strip_prefix("#asset/base/text/ui?weekday.")?;
        let weekday = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"]
            .iter()
            .position(|&s| s == tag)?;
        let mut fields = line.split_ascii_whitespace();
        let day = digits(fields.next()?, 1, 2)?;
        let (hour, minute) = time(fields.next()?)?;
        (fields.next().is_none() && (1..=31).contains(&day) && hour < 24 && minute < 60).then_some(
            Self::Partial {
                weekday,
                day,
                hour,
                minute,
            },
        )
    }
    // This cue asks the player to verify the month. It never supplies a
    // date for the result. Refuse far-away dates that recur in other months.
    fn check_month(self, start: Stamp, target: Stamp) -> bool {
        let Self::Partial {
            weekday,
            day,
            hour,
            minute,
        } = self
        else {
            return false;
        };
        let Some(from) = crate::match_report::day(start) else {
            return false;
        };
        let Some(to) = crate::match_report::day(target) else {
            return false;
        };
        // Day 1 (March 1, year 0) is a Wednesday in the Gregorian calendar.
        target > start
            && (from..=from + 6).contains(&to)
            && ((to + 1) % 7) as usize == weekday
            && target.2 == day
            && (hour, minute) >= (target.3, target.4)
    }
}

fn safe_line(s: String) -> Option<String> {
    // No help markup, raw resource keys, control characters or hidden IDs.
    let t = s.trim();
    let safe = !t.is_empty()
        && t.chars().count() <= 38
        && t.chars()
            .all(|c| c.is_alphanumeric() || " /:.-(),'+·".contains(c));
    safe.then(|| t.to_owned())
}
#[derive(Default)]
pub(crate) struct Guide {
    initial: Option<String>,
    opened: bool,
    checked: Option<Instant>,
    previous: Option<(Stamp, String)>,
    pub(crate) line: Option<(String, bool)>,
}
impl Guide {
    pub fn observe(
        &mut self,
        now: Instant,
        running: bool,
        start: Option<Stamp>,
        end: Option<Stamp>,
        target: Target,
        ko: bool,
        agenda: impl FnOnce() -> Option<String>,
        panel: impl FnOnce() -> Option<(Reading, bool)>,
    ) {
        // The end may become unstable while late results arrive. Invalidate
        // immediately even when our next UI sample is not yet due.
        if !running && end.is_none() {
            self.line = None;
            self.previous = None;
            self.checked = None;
            return;
        }
        if self.checked.is_some_and(|t| {
            now.saturating_duration_since(t)
                < Duration::from_millis(if running { 100 } else { 250 })
        }) {
            return;
        }
        self.checked = Some(now);
        let tr = |en: &'static str, kr: &'static str| if ko { kr } else { en };
        self.line = match target {
            Target::Invalid => Some((
                tr(
                    "Invalid target.txt  ·  Use YYYY-MM-DD HH:MM or home",
                    "target.txt 오류  ·  YYYY-MM-DD HH:MM 또는 home 입력",
                )
                .into(),
                true,
            )),
            Target::Home if running => {
                if !self.opened {
                    self.opened = true;
                    self.initial = agenda().and_then(safe_line);
                    self.line = self.initial.as_ref().map(|a| {
                        (
                            format!("{}   ·   {a}", tr("Home at start", "시작 시 홈 일정")),
                            false,
                        )
                    });
                }
                return;
            }
            Target::Home => {
                let next = end.zip(agenda().and_then(safe_line));
                let show = next
                    .as_ref()
                    .filter(|_| next == self.previous)
                    .map(|(_, a)| {
                        (
                            format!("{}   ·   {a}", tr("Home now", "현재 홈 일정")),
                            false,
                        )
                    });
                self.previous = next;
                show
            }
            Target::Date(goal) => {
                let Some(start) = start else {
                    self.line = None;
                    return;
                };
                let (y, m, d, h, min) = goal;
                let (message, warn) = if goal <= start {
                    (tr("Already due at start", "시작 전에 이미 도달"), true)
                } else if running {
                    match panel() {
                        Some((r, true)) if r.check_month(start, goal) => (
                            tr("Check month · Stop manually", "월 확인 후 직접 멈추세요"),
                            true,
                        ),
                        Some((r, false)) if r.check_month(start, goal) => {
                            (tr("Check month and time", "월과 시각을 확인하세요"), true)
                        }
                        Some((Reading::Full(t), stop)) if valid(&t) && t >= goal => (
                            if stop {
                                tr(
                                    "At or past target · Stop manually",
                                    "목표 도달 또는 경과 · 직접 멈추세요",
                                )
                            } else {
                                tr("At or past target", "목표 도달 또는 경과")
                            },
                            true,
                        ),
                        Some((Reading::Full(t), _)) if !valid(&t) || t < start => (
                            tr(
                                "Check on return · no auto-stop",
                                "복귀 후 확인 · 자동 정지 안 됨",
                            ),
                            false,
                        ),
                        Some((_, true)) => (
                            tr(
                                "Manual Stop · time may pass",
                                "직접 멈추기 · 시간 초과 가능",
                            ),
                            false,
                        ),
                        _ => (
                            tr(
                                "Check on return · no auto-stop",
                                "복귀 후 확인 · 자동 정지 안 됨",
                            ),
                            false,
                        ),
                    }
                } else {
                    match end {
                        Some(t) if t > start && t < goal => {
                            (tr("Returned before target", "목표 전에 복귀"), false)
                        }
                        Some(t) if t == goal => {
                            (tr("Returned at target", "목표 시각에 복귀"), false)
                        }
                        Some(t) if t > goal => {
                            (tr("Returned after target", "목표가 지난 뒤 복귀"), true)
                        }
                        _ => {
                            self.line = None;
                            return;
                        }
                    }
                };
                Some((
                    format!(
                        "{}   {y:04}-{m:02}-{d:02}  {h:02}:{min:02}    |    {message}",
                        tr("Reminder", "알림")
                    ),
                    warn,
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const START: Stamp = (2026, 2, 4, 9, 0);
    const GOAL: Stamp = (2026, 2, 6, 16, 30);

    #[test]
    fn strict_targets_and_dates() {
        assert_eq!(Target::parse("home\r\n"), Target::Home);
        assert_eq!(
            Target::parse("\u{feff}2026-02-06 16:30\r\n"),
            Target::Date(GOAL)
        );
        for value in [
            "",
            "2026-2-06 16:30",
            "2026-02-29 09:00",
            "1970-01-01 00:00",
            "2026-02-03 24:00",
            "2026-02-04 09:60",
            "2026-02-04 10:00!",
            "2026-02-06 12:01\nhome",
            "1900-02-29 23:00",
            "2026-🟤-04 10:30",
        ] {
            assert_eq!(Target::parse(value), Target::Invalid);
        }
        assert_eq!(
            Target::parse("2000-02-29 00:01"),
            Target::Date((2000, 2, 29, 0, 1))
        );
    }
    #[test]
    fn english_and_korean_popup_templates() {
        assert_eq!(popup("2/2026", "6  16:30"), Some(GOAL));
        assert_eq!(popup("2026년 2월", "6  16:30"), Some(GOAL));
        for (m, d) in [
            ("2/2026", "6"),
            ("2/2026", "31  16:30"),
            ("#asset/base/text", "6 16:30"),
            ("2026", "6 16:30"),
            ("2/2026", "6 16:30 7"),
            ("2/2026", "6 1:00"),
        ] {
            assert!(popup(m, d).is_none());
        }
    }
    #[test]
    fn only_use_the_first_agenda_and_require_settled_home_on_return() {
        let mut guide = Guide::default();
        let base = Instant::now();
        let mut step = |ms, run, end, text: Option<&str>| {
            guide.observe(
                base + Duration::from_millis(ms),
                run,
                Some(START),
                end,
                Target::Home,
                false,
                || {
                    assert!(ms != 500);
                    text.map(str::to_owned)
                },
                || panic!("no date mode"),
            );
            guide.line.clone().map(|v| v.0)
        };
        assert!(step(0, true, None, Some("Our match at 17:30 (Head Coach)"))
            .unwrap()
            .contains("Home at start"));
        assert!(step(500, true, None, None).unwrap().contains("17:30"));
        assert!(step(700, false, None, None).is_none());
        assert!(step(950, false, Some(GOAL), Some("Unread News 2")).is_none());
        assert!(step(1200, false, Some(GOAL), Some("Unread News 1")).is_none());
        assert!(step(1450, false, Some(GOAL), Some("Unread News 1"))
            .unwrap()
            .contains("Home now"));
        assert!(step(1500, false, None, None).is_none());
        assert!(step(1800, false, Some(GOAL), Some("Unread News 1")).is_none());
        assert!(step(2050, false, Some(GOAL), None).is_none());
    }
    #[test]
    fn real_popup_keys_cannot_confirm_a_month_or_a_distant_goal() {
        let partial = |value: &str, tag: &str| {
            Reading::parse("#asset/base/text/ui?loading.year_month", value, || {
                Some(format!("#asset/base/text/ui?weekday.{tag}"))
            })
        };
        assert!(partial("6  16:30", "fri").unwrap().check_month(START, GOAL));
        assert!(!partial("6  16:29", "fri").unwrap().check_month(START, GOAL));
        assert!(!partial("6  16:35", "thu").unwrap().check_month(START, GOAL));
        assert!(!partial("6  16:35", "fri")
            .unwrap()
            .check_month(START, (2026, 3, 6, 16, 30)));
        assert!(partial("4  09:15", "wed")
            .unwrap()
            .check_month(START, (2026, 2, 4, 9, 10)));
        assert!(partial("1  00:05", "thu")
            .unwrap()
            .check_month((2025, 12, 30, 17, 30), (2026, 1, 1, 0, 0)));
        assert!(partial("29  18:00", "thu")
            .unwrap()
            .check_month((2024, 2, 28, 9, 0), (2024, 2, 29, 18, 0)));
        for bad in ["0  09:10", "32  09:10", "4 24:00", "4 16:30 99", "4 12:60"] {
            assert!(partial(bad, "wed").is_none());
        }
        assert!(partial("4 09:30", "unknown").is_none());
        assert!(Reading::parse("2/2026", "6 16:30", || panic!()) == Some(Reading::Full(GOAL)));
        assert!(Reading::parse("unknown", "6 16:30", || panic!()).is_none());
    }
    #[test]
    fn unknown_labels_hide_and_korean_is_preserved() {
        for bad in [
            "",
            "#asset/base/text",
            "123\n456",
            "{Month}/{Day}",
            "a\u{202e}b",
            "123456789012345678901234567890123456789",
        ] {
            assert!(safe_line(bad.into()).is_none());
        }
        for ok in [
            "2월 6일 16:30 다음 경기",
            "Match day Wed 2/4",
            "Today's Matches",
            "16:30 우리 경기",
        ] {
            assert!(safe_line(ok.into()).is_some());
        }
    }
    #[test]
    fn no_false_deadline_on_stale_or_absent_popup() {
        let mut g = Guide::default();
        let base = Instant::now();
        let mut step = |ms, read: Option<(Stamp, bool)>| {
            g.observe(
                base + Duration::from_millis(ms),
                true,
                Some(START),
                None,
                Target::Date(GOAL),
                false,
                || panic!("no agenda"),
                || read.map(|(t, b)| (Reading::Full(t), b)),
            );
            g.line.clone().unwrap()
        };
        assert!(step(0, Some((START, true))).0.contains("Manual Stop"));
        assert!(step(100, Some((GOAL, true))).1);
        assert!(!step(200, None).1);
        assert!(step(300, Some(((2025, 12, 31, 17, 0), true)))
            .0
            .contains("Check on return"));
        assert!(!step(400, Some((GOAL, false))).0.contains("Stop manually"));
    }
    #[test]
    fn actual_return_can_be_early_exact_late_or_already_due() {
        let before = (2026, 2, 6, 16, 0);
        let after = (2026, 2, 6, 17, 0);
        for (start, end, expected) in [
            (START, before, "before target"),
            (START, GOAL, "at target"),
            (START, after, "after target"),
            (GOAL, after, "Already due"),
        ] {
            let mut g = Guide::default();
            g.observe(
                Instant::now(),
                false,
                Some(start),
                Some(end),
                Target::Date(GOAL),
                false,
                || panic!(),
                || panic!(),
            );
            assert!(g.line.unwrap().0.contains(expected));
        }
    }
    #[test]
    fn summary_clears_on_missing_or_revised_clock() {
        let mut g = Guide::default();
        let now = Instant::now();
        for (i, end) in [Some(GOAL), None, Some((2026, 2, 6, 17, 0))]
            .into_iter()
            .enumerate()
        {
            g.observe(
                now + Duration::from_millis(i as u64),
                false,
                Some(START),
                end,
                Target::Date(GOAL),
                true,
                || panic!(),
                || panic!(),
            );
            assert_eq!(g.line.is_some(), end.is_some());
        }
        assert!(g.line.unwrap().0.contains("지난 뒤"));
    }
}
