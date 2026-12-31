// rustc --edition=2021 --test verification/client_tests.rs -o client-tests
// Standalone logic tests on the host, without the game SDK.
#![allow(dead_code)]
#[path = "../src/motion.rs"] mod motion;
#[path = "../src/theme.rs"] mod theme;
#[path = "../src/menu.rs"] mod menu;
#[path = "../src/adaptive.rs"]
mod adaptive;
#[path = "../src/image_check.rs"]
mod image_check;
#[path = "../src/calendar.rs"]
mod calendar;
#[path = "../src/dashboard.rs"]
mod dashboard;
#[path = "../src/guide.rs"]
mod guide;
#[path = "../src/advance_time.rs"]
mod advance_time;
mod match_report {
    include!("../src/match_report.rs");

    // Twenty-four observed Head Coach fixtures, including the two kickoffs
    // at Feb 6, 16:30. The notification column is only an independent check.
    #[test]
    fn head_coach_uses_results_even_if_the_last_event_is_missing() {
        let fixture = include_str!("coach-fixtures.csv");
        let rows: Vec<_> = fixture.lines().skip(1).map(|line| {
            let cols: Vec<_> = line.split(',').collect();
            (cols[0].parse::<usize>().unwrap(), cols)
        }).collect();
        assert_eq!(rows.len(), 24);
        assert_eq!(rows.iter().filter(|(_, r)| r[6] == "1").count(), 17);
        let start = (2026, 2, 4, 9, 0);
        let end = (2026, 2, 6, 16, 30);
        let read = |status: usize| {
            Schedule::read(start, rows.iter().map(|r| r.0).collect(), |id, field| {
                let r = &rows.iter().find(|r| r.0 == id)?.1;
                match field {
                    "date" => Some(format!(r#""{}""#, r[1])),
                    "team1" => Some(format!(r#"{{"Normal":{}}}"#, r[2])),
                    "team2" => Some(format!(r#"{{"Normal":{}}}"#, r[3])),
                    "running_state" if r[status] == "End" => {
                        // Scores are irrelevant to this decision.
                        Some(r#"{"End":{"team1_score":2,"team2_score":0}}"#.into())
                    }
                    "running_state" => Some(format!(r#""{}""#, r[status])),
                    _ => None,
                }
            }, || false)
        };
        let mut report = Report::default();
        report.observe(Some(start), None, |_| read(4));
        report.observe(Some(start), Some(end), |_| read(5));
        assert_eq!(report.count(), Some(18));
    }
}

#[cfg(test)]
mod integrated {
    use super::{adaptive::Policy, dashboard::Dashboard};
    use std::time::{Duration, Instant};

    // A real decision spans the CPU sampler, clock and pacing deadline. Test
    // the delay requested by the client, without relying on the host scheduler.
    #[test]
    fn policy_changes_sleeps_only_inside_centered_waits() {
        let start = Instant::now();
        for (cpu, delay) in [(1_000_000, 0), (2_600_000, 33_334), (3_100_000, 150_000)] {
            for live in [true, false] {
                let mut d = Dashboard::default();
                for frame in 0..=16 {
                    let at = start + Duration::from_millis(frame * 50);
                    let pause = d.update(
                        at,
                        true,
                        true,
                        Policy::Adaptive,
                        4,
                        || Some(frame * cpu / 16),
                        0,
                        || {
                            assert!(live);
                            (false, Some(8))
                        },
                        live,
                    );
                    assert_eq!(pause.as_micros(), if frame == 16 { delay } else { 0 });
                }
                // Pressing Stop, showing a weekly panel, or entering a new
                // wait should never inherit a deadline from the old interval.
                for (ms, progress, wait) in
                    [(805, false, false), (820, true, false), (850, true, true)]
                {
                    let pause = d.update(
                        start + Duration::from_millis(ms),
                        progress,
                        wait,
                        Policy::Adaptive,
                        4,
                        || {
                            assert!(wait);
                            Some(cpu)
                        },
                        0,
                        || (!wait, None),
                        live,
                    );
                    assert_eq!(pause, Duration::ZERO);
                }
            }
        }
    }

    #[test]
    fn default_and_fixed_do_not_sample_the_process() {
        for policy in [Policy::Default, Policy::Fixed] {
            let start = Instant::now();
            let mut d = Dashboard::default();
            for ms in 0..=3000 {
                let wait = ms >= 1000 && ms < 2000;
                let delay = d.update(
                    start + Duration::from_millis(ms),
                    true,
                    wait,
                    policy,
                    4,
                    || panic!("unexpected CPU sample"),
                    0,
                    || panic!("hidden HUD"),
                    false,
                );
                assert_eq!(
                    delay.as_millis(),
                    if policy == Policy::Fixed && ms > 1000 && wait {
                        124
                    } else {
                        0
                    }
                );
            }
        }
    }
}

#[test]
fn saturated_cpu_does_not_add_sleep_to_late_frames() {
    use std::time::{Duration, Instant};
    let start = Instant::now();
    let mut d = dashboard::Dashboard::default();
    for ms in [0, 200, 400, 600, 800, 1000, 1050] {
        let delay = d.update(
            start + Duration::from_millis(ms),
            true,
            true,
            adaptive::Policy::Adaptive,
            4,
            || Some(ms * 4000),
            0,
            || panic!("no HUD"),
            false,
        );
        assert_eq!(delay.as_millis(), if ms == 1050 { 150 } else { 0 });
    }
}

#[test]
fn two_quick_advances_take_independent_baselines_and_expire() {
    use std::time::{Duration, Instant};
    let base = Instant::now();
    let mut panel = dashboard::Dashboard::default();
    let mut reads = vec![];
    // The next advance begins before the previous five-second result expires.
    for (ms, busy, hour, minute) in [
        (0, true, 9, 0),
        (100, true, 9, 0),
        (200, false, 16, 30),
        (450, false, 16, 30),
        (500, true, 16, 30),
        (600, true, 16, 30),
        (700, false, 23, 50),
        (950, false, 23, 50),
        (5700, false, 23, 50),
    ] {
        let now = base + Duration::from_millis(ms);
        let delay = panel.update(
            now, busy, false, adaptive::Policy::Adaptive, 4,
            || panic!("no match wait"), 0, || (true, None), true,
        );
        panel.observe_summary(now, || {
            reads.push(ms);
            Some((2026, 2, 4, hour, minute))
        }, |_| panic!("no schedule"), |_| None);
        assert_eq!(delay, Duration::ZERO);
        assert_eq!(panel.visible(), ms < 5700);
    }
    assert_eq!(reads, [0, 200, 450, 500, 700, 950]);
}

#[test]
fn adaptive_heavy_wait_and_fixed_are_distinct() {
    use adaptive::Policy;
    use std::time::{Duration, Instant};
    let start = Instant::now();
    let mut panel = dashboard::Dashboard::default();
    let mut frame = |ms, waiting, policy, cpu| {
        panel.update(
            start + Duration::from_millis(ms),
            true, waiting, policy, 4, || cpu, 0, || (false, Some(1)), true,
        )
    };
    // First sample, late activation frame, then 50 ms of work on a 200 ms budget.
    assert_eq!(frame(0, true, Policy::Adaptive, Some(0)), Duration::ZERO);
    assert_eq!(frame(800, true, Policy::Adaptive, Some(3_200_000)), Duration::ZERO);
    assert_eq!(frame(850, true, Policy::Adaptive, None), Duration::from_millis(150));
    assert_eq!(frame(1100, true, Policy::Adaptive, None), Duration::ZERO);
    // The next CPU sample is unavailable. Immediately release the cap.
    assert_eq!(frame(1590, true, Policy::Adaptive, None), Duration::ZERO);
    assert_eq!(frame(1600, true, Policy::Adaptive, None), Duration::ZERO);
    assert_eq!(frame(1610, false, Policy::Adaptive, None), Duration::ZERO);
    assert_eq!(frame(1620, true, Policy::Fixed, None), Duration::ZERO);
    assert_eq!(frame(1670, true, Policy::Fixed, None), Duration::from_millis(75));
    assert_eq!(frame(1680, false, Policy::Fixed, None), Duration::ZERO);
    assert_eq!(frame(1690, true, Policy::Default, None), Duration::ZERO);
    assert_eq!(frame(1700, true, Policy::Default, None), Duration::ZERO);
}

#[test]
fn moderate_cpu_still_uses_twelve_fps_before_sustained_pressure() {
    use adaptive::Policy;
    use std::time::{Duration, Instant};
    let start = Instant::now();
    let mut panel = dashboard::Dashboard::default();
    let mut interval = |idx: u64| {
        panel.update(
            start + Duration::from_millis(60 * idx),
            true, true, Policy::Adaptive, 4,
            || Some(192_000 * idx), 0, || (false, Some(2)), true,
        )
    };
    for i in 0..14 {
        assert_eq!(interval(i), Duration::ZERO);
    }
    assert_eq!(interval(14), Duration::from_micros(23_334));
    for i in 15..28 {
        assert_eq!(interval(i), Duration::from_micros(23_334));
    }
    assert_eq!(interval(28), Duration::from_millis(140));
}

#[path = "../src/title.rs"]
mod title;
