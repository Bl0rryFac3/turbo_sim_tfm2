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
    pub fn static_logo(ctx: &mut StableClient<'_>, theme: Theme, x: f32, y: f32, size: f32, z: i32) {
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
    #[allow(clippy::too_many_arguments)]
    pub fn animated_logo(ctx: &mut StableClient<'_>, theme: Theme, x:f32,y:f32,
        size:f32,z:i32,ms:u64,running:bool,active:bool) {
        match theme {
            Theme::Night => crate::hare::draw(ctx,x,y,size,z,ms,running,active),
            _ => crate::dials::draw(ctx,theme,x,y,size,z,ms,running,active),
        }
    }

    // Clip each skyline primitive before mapping it into the current UI rectangle.
    // Travel comes from the visible calendar or a title preview, never a game tick.
    #[allow(clippy::too_many_arguments)]
    pub fn animated_skyline(ctx: &mut StableClient<'_>, x: f32, y: f32, w:f32, h:f32,
        z:i32,ms:u64,running:bool,active:bool) {
        let mut rect = |l:i32,t:i32,a:i32,b:i32,c:u32| {
            if l>=268 || l+a<=0 || t>=48 || t+b<=0 {return}
            let ux = |v:i32| (x + v.clamp(0,268) as f32 * w/268.).round();
            let uy = |v:i32| (y + v.clamp(0,48) as f32 * h/48.).round();
            let (x1,y1,x2,y2)=(ux(l),uy(t),ux(l+a),uy(t+b));
            if x2>x1 && y2>y1 {ctx.draw_rect("UI",x1,y1,x2-x1,y2-y1,z,0.,c);}
        };
        let t = if active {ms} else {0};
        // The sky advances slowly on the title. On the calendar the supplied
        // clock subtracts measured waits, so the foreground can coast to a rest.
        let travel = if running {t} else {t/7};
        for (i,c) in [0x1b1c41ff,0x252452ff,0x383167ff,0x49396fff].into_iter().enumerate(){
            rect(0,i as i32*12,268,12,c);
        }
        for i in 0..40_i32 {
            let x=(73*i+5)%267;
            let y=(7*i*i+3*i)%28+1;
            let f=((t/300+i as u64*9)%23) as i32;
            let c=match (f,i%4) {
                (0|1,_)=>0xf8e2baff,
                (2|22,_)|(_,0)=>0xb4baf5ff,
                (_,1)=>0x8888ceff,
                _=>0x6566a6ff,
            };
            rect(x,y,1,1,c);
        }
        let far=(travel/150)%16;
        for i in 0..18_i32 {
            // Repeat only at a common multiple of both roof and antenna cycles.
            let n=((travel/150/16)%42) as i32+i;
            let top=23+(n*7+n*n*3)%14;
            let left=i*16-far as i32;
            rect(left,top,15,44-top,0x302d5aff);
            if n%3==1 { rect(left+4,top-3,5,3,0x302d5aff); }
        }
        // A second layer travels faster. Index buildings in world coordinates
        // to avoid reshuffling roofs and lights at a tile boundary.
        // 15708 = lcm(11, 7, 3, 4, 17). Keep the same buildings across wraps.
        let pos=(travel/51)%(12*15708);
        for i in 0..24_i32 {
            let n=(pos/12) as i32+i;
            let l=i*12-(pos%12) as i32;
            let r=28+(3*n*n+5*n)%11;
            rect(l,r,11,46-r,0x161633ff);
            if n%7==2 {rect(l+7,r-5,1,5,0x161633ff);rect(l+7,r-6,1,1,0xea99a4ff);}
            for j in 0..3 {
                let k=(n*2+j*5)%3;
                let base=r+2+k*3;
                if base>=44 {continue}
                let lit= (n+j*3)%4;
                let dim=(t/850+(n+j*3) as u64)%17==0;
                let col=match lit { 0=>0x96afecff,1=>0xecaa9cff,2=>0xb19feaff,_=>0x534d80ff };
                rect(l+2+j*3,base,1,1,if dim {0x484574ff} else {col});
                if base+4<44 && (n+j)%2==0 {rect(l+2+j*3,base+4,1,1,0x585285ff);}
            }
        }
        rect(0,44,268,4,0x12132cff);
        rect(0,45,268,1,0x504d87ff);
        let offset=((if running {t} else {0})/18%14) as i32;
        for i in 0..21 {rect(i*14-offset,47,8,1,0x9290beff);}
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
