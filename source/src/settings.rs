use mod_api_stable::{SceneKindV1, StableClient, StableExtension, TextAlignXV1, TextAlignYV1, UiEventKindV1};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::OnceLock;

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
            _ => return Err("Set turbo.txt to off, smart or on."),
        },
        Err(error) if error.kind() == ErrorKind::NotFound => Mode::Days,
        Err(_) => return Err("Could not read turbo.txt."),
    };
    CONFIG.set(path).map_err(|_| "Draft settings already loaded.")?;
    TFM2_TURBO_MODE.store(selected as u8, Ordering::Release);
    Ok(())
}

fn save(selected: Mode) -> io::Result<()> {
    let path = CONFIG.get().ok_or_else(|| io::Error::other("Missing settings path"))?;
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    let result = fs::write(&temporary, selected.setting()).and_then(|_| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result?;
    TFM2_TURBO_MODE.store(selected as u8, Ordering::Release);
    Ok(())
}

const BUTTON: &str = "body.turbo_sim";
const SOURCE: &str = r#"
turbo_sim:button {
    width: 420px; height: 74px;
    anchor_x: 0.258; anchor_y: 0.87; pivot_x: 0.5; pivot_y: 0.5;
}
"#;

// Event callbacks have a restricted client context. Apply requests once per
// update, after checking the title screen and any open modal dialogs.
static CLICKED: AtomicBool = AtomicBool::new(false);

fn is_title(ctx: &StableClient<'_>) -> bool {
    ctx.scene_kind() == Some(SceneKindV1::Title)
        && ctx.ui_visible("body.buttons") == Some(true)
        && !["body.load_popup", "body.mods_popup", "body.option", "body.credits_screen",
            "body.multiplayer_buttons", "body.mod_diagnostics_popup", "body.mod_compat_popup",
            "body.delete_confirm", "body.disconnect_popup", "body.host_new_popup"]
            .iter().any(|path| ctx.ui_visible(path) == Some(true))
}

#[derive(Default)]
pub(crate) struct Menu {
    mounted: AtomicBool,
    showing: AtomicBool,
    save_failed: AtomicBool,
}

impl StableExtension for Menu {
    fn post_update(&self, ctx: &mut StableClient<'_>, _: u64) {
        let visible = is_title(ctx);
        let clicked = CLICKED.swap(false, Ordering::Relaxed);
        self.showing.store(visible, Ordering::Relaxed);
        if ctx.scene_kind() != Some(SceneKindV1::Title) {
            self.mounted.store(false, Ordering::Relaxed);
            return;
        }
        if visible && !ctx.ui_exists(BUTTON) && !self.mounted.swap(true, Ordering::Relaxed) {
            if ctx.ui_spawn_source("body", SOURCE) {
                ctx.ui_register_path_events(BUTTON, |ctx| {
                    if ctx.ui_current_event().and_then(|event| event.kind) == Some(UiEventKindV1::Click) {
                        CLICKED.store(true, Ordering::Relaxed);
                    }
                });
            }
        }
        if ctx.ui_visible(BUTTON) == Some(!visible) {
            ctx.ui_set_visible(BUTTON, visible);
        }
        if visible && (clicked || ctx.key_pressed("F8")) {
            self.save_failed.store(save(mode().next()).is_err(), Ordering::Relaxed);
        }
    }

    fn post_render(&self, ctx: &mut StableClient<'_>) {
        if !self.showing.load(Ordering::Relaxed) || !ctx.can_draw() {
            return;
        }
        let hint = if self.save_failed.load(Ordering::Relaxed) {
            "Could not save turbo.txt. Press F8 to retry."
        } else {
            "Simple drafts    /    Click or press F8 to change"
        };
        let label = format!("Turbo Sim   ·   {}", mode().label());
        ctx.draw_rect("UI", 285., 902., 420., 74., 5000, 10., 0x141923f5);
        ctx.draw_text("UI", &label, "asset/base/font/set/bold",
            (285., 908., 420., 33.), 5001, 22., 0xf3f5f8ff,
            TextAlignXV1::Center, TextAlignYV1::Center);
        ctx.draw_text("UI", hint, "asset/base/font/set/regular",
            (285., 940., 420., 27.), 5001, 17., 0x6ce8cdff,
            TextAlignXV1::Center, TextAlignYV1::Center);
    }
}
