// Global appearance, independent of F6-F10 and save data.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Theme {
    Match,
    #[default]
    Wing,
    Night,
}
impl Theme {
    pub fn from_index(i: u8) -> Self {
        match i {
            0 => Self::Match,
            2 => Self::Night,
            _ => Self::Wing,
        }
    }
    pub fn parse(s: &str) -> Self {
        match s.trim_start_matches('\u{feff}').trim() {
            "match" => Self::Match,
            "night" => Self::Night,
            _ => Self::Wing,
        }
    }
    pub fn setting(self) -> &'static str {
        match self {
            Self::Match => "match\n",
            Self::Wing => "wing\n",
            Self::Night => "night\n",
        }
    }
}
#[test]
fn appearance_roundtrip_and_default() {
    for t in [Theme::Match, Theme::Wing, Theme::Night] {
        assert_eq!(Theme::from_index(t as u8), t);
        assert_eq!(Theme::parse(t.setting()), t);
    }
    assert_eq!(Theme::parse(""), Theme::Wing);
    assert_eq!(Theme::parse("broken"), Theme::Wing);
}
#[cfg(target_os = "windows")]
pub use paint::*;
#[cfg(target_os = "windows")]
mod paint {
    use super::Theme;
    use mod_api_stable::{StableClient, TextAlignXV1, TextAlignYV1};
    type Sprite = (u8, &'static [(u8, u8, u8, u8, u32)]);
    include!("pixels.rs");
    fn sprite(
        ctx: &mut StableClient<'_>,
        (n, data): Sprite,
        x: f32,
        y: f32,
        s: f32,
        z: i32,
        tint: Option<u32>,
    ) {
        let px = s / n as f32;
        for &(i, j, w, h, c) in data {
            let l = (x + i as f32 * px).round();
            let r = (x + (i + w) as f32 * px).round();
            let t = (y + j as f32 * px).round();
            let b = (y + (j + h) as f32 * px).round();
            if r > l && b > t {
                ctx.draw_rect("UI", l, t, r - l, b - t, z, 0., tint.unwrap_or(c));
            }
        }
    }
    pub fn logo(ctx: &mut StableClient<'_>, theme: Theme, x: f32, y: f32, size: f32, z: i32) {
        sprite(
            ctx,
            match theme {
                Theme::Match => A,
                Theme::Wing => B,
                Theme::Night => C,
            },
            x,
            y,
            size,
            z,
            None,
        )
    }
    pub fn glyph(
        ctx: &mut StableClient<'_>,
        key: u8,
        x: f32,
        y: f32,
        size: f32,
        z: i32,
        color: u32,
    ) {
        sprite(
            ctx,
            match key {
                6 => REPLAY,
                7 => PROFILES,
                8 => DRAFT,
                9 => DASHBOARD,
                10 => PACING,
                _ => PIN,
            },
            x,
            y,
            size,
            z,
            Some(color),
        )
    }
    pub fn skyline(ctx: &mut StableClient<'_>, x: f32, y: f32, w: f32, h: f32, z: i32) {
        let mut rect = |l: f32, t: f32, a: f32, b: f32, c: u32| {
            let x1 = (x + l * w / 268.).round();
            let y1 = (y + t * h / 48.).round();
            let x2 = (x + (l + a).min(268.) * w / 268.).round();
            let y2 = (y + (t + b).min(48.) * h / 48.).round();
            if x2 > x1 && y2 > y1 {
                ctx.draw_rect("UI", x1, y1, x2 - x1, y2 - y1, z, 0., c);
            }
        };
        for (i, c) in [0x1b1c41ff, 0x262656ff, 0x393467ff, 0x4b3672ff]
            .into_iter()
            .enumerate()
        {
            rect(0., i as f32 * 12., 268., 12., c);
        }
        for i in 0..57 {
            rect(
                ((i * 73 + 5) % 267) as f32,
                ((i * i * 7 + i * 3) % 31 + 1) as f32,
                1.,
                1.,
                [0x8d82cfff, 0xffb8bfff, 0xaeeeffff][i % 3],
            );
        }
        for i in 0..27 {
            let l = (i * 10) as f32;
            let t = 29. + ((i * i * 3 + 5 * i) % 11) as f32;
            rect(l, t, 9., 46. - t, 0x161633ff);
            for j in 0..3 {
                for k in 0..3 {
                    if t + 3. + 4. * (k as f32) < 45. && (i * 3 + j * 11 + k) % 4 != 1 {
                        rect(
                            l + 1. + j as f32 * 3.,
                            t + 2. + k as f32 * 4.,
                            1.,
                            1.,
                            [0xffba98ff, 0x9f94d6ff, 0x433c71ff][(i + j + k * 2) % 3],
                        );
                    }
                }
            }
        }
        rect(0., 44., 268., 4., 0x12132cff);
        rect(0., 45., 268., 1., 0x504d87ff);
        for i in 0..20 {
            rect(i as f32 * 14., 47., 8., 1., 0x9290beff);
        }
    }
    pub fn wordmark(
        ctx: &mut StableClient<'_>,
        theme: Theme,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        z: i32,
    ) {
        if theme == Theme::Match {
            ctx.draw_text(
                "UI",
                "Turbo Sim",
                "asset/base/font/set/bold",
                (x, y, w, h),
                z,
                h * 0.63,
                0xf6f7fcff,
                TextAlignXV1::Left,
                TextAlignYV1::Center,
            );
            return;
        }
        let wing = theme == Theme::Wing;
        let letters = [
            [31, 31, 4, 4, 4, 4, 4],
            [17, 17, 17, 17, 17, 17, 14],
            [30, 17, 17, 30, 20, 18, 17],
            [30, 17, 17, 30, 17, 17, 30],
            [14, 17, 17, 17, 17, 17, 14],
            [15, 16, 16, 14, 1, 1, 30],
            [31, 4, 4, 4, 4, 4, 31],
            [17, 27, 31, 21, 17, 17, 17],
        ];
        let u = w / 52.;
        let v = h * 0.106;
        for shadow in [true, false] {
            for (i, rows) in letters.iter().enumerate() {
                let col = if shadow {
                    if wing {
                        0x14111eff
                    } else {
                        0x514782ff
                    }
                } else if i < 5 {
                    0xf9f7ffff
                } else if wing {
                    0xffcb60ff
                } else {
                    0x7fe9fcff
                };
                for (row, flags) in rows.iter().enumerate() {
                    let shift = if wing { (6 - row) as f32 * 0.26 } else { 0. };
                    let base = x + u
                        * (i as f32 * 6.
                            + shift
                            + if i >= 5 { 2. } else { 0. }
                            + if shadow { 0.48 } else { 0. });
                    let py = y + h * 0.087 + v * (row as f32 + if shadow { 0.78 } else { 0. });
                    let mut j = 0;
                    while j < 5 {
                        if flags & (16 >> j) == 0 {
                            j += 1;
                            continue;
                        }
                        let start = j;
                        j += 1;
                        while j < 5 && flags & (16 >> j) != 0 {
                            j += 1;
                        }
                        ctx.draw_rect(
                            "UI",
                            (base + start as f32 * u).round(),
                            py.round(),
                            ((j - start) as f32 * u + if wing { 1.5 } else { 0.8 }).round(),
                            v.ceil() + 0.2,
                            z + if shadow { 0 } else { 1 },
                            0.,
                            col,
                        );
                    }
                }
            }
        }
    }
}
