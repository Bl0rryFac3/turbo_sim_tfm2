// Count scheduled series observed to finish. This never drives a calendar action.
// Do not use MatchFinished notifications here. The last batch may still be pending
// when control returns, and the reporter career has no reliable team identity.
use crate::advance_time::{valid, Stamp};
use std::time::Duration;
#[cfg(target_os = "windows")]
use std::time::Instant;

const MAX_IDS: usize = 2048;
const MAX_FIXTURES: usize = 192;
const DAYS: u32 = 7;
const MAX_SCAN: Duration = Duration::from_millis(32);

pub(crate) fn day(stamp: Stamp) -> Option<u32> {
    if !valid(&stamp) {
        return None;
    }
    let (y, m, d, _, _) = stamp;
    // March-based years put leap day at the end of the year.
    let y = y as u32 - u32::from(m <= 2);
    let m = if m <= 2 { m + 9 } else { m - 3 };
    Some(365 * y + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + d)
}

fn date(text: &str) -> Option<(Stamp, u32)> {
    let s = text.strip_prefix('"')?.strip_suffix('"')?;
    if s.len() != 19
        || !s.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            10 => b == b'T',
            13 | 16 => b == b':',
            _ => b.is_ascii_digit(),
        })
    {
        return None;
    }
    let v = (
        s[..4].parse().ok()?,
        s[5..7].parse().ok()?,
        s[8..10].parse().ok()?,
        s[11..13].parse().ok()?,
        s[14..16].parse().ok()?,
    );
    if !valid(&v) {
        return None;
    }
    let sec = s[17..].parse().ok()?;
    (sec < 60).then_some((v, sec))
}

fn team(s: &str) -> Option<usize> {
    s.strip_prefix(r#"{"Normal":"#)?
        .strip_suffix('}')?
        .parse()
        .ok()
}

#[derive(PartialEq, Eq, Debug, Clone, Copy, PartialOrd, Ord)]
enum State {
    Wait,
    Running,
    End,
}

fn state(s: &str) -> Option<State> {
    match s {
        r#""Wait""# => Some(State::Wait),
        r#""Running""# => Some(State::Running),
        _ if s.starts_with(r#"{"End":{"#)
            && s.ends_with("}}")
            && s.contains(r#""team1_score":"#)
            && s.contains(r#""team2_score":"#) =>
        {
            Some(State::End)
        }
        _ => None,
    }
}

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
struct Fixture {
    id: usize,
    at: (Stamp, u32),
    teams: (usize, usize),
    status: State,
}
#[derive(Debug)]
pub(crate) struct Schedule {
    ids: Vec<usize>,
    rows: Vec<Fixture>,
}
impl Fixture {
    // The clock can settle while background results are still arriving.
    // A player match at the exact return minute can legitimately be Running.
    fn unresolved(&self, end: Stamp, current: State) -> bool {
        (self.at.0 < end && current != State::End) || (self.at.0 == end && current == State::Wait)
    }
}

impl Schedule {
    fn read(
        start: Stamp,
        mut ids: Vec<usize>,
        mut get: impl FnMut(usize, &str) -> Option<String>,
        mut expired: impl FnMut() -> bool,
    ) -> Option<Self> {
        if ids.is_empty() || ids.len() > MAX_IDS {
            return None;
        }
        ids.sort_unstable();
        if ids.windows(2).any(|w| w[0] == w[1]) {
            return None;
        }
        let first = day(start)?;
        let mut rows = Vec::new();
        for (i, &id) in ids.iter().enumerate() {
            if i % 16 == 0 && expired() {
                return None;
            }
            let at = date(&get(id, "date")?)?;
            if !(first..first + DAYS).contains(&day(at.0)?) {
                continue;
            }
            if rows.len() == MAX_FIXTURES {
                return None;
            }
            let teams = (team(&get(id, "team1")?)?, team(&get(id, "team2")?)?);
            if teams.0 == teams.1 {
                return None;
            }
            rows.push(Fixture {
                id,
                at,
                teams,
                status: state(&get(id, "running_state")?)?,
            });
        }
        if expired() || rows.is_empty() {
            return None;
        }
        Some(Self { ids, rows })
    }

    #[cfg(target_os = "windows")]
    pub(crate) fn capture(ctx: &mod_api_stable::StableClient<'_>, start: Stamp) -> Option<Self> {
        use mod_api_stable::RecordKindV1::MatchNormal;
        let now = Instant::now();
        Self::read(
            start,
            ctx.record_ids(MatchNormal),
            |id, field| ctx.record_get_json(MatchNormal, id, field),
            || now.elapsed() >= MAX_SCAN,
        )
    }

    fn completed(&self, after: &Self, end: Stamp) -> Option<usize> {
        if self.ids != after.ids || self.rows.len() != after.rows.len() {
            return None;
        }
        let mut count = 0;
        for (&a, &b) in self.rows.iter().zip(&after.rows) {
            if (Fixture {
                status: b.status,
                ..a
            }) != b
                || b.status < a.status
                || b.unresolved(end, b.status)
            {
                return None;
            }
            if a.status != State::End && b.status == State::End {
                if b.at.0 > end {
                    return None;
                }
                count += 1;
            }
        }
        Some(count)
    }
}

// A single dashboard interval takes at most two full schedule snapshots.
// A changed endpoint suppresses the result for the rest of the summary.
#[derive(Default)]
pub(crate) enum Report {
    #[default]
    New,
    Open(Stamp, Schedule, Option<usize>),
    Ready(Stamp, usize),
    Hidden,
}
impl Report {
    // On the next clock check, try the last unfinished fixture first. The
    // cursor never caches scores. If it clears, recheck all other fixtures,
    // including earlier ones, before taking the full validation snapshot.
    pub(crate) fn waiting(
        &mut self,
        end: Stamp,
        mut get: impl FnMut(usize) -> Option<String>,
    ) -> bool {
        let Self::Open(_, initial, pending) = self else {
            return false;
        };
        let mut missing = |row: &Fixture| {
            row.at.0 <= end
                && row.status != State::End
                && get(row.id)
                    .as_deref()
                    .and_then(state)
                    .is_none_or(|current| row.unresolved(end, current))
        };
        if pending
            .and_then(|i| initial.rows.get(i))
            .is_some_and(&mut missing)
        {
            return true;
        }
        let last = pending.take();
        *pending = initial
            .rows
            .iter()
            .enumerate()
            .find(|(i, row)| Some(*i) != last && missing(row))
            .map(|(i, _)| i);
        pending.is_some()
    }

    pub(crate) fn observe(
        &mut self,
        start: Option<Stamp>,
        end: Option<Stamp>,
        capture: impl FnOnce(Stamp) -> Option<Schedule>,
    ) {
        match self {
            Self::New => {
                *self = start
                    .and_then(|s| capture(s).map(|data| Self::Open(s, data, None)))
                    .unwrap_or(Self::Hidden);
            }
            Self::Open(s, initial, _) => {
                let Some(stop) = end else { return };
                let valid_span = stop > *s
                    && day(*s)
                        .zip(day(stop))
                        .is_some_and(|(first, last)| last < first + DAYS);
                *self = if valid_span {
                    capture(*s)
                        .and_then(|last| initial.completed(&last, stop))
                        .map(|n| Self::Ready(stop, n))
                        .unwrap_or(Self::Hidden)
                } else {
                    Self::Hidden
                };
            }
            Self::Ready(at, _) if Some(*at) != end => *self = Self::Hidden,
            _ => {}
        }
    }
    pub(crate) fn count(&self) -> Option<usize> {
        match self {
            Self::Ready(_, n) => Some(*n),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const START: Stamp = (2026, 2, 4, 9, 0);
    const END: Stamp = (2026, 2, 6, 16, 30);
    const FINISHED: &str = r#"{"End":{"loser":87,"team1_score":2,"team2_score":0,"winner":81}}"#;

    fn row(id: usize, status: State) -> Fixture {
        Fixture {
            id,
            at: (END, 0),
            teams: (81, 87),
            status,
        }
    }
    fn snap(rows: Vec<Fixture>) -> Schedule {
        Schedule {
            ids: rows.iter().map(|r| r.id).collect(),
            rows,
        }
    }
    fn sample(id: usize, key: &str) -> Option<String> {
        match key {
            "date" => Some(format!(r#""2026-02-{:02}T16:30:00""#, id + 4)),
            "team1" => Some(r#"{"Normal":81}"#.to_owned()),
            "team2" => Some(r#"{"Normal":87}"#.to_owned()),
            "running_state" => Some(FINISHED.to_owned()),
            _ => None,
        }
    }
    #[test]
    fn overlapping_kickoff_and_completion_count_series_once() {
        let a = snap(vec![
            row(4, State::Wait),
            row(785, State::Wait),
            row(800, State::End),
        ]);
        let b = snap(vec![
            row(4, State::Running),
            row(785, State::End),
            row(800, State::End),
        ]);
        assert_eq!(a.completed(&b, END), Some(1));
        assert_eq!(b.completed(&b, END), Some(0));
        assert_eq!(a.completed(&b, START), None);
        assert_eq!(b.completed(&a, END), None);
    }
    #[test]
    fn reject_changed_teams_dates_ids_and_membership() {
        let x = row(10, State::Running);
        let old = snap(vec![x]);
        for change in [
            Fixture {
                at: (START, 0),
                ..x
            },
            Fixture {
                teams: (87, 81),
                ..x
            },
            Fixture { id: 11, ..x },
            Fixture {
                status: State::Wait,
                ..x
            },
        ] {
            assert_eq!(old.completed(&snap(vec![change]), END), None);
        }
        assert_eq!(old.completed(&snap(vec![]), END), None);
        let mut extra = snap(vec![x]);
        extra.ids.push(42);
        assert_eq!(old.completed(&extra, END), None);
    }
    #[test]
    fn invalid_records_and_excess_work_hide_count() {
        for ids in [vec![], vec![1, 1], (0..=MAX_IDS).collect()] {
            assert!(Schedule::read(START, ids, |_, _| panic!(), || false).is_none());
        }
        assert!(Schedule::read(START, vec![1], |_, _| panic!(), || true).is_none());
        assert!(Schedule::read(START, vec![1], |_, _| None, || false).is_none());
        assert!(Schedule::read(
            START,
            (0..=MAX_FIXTURES).collect(),
            |_, key| sample(0, key),
            || false
        )
        .is_none());
        assert!(Schedule::read(START, vec![7], sample, || false).is_none());
        let data = Schedule::read(START, vec![7, 6, 1], sample, || false).unwrap();
        assert_eq!(data.ids, [1, 6, 7]);
        assert_eq!(data.rows.len(), 2);
        assert_eq!(data.rows[1].status, State::End);
        for bad in ["", r#""Unknown""#, r#"{"End":{}}"#, "null"] {
            assert_eq!(state(bad), None);
        }
        assert_eq!(team(r#"{"TBD":0}"#), None);
    }
    #[test]
    fn strict_calendar_across_leap_and_year_boundaries() {
        for (a, b) in [
            ((2028, 2, 28, 0, 0), (2028, 3, 1, 0, 0)),
            ((2026, 12, 31, 0, 0), (2027, 1, 2, 0, 0)),
        ] {
            assert_eq!(day(b).unwrap() - day(a).unwrap(), 2);
        }
        for bad in [
            r#""2026-02-29T00:00:00""#,
            r#""2026-01-01T00:00:60""#,
            "null",
            r#""2026-02-01""#,
        ] {
            assert!(date(bad).is_none());
        }
    }
    #[test]
    fn two_reads_only_and_changed_clock_drops_result() {
        let mut r = Report::default();
        r.observe(Some(START), None, |_| {
            Some(snap(vec![row(785, State::Wait)]))
        });
        for _ in 0..500 {
            r.observe(Some(START), None, |_| panic!("busy scan"));
        }
        r.observe(Some(START), Some(END), |_| {
            Some(snap(vec![row(785, State::End)]))
        });
        r.observe(Some(START), Some(END), |_| panic!("repeat scan"));
        assert_eq!(r.count(), Some(1));
        r.observe(Some(START), None, |_| panic!());
        r.observe(Some(START), Some(END), |_| panic!());
        assert_eq!(r.count(), None);
    }
    #[test]
    fn clock_can_settle_before_results_arrive() {
        let late = (2026, 2, 6, 23, 50);
        let first = snap(vec![row(0, State::Wait), row(1, State::Wait)]);
        let partial = snap(vec![row(0, State::End), row(1, State::Wait)]);
        let running = snap(vec![row(0, State::End), row(1, State::Running)]);
        assert_eq!(first.completed(&partial, late), None);
        assert_eq!(first.completed(&running, late), None);
        assert_eq!(first.completed(&running, END), Some(1));
        let mut report = Report::Open(START, first, None);
        assert!(report.waiting(late, |_| None));
        assert!(report.waiting(late, |id| Some(
            if id == 0 { FINISHED } else { r#""Wait""# }.into()
        )));
        assert!(report.waiting(late, |_| Some(r#""Running""#.into())));
        assert_eq!(report.count(), None);
        assert!(!report.waiting(late, |_| Some(FINISHED.into())));
        report.observe(Some(START), Some(late), |_| {
            Some(snap(vec![row(0, State::End), row(1, State::End)]))
        });
        assert_eq!(report.count(), Some(2));
        assert!(!report.waiting(late, |_| panic!()));
    }
    #[test]
    fn missing_data_and_long_intervals_never_guess() {
        for end in [START, (2026, 2, 11, 0, 0), (2026, 2, 3, 0, 0)] {
            let mut r = Report::default();
            r.observe(Some(START), None, |_| Some(snap(vec![row(1, State::Wait)])));
            r.observe(Some(START), Some(end), |_| panic!());
            assert_eq!(r.count(), None);
        }
        let mut r = Report::default();
        r.observe(Some(START), None, |_| None);
        r.observe(Some(START), Some(END), |_| panic!());
        assert_eq!(r.count(), None);
    }

    #[test]
    fn late_fixture_is_polled_first_and_earlier_changes_still_block() {
        let rows = (0..24).map(|id| row(id, State::Wait)).collect();
        let mut report = Report::Open(START, snap(rows), None);
        let mut calls = 0;
        for _ in 0..12 {
            assert!(report.waiting(END, |id| {
                calls += 1;
                (id != 23).then(|| FINISHED.into())
            }));
        }
        assert_eq!(calls, 35);
        assert!(report.waiting(END, |id| (id != 2).then(|| FINISHED.into())));
        assert_eq!(report.count(), None);
        assert!(!report.waiting(END, |_| Some(FINISHED.into())));
        // A late schedule change must still prevent the result being shown.
        report.observe(Some(START), Some(END), |_| {
            Some(snap(vec![row(2, State::End)]))
        });
        assert_eq!(report.count(), None);
    }

    #[test]
    fn shortened_interval_does_not_wait_for_future_fixture() {
        let mut report = Report::Open(START, snap(vec![row(0, State::Wait)]), None);
        assert!(report.waiting(END, |_| None));
        assert!(!report.waiting((2026, 2, 5, 23, 50), |_| panic!("future record")));
    }
}
