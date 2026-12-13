// Wall time of the game's calendar progress panel. The server and the player
// own calendar progression. No persistent game options are changed.
use std::time::{Duration, Instant};

const RESULT_LIFETIME: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Default)]
pub(crate) enum Clock {
    #[default]
    Idle,
    Running(Instant),
    Finished {
        at: Instant,
        elapsed: Duration,
    },
}

impl Clock {
    pub(crate) fn observe(&mut self, now: Instant, advancing: bool) {
        match (*self, advancing) {
            (Self::Running(_), true) => {}
            (_, true) => *self = Self::Running(now),
            (Self::Running(start), false) => {
                *self = Self::Finished {
                    at: now,
                    elapsed: now.saturating_duration_since(start),
                };
            }
            (Self::Finished { at, .. }, false)
                if now.saturating_duration_since(at) >= RESULT_LIFETIME =>
            {
                *self = Self::Idle;
            }
            _ => {}
        }
    }

    pub(crate) fn display(&self, now: Instant) -> Option<(bool, u64)> {
        let (running, duration) = match *self {
            Self::Idle => return None,
            Self::Running(start) => (true, now.saturating_duration_since(start)),
            Self::Finished { elapsed, .. } => (false, elapsed),
        };
        Some((running, (duration.as_millis() / 100) as u64))
    }
}

// The game writes a flat config/game/base.json. Default to English when the
// language setting cannot be read. Never write to the game's own config.
pub(crate) fn korean(config: &str) -> bool {
    config
        .trim()
        .trim_start_matches('{')
        .trim_end_matches('}')
        .split(',')
        .any(|pair| {
            let Some((key, value)) = pair.split_once(':') else {
                return false;
            };
            key.trim() == r#""lang""#
                && matches!(value.trim(), r#""ko""# | r#""ko-KR""# | r#""ko-kr""#)
        })
}

// Opt-in client pacing only during "Calculating other matches".
// Use a fresh deadline each frame. Never accumulate late frames or sleep
// on the first frame after entering a wait.

pub(crate) fn refresh_delay(previous: Option<Instant>, now: Instant, period: Duration) -> Duration {
    match previous {
        Some(last) if now >= last => period.saturating_sub(now - last),
        _ => Duration::ZERO,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pacing_is_explicit_and_never_adds_a_second_frame_to_a_late_update() {
        let t = Instant::now();
        assert_eq!(
            refresh_delay(None, t, Duration::from_millis(125)),
            Duration::ZERO
        );
        for ms in [0, 1, 62, 124, 125, 126, 500, 20_000] {
            let delay = refresh_delay(
                Some(t),
                t + Duration::from_millis(ms),
                Duration::from_millis(125),
            );
            assert_eq!(delay, Duration::from_millis(125_u64.saturating_sub(ms)));
        }
    }

    #[test]
    fn elapsed_time_does_not_reset_on_repeated_frames() {
        let mut clock = Clock::Idle;
        let t = Instant::now();
        clock.observe(t, false);
        assert_eq!(clock.display(t), None);
        clock.observe(t, true);
        clock.observe(t + Duration::from_millis(1234), true);
        assert_eq!(
            clock.display(t + Duration::from_millis(1360)),
            Some((true, 13))
        );
        let stop = t + Duration::from_millis(5609);
        clock.observe(stop, false);
        clock.observe(stop + Duration::from_secs(4), false);
        assert_eq!(
            clock.display(stop + Duration::from_secs(4)),
            Some((false, 56))
        );
        clock.observe(stop + RESULT_LIFETIME, false);
        assert_eq!(clock.display(stop + RESULT_LIFETIME), None);
    }
    #[test]
    fn immediately_restarting_starts_a_new_measurement() {
        let mut clock = Clock::Idle;
        let t = Instant::now();
        clock.observe(t, true);
        clock.observe(t + Duration::from_secs(75), false);
        clock.observe(t + Duration::from_secs(76), true);
        assert_eq!(clock.display(t + Duration::from_secs(77)), Some((true, 10)));
    }
    #[test]
    fn language_uses_only_the_game_setting() {
        assert!(korean(r#"{"lang":"ko","log":false}"#));
        assert!(korean(r#"{ "test":23, "lang" : "ko" }"#));
        assert!(!korean(r#"{"lang":"en","name":"ko"}"#));
        assert!(!korean(""));
    }
}

// Reading this preference happens once, before any calendar shortcuts are
// selected. Changing it at the title never mutates a running match.
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub(crate) enum ReplayMode {
    #[default]
    Fast,
    Keep,
}
impl ReplayMode {
    pub fn parse(raw: &str) -> Self {
        match raw.trim_start_matches('\u{feff}').trim() {
            "fast" => Self::Fast,
            // An invalid existing file cannot silently discard replays.
            _ => Self::Keep,
        }
    }
    pub fn setting(self) -> &'static str {
        match self {
            Self::Fast => "fast\n",
            Self::Keep => "keep\n",
        }
    }
    pub fn other(self) -> Self {
        match self {
            Self::Fast => Self::Keep,
            Self::Keep => Self::Fast,
        }
    }
}
#[cfg(test)]
#[test]
fn replay_preference_roundtrip_and_undo() {
    use ReplayMode::*;
    for m in [Fast, Keep] {
        assert_eq!(ReplayMode::parse(m.setting()), m);
        assert_eq!(m.other().other(), m);
    }
    for s in ["", "off", "Fast", "broken", "keep"] {
        assert_eq!(ReplayMode::parse(s), Keep);
    }
    assert_eq!(ReplayMode::parse("\u{feff}fast\r\n"), Fast);
}

// Fold press/release pairs from one SDK frame. A long title-frame stall
// can batch two taps, and the second one should cancel the first.
// A click and a single hotkey in one frame represent the same request.
pub(crate) fn replay_request(clicked: bool, events: impl Iterator<Item = bool>) -> bool {
    let mut held = false;
    let mut toggle = false;
    for pressed in events {
        if pressed && !held {
            toggle = !toggle;
        }
        held = pressed;
    }
    clicked || toggle
}

#[test]
fn replay_clicks_and_taps_in_one_frame() {
    let key = |v: &[bool]| replay_request(false, v.iter().copied());
    assert!(!key(&[]));
    assert!(!key(&[false]));
    assert!(key(&[true, false]));
    assert!(key(&[true, true, false]));
    assert!(!key(&[true, false, true, false]));
    assert!(key(&[true, false, true, false, true]));
    assert!(replay_request(true, std::iter::empty()));
    assert!(replay_request(true, [true].into_iter()));
}
