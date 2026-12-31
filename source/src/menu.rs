// Title controls and their paint geometry share the same design-space regions.
// The samples use a 1280x800 window with 40 px bars above and below
// the 1280x720 UI. Only the boundary to the SDK converts to game coordinates.

type Pair = (&'static str, &'static str);
fn tr(ko: bool, s: Pair) -> &'static str {
    if ko {
        s.1
    } else {
        s.0
    }
}
const LABELS: [Pair; 6] = [
    ("Replays", "리플레이"),
    ("Display presets", "화면 프리셋"),
    ("AI draft", "AI 밴픽"),
    ("While simulating", "진행 중 표시"),
    ("FPS while waiting", "경기 대기 중 FPS"),
    ("Show last advance", "최근 진행 시간 표시"),
];
const SHORT: [Pair; 6] = [
    ("Replays", "리플레이"),
    ("Presets", "프리셋"),
    ("Draft", "밴픽"),
    ("Display", "표시"),
    ("Wait FPS", "대기 FPS"),
    ("Last advance", "최근 진행"),
];
const CHOICES: [&[Pair]; 6] = [
    &[
        ("Fast (fewer replays)", "빠른 진행 (일부 생략)"),
        ("Keep replays", "기본 리플레이 유지"),
    ],
    &[("Preset 1", "프리셋 1"), ("Preset 2", "프리셋 2")],
    &[
        ("Faster Days", "빠른 날짜 진행"),
        ("Smart Turbo", "스마트 터보"),
        ("Full Turbo", "풀 터보"),
    ],
    &[
        ("Off", "꺼짐"),
        ("Timer", "타이머"),
        ("Live dashboard", "실시간 현황"),
        ("Dashboard with reminders", "실시간 현황 및 알림"),
    ],
    &[
        ("Game default", "기본 설정"),
        ("Fixed 8 FPS", "8 FPS 고정"),
        ("Automatic", "자동 조절"),
        ("Auto for match and weekly waits", "주간 진행도 자동 조절"),
    ],
    &[("Off", "꺼짐"), ("On", "켜짐")],
];
const PRESET_DISPLAY: [Pair; 4] = [
    ("No live display", "현황과 타이머 숨김"),
    ("Timer only", "타이머만 표시"),
    ("Live dashboard", "실시간 현황"),
    ("Dashboard with reminders", "알림이 있는 실시간 현황"),
];
const HELP: [&[Pair]; 6] = [
    &[
        (
            "Some matches in Simple mode may have a score but no replay.",
            "간단 모드에서 일부 경기의 리플레이가 생략됩니다.",
        ),
        (
            "Keep the game’s usual replays and AI drafts in Simple mode.",
            "기본 리플레이와 AI를 유지합니다. 빠른 밴픽은 꺼집니다.",
        ),
    ],
    // A preset's description depends on the saved wait policy, not slot number.
    &[
        (
            "Keep the game’s usual frame rate.",
            "기본 프레임 속도를 유지합니다.",
        ),
        (
            "Limit the screen to 8 FPS while waiting for matches.",
            "경기 대기 중에는 8 FPS로 제한합니다.",
        ),
        (
            "Lower FPS as needed while waiting for matches.",
            "경기 대기 중 부하가 높으면 FPS를 낮춥니다.",
        ),
        (
            "Lower FPS during busy waits and weekly pauses.",
            "경기 대기와 주간 진행 정지 중 부하가 높으면 FPS를 낮춥니다.",
        ),
    ],
    &[
        (
            "The game’s AI makes every pick and ban.",
            "모든 밴픽을 기존 AI가 결정합니다.",
        ),
        (
            "Picks and bans are random while both teams have 1–3 picks. Otherwise the AI decides.",
            "양 팀이 각각 1~3명을 선택했을 때만 허용된 후보 중 무작위로 선택합니다.",
        ),
        (
            "Pick and ban at random from the available champions.",
            "해당 밴픽 내내 허용된 후보 중 무작위로 선택합니다.",
        ),
    ],
    &[
        (
            "Hide the timer and dashboard while the calendar advances.",
            "실시간 현황을 숨깁니다. 최근 기록은 별도로 설정합니다.",
        ),
        (
            "Show only how long the current advance has taken.",
            "추가 통계 없이 경과 시간만 표시합니다.",
        ),
        (
            "See elapsed time, match waits and your last three times.",
            "경과 시간과 경기 대기, 최근 기록을 표시합니다.",
        ),
        (
            "Add a date reminder to the dashboard. You still press Stop.",
            "날짜 알림을 표시합니다. 직접 정지해야 합니다.",
        ),
    ],
    &[
        (
            "Keep the game’s usual refresh rate.",
            "기본 화면 갱신 속도를 유지합니다.",
        ),
        (
            "Limit the screen to 8 FPS during match waits.",
            "경기 대기 중에는 8 FPS로 제한합니다.",
        ),
        (
            "Lower FPS as needed while waiting for matches.",
            "경기 대기 중 부하가 높으면 화면 갱신을 줄입니다.",
        ),
        (
            "Also lower FPS if weekly progress stalls under load.",
            "주간 진행 바가 오래 멈추면 부하도 확인합니다.",
        ),
    ],
    &[
        (
            "Hide the time when the five-second summary disappears.",
            "5초 동안 표시되는 요약이 사라지면 진행 시간도 숨깁니다.",
        ),
        (
            "Keep the last elapsed time visible even with the dashboard off.",
            "실시간 현황을 꺼도 최근 진행 시간을 계속 표시합니다.",
        ),
    ],
];

use crate::theme::Theme::{self, Match, Night, Wing};
use crate::motion::Mode as Motion;

// Each file is replaced atomically. If the second change fails, roll
// back the first preference. Keep the chooser open for a retry on error.
pub(crate) fn save_appearance(
    active: &mut (Theme, Motion),
    next: (Theme, Motion),
    mut write: impl FnMut(&str, &str) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let old_motion = active.1;
    if old_motion != next.1 {
        write("motion.txt", next.1.setting())?;
        active.1 = next.1;
    }
    if active.0 != next.0 {
        if let Err(error) = write("theme.txt", next.0.setting()) {
            if active.1 != old_motion && write("motion.txt", old_motion.setting()).is_ok() {
                active.1 = old_motion;
            }
            return Err(error);
        }
        active.0 = next.0;
    }
    Ok(())
}

const MOTION: [(Motion, Pair, Pair); 3] = [
    (Motion::Full, ("Full", "전체"), (
        "Animate theme art and transitions while Turbo Sim is visible.",
        "터보 심이 표시되는 동안 테마와 화면 전환에 애니메이션을 사용합니다.",
    )),
    (Motion::Reduced, ("Reduced", "최소화"), (
        "Keep theme art still and use short fades between panels.",
        "테마 그림을 멈추고 화면 전환 시 짧은 페이드 효과만 사용합니다.",
    )),
    (Motion::Off, ("Off", "끄기"), (
        "No animation. Timers, reminders and results stay visible.",
        "애니메이션 없이 타이머와 알림, 결과를 그대로 표시합니다.",
    )),
];

#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub page: Page,
    pub theme: Theme,
    // This is a local preview on the Appearance page. Only Apply commits it.
    pub motion: Motion,
    pub transition: Option<(Action, u64)>,
    pub ko: bool,
    pub active_keep: bool,
    /// Selection indices in UI order for F6 .. F10 and Show last advance.
    pub saved: [u8; 6],
    /// Raw F9 and F10 indices, including the inactive user preset.
    pub presets: [[u8; 2]; 2],
    pub failed: bool,
    pub invalid_draft: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Closed,
    Main,
    Detail(u8),
    Appearance(Theme),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Open,
    Close,
    Edit(u8),
    Set(u8, u8),
    TogglePin,
    Appearance,
    Preview(Theme),
    Motion(Motion),
    Cancel,
    Apply,
}

const KEYS: [u8; 6] = [6, 8, 7, 9, 10, 11];
const THEMES: [Theme; 3] = [Match, Wing, Night];
const SCALE: f32 = 1.5;
const BOTTOM: f32 = 742.;
type Box2 = (f32, f32, f32, f32);
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect(f32, f32, f32, f32);
impl Rect {
    fn game(self) -> Box2 {
        (
            self.0 * SCALE,
            (self.1 - 40.) * SCALE,
            self.2 * SCALE,
            self.3 * SCALE,
        )
    }
    fn inset(self, n: f32) -> Self {
        Self(self.0 + n, self.1 + n, self.2 - 2. * n, self.3 - 2. * n)
    }
    fn center_y(self) -> f32 {
        self.1 + self.3 / 2.
    }
    fn right(self) -> f32 {
        self.0 + self.2
    }
    fn cols(self, left: f32, width: f32) -> Self {
        Self(self.0 + left, self.1, width, self.3)
    }
}
// No per-frame heap allocation for animated layouts. The longest sidebar
// holds two top controls, six tabs and up to four choices.
#[derive(Default)]
struct Hits {
    slots: [Option<(Action, Rect)>; 13],
    len: usize,
}
impl Hits {
    fn push(&mut self, item: (Action, Rect)) {
        self.slots[self.len] = Some(item);
        self.len += 1;
    }
}
impl IntoIterator for Hits {
    type Item = (Action, Rect);
    type IntoIter = std::iter::Flatten<std::array::IntoIter<Option<Self::Item>, 13>>;
    fn into_iter(self) -> Self::IntoIter {
        self.slots.into_iter().flatten()
    }
}
struct Layout {
    body: Rect,
    header: Rect,
    hits: Hits,
}

impl State {
    pub fn stage(&mut self, action: Action, current: Motion) {
        match action {
            Action::Appearance | Action::Cancel => self.motion = current,
            Action::Motion(next) if matches!(self.page, Page::Appearance(_)) => {
                self.motion = next;
            }
            _ => {}
        }
    }

    // A single timestamp drives feedback. Late frames skip intermediate
    // steps. No animation queues, extra UI nodes or delays to control input.
    fn remaining(self, action: Action, now: u64) -> f32 {
        let Some((last, at)) = self.transition else { return 0. };
        if action != last || self.failed || self.motion == Motion::Off {
            return 0.;
        }
        let duration = if self.motion == Motion::Reduced { 120. } else { 180. };
        let left = 1. - (now.saturating_sub(at) as f32 / duration).min(1.);
        left * left
    }
    fn section(self) -> Option<u8> {
        match self.page {
            Page::Detail(i @ 6..=11) => Some(i),
            Page::Main if self.theme == Night => Some(11),
            _ => None,
        }
    }
    fn layout(self) -> Layout {
        use Action::*;
        let mut hits = Hits::default();
        if let Page::Appearance(_) = self.page {
            let body = Rect(77., 244., 506., 498.);
            hits.push((Cancel, Rect(538., 255., 31., 31.)));
            for (i, (mode, _, _)) in MOTION.iter().enumerate() {
                hits.push((Motion(*mode), Rect(214. + 119. * i as f32, 341., 113., 36.)));
            }
            for (n, t) in THEMES.iter().enumerate() {
                hits.push((Preview(*t), Rect(94., 394. + 93. * n as f32, 472., 84.)));
            }
            hits.push((Cancel, Rect(361., 695., 98., 33.)));
            hits.push((Apply, Rect(468., 695., 98., 33.)));
            return Layout {
                body,
                header: Rect(77., 244., 506., 52.),
                hits,
            };
        }
        let (x, w, launch, hh) = match self.theme {
            Match => (98., 464., 63., 54.),
            Wing => (82., 496., 76., 70.),
            Night => (62., 536., 92., 94.),
        };
        if self.page == Page::Closed {
            let body = Rect(x, BOTTOM - launch, w, launch);
            hits.push((Open, body));
            return Layout {
                body,
                header: body,
                hits,
            };
        }
        let rail = self.theme == Night;
        let tab = self.section();
        let count = tab.map_or(0, |key| CHOICES[(key - 6) as usize].len());
        let ch = match (rail, tab, count) {
            (true, _, 4) => 56.,
            (_, Some(7), _) => 86.,
            (true, _, _) => 77.,
            (_, _, 3) => 71.,
            _ => 62.,
        };
        let height = if rail {
            442.
        } else if tab.is_some() {
            hh + 111. + (ch + 6.) * count as f32
        } else {
            if self.theme == Wing {
                431.
            } else {
                422.
            }
        };
        let y = BOTTOM - height;
        let body = Rect(x, y, w, height);
        let header = Rect(x, y, w, hh);
        let controls_y = if rail { y + 12. } else { y + (hh - 32.) / 2. };
        hits.push((Appearance, Rect(x + w - 168., controls_y, 116., 32.)));
        hits.push((Close, Rect(x + w - 42., controls_y, 31., 32.)));
        if rail {
            for (i, k) in KEYS.into_iter().enumerate() {
                hits.push((
                    Edit(k),
                    Rect(x + 10., y + hh + 9. + 46. * i as f32, 132., 44.),
                ));
            }
        }
        if let Some(k) = tab {
            let (cx, cy, cw) = if rail {
                if k == 11 {
                    hits.push((TogglePin, Rect(x + w - 59., y + hh + 5., 46., 32.)))
                }
                (x + 164., y + hh + 42., w - 180.)
            } else {
                hits.push((Open, Rect(x + w - 124., y + hh + 7., 108., 34.)));
                (x + 14., y + hh + 48., w - 28.)
            };
            for n in 0..count {
                hits.push((Set(k, n as u8), Rect(cx, cy + n as f32 * (ch + 6.), cw, ch)));
            }
        } else {
            let (margin, rh, divider) = if self.theme == Wing {
                (15., 39., 0.)
            } else {
                (11., 38., 13.)
            };
            let mut top = y + hh;
            for k in KEYS {
                if k == 6 || k == 7 {
                    top += 32.;
                }
                if k == 11 {
                    top += divider;
                }
                hits.push((
                    if k == 11 { TogglePin } else { Edit(k) },
                    Rect(x + margin, top, w - 2. * margin, rh - 1.),
                ));
                top += rh;
            }
        }
        Layout { body, header, hits }
    }
}

pub fn buttons(state: &State) -> Vec<(Action, Box2)> {
    state
        .layout()
        .hits
        .into_iter()
        .map(|(a, r)| (a, r.game()))
        .collect()
}

impl State {
    fn text(self, en: &'static str, ko: &'static str) -> &'static str {
        tr(self.ko, (en, ko))
    }
    fn index(self, key: u8) -> usize {
        let i = (key - 6) as usize;
        (self.saved[i] as usize).min(CHOICES[i].len() - 1)
    }
    fn label(self, key: u8) -> &'static str {
        if key == 8 && self.active_keep {
            self.text("Saved for Fast", "빠른 진행용 밴픽")
        } else {
            tr(self.ko, LABELS[(key - 6) as usize])
        }
    }
    fn pending(self) -> bool {
        self.active_keep != (self.index(6) == 1)
    }
    fn value(self, key: u8) -> &'static str {
        match key {
            7 => self.text("View both", "목록 보기"),
            6 if self.pending() && self.active_keep => {
                self.text("Fast after restart", "재시작 후 빠른 진행")
            }
            6 if self.pending() => self.text("Keep after restart", "재시작 후 유지"),
            _ => tr(self.ko, CHOICES[(key - 6) as usize][self.index(key)]),
        }
    }
    fn option(self, key: u8, n: u8) -> (&'static str, &'static str) {
        if key == 7 {
            let (v, f) = if self.index(7) == n as usize {
                (self.index(9), self.index(10))
            } else {
                let [v, f] = self.presets[n as usize];
                (v.min(3) as usize, f.min(3) as usize)
            };
            (tr(self.ko, PRESET_DISPLAY[v]), tr(self.ko, HELP[1][f]))
        } else {
            let i = (key - 6) as usize;
            (
                tr(self.ko, CHOICES[i][n as usize]),
                tr(self.ko, HELP[i][n as usize]),
            )
        }
    }
    pub fn record_save(&mut self, action: Action, failed: bool) {
        self.failed = failed;
        if failed {
            if let Action::Set(key, _) = action {
                self.page = Page::Detail(key);
            }
        }
    }
    fn notice(self) -> &'static str {
        if self.failed {
            return self.text(
                "Could not save this setting. Please try again.",
                "설정을 저장하지 못했습니다. 다시 시도해 주세요.",
            );
        }
        if self.pending() && matches!(self.section(), None | Some(6)) {
            return self.text(
                "Restart to apply this change. Press F6 again to cancel.",
                "변경 사항은 재시작 후 적용됩니다. F6를 다시 누르면 취소됩니다.",
            );
        }
        if self.invalid_draft && matches!(self.section(), None | Some(8)) {
            return self.text(
                "Invalid turbo.txt. Using Faster Days. Select a draft mode to save it.",
                "turbo.txt 오류로 빠른 날짜 진행을 사용합니다. 밴픽 방식을 다시 선택하세요.",
            );
        }
        match self.section() {
            Some(7)=>self.text("F7 switches between the two. Changes to F9 and F10 are saved to the selected preset.","F7로 두 프리셋을 전환합니다. F9와 F10의 변경 사항은 선택한 프리셋에 저장됩니다."),
            Some(8) if self.active_keep=>self.text("Keep uses the game’s AI. This choice takes effect in Fast mode.","기본 AI를 유지합니다. 이 설정은 빠른 진행 모드에서 적용됩니다."),
            Some(8)=>self.text("Smart Turbo and Full Turbo can change results. Your team and fully simulated Reporter matches keep the usual AI.","스마트 터보와 풀 터보는 경기 결과에 영향을 줄 수 있습니다. 내 팀과 전체 시뮬레이션 기자 경기는 기본 AI를 사용합니다."),
            Some(11)=>self.text("This can show the time of an advance you stopped early. Leaving the career clears it.","중간에 정지한 경우에도 진행 시간이 표시될 수 있습니다. 커리어를 나가면 기록이 지워집니다."),
            Some(k)=>self.option(k,self.index(k) as u8).1,
            None if self.active_keep=>self.text("Keep uses the game’s AI. F8 saves your draft choice for Fast mode.","기본 AI를 유지합니다. F8로 빠른 진행용 밴픽을 저장합니다."),
            None if self.index(8)!=0=>self.text("Smart Turbo and Full Turbo can change results in Simple mode.","스마트 터보와 풀 터보는 간단 모드에서 경기 결과에 영향을 줄 수 있습니다."),
            _=>self.option(11,self.index(11) as u8).1,
        }
    }
}

#[cfg(target_os = "windows")]
pub use paint::draw;

#[cfg(target_os = "windows")]
mod paint {
    use super::*;
    use crate::theme;
    use mod_api_stable::{StableClient, TextAlignXV1 as Align, TextAlignYV1};
    use Align::{Center, Left, Right};
    const BASE: i32 = 100000;
    const TEXT: i32 = BASE + 20;
    const WHITE: u32 = 0xf3f5f8ff;
    const SLATE: u32 = 0x141821ff;
    const TINT: u32 = 0xb6c0d2ff;
    const GOLD: u32 = 0xffbf51ff;
    const MINT: u32 = 0x49d9bcff;
    const CYAN: u32 = 0x64e4edff;
    #[derive(Clone, Copy)]
    struct Colors {
        accent: u32,
        ink: u32,
        fg: u32,
        lo: u32,
        edge: u32,
        mid: u32,
    }
    fn palette(t: Theme) -> Colors {
        let [accent, ink, fg, lo, edge, mid] = match t {
            Match => [MINT, SLATE, WHITE, TINT, 0x343c4cff, 0x1e2532ff],
            Wing => [
                GOLD, 0x191a26ff, 0xfff4dbff, 0xc2c0caff, 0x48414cff, 0x292838ff,
            ],
            Night => [
                CYAN, 0x17192eff, 0xf4eeffff, 0xc8c6e3ff, 0x45436bff, 0x292947ff,
            ],
        };
        Colors {
            accent,
            ink,
            fg,
            lo,
            edge,
            mid,
        }
    }
    struct Painter<'c, 'a> {
        ctx: &'c mut StableClient<'a>,
        state: State,
        p: Colors,
        now: u64,
    }
    impl Painter<'_, '_> {
        fn rect(&mut self, r: Rect, z: i32, round: f32, color: u32) {
            let (x, y, w, h) = r.game();
            self.ctx
                .draw_rect("UI", x, y, w, h, BASE + z, round * SCALE, color);
        }
        fn panel(&mut self, r: Rect, z: i32, round: f32, edge: u32, color: u32) {
            self.rect(r, z, round, edge);
            self.rect(r.inset(1.), z + 1, (round - 1.).max(0.), color)
        }
        fn line(&mut self, x: f32, y: f32, u: f32, v: f32, width: f32, color: u32) {
            self.ctx.draw_line(
                "UI",
                x * SCALE,
                (y - 40.) * SCALE,
                u * SCALE,
                (v - 40.) * SCALE,
                width * SCALE,
                BASE + 16,
                color,
            );
        }
        fn text(&mut self, r: Rect, s: &str, size: f32, color: u32, align: Align) {
            self.ctx.draw_text(
                "UI",
                s,
                "asset/base/font/set/bold",
                r.game(),
                TEXT,
                size * SCALE,
                color,
                align,
                TextAlignYV1::Center,
            );
        }
        // Break descriptions on a word boundary so both languages fit in
        // at most two lines.
        fn help(&mut self, r: Rect, s: &str, color: u32) {
            let rate = if self.state.ko { 0.9 } else { 0.56 };
            let n = s.chars().count() as f32;
            let fit = |n: f32| (r.2 / (n.max(1.) * rate)).min(12.);
            if fit(n) >= 11.65 {
                self.text(r, s, 11.8, color, Left);
            } else {
                let left = s
                    .char_indices()
                    .filter(|&(_, c)| c == ' ')
                    .min_by_key(|&(i, _)| i.abs_diff(s.len() / 2))
                    .map(|(i, _)| i)
                    .unwrap_or(s.len());
                let (a, b) = s.split_at(left);
                let b = b.trim_start();
                let size = fit(a.chars().count().max(b.chars().count()) as f32).clamp(10., 11.8);
                let h = 14.5;
                self.text(Rect(r.0, r.center_y() - h, r.2, h), a, size, color, Left);
                self.text(Rect(r.0, r.center_y(), r.2, h), b, size, color, Left);
            }
        }
        fn logo(&mut self, t: Theme, x: f32, cy: f32, size: f32) {
            theme::animated_logo(
                self.ctx,
                t,
                x * SCALE,
                (cy - size / 2. - 40.) * SCALE,
                size * SCALE,
                BASE + 12,
                self.now,
                matches!(self.state.page, Page::Appearance(selected) if selected == t),
                self.state.motion == Motion::Full,
            );
        }
        fn icon(&mut self, k: u8, x: f32, y: f32, color: u32) {
            theme::glyph(
                self.ctx,
                k,
                x * SCALE,
                (y - 47.) * SCALE,
                14. * SCALE,
                BASE + 14,
                color,
            );
        }
        fn sky(&mut self, r: Rect) {
            let (x, y, w, h) = r.game();
            theme::animated_skyline(
                self.ctx, x, y, w, h, BASE + 4, self.now,
                self.state.page == Page::Appearance(Night), self.state.motion == Motion::Full,
            )
        }
        fn mark(&mut self, t: Theme, r: Rect) {
            let (x, y, w, h) = r.game();
            theme::wordmark(self.ctx, t, x, y, w, h, BASE + 15)
        }
        fn color_key(&mut self, x: f32, y: f32) {
            for (n, c) in [MINT, GOLD, 0xbf9dffff].into_iter().enumerate() {
                self.rect(Rect(x + n as f32 * 6., y - 6., 5., 12.), 12, 0., c);
            }
        }
        fn racing(&mut self, r: Rect, start: f32) {
            // The checkered ribbon is decorative, never a second progress bar.
            let h = r.3 / 8.;
            for i in 0..8 {
                let x = r.0 + start - (i as f32 - 3.5) * h * 0.36;
                let y = r.1 + h * i as f32;
                self.rect(Rect(x, y, 8., h + 0.25), 6, 0., 0xfb6847ff);
                self.rect(Rect(x + 8., y, 18., h + 0.25), 6, 0., GOLD);
                for j in 0..2 {
                    let u = x + 26. + (2 * j + i % 2) as f32 * h;
                    self.rect(Rect(u, y, h, h + 0.25), 6, 0., 0x4a4451ff);
                }
            }
        }
        fn cross(&mut self, r: Rect) {
            let x = r.0 + r.2 / 2.;
            let y = r.center_y();
            self.line(x - 5., y - 5., x + 5., y + 5., 1.65, TINT);
            self.line(x - 5., y + 5., x + 5., y - 5., 1.65, TINT);
        }
        fn arrow(&mut self, x: f32, y: f32, color: u32) {
            self.line(x, y - 4., x + 4., y, 1.7, color);
            self.line(x + 4., y, x, y + 4., 1.7, color);
        }
        fn check(&mut self, x: f32, y: f32) {
            self.line(x - 5., y - 1., x - 1., y + 3., 2., SLATE);
            self.line(x - 1., y + 3., x + 5., y - 4., 2., SLATE);
        }
        fn toggle(&mut self, x: f32, y: f32) {
            let on = self.state.index(11) == 1;
            let col = if on { self.p.accent } else { 0x5d6579ff };
            self.rect(Rect(x, y - 9., 32., 18.), 9, 9., col);
            let slide = if self.state.motion == Motion::Full {
                self.state.remaining(Action::TogglePin, self.now)
            } else { 0. };
            let position = if on { 1. - slide } else { slide };
            if on && position > 0.78 {
                self.check(x + 9., y)
            }
            self.rect(
                Rect(x + 3. + 14. * position, y - 6., 12., 12.),
                10,
                6.,
                WHITE,
            );
        }
        fn shortcut(&mut self, key: u8, x: f32, y: f32) {
            if key == 11 {
                self.icon(key, x + 9., y, self.p.fg);
                return;
            }
            let r = Rect(x, y - 10.5, 32., 21.);
            if self.state.theme != Night {
                self.rect(
                    r,
                    8,
                    3.,
                    if self.state.theme == Wing {
                        0x343342ff
                    } else {
                        0x292f3dff
                    },
                );
            }
            self.text(
                r,
                ["F6", "F7", "F8", "F9", "F10"][(key - 6) as usize],
                11.3,
                self.p.lo,
                Center,
            );
        }
        fn banner(&mut self, r: Rect, collapsed: bool) {
            let t = self.state.theme;
            let mid = r.center_y();
            let x = r.0;
            match t {
                Match => {
                    self.logo(Match, x + 18., mid, 26.);
                    self.mark(Match, Rect(x + 54., mid - 13., 88., 26.));
                    if !collapsed {
                        self.rect(Rect(x + 149., mid - 10., 1., 20.), 6, 0., 0x434854ff);
                        self.text(
                            r.cols(163., 110.),
                            self.state.text("Settings", "설정"),
                            13.,
                            self.p.lo,
                            Left,
                        );
                    }
                }
                Wing => {
                    self.rect(r.inset(1.), 3, 0., 0x262433ff);
                    self.rect(Rect(x, r.1, r.2, 3.), 6, 0., GOLD);
                    if !collapsed {
                        self.racing(Rect(x, r.1 + 3., r.2, r.3 - 3.), 245.);
                    }
                    self.logo(Wing, x + 13., mid + 1., if collapsed { 46. } else { 52. });
                    self.mark(Wing, Rect(x + 75., mid - 16., 146., 32.));
                }
                Night => {
                    self.sky(r.inset(2.));
                    self.logo(Night, x + 17., mid, 66.);
                    let y = mid - if collapsed { 21. } else { 28. };
                    self.mark(Night, Rect(x + 95., y, 176., 42.));
                    if !collapsed {
                        // Keep the caption clear of lit windows in every skyline frame.
                        let width = if self.state.ko { 38. } else { 66. };
                        self.rect(Rect(x + 90., mid + 12., width, 20.), 7, 0., 0x17172fff);
                        self.text(
                            Rect(x + 96., mid + 12., width - 6., 20.),
                            self.state.text("Settings", "설정"),
                            12.,
                            WHITE,
                            Left,
                        );
                    }
                }
            }
            if collapsed {
                let side = r.right() - 119.;
                if t == Night {
                    self.panel(
                        Rect(side, mid - 16., 101., 32.),
                        7,
                        0.,
                        0x9085b0ff,
                        0x17172fff,
                    )
                }
                self.text(
                    r.cols(r.2 - 119., 72.),
                    self.state.text("Settings", "설정"),
                    14.,
                    self.p.accent,
                    Right,
                );
                self.arrow(r.right() - 35., mid, self.p.accent);
            } else {
                self.rect(Rect(x, r.1 + r.3 - 1., r.2, 1.), 5, 0., self.p.edge);
            }
        }
        fn style_button(&mut self, r: Rect) {
            self.panel(
                r,
                8,
                if self.state.theme == Match { 4. } else { 0. },
                0x575b70ff,
                0x151a27ff,
            );
            self.color_key(r.0 + 9., r.center_y());
            self.text(
                r.cols(31., 80.),
                self.state.text("Appearance", "테마"),
                12.5,
                self.p.fg,
                Center,
            );
        }
        fn row(&mut self, k: u8, r: Rect) {
            let cs = self.p;
            let cy = r.center_y();
            let t = self.state.theme;
            let x = r.0;
            let s = self.state;
            if t == Night {
                let active = s.section() == Some(k);
                if active {
                    self.rect(r, 4, 0., 0x37325dff);
                    self.rect(r.cols(0., 3.), 5, 0., 0xbca6fbff);
                }
                self.icon(k, x + 8., cy, cs.fg);
                self.text(
                    r.cols(29., if k == 11 { 100. } else { 70. }),
                    tr(s.ko, SHORT[(k - 6) as usize]),
                    12.5,
                    if active { WHITE } else { cs.lo },
                    Left,
                );
                if k != 11 {
                    self.shortcut(k, r.right() - 33., cy);
                }
                return;
            }
            if k == 6 || k == 7 {
                let heading = match (k, t) {
                    (6, Wing) => s.text("SIMPLE MODE", "간단 모드"),
                    (6, _) => s.text("Simple mode", "간단 모드"),
                    (_, Wing) => s.text("CALENDAR", "달력"),
                    _ => s.text("Calendar", "달력"),
                };
                self.text(
                    Rect(x + 10., r.1 - 29., 218., 28.),
                    heading,
                    12.5,
                    if t == Wing { GOLD } else { cs.lo },
                    Left,
                );
            }
            let hi = k == 11 && s.index(11) == 1;
            if hi {
                self.rect(
                    r,
                    4,
                    if t == Wing { 0. } else { 4. },
                    if t == Wing { 0x39313aff } else { cs.mid },
                );
                if t == Wing {
                    self.rect(r.cols(0., 3.), 5, 0., GOLD);
                }
            }
            if t == Wing {
                self.icon(k, x + 11., cy, cs.fg);
                if k != 11 {
                    self.shortcut(k, r.right() - 42., cy);
                    self.rect(Rect(x, r.1 + r.3, r.2, 1.), 6, 0., 0x393744ff);
                }
            } else {
                self.shortcut(k, x + 8., cy);
                if k == 11 {
                    self.rect(Rect(x + 5., r.1 - 7., r.2 - 10., 1.), 6, 0., cs.edge)
                } else {
                    self.arrow(r.right() - 19., cy, cs.lo)
                }
            }
            let label_x = if t == Wing { 37. } else { 51. };
            let end = if t == Wing || k == 11 { 54. } else { 36. };
            self.text(r.cols(label_x, 147.), s.label(k), 13., cs.fg, Left);
            let color = if k == 6 && s.pending() {
                GOLD
            } else if hi {
                cs.accent
            } else if t == Wing {
                cs.fg
            } else {
                0xc9d3e3ff
            };
            self.text(
                r.cols(label_x + 141., r.2 - end - label_x - 141.),
                s.value(k),
                if k == 10 && s.index(k) == 3 { 12. } else { 13. },
                color,
                Right,
            );
            if k == 11 {
                self.toggle(r.right() - 42., cy);
            }
        }
        fn choice(&mut self, k: u8, n: u8, r: Rect) {
            let cs = self.p;
            let s = self.state;
            let selected = n as usize == s.index(k);
            let x = r.0;
            let cy = r.center_y();
            let round = if s.theme == Match { 5. } else { 0. };
            let color = if selected { cs.accent } else { cs.edge };
            let fill = match (selected, s.theme) {
                (true, Wing) => 0x332e32ff,
                (true, Night) => 0x1e3449ff,
                _ => cs.mid,
            };
            self.panel(r, 4, round, color, fill);
            if s.theme == Wing {
                self.rect(r.cols(0., 4.), 7, 0., color);
            }
            let dot = Rect(x + 11., cy - 9., 18., 18.);
            self.panel(
                dot,
                8,
                if s.theme == Match { 9. } else { 1. },
                if selected { color } else { 0x697288ff },
                if selected { color } else { fill },
            );
            if selected {
                self.check(x + 20., cy)
            }
            let (title, help) = s.option(k, n);
            let tx = x + 39.;
            let ty = cy - if r.3 >= 71. { 25. } else { 23. };
            self.text(
                Rect(tx, ty, r.2 - 51., 19.),
                title,
                13.5,
                if selected { cs.accent } else { cs.fg },
                Left,
            );
            if k == 7 {
                self.text(
                    Rect(r.right() - 80., ty, 67., 19.),
                    tr(s.ko, CHOICES[1][n as usize]),
                    11.5,
                    cs.lo,
                    Right,
                );
            }
            self.help(Rect(tx, ty + 19., r.2 - 48., 29.), help, cs.lo);
        }
        fn notice(&mut self, r: Rect) {
            let t = self.state.theme;
            let bg = match t {
                Match => 0x10141cff,
                Wing => 0x252330ff,
                Night => 0x262441ff,
            };
            self.rect(r, 4, 0., bg);
            self.rect(Rect(r.0, r.1, r.2, 1.), 5, 0., self.p.edge);
            let left = match t {
                Wing => {
                    for (i, c) in [0xff704cff, GOLD, 0xffeaacff].into_iter().enumerate() {
                        let x = r.0 + 16. + i as f32 * 7.;
                        self.line(x, r.center_y() + 7., x + 4., r.center_y() - 7., 4., c)
                    }
                    44.
                }
                Night => {
                    self.rect(
                        Rect(r.0 + 14., r.center_y() - 1., 8., 8.),
                        6,
                        0.,
                        0x6450b1ff,
                    );
                    self.rect(
                        Rect(r.0 + 18., r.center_y() - 5., 8., 8.),
                        7,
                        0.,
                        0xb496ffff,
                    );
                    38.
                }
                Match => 18.,
            };
            let col = if self.state.failed || self.state.invalid_draft || self.state.pending() {
                GOLD
            } else {
                self.p.lo
            };
            self.help(r.cols(left, r.2 - left - 12.), self.state.notice(), col);
        }
        fn feedback(&mut self, a: Action, r: Rect) {
            if self.state.motion != Motion::Full {
                return;
            }
            let amount = self.state.remaining(a, self.now);
            if amount > 0. {
                // Brief tint behind text, with the original click geometry.
                let tint = (self.p.accent & 0xffffff00) | (amount * 70.) as u32;
                self.rect(r.inset(2.), 17, 2., tint);
            }
        }
        fn settings(&mut self, layout: Layout) {
            let s = self.state;
            let t = s.theme;
            let body = layout.body;
            let cs = self.p;
            let rad = if t == Match { 8. } else { 0. };
            self.panel(
                body,
                0,
                rad,
                if t == Night { 0x615b8bff } else { cs.edge },
                cs.ink,
            );
            self.banner(layout.header, s.page == Page::Closed);
            if s.page == Page::Closed {
                return;
            }
            let y = layout.header.1 + layout.header.3;
            if let Some(k) = s.section() {
                if t == Night {
                    self.rect(Rect(body.0 + 2., y, 148., 295.), 2, 0., 0x121429ff);
                    self.text(
                        Rect(body.0 + 164., y, 287., 42.),
                        s.label(k),
                        15.,
                        cs.fg,
                        Left,
                    );
                } else {
                    self.shortcut(k, body.0 + 19., y + 24.);
                    self.text(
                        Rect(body.0 + 63., y, 254., 48.),
                        s.label(k),
                        15.,
                        cs.fg,
                        Left,
                    );
                }
            }
            for (a, r) in layout.hits {
                match a {
                    Action::Appearance => self.style_button(r),
                    Action::Close => {
                        if t == Night {
                            self.rect(r, 8, 0., 0x17172fff);
                        }
                        self.cross(r)
                    }
                    Action::Open => self.text(
                        r.cols(0., r.2 - 5.),
                        s.text("All settings", "전체 설정"),
                        12.5,
                        cs.accent,
                        Right,
                    ),
                    Action::Edit(k) => self.row(k, r),
                    Action::Set(k, n) => self.choice(k, n, r),
                    Action::TogglePin if t == Night => {
                        self.toggle(r.right() - 8. - 32., r.center_y())
                    }
                    Action::TogglePin => self.row(11, r),
                    _ => {}
                }
                self.feedback(a, r);
            }
            self.notice(Rect(body.0 + 2., BOTTOM - 53., body.2 - 4., 51.));
        }
        fn chooser(&mut self, layout: Layout, selection: Theme) {
            let s = self.state;
            let name = |t| match t {
                Match => "Match Clock",
                Wing => "Wingbeat",
                Night => "Night Relay",
            };
            let body = layout.body;
            self.panel(body, 0, 8., 0x394052ff, SLATE);
            self.color_key(98., layout.header.center_y());
            self.text(
                layout.header.cols(48., 120.),
                s.text("Appearance", "테마"),
                17.,
                WHITE,
                Left,
            );
            self.rect(Rect(243., 262., 1., 16.), 5, 0., 0x4b5566ff);
            self.text(layout.header.cols(180., 100.), "Turbo Sim", 12., TINT, Left);
            self.rect(Rect(77., 296., 506., 1.), 4, 0., 0x303643ff);
            self.text(
                Rect(97., 298., 468., 42.),
                tr(s.ko, MOTION[s.motion as usize].2),
                11.9,
                TINT,
                Left,
            );
            self.text(
                Rect(97., 341., 113., 36.),
                s.text("Motion", "애니메이션"),
                13.5,
                WHITE,
                Left,
            );
            self.rect(Rect(78., 681., 504., 59.), 2, 4., 0x10141dff);
            self.rect(Rect(78., 681., 504., 1.), 3, 0., 0x303643ff);
            if s.failed {
                self.text(
                    Rect(97., 695., 255., 33.),
                    s.text(
                        "Could not save. Please try again.",
                        "저장 실패. 다시 시도해 주세요.",
                    ),
                    12.,
                    GOLD,
                    Left,
                )
            } else {
                self.text(
                    Rect(97., 695., 80., 33.),
                    s.text("Current", "현재 테마"),
                    12.,
                    TINT,
                    Left,
                );
                self.text(Rect(169., 695., 185., 33.), name(s.theme), 12., WHITE, Left);
            }
            for (a, r) in layout.hits {
                match a {
                    Action::Motion(m) => {
                        let on = s.motion == m;
                        let accent = palette(selection).accent;
                        let bg = if on { accent } else { 0x242b39ff };
                        let fg = if on { SLATE } else { WHITE };
                        self.panel(r, 4, 4., if on { accent } else { 0x455167ff }, bg);
                        self.text(r, tr(s.ko, MOTION[m as usize].1), 13., fg, Center);
                    }
                    Action::Preview(t) => {
                        let on = selection == t;
                        let cs = palette(t);
                        let y = r.center_y();
                        let edge = if on { cs.accent } else { 0x393f50ff };
                        self.rect(r, 2, 5., edge);
                        let inner = r.inset(if on { 2. } else { 1. });
                        self.rect(
                            inner,
                            3,
                            4.,
                            if t == Match { 0x202733ff } else { 0x252534ff },
                        );
                        match t {
                            Wing => self.racing(inner, 239.),
                            Night => {
                                self.sky(inner);
                                self.rect(inner, 5, 0., 0x15152b65);
                            }
                            Match => {}
                        }
                        let (sz, sub) = match t {
                            Match => (40., s.text("Compact calendar", "간결한 달력")),
                            Wing => (52., s.text("Racing stopwatch", "레이싱 스톱워치")),
                            Night => (60., s.text("Pixel skyline", "픽셀 도시")),
                        };
                        self.logo(t, r.0 + 44. - sz / 2., y, sz);
                        self.text(
                            Rect(r.0 + 87., y - 24., 139., 26.),
                            name(t),
                            17.,
                            cs.fg,
                            Left,
                        );
                        self.text(
                            Rect(r.0 + 87., y + 3., 134., 22.),
                            sub,
                            12.,
                            0xccd3e2ff,
                            Left,
                        );
                        self.text(
                            r.cols(r.2 - 164., 106.),
                            "0:53.1",
                            if t == Match { 22. } else { 25. },
                            cs.accent,
                            Right,
                        );
                        let dot = Rect(r.right() - 34., y - 9.5, 19., 19.);
                        self.panel(
                            dot,
                            8,
                            9.,
                            if on { cs.accent } else { 0x8d95aaff },
                            if on { cs.accent } else { SLATE },
                        );
                        if on {
                            self.check(dot.0 + 9.5, y);
                        }
                    }
                    Action::Cancel if r.2 < 40. => self.cross(r),
                    Action::Cancel => {
                        self.panel(r, 6, 4., 0x455167ff, 0x1c2331ff);
                        self.text(r, s.text("Cancel", "취소"), 12.5, WHITE, Center);
                    }
                    Action::Apply => {
                        self.rect(r, 6, 4., MINT);
                        self.text(r, s.text("Apply", "적용"), 12.5, SLATE, Center);
                    }
                    _ => {}
                }
                self.feedback(a, r);
            }
        }
    }
    pub fn draw(ctx: &mut StableClient<'_>, state: &State) {
        let mut painter = Painter {
            ctx,
            state: *state,
            p: palette(state.theme),
            now: if state.motion == Motion::Off { 0 } else { crate::motion::ms() },
        };
        let layout = state.layout();
        let body = layout.body;
        if let Page::Appearance(t) = state.page {
            painter.chooser(layout, t);
        } else {
            painter.settings(layout);
        }
        if let Some((action, _)) = state.transition {
            if matches!(action, Action::Open | Action::Close | Action::Edit(_)
                    | Action::Appearance | Action::Apply | Action::Cancel) {
                let left = state.remaining(action, painter.now);
                if left > 0. {
                    // Fade in place. The true panel and its hit boxes are usable
                    // from the first frame, including at low refresh rates.
                    painter.rect(body.inset(1.), 28, 4., 0x10141d00 | (left * 145.) as u32);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn animation_preview_preserves_live_settings_and_cancel_restores_motion() {
        let mut s = State {
            theme: Wing,
            saved: [1, 1, 2, 3, 1, 1],
            page: Page::Appearance(Night),
            ..State::default()
        };
        let saved = s.saved;
        for (mode, title, help) in MOTION {
            assert!(!title.0.is_empty() && !title.1.is_empty());
            assert!(!help.0.is_empty() && !help.1.is_empty());
            s.stage(Action::Motion(mode), Motion::Reduced);
            assert_eq!(s.motion, mode);
            assert_eq!(s.theme, Wing);
            assert_eq!(s.saved, saved);
            assert_eq!(buttons(&s).iter().filter(|(a,_)| *a == Action::Motion(mode)).count(), 1);
            s.stage(Action::Cancel, Motion::Reduced);
            assert_eq!(s.motion, Motion::Reduced);
        }
    }

    #[test]
    fn appearance_apply_changes_only_requested_files() {
        let mut active = (Match, Motion::Full);
        save_appearance(&mut active, (Match, Motion::Off), |name, value| {
            assert_eq!((name, value), ("motion.txt", "off\n"));
            Ok(())
        }).unwrap();
        assert_eq!(active, (Match, Motion::Off));
        save_appearance(&mut active, (Night, Motion::Off), |name, value| {
            assert_eq!((name, value), ("theme.txt", "night\n"));
            Ok(())
        }).unwrap();
        save_appearance(&mut active, (Night, Motion::Off), |_, _| unreachable!()).unwrap();
    }

    #[test]
    fn appearance_failure_and_rollback_preserve_durable_state() {
        for fail_at in [1, 2, 3] {
            let mut writes = 0;
            let mut active = (Wing, Motion::Full);
            let result = save_appearance(&mut active, (Night, Motion::Reduced), |path, value| {
                writes += 1;
                if writes == 3 {
                    assert_eq!((path, value), ("motion.txt", "full\n"));
                }
                if writes == fail_at || (writes == 2 && fail_at == 3) {
                    return Err(std::io::Error::other("test failure"));
                }
                Ok(())
            });
            assert!(result.is_err());
            assert_eq!(active.0, Wing);
            assert_eq!(active.1, if fail_at == 3 { Motion::Reduced } else { Motion::Full });
        }
    }

    #[test]
    fn animation_feedback_expires_and_does_not_move_controls() {
        for (mode, duration) in [(Motion::Full, 180), (Motion::Reduced, 120), (Motion::Off, 0)] {
            let mut s = State { page: Page::Main, motion: mode, ..State::default() };
            let before = buttons(&s);
            s.transition = Some((Action::Open, 500));
            assert_eq!(s.remaining(Action::Open, 500) > 0., mode != Motion::Off);
            assert_eq!(s.remaining(Action::Open, 500 + duration), 0.);
            assert_eq!(s.remaining(Action::TogglePin, 500), 0.);
            assert_eq!(before, buttons(&s));
        }
    }

    #[test]
    fn all_live_buttons_are_disjoint_and_stay_on_title_map() {
        let mut regions = vec![];
        for theme in THEMES {
            for page in [Page::Closed, Page::Main, Page::Appearance(theme)]
                .into_iter()
                .chain(KEYS.map(Page::Detail))
            {
                let s = State {
                    page,
                    theme,
                    ..State::default()
                };
                let v = buttons(&s);
                for (n, (action, &(x, y, w, h))) in v.iter().map(|(a, r)| (a, r)).enumerate() {
                    // Map is x40..620 and y80..720. The launcher sits over its
                    // lower edge with clearance from the native menu on right.
                    assert!(
                        x >= 60. && y >= 60. && x + w <= 930. && y + h <= 1080. && w > 0. && h > 0.
                    );
                    for (other, (xx, yy, ww, hh)) in v.iter().copied().skip(n + 1) {
                        assert!(
                            x + w <= xx || xx + ww <= x || y + h <= yy || yy + hh <= y,
                            "{action:?} overlaps {other:?} in {page:?}"
                        );
                    }
                    if !regions.contains(&(x, y, w, h)) {
                        regions.push((x, y, w, h));
                    }
                }
                if let Page::Detail(k) = page {
                    assert_eq!(
                        v.iter()
                            .filter(|(a, _)| matches!(a,Action::Set(kk,_) if *kk==k))
                            .count(),
                        CHOICES[(k - 6) as usize].len()
                    );
                }
            }
        }
        assert!(regions.len() <= 128);
    }

    #[test]
    fn both_presets_show_user_values_in_either_language() {
        let mut s = State {
            saved: [0, 1, 2, 2, 3, 0],
            presets: [[1, 1], [0, 0]],
            ..State::default()
        };
        for ko in [true, false] {
            s.ko = ko;
            assert_eq!(
                s.option(7, 1),
                (tr(ko, PRESET_DISPLAY[2]), tr(ko, HELP[1][3]))
            );
            assert_eq!(
                s.option(7, 0),
                (tr(ko, PRESET_DISPLAY[1]), tr(ko, HELP[1][1]))
            );
        }
    }
    #[test]
    fn pending_and_active_keep_are_different() {
        let mut s = State {
            page: Page::Detail(6),
            ..State::default()
        };
        s.saved[0] = 1;
        assert!(s.value(6).contains("restart"));
        assert_eq!(s.label(8), "AI draft");
        s.active_keep = true;
        assert_eq!(s.value(6), "Keep replays");
        assert_eq!(s.label(8), "Saved for Fast");
        s.saved[0] = 0;
        assert_eq!(s.label(8), "Saved for Fast");
        assert!(s.notice().contains("Restart"));
    }
}

#[test]
fn a_failed_shortcut_opens_a_visible_error_without_changing_values() {
    for k in 6..=10 {
        let mut s = State::default();
        s.record_save(Action::Set(k, 1), true);
        assert_eq!(s.page, Page::Detail(k));
        assert_eq!(s.saved, [0;6]);
        assert!(s.notice().contains("Could not save"));
    }
}

#[test]
fn damaged_draft_config_is_visible() {
    let s = State {page:Page::Main, invalid_draft:true, ..State::default()};
    assert!(s.notice().contains("turbo.txt"));
}
