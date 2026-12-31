use crate::motion;
use crate::{
    adaptive::{self, Policy},
    calendar::{self, ReplayMode},
    dashboard::{self, Dashboard, View},
};
use crate::{
    menu::{self, Action, Page, State},
    theme::Theme,
};
use mod_api_stable::{InputEventKindV1, SceneKindV1, StableClient, StableExtension, UiEventKindV1};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::sync::atomic::AtomicUsize;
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

    fn setting(self) -> &'static str {
        match self {
            Self::Days => "off\n",
            Self::Smart => "smart\n",
            Self::Full => "on\n",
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
static THEME: AtomicU8 = AtomicU8::new(Theme::Wing as u8);
static PIN: AtomicBool = AtomicBool::new(false);
fn theme() -> Theme {
    Theme::from_index(THEME.load(Ordering::Relaxed))
}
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
    let read = |name: &str| fs::read_to_string(path.with_file_name(name)).unwrap_or_default();
    THEME.store(Theme::parse(&read("theme.txt")) as u8, Ordering::Relaxed);
    motion::set(motion::Mode::parse(&read("motion.txt")));
    PIN.store(
        read("last_advance.txt")
            .trim_start_matches('\u{feff}')
            .trim()
            == "on",
        Ordering::Relaxed,
    );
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
static CLICK: AtomicUsize = AtomicUsize::new(0);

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

type Bounds = (f32, f32, f32, f32);
struct Node {
    bounds: Bounds,
    path: String,
    action: Option<Action>,
}
#[derive(Default)]
struct Controls {
    state: State,
    nodes: Vec<Node>,
}

impl Controls {
    fn refresh(&mut self) {
        let b = B.load(Ordering::Relaxed);
        self.state.theme = theme();
        // Staged selections belong only to the chooser. Any other exit,
        // including a shortcut into a detail page, discards the preview.
        if !matches!(self.state.page, Page::Appearance(_)) {
            self.state.motion = motion::mode();
        }
        self.state.active_keep = keep_replays();
        self.state.invalid_draft = invalid_file();
        self.state.saved = [
            (pending_mode() == ReplayMode::Keep) as u8,
            b as u8,
            match mode() {
                Mode::Days => 0,
                Mode::Smart => 1,
                Mode::Full => 2,
            },
            view() as u8,
            policy() as u8,
            PIN.load(Ordering::Relaxed) as u8,
        ];
        self.state.presets[b as usize] = [view() as u8, policy() as u8];
        if let Some(config) = CONFIG.get() {
            let (stats, fps) = names(!b);
            let read =
                |name: &str| fs::read_to_string(config.with_file_name(name)).unwrap_or_default();
            self.state.presets[(!b) as usize] = [
                View::parse(&read(stats)) as u8,
                Policy::parse(&read(fps)) as u8,
            ];
        }
    }
    fn set(&mut self, k: u8, v: u8) -> io::Result<()> {
        let (stats, fps) = names(B.load(Ordering::Relaxed));
        match (k, v) {
            (6, 0..=1) => {
                let req = if v == 1 {
                    ReplayMode::Keep
                } else {
                    ReplayMode::Fast
                };
                persist("replays.txt", req.setting())?;
                NEXT_KEEP.store(v == 1, Ordering::Relaxed);
            }
            (7, 0..=1) => {
                persist("profile.txt", if v == 1 { "B\n" } else { "A\n" })?;
                select(v == 1);
            }
            (8, 0..=2) => {
                save([Mode::Days, Mode::Smart, Mode::Full][v as usize])?;
            }
            (9, 0..=3) => {
                persist(
                    stats,
                    [View::Off, View::Timer, View::Live, View::Guide][v as usize].setting(),
                )?;
                VIEW.store(v, Ordering::Relaxed);
            }
            (10, 0..=3) => {
                persist(
                    fps,
                    [
                        Policy::Default,
                        Policy::Fixed,
                        Policy::Adaptive,
                        Policy::Weekly,
                    ][v as usize]
                        .setting(),
                )?;
                POLICY.store(v, Ordering::Relaxed);
            }
            (11, 0..=1) => {
                persist("last_advance.txt", if v == 1 { "on\n" } else { "off\n" })?;
                PIN.store(v == 1, Ordering::Relaxed);
            }
            _ => return Err(io::Error::other("invalid choice")),
        }
        Ok(())
    }
    fn act(&mut self, a: Action) -> io::Result<()> {
        self.state.stage(a, motion::mode());
        self.state.page = match a {
            Action::Open | Action::Cancel => Page::Main,
            Action::Close => Page::Closed,
            Action::Edit(k) => Page::Detail(k),
            Action::Set(k, v) => {
                self.set(k, v)?;
                Page::Detail(k)
            }
            Action::TogglePin => {
                self.set(11, 1 - self.state.saved[5])?;
                self.state.page
            }
            Action::Appearance => Page::Appearance(theme()),
            Action::Preview(t) => Page::Appearance(t),
            Action::Motion(_) => self.state.page,
            Action::Apply => {
                if let Page::Appearance(t) = self.state.page {
                    let mut active = (theme(), motion::mode());
                    let saved = menu::save_appearance(&mut active, (t, self.state.motion), persist);
                    // Even if both a write and its rollback are rejected,
                    // active values follow only successful replacements.
                    THEME.store(active.0 as u8, Ordering::Relaxed);
                    motion::set(active.1);
                    saved?;
                }
                Page::Main
            }
        };
        Ok(())
    }
    // A title UI build owns its callbacks. Reuse each geometry even when two
    // pages map it to different choices. Never spawn controls while a modal is up.
    fn layout(&mut self, ctx: &mut StableClient<'_>, visible: bool) {
        // A settings/dialog transition may replace the whole native UI tree.
        if visible && self.nodes.first().is_some_and(|n| !ctx.ui_exists(&n.path)) {
            self.nodes.clear();
        }
        let mut needed = if visible {
            menu::buttons(&self.state)
        } else {
            Vec::new()
        };
        for n in &mut self.nodes {
            let old = n.action.is_some();
            n.action = needed
                .iter()
                .position(|&(_, b)| b == n.bounds)
                .map(|j| needed.swap_remove(j).0);
            if old != n.action.is_some() {
                ctx.ui_set_visible(&n.path, n.action.is_some());
            }
        }
        for (action, bounds) in needed {
            let i = self.nodes.len() + 1;
            let path = format!("body.turbo_ui_{i}");
            let (x, y, w, h) = bounds;
            let src=format!("turbo_ui_{i}:button {{ width: {w}px; height: {h}px; anchor_x: {:.7}; anchor_y: {:.7}; pivot_x: 0.5; pivot_y: 0.5; }}",(x+w*0.5)/1920.,(y+h*0.5)/1080.);
            if (ctx.ui_exists(&path) || ctx.ui_spawn_source("body", &src))
                && ctx.ui_register_path_events(&path, move |ctx| {
                    if ctx.ui_current_event().and_then(|e| e.kind) == Some(UiEventKindV1::Click) {
                        CLICK.store(i, Ordering::Relaxed);
                    }
                })
            {
                ctx.ui_set_visible(&path, true);
                self.nodes.push(Node {
                    path,
                    bounds,
                    action: Some(action),
                });
            }
        }
    }
}
#[derive(Default)]
pub(crate) struct Menu {
    ui: Mutex<Controls>,
    in_title: AtomicBool,
    in_main: AtomicBool,
    in_career: AtomicBool,
    showing: AtomicBool,
    korean: AtomicBool,
    dashboard: Mutex<Dashboard>,
    tracking: AtomicBool,
}
impl Menu {
    fn track_calendar(&self, ctx: &StableClient<'_>) {
        let view = view();
        let policy = policy();
        if view == View::Off && policy == Policy::Default && !PIN.load(Ordering::Relaxed) {
            return;
        }
        if ctx.client_scene_kind() != Some(mod_api_stable::ClientSceneKindV1::Main) {
            if self.in_main.swap(false, Ordering::Relaxed) {
                self.tracking.store(false, Ordering::Relaxed);
                if let Ok(mut d) = self.dashboard.lock() {
                    d.leave_calendar();
                }
            }
            return;
        }
        self.in_main.store(true, Ordering::Relaxed);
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
        self.in_main.store(false, Ordering::Relaxed);
        self.in_career.store(false, Ordering::Relaxed);
        self.tracking.store(false, Ordering::Relaxed);
        if let Ok(mut d) = self.dashboard.lock() {
            *d = Dashboard::default();
        }
    }
    fn draw_clock(&self, ctx: &mut StableClient<'_>) {
        let pin = PIN.load(Ordering::Relaxed);
        if !self.in_main.load(Ordering::Relaxed)
            || (!pin && (!self.tracking.load(Ordering::Relaxed) || view() == View::Off))
            || !ctx.can_draw()
        {
            return;
        }
        if let Ok(d) = self.dashboard.lock() {
            let pinned = if pin { d.last_interval } else { None };
            d.draw(
                ctx,
                self.korean.load(Ordering::Relaxed),
                view(),
                policy(),
                theme(),
                pinned,
            );
        }
    }
    fn leave_title(&self) {
        self.showing.store(false, Ordering::Relaxed);
        if self.in_title.swap(false, Ordering::Relaxed) {
            if let Ok(mut ui) = self.ui.lock() {
                *ui = Controls::default();
            }
        }
        CLICK.store(0, Ordering::Relaxed);
    }
}
impl StableExtension for Menu {
    fn on_end(&self) {
        self.leave_title();
        self.reset();
    }
    fn post_update(&self, ctx: &mut StableClient<'_>, _: u64) {
        let scene = ctx.scene_kind();
        if scene == Some(SceneKindV1::InGame) {
            self.in_career.store(true, Ordering::Relaxed);
        } else if self.in_career.load(Ordering::Relaxed) {
            self.reset();
        }
        if scene != Some(SceneKindV1::Title) {
            if self.in_title.load(Ordering::Relaxed) {
                self.leave_title();
            }
            if scene == Some(SceneKindV1::InGame) {
                self.track_calendar(ctx);
            }
            return;
        }
        self.in_title.store(true, Ordering::Relaxed);
        let visible = title_controls_available(ctx);
        let was_visible = self.showing.swap(visible, Ordering::Relaxed);
        let clicked = CLICK.swap(0, Ordering::Relaxed);
        let Ok(mut ui) = self.ui.lock() else {
            return;
        };
        if !visible {
            if was_visible {
                ui.layout(ctx, false);
            }
            return;
        }
        if !was_visible {
            let ko = std::env::current_exe()
                .ok()
                .and_then(|exe| {
                    fs::read_to_string(exe.parent()?.join("config/game/base.json")).ok()
                })
                .is_some_and(|config| calendar::korean(&config));
            self.korean.store(ko, Ordering::Relaxed);
            ui.state.ko = ko;
            ui.refresh();
            ui.layout(ctx, true);
            return;
        }
        let click = clicked
            .checked_sub(1)
            .and_then(|i| ui.nodes.get(i))
            .and_then(|n| n.action);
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
        let s = ui.state.saved;
        // A click consumes the frame so a coincident shortcut cannot toggle twice.
        let action = click.or_else(|| {
            if calendar::replay_request(false, taps) {
                Some(Action::Set(6, (pending_mode().other() == ReplayMode::Keep) as u8))
            } else if pressed("F7") {
                Some(Action::Set(7, 1 - s[1]))
            } else if pressed("F8") {
                Some(Action::Set(
                    8,
                    if invalid_file() { 0 } else { (s[2] + 1) % 3 },
                ))
            } else if pressed("F9") {
                Some(Action::Set(9, view().next() as u8))
            } else if pressed("F10") {
                Some(Action::Set(10, policy().next() as u8))
            } else {
                None
            }
        });
        if let Some(a) = action {
            let failed = ui.act(a).is_err();
            ui.state.record_save(a, failed);
            ui.refresh();
            ui.state.transition = if !failed && ui.state.motion != motion::Mode::Off {
                Some((a, motion::ms()))
            } else {
                None
            };
            ui.layout(ctx, true);
        }
    }
    fn post_render(&self, ctx: &mut StableClient<'_>) {
        if !self.showing.load(Ordering::Relaxed) {
            self.draw_clock(ctx);
        } else if ctx.can_draw() {
            if let Ok(ui) = self.ui.lock() {
                menu::draw(ctx, &ui.state);
            }
        }
    }
}
