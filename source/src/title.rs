// Game UI coordinates are based on a 1920 x 1080 canvas. Each painted row
// and SDK button share these bounds, including the unclickable gaps.
pub const X: f32 = 205.;
pub const W: f32 = 580.;
pub const H: f32 = 46.;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Row {
    Replays,
    Profile,
    Draft,
    Display,
    Refresh,
}
pub const ROWS: [Row; 5] = [
    Row::Replays,
    Row::Profile,
    Row::Draft,
    Row::Display,
    Row::Refresh,
];
impl Row {
    pub fn bit(self) -> u8 {
        1 << self as u8
    }
    pub fn y(self) -> f32 {
        741. + 52. * self as u8 as f32
    }
    pub fn path(self) -> &'static str {
        match self {
            Self::Replays => "body.turbo_sim_replays",
            Self::Profile => "body.turbo_sim_profile",
            Self::Draft => "body.turbo_sim",
            Self::Display => "body.turbo_sim_display",
            Self::Refresh => "body.turbo_sim_refresh",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Replays => "F6",
            Self::Profile => "F7",
            Self::Draft => "F8",
            Self::Display => "F9",
            Self::Refresh => "F10",
        }
    }
    pub fn source(self) -> String {
        format!("{}:button {{ width: {}px; height: {}px; anchor_x: {:.7}; anchor_y: {:.7}; pivot_x: 0.5; pivot_y: 0.5; }}",
            self.path().trim_start_matches("body."),W,H,(X+W/2.)/1920.,(self.y()+H/2.)/1080.)
    }
    pub fn requested(self, clicks: u8, pressed: bool) -> bool {
        clicks & self.bit() != 0 || pressed
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rows_are_disjoint_and_tied_to_one_action() {
        for (i, row) in ROWS.into_iter().enumerate() {
            assert_eq!(row.key(), format!("F{}", 6 + i));
            assert!(row
                .source()
                .starts_with(&format!("{}:button", &row.path()[5..])));
            assert!(row.y() >= 740. && row.y() + H < 1000.);
            for other in ROWS {
                assert_eq!(row.requested(other.bit(), false), row == other);
                assert!(row.requested(other.bit(), true));
                if row != other {
                    assert_ne!(row.path(), other.path());
                    assert!((row.y() - other.y()).abs() > H);
                }
            }
        }
    }
    #[test]
    fn mouse_and_key_in_one_frame_are_one_action() {
        for row in ROWS {
            assert!(!row.requested(0, false));
            assert!(row.requested(row.bit(), true));
            assert_eq!(row.requested(row.bit(), false), row.requested(0, true));
        }
    }
}
