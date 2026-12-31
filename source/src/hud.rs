// Calendar overlay. Positions use the game's 1920 × 1080 UI canvas.
// Nothing in this file is a hit target. Stop and the native progress bar
// remain in the game's own window, above the dashboard and below the guide.
use super::*;
use crate::theme::{self, Theme};
use mod_api_stable::{StableClient, TextAlignXV1 as Align, TextAlignYV1};

type Rect = (f32, f32, f32, f32);
const BASE: i32 = 100000;
const WARNING: u32 = 0xffce78ff;
const LEFT: f32 = 530.;
const WIDTH: f32 = 860.;
const TOP: f32 = 774.;
const SX: f32 = 14.;
const SW: f32 = 236.;
const BOTTOM: f32 = 1052.;

#[derive(Clone, Copy)]
struct Skin {
    bg: u32,
    panel: u32,
    text: u32,
    dim: u32,
    edge: u32,
    accent: u32,
    round: f32,
}

impl Skin {
    fn for_theme(theme: Theme) -> Self {
        match theme {
            Theme::Match => Self {
                bg: 0x141821ff,
                panel: 0x1e2532ff,
                text: 0xf3f5f8ff,
                dim: 0xb6c0d2ff,
                edge: 0x343c4cff,
                accent: 0x49d9bcff,
                round: 10.,
            },
            Theme::Wing => Self {
                bg: 0x191a26ff,
                panel: 0x292838ff,
                text: 0xfff4dbff,
                dim: 0xc2c0caff,
                edge: 0x48414cff,
                accent: 0xffbf51ff,
                round: 0.,
            },
            Theme::Night => Self {
                bg: 0x17192eff,
                panel: 0x262441ff,
                text: 0xf4eeffff,
                dim: 0xc8c6e3ff,
                edge: 0x615b8bff,
                accent: 0x64e4edff,
                round: 0.,
            },
        }
    }
}

struct Hud<'a, 'b> {
    ctx: &'a mut StableClient<'b>,
    theme: Theme,
    skin: Skin,
    motion: crate::motion::Frame,
    full: bool,
    ko: bool,
}

impl Hud<'_, '_> {
    fn tr(&self, en: &'static str, ko: &'static str) -> &'static str {
        if self.ko {
            ko
        } else {
            en
        }
    }

    fn text(&mut self, text: &str, bounds: Rect, size: f32, color: u32, align: Align) {
        self.ctx.draw_text(
            "UI",
            text,
            "asset/base/font/set/bold",
            bounds,
            BASE + 8,
            size,
            color,
            align,
            TextAlignYV1::Center,
        );
    }

    fn fill(&mut self, (x, y, w, h): Rect, color: u32) {
        self.ctx.draw_rect("UI", x, y, w, h, BASE + 3, 0., color);
    }

    fn frame(&mut self, (x, y, w, h): Rect, color: u32) {
        let p = self.skin;
        let b = if self.theme == Theme::Night { 3. } else { 1.5 };
        let edge = if self.motion.entry < 1. {
            let a = (1.-self.motion.entry) * 0.55;
            let mut out=255;
            for shift in [8u32,16,24] {
                let l = ((p.edge>>shift)&255) as f32;
                let h = ((p.accent>>shift)&255) as f32;
                out |= ((l+(h-l)*a).round() as u32)<<shift;
            }
            out
        } else { p.edge };
        self.ctx.draw_rect("UI", x, y, w, h, BASE, p.round, edge);
        self.ctx.draw_rect(
            "UI",
            x + b,
            y + b,
            w - b * 2.,
            h - b * 2.,
            BASE + 1,
            p.round,
            color,
        );
    }

    fn logo(&mut self, x: f32, y: f32, size: f32) {
        let f = self.motion;
        // Ease the emblem into its own allocation. Text and hit areas never move.
        let slide = if self.full { (1. - f.entry) * 6. } else { 0. };
        theme::animated_logo(self.ctx, self.theme, x, y + slide.round(), size, BASE + 5,
            f.travel, f.running || (self.theme == Theme::Match && f.advancing), f.active);
    }

    // Accent appears as soon as control is restored. It does not imply a match win.
    fn return_mark(&mut self, x: f32, y: f32, width: f32) {
        let f = self.motion;
        if !f.returning || !self.full || f.elapsed >= 680 { return; }
        let a = crate::motion::ease(f.elapsed, 220);
        let fade = 1.-crate::motion::ease(f.elapsed.saturating_sub(320), 360);
        let c = (self.skin.accent & 0xffffff00) | (fade * 220.) as u32;
        self.fill((x, y, (width * a).max(1.), 2.), c);

    }

    fn timer(&mut self, elapsed: u64) {
        let p = self.skin;
        self.frame((770., TOP, 380., 69.), p.bg);
        self.logo(786., TOP + 16., 36.);
        self.text(
            self.tr("Advancing", "날짜 진행 중"),
            (837., TOP, 170., 69.),
            20.,
            p.text,
            Align::Left,
        );
        self.text(
            &time(elapsed),
            (1010., TOP, 120., 69.),
            time_size(elapsed, 28.),
            p.accent,
            Align::Right,
        );
    }

    fn reminder(&mut self, line: &str, warn: bool, weekly: bool) {
        let y = if weekly { TOP - 63. } else { 256. };
        let p = self.skin;
        let color = if warn { WARNING } else { p.text };
        self.frame((LEFT, y, WIDTH, 50.), p.bg);
        if warn {
            self.fill((LEFT+4., y+9., 3., 32.), WARNING);
        }
        theme::glyph(
            self.ctx,
            11,
            LEFT + 16.,
            y + 14.,
            21.,
            BASE + 5,
            if warn { WARNING } else { p.accent },
        );
        let clean = line.replace(['|', '·'], " ");
        self.text(
            &clean,
            (LEFT + 49., y, WIDTH - 61., 50.),
            19.,
            color,
            Align::Center,
        );
    }

    // No second progress bar or timer from synthetic animation ticks.
    fn live(&mut self, d: &Dashboard, elapsed: u64, policy: Policy) {
        let p = self.skin;
        let waiting = d.last_frame.is_some();
        let bar_check = d.weekly && policy == Policy::Weekly;
        let phase = match (d.weekly, waiting) {
            (true, true) => self.tr("Weekly bar paused", "주간 진행 바 정지"),
            (true, false) => self.tr("Weekly advance", "주간 일정 진행 중"),
            (false, true) => self.tr("Waiting for matches", "경기 대기 중"),
            (false, false) => self.tr("Advancing", "날짜 진행 중"),
        };
        let policy = policy.effective(d.weekly);
        let pace = match (policy, d.limited, waiting) {
            (Policy::Adaptive, true, _) if d.governor.cap() == Cap::Gentle => {
                self.tr("Limited to 12 FPS", "12 FPS 제한")
            }
            (Policy::Adaptive, true, _) => self.tr("Limited to 5 FPS", "5 FPS 제한"),
            (Policy::Adaptive, _, true) => self.tr("Checking load", "부하 확인 중"),
            (Policy::Adaptive, _, _) => self.tr("Auto FPS ready", "FPS 자동 조절 대기 중"),
            (Policy::Fixed, true, _) => self.tr("Limited to 8 FPS", "8 FPS 제한"),
            (Policy::Fixed, _, _) => self.tr("8 FPS ready", "8 FPS 고정 대기 중"),
            _ => self.tr("Game default", "기본 FPS"),
        };
        let cpu = if policy == Policy::Adaptive && waiting {
            d.governor.cores_tenths
        } else {
            None
        };
        let footer = d.history[0].is_some() || cpu.is_some();
        let high = if footer { 204. } else { 155. };
        self.frame((LEFT, TOP, WIDTH, high), p.bg);
        let watch = self.tr("Elapsed", "경과 시간");
        let (head, col) = match self.theme {
            Theme::Match => {
                self.logo(LEFT + 21., TOP + 9., 41.);
                self.text(
                    watch,
                    (LEFT + 25., TOP + 65., 160., 31.),
                    18.,
                    p.dim,
                    Align::Left,
                );
                self.text(
                    &time(elapsed),
                    (LEFT + 25., TOP + 93., 166., 53.),
                    time_size(elapsed, 35.),
                    p.accent,
                    Align::Left,
                );
                (LEFT + 74., LEFT + 213.)
            }
            Theme::Wing => {
                self.fill((LEFT + 2., TOP + 3., 254., 149.), 0x302934ff);
                self.fill((LEFT, TOP, WIDTH, 3.), p.accent);
                for (offset, width, color) in [(0., 8., 0x534151ff), (16., 4., p.accent)] {
                    self.ctx.draw_line(
                        "UI",
                        LEFT + 232. + offset,
                        TOP + 151.,
                        LEFT + 264. + offset,
                        TOP + 5.,
                        width,
                        BASE + 4,
                        color,
                    );
                }
                self.logo(LEFT + 7., TOP + 39., 75.);
                self.text(
                    watch,
                    (LEFT + 89., TOP + 34., 144., 35.),
                    18.,
                    p.dim,
                    Align::Left,
                );
                self.text(
                    &time(elapsed),
                    (LEFT + 87., TOP + 63., 150., 60.),
                    time_size(elapsed, 43.),
                    p.accent,
                    Align::Left,
                );
                (LEFT + 286., LEFT + 286.)
            }
            Theme::Night => {
                self.fill((LEFT + 3., TOP + 3., 231., high - 6.), 0x1b1d42ff);
                let h = if footer { 103. } else { 61. };
                theme::animated_skyline(self.ctx, LEFT + 3., TOP + high - h - 3.,
                    231., h, BASE + 4, self.motion.travel, true, self.full);
                let size = if footer { 89. } else { 63. };
                self.logo(LEFT + (237. - size) * 0.5, TOP + high - size - 7., size);
                self.text(
                    watch,
                    (LEFT + 8., TOP + 9., 220., 30.),
                    18.,
                    p.dim,
                    Align::Center,
                );
                self.text(
                    &time(elapsed),
                    (LEFT + 8., TOP + 36., 220., 51.),
                    time_size(elapsed, 42.),
                    p.accent,
                    Align::Center,
                );
                (LEFT + 255., LEFT + 255.)
            }
        };
        let right = LEFT + WIDTH - 23.;
        self.text(phase, (head, TOP + 3., 236., 54.), 21., p.text, Align::Left);
        if waiting && !d.weekly {
            if let Some(n) = d.pending {
                let left = if self.ko {
                    format!("{n}경기 남음")
                } else {
                    format!("{n} left")
                };
                self.text(
                    &left,
                    (head + 237., TOP + 3., 110., 54.),
                    18.,
                    p.accent,
                    Align::Left,
                );
            }
        }
        self.text(
            pace,
            (right - 192., TOP + 3., 192., 54.),
            18.,
            if d.limited { p.accent } else { p.dim },
            Align::Right,
        );
        let start = if self.theme == Theme::Match {
            LEFT + 24.
        } else {
            head
        };
        self.fill((start, TOP + 59., right - start, 1.5), p.edge);
        if self.full && self.motion.waiting {
            // Status lights only. The game owns the actual progress bar.
            let lit = self.motion.elapsed / 360 % 3;
            for i in 0..3 {
                self.fill((right - 23. + 8. * i as f32, TOP + 57., 5., 5.),
                    if i == lit { p.accent } else { p.dim });
            }
        }
        let stats = [
            (
                if bar_check {
                    self.tr("Bar pause", "진행 바 정지")
                } else {
                    self.tr("Match wait", "경기 대기")
                },
                time(d.wait.as_millis() as u64 / 100),
            ),
            (
                self.tr("Time at FPS limit", "FPS 제한 시간"),
                time(d.capped.as_millis() as u64 / 100),
            ),
            (
                self.tr("Random picks and bans", "무작위 밴픽 횟수"),
                d.choices.to_string(),
            ),
        ];
        let body = right - col;
        let mut x = col;
        for ((title, value), fraction) in stats.iter().zip([0.275, 0.326, 0.399]) {
            let w = body * fraction;
            self.text(title, (x, TOP + 66., w, 31.), 17., p.dim, Align::Left);
            self.text(value, (x, TOP + 95., w, 45.), 25., p.text, Align::Left);
            x += w;
        }
        if !footer {
            return;
        }
        let x = if self.theme == Theme::Night {
            head
        } else {
            LEFT + 24.
        };
        let end = LEFT + WIDTH - 22.;
        let y = TOP + 153.;
        self.fill((x, y, end - x, 1.5), p.edge);
        if d.history[0].is_some() {
            self.text(
                self.tr("Recent sim times", "최근 진행 시간"),
                (x, y + 1., 151., 47.),
                16.,
                p.dim,
                Align::Left,
            );
            for (i, t) in d.history.iter().flatten().enumerate() {
                self.text(
                    &time(*t),
                    (x + 149. + 84. * i as f32, y + 1., 80., 47.),
                    time_size(*t, 17.),
                    p.text,
                    Align::Left,
                );
            }
        }
        if let Some(n) = cpu {
            let text = if self.ko {
                format!("게임 CPU  {}.{}코어", n / 10, n % 10)
            } else {
                format!("Game CPU  {}.{} cores", n / 10, n % 10)
            };
            self.text(
                &text,
                (end - 180., y + 1., 180., 47.),
                16.,
                p.dim,
                Align::Right,
            );
        } else if self.theme == Theme::Wing {
            for i in 0..4 {
                for j in 0..2 {
                    self.fill(
                        (
                            end - 84. + i as f32 * 21. + j as f32 * 10.,
                            y + 14. + j as f32 * 10.,
                            10.,
                            10.,
                        ),
                        0x625761ff,
                    );
                }
            }
        }
    }

    // Read native bounds instead of assuming the Reporter layout. Manager
    // and Coach have extra sidebar rows. The horizontal navigation variant
    // has no free sidebar at all. Never cover it with a desktop overlay.
    fn side_top(&self) -> Option<f32> {
        if self.ctx.ui_visible("main.top.left") != Some(true) {
            return None;
        }
        let (x, y, w, h) = self.ctx.ui_node_rect("main.top.left")?;
        if x.abs() > 1. || y.abs() > 1. || !(252. ..=290.).contains(&w) || h < BOTTOM {
            return None;
        }
        let mut bottom = 0_f32;
        for path in ["main.top.left.etc_category", "main.top.left.house_category"] {
            if let Some((_, y, _, h)) = self.ctx.ui_node_rect(path) {
                if h > 0. && y >= 0. {
                    bottom = bottom.max(y + h);
                }
            }
        }
        Some(if bottom >= 300. { bottom + 24. } else { BOTTOM })
    }

    fn header(&self) -> Option<(f32, f32)> {
        let (x, y, w, _) = self.ctx.ui_node_rect("main.bottom.time")?;
        let (back, by, _, _) = self.ctx.ui_node_rect("main.bottom.undo_scene")?;
        // Reject the unlaid-out placeholder clock (x=296) while changing tabs.
        if x < 550. || !(14. ..=25.).contains(&y) || (by - y).abs() > 2. || w <= 0. {
            return None;
        }
        header_slot(x + w, back)
    }

    fn pin_title(&self) -> &'static str {
        self.tr("Last sim time", "최근 진행 시간")
    }

    fn header_time(&mut self, (x, w): (f32, f32), t: u64) {
        let title = self.pin_title();
        let p = self.skin;
        let bg = if self.theme == Theme::Match {
            0x162b2dff
        } else {
            p.panel
        };
        if w < 296. {
            self.frame((x, 8., w, 64.), bg);
            self.return_mark(x+8., 67., w-16.);
            let size = if w < 137. {
                if self.ko {
                    12.
                } else {
                    14.
                }
            } else {
                16.
            };
            self.text(
                title,
                (x + 2., 10., w - 4., 25.),
                size,
                p.text,
                Align::Center,
            );
            self.text(
                &time(t),
                (x + 2., 33., w - 4., 35.),
                time_size(t, 24.),
                p.accent,
                Align::Center,
            );
            return;
        }
        self.frame((x, 17., w, 46.), bg);
        self.return_mark(x+8., 59., w-16.);
        self.logo(x + 15., 26., 27.);
        self.text(
            title,
            (x + 52., 17., 138., 46.),
            if self.ko { 16. } else { 18. },
            p.text,
            Align::Left,
        );
        self.text(
            &time(t),
            (x + 190., 17., 88., 46.),
            time_size(t, 21.),
            p.accent,
            Align::Right,
        );
    }

    fn pin(&mut self, y: f32, t: u64) {
        let p = self.skin;
        let title = self.pin_title();
        let duration = time(t);
        self.frame((SX, y, SW, 96.), p.panel);
        if self.theme == Theme::Wing {
            self.fill((SX, y, 4., 96.), p.accent);
            for i in [0., 13.] {
                self.ctx.draw_line(
                    "UI",
                    213. + i,
                    y + 94.,
                    220. + i,
                    y + 80.,
                    5.,
                    BASE + 4,
                    0xfa8257ff,
                );
            }
        }
        self.logo(27., y + 22., 52.);
        self.text(
            title,
            (89., y + 7., 153., 32.),
            if self.ko { 16. } else { 18. },
            p.dim,
            Align::Left,
        );
        self.text(
            &duration,
            (88., y + 35., 141., 50.),
            time_size(t, 37.),
            p.accent,
            Align::Left,
        );
    }

    fn summary(&mut self, d: &Dashboard, y: f32, h: f32, t: u64, bar: bool) {
        let p = self.skin;
        self.frame((SX, y, SW, h), p.panel);
        self.return_mark(SX+10., y+h-6., SW-20.);
        if self.theme == Theme::Wing {
            self.fill((SX, y, 4., h), p.accent);
        }
        self.logo(197., y + 14., 37.);
        self.text(
            self.pin_title(),
            (SX + 15., y + 10., 164., 31.),
            18.,
            p.text,
            Align::Left,
        );
        self.text(
            &time(t),
            (SX + 15., y + 39., 204., 47.),
            time_size(t, 39.),
            p.accent,
            Align::Left,
        );
        if h < 120. {
            return;
        }
        let mut top = y + 93.;
        if let Some(date) = d.date.label() {
            self.text(&date, (SX + 15., top, 210., 26.), 17., p.dim, Align::Left);
            top += 27.;
            if let Some(n) = d.results.count() {
                let count = if self.ko {
                    format!("완료된 경기  {n}")
                } else {
                    format!("Matches finished  {n}")
                };
                self.text(&count, (SX + 15., top, 210., 26.), 17., p.dim, Align::Left);
                top += 27.;
            }
        }
        self.fill((SX + 15., top + 4., 206., 1.5), p.edge);
        top += 11.;
        for (label, value) in [
            (
                if bar {
                    self.tr("Bar pause", "진행 바 정지")
                } else {
                    self.tr("Match wait", "경기 대기")
                },
                d.wait,
            ),
            (self.tr("FPS limit time", "FPS 제한 시간"), d.capped),
        ] {
            let n = value.as_millis() as u64 / 100;
            self.text(label, (SX + 15., top, 125., 27.), 17., p.dim, Align::Left);
            self.text(
                &time(n),
                (SX + 140., top, 81., 27.),
                time_size(n, 18.),
                p.text,
                Align::Right,
            );
            top += 28.;
        }
    }

    // A reminder on return must not sit across the action button or
    // agenda. Use the same free sidebar space as the return summary.
    fn returned_guide(&mut self, text: &str, warn: bool, top: f32, bottom: f32) {
        let p = self.skin;
        let lines = guide_lines(text);
        let h = 16. + 24. * lines.len() as f32;
        let Some(y) = side_slot(top, bottom, h, false) else {
            return;
        };
        self.frame((SX, y, SW, h), p.bg);
        for (i, line) in lines.iter().enumerate() {
            let color = if warn {
                WARNING
            } else if i == 0 {
                p.accent
            } else {
                p.text
            };
            self.text(
                line.trim(),
                (SX + 12., y + 8. + i as f32 * 24., 212., 24.),
                16.,
                color,
                Align::Left,
            );
        }
    }
}

impl Dashboard {
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        ctx: &mut StableClient<'_>,
        ko: bool,
        view: View,
        policy: Policy,
        theme: Theme,
        pinned: Option<u64>,
    ) {
        let now = Instant::now();
        let mode = crate::motion::mode();
        // Include the current partial wait, otherwise travel can jitter between
        // two governor samples. This is local to rendering, not time accounting.
        let visible_wait = self.wait + self.last_frame.map_or(Duration::ZERO,
            |at| now.saturating_duration_since(at));
        let mut hud = Hud {
            motion: crate::motion::Frame::sample(mode, self.clock, now,
                visible_wait, self.last_frame.is_some()),
            full: mode == crate::motion::Mode::Full,
            ctx,
            ko,
            theme,
            skin: Skin::for_theme(theme),
        };
        let tick = self.clock.display(now);
        let guide = self.guide.line.as_ref().filter(|_| view == View::Guide);
        if let Some((true, t)) = tick {
            if let Some((line, warn)) = guide {
                hud.reminder(line, *warn, self.weekly);
            }
            match view {
                View::Off => {}
                View::Timer => hud.timer(t),
                View::Live | View::Guide => hud.live(self, t, policy),
            }
            return;
        }
        let summary = tick.filter(|_| view != View::Off).map(|(_, t)| t);
        let pin = pinned.filter(|&p| summary != Some(p));
        if summary.is_none() && pin.is_none() {
            return;
        }
        if hud.ctx.ui_visible("loading") == Some(true) {
            return;
        }
        let Some(mut top) = hud.side_top() else {
            return;
        };
        let mut bottom = BOTTOM;
        let near_top = theme == Theme::Night;
        let sidebar_free = side_slot(top, bottom, 96., near_top);
        // A Manager's navigation can run all the way down to Records.
        // In that case prefer the current summary in the header, then
        // return to the previously pinned time once the summary expires.
        if let Some(t) = pin {
            let safe_header = if sidebar_free.is_none()
                || (theme == Theme::Match && hud.ctx.client_main_tab().as_deref() == Some("Home"))
            {
                hud.header()
            } else {
                None
            };
            if let Some(slot) = safe_header.filter(|_| summary.is_none() || sidebar_free.is_some())
            {
                hud.header_time(slot, t);
            } else if let Some(y) = sidebar_free {
                if summary.is_none() || bottom - top >= 202. {
                    hud.pin(y, t);
                    if near_top {
                        top = y + 106.;
                    } else {
                        bottom = y - 10.;
                    }
                }
            }
        }
        let Some(t) = summary else {
            return;
        };
        if sidebar_free.is_none() {
            if let Some(slot) = hud.header() {
                hud.header_time(slot, t);
            }
            return;
        }
        let height = if view == View::Timer {
            96.
        } else {
            170. + if self.date.end.is_some() { 27. } else { 0. }
                + if self.results.count().is_some() {
                    27.
                } else {
                    0.
                }
        };
        let h = if height <= bottom - top { height } else { 96. };
        if let Some(y) = side_slot(top, bottom, h, near_top) {
            hud.summary(self, y, h, t, self.weekly && policy == Policy::Weekly);
            if near_top {
                top = y + h + 10.;
            } else {
                bottom = y - 10.;
            }
        }
        if let Some((line, warn)) = guide {
            hud.returned_guide(line, *warn, top, bottom);
        }
    }
}
