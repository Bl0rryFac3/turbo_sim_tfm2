use crate::title::{Row, H, ROWS, W, X};
use crate::{
    adaptive::{self, Policy},
    calendar::{self, ReplayMode},
    dashboard::{self, Dashboard, View},
};
use mod_api_stable::{
    InputEventKindV1, SceneKindV1, StableClient, StableExtension, TextAlignXV1, TextAlignYV1,
    UiEventKindV1,
};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

#[derive(Clone, Copy)]
#[repr(u8)]
pub(crate) enum Mode {
    Days = 0,
    Full = 1,
    Smart = 2,
}

impl Mode {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Days => "Faster Days",
            Self::Smart => "Smart Turbo",
            Self::Full => "Full Turbo",
        }
    }

    fn description(self, ko: bool) -> &'static str {
        if ko {
            return match self {
                Self::Days => "모든 밴픽을 기존 AI가 결정합니다",
                Self::Smart => "밴픽 중반에만 허용된 후보 중 무작위로 선택합니다",
                Self::Full => "밴픽 내내 허용된 후보 중 무작위로 선택합니다",
            };
        }
        match self {
            Self::Days => "Normal AI decisions throughout the draft",
            Self::Smart => "Random legal choices only in the middle",
            Self::Full => "Random legal choices throughout the draft",
        }
    }

    fn setting(self) -> &'static str {
        match self {
            Self::Days => "off\n",
            Self::Smart => "smart\n",
            Self::Full => "on\n",
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Days => Self::Smart,
            Self::Smart => Self::Full,
            Self::Full => Self::Days,
        }
    }
}

// The game reads this byte once per draft job. The title screen can update it
// without changing executable code while worker threads are running.
#[no_mangle]
static TFM2_TURBO_MODE: AtomicU8 = AtomicU8::new(Mode::Days as u8);
static INVALID_FILE: AtomicBool = AtomicBool::new(false);

pub(crate) fn invalid_file() -> bool {
    INVALID_FILE.load(Ordering::Relaxed)
}

static ACTIVE_REPLAYS: OnceLock<ReplayMode> = OnceLock::new();
static NEXT_KEEP: AtomicBool = AtomicBool::new(false);

pub(crate) fn start_replay_mode(exe: &std::path::Path) -> Result<bool, &'static str> {
    let dir = exe.parent().ok_or("Missing game folder.")?;
    let path = dir.join("mods").join(crate::MOD_ID).join("replays.txt");
    let mode = match fs::read_to_string(path) {
        Ok(raw) => ReplayMode::parse(&raw),
        Err(e) if e.kind() == ErrorKind::NotFound => ReplayMode::Fast,
        Err(_) => return Err("Could not read replays.txt."),
    };
    ACTIVE_REPLAYS
        .set(mode)
        .map_err(|_| "Replay setting already loaded.")?;
    NEXT_KEEP.store(mode == ReplayMode::Keep, Ordering::Relaxed);
    Ok(mode == ReplayMode::Keep)
}
pub(crate) fn keep_replays() -> bool {
    ACTIVE_REPLAYS.get() == Some(&ReplayMode::Keep)
}
fn pending_mode() -> ReplayMode {
    if NEXT_KEEP.load(Ordering::Relaxed) {
        ReplayMode::Keep
    } else {
        ReplayMode::Fast
    }
}

static POLICY: AtomicU8 = AtomicU8::new(0);
static TARGET: OnceLock<crate::guide::Target> = OnceLock::new();
static VIEW: AtomicU8 = AtomicU8::new(0);
static B: AtomicBool = AtomicBool::new(false);

fn view() -> View {
    match VIEW.load(Ordering::Relaxed) {
        1 => View::Timer,
        2 => View::Live,
        3 => View::Guide,
        _ => View::Off,
    }
}
fn policy() -> Policy {
    match POLICY.load(Ordering::Relaxed) {
        1 => Policy::Fixed,
        2 => Policy::Adaptive,
        3 => Policy::Weekly,
        _ => Policy::Default,
    }
}
fn names(b: bool) -> (&'static str, &'static str) {
    if b {
        ("stats_b.txt", "wait_fps_b.txt")
    } else {
        ("stats.txt", "wait_fps.txt")
    }
}
fn select(b: bool) {
    let Some(config) = CONFIG.get() else { return };
    let (stats, fps) = names(b);
    let read = |name: &str| fs::read_to_string(config.with_file_name(name)).unwrap_or_default();
    VIEW.store(View::parse(&read(stats)) as u8, Ordering::Relaxed);
    POLICY.store(Policy::parse(&read(fps)) as u8, Ordering::Relaxed);
    B.store(b, Ordering::Relaxed);
}
static CONFIG: OnceLock<PathBuf> = OnceLock::new();

pub(crate) fn mode() -> Mode {
    match TFM2_TURBO_MODE.load(Ordering::Acquire) {
        1 => Mode::Full,
        2 => Mode::Smart,
        _ => Mode::Days,
    }
}

pub(crate) fn load(path: PathBuf) -> Result<(), &'static str> {
    let selected = match fs::read_to_string(&path) {
        Ok(text) => match text.trim_start_matches('\u{feff}').trim() {
            "off" => Mode::Days,
            "on" => Mode::Full,
            "smart" => Mode::Smart,
            _ => {
                // Keep normal AI decisions and let the user repair the file
                // through the title screen. Do not overwrite it on startup.
                INVALID_FILE.store(true, Ordering::Relaxed);
                Mode::Days
            }
        },
        Err(error) if error.kind() == ErrorKind::NotFound => Mode::Days,
        Err(_) => return Err("Could not read turbo.txt."),
    };
    TARGET.get_or_init(|| {
        use crate::guide::Target;
        let file = path.with_file_name("target.txt");
        match fs::metadata(&file) {
            Ok(meta) if meta.is_file() && meta.len() <= 128 => fs::read_to_string(file)
                .map(|s| Target::parse(&s))
                .unwrap_or(Target::Invalid),
            Err(e) if e.kind() == ErrorKind::NotFound => Target::Home,
            _ => Target::Invalid,
        }
    });
    let profile = fs::read_to_string(path.with_file_name("profile.txt")).unwrap_or_default();
    CONFIG
        .set(path)
        .map_err(|_| "Draft settings already loaded.")?;
    select(profile.trim_start_matches('\u{feff}').trim() == "B");
    TFM2_TURBO_MODE.store(selected as u8, Ordering::Release);
    Ok(())
}

fn persist(name: &str, value: &str) -> io::Result<()> {
    let path = CONFIG
        .get()
        .ok_or_else(|| io::Error::other("Missing settings path"))?
        .with_file_name(name);
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    let result = fs::write(&temporary, value).and_then(|_| fs::rename(&temporary, &path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn save(selected: Mode) -> io::Result<()> {
    persist("turbo.txt", selected.setting())?;
    INVALID_FILE.store(false, Ordering::Relaxed);
    TFM2_TURBO_MODE.store(selected as u8, Ordering::Release);
    Ok(())
}

// Queue clicks until the title screen and modal state can be checked.
static CLICKS: AtomicU8 = AtomicU8::new(0);

fn title_controls_available(ctx: &StableClient<'_>) -> bool {
    ctx.ui_visible("body.buttons") == Some(true)
        && ![
            "body.load_popup",
            "body.mods_popup",
            "body.option",
            "body.credits_screen",
            "body.multiplayer_buttons",
            "body.mod_diagnostics_popup",
            "body.mod_compat_popup",
            "body.delete_confirm",
            "body.disconnect_popup",
            "body.host_new_popup",
        ]
        .iter()
        .any(|path| ctx.ui_visible(path) == Some(true))
}

#[derive(Default)]
pub(crate) struct Menu {
    registered: AtomicU8,
    showing: AtomicBool,
    save_failed: AtomicBool,
    replay_failed: AtomicBool,
    stats_failed: AtomicBool,
    refresh_failed: AtomicBool,
    profile_failed: AtomicBool,
    korean: AtomicBool,
    dashboard: Mutex<Dashboard>,
    tracking: AtomicBool,
}
impl Menu {
    fn track_calendar(&self, ctx: &StableClient<'_>) {
        let view = view();
        let policy = policy();
        if view == View::Off && policy == Policy::Default {
            return;
        }
        if ctx.client_scene_kind() != Some(mod_api_stable::ClientSceneKindV1::Main) {
            if self.tracking.load(Ordering::Relaxed) {
                self.reset();
            }
            return;
        }
        let visible = |path: &str| ctx.ui_visible(path) == Some(true);
        let loading = visible("loading");
        if !loading && !self.tracking.load(Ordering::Relaxed) {
            return;
        }
        let centered = loading
            && visible("loading.bg.special_popup")
            && visible("loading.bg.special_popup.date");
        let waiting = centered && visible("loading.bg.special_popup.wait");
        let advancing = centered
            || (loading && visible("loading.bg.panel") && visible("loading.bg.panel.list"));
        let live = matches!(view, View::Live | View::Guide);
        let sample = || {
            // Use the game's own progress bar. A second sampled percentage
            // can lag by a frame and disagree with the native display.
            let pending = if waiting {
                ctx.ui_text("loading.bg.special_popup.wait.seg_row.p1.text")
                    .and_then(|s| dashboard::number(&s))
            } else {
                None
            };
            (!centered, pending)
        };
        static CPUS: OnceLock<usize> = OnceLock::new();
        let weekly_auto = advancing && !centered && policy == Policy::Weekly;
        let policy = policy.effective(advancing && !centered);
        let widths = if weekly_auto && visible("loading.bg.panel.loading.bar") {
            ctx.ui_node_rect("loading.bg.panel.loading.bar")
                .zip(ctx.ui_node_rect("loading.bg.panel.loading"))
                .map(|(part, total)| (part.2, total.2))
        } else {
            None
        };
        let cores = if (waiting || weekly_auto) && policy == Policy::Adaptive {
            *CPUS.get_or_init(|| {
                std::thread::available_parallelism()
                    .map(usize::from)
                    .unwrap_or(0)
            })
        } else {
            1
        };
        let delay = {
            let Ok(mut d) = self.dashboard.lock() else {
                return;
            };
            let now = Instant::now();
            let paused = d.weekly_bar.paused(now, widths);
            let delay = d.update(
                now,
                advancing,
                waiting || paused,
                policy,
                cores,
                adaptive::cpu_time,
                if live {
                    crate::turbo::fast_choices()
                } else {
                    0
                },
                sample,
                live,
            );
            if live {
                d.observe_summary(
                    now,
                    || ctx.game_time(),
                    |id| {
                        ctx.record_get_json(
                            mod_api_stable::RecordKindV1::MatchNormal,
                            id,
                            "running_state",
                        )
                    },
                    |start| crate::match_report::Schedule::capture(ctx, start),
                );
            }
            if view == View::Guide {
                d.observe_guide(
                    now,
                    TARGET.get().copied().unwrap_or_default(),
                    self.korean.load(Ordering::Relaxed),
                    || {
                        const HOME: &str = "main.top.right.home.data.queue";
                        const LINE: &str = "main.top.right.home.data.queue.list.step0.text";
                        if ctx.client_main_tab().as_deref() == Some("Home")
                            && visible(HOME)
                            && visible(LINE)
                        {
                            ctx.ui_text(LINE)
                        } else {
                            None
                        }
                    },
                    || {
                        const MONTH: &str = "loading.bg.special_popup.date.month";
                        const DAY: &str = "loading.bg.special_popup.date.value";
                        if !centered || !visible(MONTH) || !visible(DAY) {
                            return None;
                        }
                        const WEEKDAY: &str = "loading.bg.special_popup.date.weekday";
                        let stamp = crate::guide::Reading::parse(
                            &ctx.ui_text(MONTH)?,
                            &ctx.ui_text(DAY)?,
                            || {
                                if visible(WEEKDAY) {
                                    ctx.ui_text(WEEKDAY)
                                } else {
                                    None
                                }
                            },
                        )?;
                        Some((stamp, visible("loading.bg.special_popup.stop")))
                    },
                );
            }
            self.tracking.store(d.visible(), Ordering::Relaxed);
            delay
        };
        if !delay.is_zero() {
            std::thread::sleep(delay);
            if let Ok(mut d) = self.dashboard.lock() {
                d.slept();
            }
        }
    }
    fn reset(&self) {
        self.tracking.store(false, Ordering::Relaxed);
        if let Ok(mut d) = self.dashboard.lock() {
            *d = Dashboard::default();
        }
    }
    fn draw_clock(&self, ctx: &mut StableClient<'_>) {
        if self.tracking.load(Ordering::Relaxed) && view() != View::Off && ctx.can_draw() {
            if let Ok(d) = self.dashboard.lock() {
                d.draw(ctx, self.korean.load(Ordering::Relaxed), view(), policy());
            }
        }
    }
}

impl StableExtension for Menu {
    fn post_update(&self, ctx: &mut StableClient<'_>, _: u64) {
        if ctx.scene_kind() != Some(SceneKindV1::Title) {
            if self.showing.load(Ordering::Relaxed) || self.registered.load(Ordering::Relaxed) != 0
            {
                self.registered.store(0, Ordering::Relaxed);
                self.showing.store(false, Ordering::Relaxed);
                CLICKS.store(0, Ordering::Relaxed);
            }
            self.track_calendar(ctx);
            return;
        }
        if self.tracking.load(Ordering::Relaxed) {
            self.reset();
        }
        let visible = title_controls_available(ctx);
        let clicks = CLICKS.swap(0, Ordering::Relaxed);
        let was_visible = self.showing.swap(visible, Ordering::Relaxed);
        if visible && !was_visible {
            self.reset();
            let ko = std::env::current_exe()
                .ok()
                .and_then(|exe| {
                    fs::read_to_string(exe.parent()?.join("config/game/base.json")).ok()
                })
                .is_some_and(|config| calendar::korean(&config));
            self.korean.store(ko, Ordering::Relaxed);
        }
        // UI callbacks are scoped to a title UI build. The SDK retains each
        // registration, so hide nodes in dialogs instead of registering again.
        for row in ROWS {
            let path = row.path();
            if visible && !ctx.ui_exists(path) && ctx.ui_spawn_source("body", &row.source()) {
                if self.registered.fetch_or(row.bit(), Ordering::Relaxed) & row.bit() == 0 {
                    ctx.ui_register_path_events(path, move |ctx| {
                        if ctx.ui_current_event().and_then(|e| e.kind) == Some(UiEventKindV1::Click)
                        {
                            CLICKS.fetch_or(row.bit(), Ordering::Relaxed);
                        }
                    });
                }
            }
            if ctx.ui_visible(path) == Some(!visible) {
                ctx.ui_set_visible(path, visible);
            }
        }
        if !visible || !was_visible {
            return;
        }
        // Use one SDK snapshot for every title shortcut. Ignore releases
        // from another scene, and never buffer input across a dialog.
        let input = ctx.input_events();
        let pressed = |name: &str| {
            input
                .iter()
                .any(|e| e.kind == Some(InputEventKindV1::KeyPressed) && e.key == name)
        };
        let taps = input
            .iter()
            .filter(|e| e.key == "F6")
            .filter_map(|e| match e.kind {
                Some(InputEventKindV1::KeyPressed) => Some(true),
                Some(InputEventKindV1::KeyReleased) => Some(false),
                _ => None,
            });
        if calendar::replay_request(Row::Replays.requested(clicks, false), taps) {
            let next = pending_mode().other();
            let ok = persist("replays.txt", next.setting()).is_ok();
            if ok {
                NEXT_KEEP.store(next == ReplayMode::Keep, Ordering::Relaxed);
            }
            self.replay_failed.store(!ok, Ordering::Relaxed);
        }
        if Row::Profile.requested(clicks, pressed(Row::Profile.key())) {
            let b = !B.load(Ordering::Relaxed);
            let saved = persist("profile.txt", if b { "B\n" } else { "A\n" }).is_ok();
            if saved {
                select(b);
                self.stats_failed.store(false, Ordering::Relaxed);
                self.refresh_failed.store(false, Ordering::Relaxed);
            }
            self.profile_failed.store(!saved, Ordering::Relaxed);
        }
        let (stats, fps) = names(B.load(Ordering::Relaxed));
        if Row::Display.requested(clicks, pressed(Row::Display.key())) {
            let next = view().next();
            let saved = persist(stats, next.setting()).is_ok();
            if saved {
                VIEW.store(next as u8, Ordering::Relaxed);
            }
            self.stats_failed.store(!saved, Ordering::Relaxed);
        }
        if Row::Refresh.requested(clicks, pressed(Row::Refresh.key())) {
            let next = policy().next();
            let saved = persist(fps, next.setting()).is_ok();
            if saved {
                POLICY.store(next as u8, Ordering::Relaxed);
            }
            self.refresh_failed.store(!saved, Ordering::Relaxed);
        }
        if Row::Draft.requested(clicks, pressed(Row::Draft.key())) {
            let next = if invalid_file() {
                Mode::Days
            } else {
                mode().next()
            };
            self.save_failed
                .store(save(next).is_err(), Ordering::Relaxed);
        }
    }

    fn post_render(&self, ctx: &mut StableClient<'_>) {
        if !self.showing.load(Ordering::Relaxed) {
            self.draw_clock(ctx);
            return;
        }
        if !ctx.can_draw() {
            return;
        }
        let ko = self.korean.load(Ordering::Relaxed);
        let tr = |en: &'static str, kr: &'static str| if ko { kr } else { en };
        let keep = keep_replays();
        let next_keep = pending_mode() == ReplayMode::Keep;
        let pending = next_keep != keep;
        let selected = mode();
        let draft = match selected {
            Mode::Days => tr("Faster Days", "빠른 날짜 진행"),
            Mode::Smart => tr("Smart Turbo", "스마트 터보"),
            Mode::Full => tr("Full Turbo", "풀 터보"),
        };
        let replay = match (keep, next_keep) {
            (false, false) => tr("Fast · fewer replays", "빠른 진행 · 일부 생략"),
            (true, true) => tr("Keep game replays", "기본 리플레이 유지"),
            (false, true) => tr("Keep after restart", "재시작 후 유지"),
            (true, false) => tr("Fast after restart", "재시작 후 빠른 진행"),
        };
        let profile = if B.load(Ordering::Relaxed) {
            tr("Profile B", "프로필 B")
        } else {
            tr("Profile A", "프로필 A")
        };
        let display = match view() {
            View::Off => tr("Off", "꺼짐"),
            View::Timer => tr("Timer", "타이머"),
            View::Live => tr("Live dashboard", "실시간 현황"),
            View::Guide => tr("Live + guide", "실시간 + 안내"),
        };
        let refresh = match policy() {
            Policy::Default => tr("Default FPS", "기본 FPS"),
            Policy::Fixed => tr("Fixed 8 FPS", "8 FPS 고정"),
            Policy::Adaptive => tr("Adaptive", "자동 조절"),
            Policy::Weekly => tr("Adaptive + weekly", "자동 조절 + 주간"),
        };
        const MINT: u32 = 0x64ecd2ff;
        const WHITE: u32 = 0xf3f5f8ff;
        const AMBER: u32 = 0xffbe72ff;
        const DIM: u32 = 0xb6c5dbff;
        let title = tr("TURBO SIM", "터보 시뮬레이션");
        let label = |ctx: &mut StableClient<'_>,
                     text: &str,
                     x: f32,
                     y: f32,
                     w: f32,
                     size: f32,
                     align: TextAlignXV1,
                     color: u32| {
            ctx.draw_text(
                "UI",
                text,
                "asset/base/font/set/bold",
                (x, y, w, H),
                5004,
                size,
                color,
                align,
                TextAlignYV1::Center,
            );
        };
        use TextAlignXV1::{Center, Left, Right};
        ctx.draw_rect("UI", X - 15., 681., W + 30., 361., 5000, 15., 0x0b101bf9);
        ctx.draw_rect("UI", X + 7., 700., 5., 22., 5001, 2., MINT);
        label(ctx, title, X + 24., 688., 240., 22., Left, WHITE);
        label(
            ctx,
            tr("Click a row to change", "항목을 클릭하여 변경"),
            X + 250.,
            688.,
            W - 260.,
            18.,
            Right,
            DIM,
        );
        for row in ROWS {
            let (name, value, failed) = match row {
                Row::Replays => (
                    tr("Simple replays", "간단 모드 리플레이"),
                    replay,
                    &self.replay_failed,
                ),
                Row::Profile => (
                    tr("Display profile", "표시 프로필"),
                    profile,
                    &self.profile_failed,
                ),
                Row::Draft => (
                    if keep {
                        tr("Saved for Fast", "빠른 진행용 밴픽")
                    } else {
                        tr("Simple AI draft", "간단 모드 AI 밴픽")
                    },
                    draft,
                    &self.save_failed,
                ),
                Row::Display => (
                    tr("Calendar display", "날짜 진행 표시"),
                    display,
                    &self.stats_failed,
                ),
                Row::Refresh => (
                    tr("Match wait", "경기 대기 중"),
                    refresh,
                    &self.refresh_failed,
                ),
            };
            let y = row.y();
            let failed = failed.load(Ordering::Relaxed);
            let invalid = row == Row::Draft && invalid_file();
            let warning = failed || invalid || (row == Row::Replays && pending);
            let value = if failed {
                tr("Save failed · retry", "저장 실패 · 다시 시도")
            } else if invalid {
                tr("Invalid · reset", "설정 오류 · 초기화")
            } else {
                value
            };
            ctx.draw_rect(
                "UI",
                X,
                y,
                W,
                H,
                5001,
                8.,
                if warning { 0x372c24ff } else { 0x1a2332ff },
            );
            ctx.draw_rect("UI", X + 10., y + 8., 57., H - 16., 5002, 5., 0x2c394dff);
            label(ctx, row.key(), X + 10., y, 57., 17., Center, WHITE);
            label(ctx, name, X + 82., y, 219., 19., Left, WHITE);
            label(
                ctx,
                value,
                X + 301.,
                y,
                W - 346.,
                19.,
                Right,
                if warning { AMBER } else { MINT },
            );
            let tip = X + W - 17.;
            let mid = y + H / 2.;
            ctx.draw_line("UI", tip - 6., mid - 7., tip, mid, 2.2, 5003, DIM);
            ctx.draw_line("UI", tip, mid, tip - 6., mid + 7., 2.2, 5003, DIM);
        }
        let hint = if pending {
            tr(
                "Click the replay row again to cancel the restart change.",
                "리플레이 항목을 다시 클릭하면 변경을 취소합니다.",
            )
        } else if keep {
            tr(
                "Keep uses game AI. Saved drafts apply in Fast mode.",
                "리플레이 유지 중에는 기존 AI가 밴픽을 결정합니다.",
            )
        } else {
            selected.description(ko)
        };
        label(
            ctx,
            hint,
            X,
            995.,
            W,
            17.,
            Center,
            if pending { AMBER } else { DIM },
        );
    }
}
