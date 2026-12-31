// Original calendar and stopwatch artwork on small integer grids. Select the
// current pose from elapsed time so skipped renders never stretch an action.
use crate::theme::Theme;
use mod_api_stable::StableClient;

type Ink<'a> = dyn FnMut(i32, i32, i32, i32, u32) + 'a;

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(
    ctx: &mut StableClient<'_>, theme: Theme, x: f32, y: f32, size: f32, z: i32,
    ms: u64, running: bool, active: bool,
) {
    if theme == Theme::Night {
        return crate::theme::static_logo(ctx, theme, x, y, size, z);
    }
    // A stationary pose shares its silhouette with the moving artwork.
    // Keep the running clock recognizable even with movement disabled.
    let ms = if active { ms } else { 0 };
    let unit = size / if theme == Theme::Match && !running { 20. } else { 32. };
    let mut ink = |i: i32, j: i32, w: i32, h: i32, c: u32| {
        let l = (x + unit * i as f32).round();
        let r = (x + unit * (i + w) as f32).round();
        let t = (y + unit * j as f32).round();
        let b = (y + unit * (j + h) as f32).round();
        if l < r && t < b {
            ctx.draw_rect("UI", l, t, r - l, b - t, z, 0., c);
        }
    };
    match theme {
        Theme::Match if running => dial(&mut ink, ms),
        Theme::Match => calendar(&mut ink, ms),
        Theme::Wing => wing(&mut ink, ms, running && active),
        Theme::Night => unreachable!(),
    }
}

const SEA: u32 = 0x36d6b5ff;
const FOAM: u32 = 0x87fde0ff;
const RING: u32 = 0x101725ff;
const IVORY: u32 = 0xfff1ccff;
const GOLD: u32 = 0xffbe46ff;
const RED: u32 = 0xfb6847ff;
const INK: u32 = 0x161426ff;

fn calendar(p: &mut Ink<'_>, ms: u64) {
    // Fixed wire rings. Light passes from the long arrow to the leading tip.
    p(1, 2, 16, 18, RING);
    p(0, 3, 18, 16, RING);
    p(1, 4, 16, 4, SEA);
    p(2, 3, 14, 1, SEA);
    p(1, 6, 16, 2, 0x228f86ff);
    p(1, 8, 16, 10, 0xe3eff7ff);
    p(2, 18, 14, 1, 0x93abc4ff);
    p(2, 8, 15, 9, 0x1a2636ff);
    for x in [3, 11] {
        p(x, 0, 4, 5, RING);
        p(x + 1, 1, 2, 3, 0xe3eff7ff);
    }
    let phase = ms % 1800;
    let shift = match phase {
        0..=220 => -2,
        221..=375 | 810..=965 => -1,
        376..=809 => 0,
        _ => -2,
    };
    let back = if phase < 375 { FOAM } else { SEA };
    let front = if (375..960).contains(&phase) { 0xc6fff2ff } else { SEA };
    p(5 + shift, 12, 6, 1, back);
    for j in 0_i32..7 {
        let k = 3 - (3 - j).abs();
        p(8 + shift + k, 9 + j, 3, 1, back);
        p(12 + shift + k, 9 + j, 5, 1, RING);
        p(13 + shift + k, 9 + j, 3, 1, front);
    }
}

// Pixel line with a square tip. The longer hand moves on every visible
// refresh at 8 FPS. No callback, timer or mutable animation state is needed.
fn hand(p: &mut Ink<'_>, x: i32, y: i32, angle: f32, radius: f32, c: u32) {
    let (sin, cos) = angle.sin_cos();
    let dx = (sin * radius).round() as i32;
    let dy = (-cos * radius).round() as i32;
    let n = dx.abs().max(dy.abs());
    for i in 1..=n {
        p(x + (i * dx + dx.signum() * n / 2) / n,
          y + (i * dy + dy.signum() * n / 2) / n, 2, 2, c);
    }
}

fn angle(ms: u64, period: u64) -> f32 {
    (ms % period) as f32 * std::f32::consts::TAU / period as f32
}

fn dial(p: &mut Ink<'_>, ms: u64) {
    const MARKS: [(i32, i32); 12] = [
        (15, 1), (22, 3), (27, 8), (29, 15), (27, 22), (22, 27),
        (15, 29), (8, 27), (3, 22), (1, 15), (3, 8), (8, 3),
    ];
    // A low-contrast half-step between hour marks keeps the ring readable
    // at calendar size without a solid outer border.
    for &(x,y) in &[
        (19,2), (25,5), (28,11), (28,19), (25,25), (19,28),
        (11,28), (5,25), (2,19), (2,11), (5,5), (11,2),
    ] {
        p(x,y,2,2,0x335750ff);
    }
    for (k, (x, y)) in MARKS.into_iter().enumerate() {
        p(x, y, 2, 2, if k % 3 == 0 { FOAM } else { SEA });
    }
    hand(p, 15, 15, angle(ms, 32000) + 4.35, 7., 0x86aba6ff);
    hand(p, 15, 15, angle(ms, 4000), 11., SEA);
    p(14, 14, 4, 4, 0xdffff9ff);
}

// The feather tips flex most, while the hinge stays at the watch rim.
// Compile each pose down to horizontally adjacent runs, once at build time.
const PLUME: [&[u8; 16]; 15] = [
    b"########........",
    b"#WWWWWW###......",
    b".#ooWWWWWW##....",
    b".##oooWWWWWW#...",
    b"..###ooooWWWW#..",
    b"..######oooWWW#.",
    b"...#WWWWWoooWW#.",
    b"....#ooWWWWooWW#",
    b".....##oooWWooW#",
    b".....#####ooooW#",
    b".....#oWWWWoooo#",
    b".....##oooWWoo#.",
    b"......##oooooo#.",
    b"........##ooo#..",
    b"..........####..",
];
type Run = (u8, u8, u8, u8);
struct Pose { runs: [Run; 96], count: usize }
const fn pose(lift: i32) -> Pose {
    let mut rows = [[b'.'; 16]; 27];
    let mut x = 0;
    while x < 16 {
        // The wrist moves less than the tip. Curve the downstroke to
        // keep the pale feather edges separated even at full extension.
        let d = 15 - x as i32;
        let dy = if lift > 0 { (d * lift * (d + 24) + 292) / 585 }
                 else { (d * lift - 7) / 15 };
        let mut y = 0;
        while y < 15 {
            rows[(6 + dy) as usize + y][x] = PLUME[y][x];
            y += 1;
        }
        x += 1;
    }
    let mut out = Pose { runs: [(0, 0, 0, 0); 96], count: 0 };
    let mut y = 0;
    while y < rows.len() {
        let mut x = 0;
        while x < 16 {
            let col = rows[y][x];
            let left = x;
            while x < 16 && rows[y][x] == col { x += 1; }
            if col != b'.' {
                out.runs[out.count] = (left as u8, y as u8 + 4, (x - left) as u8, col);
                out.count += 1;
            }
        }
        y += 1;
    }
    out
}
static FLAPS: [Pose; 13] = [
    pose(-6), pose(-5), pose(-4), pose(-3), pose(-2), pose(-1), pose(0),
    pose(1), pose(2), pose(3), pose(4), pose(5), pose(6),
];

fn wing(p: &mut Ink<'_>, ms: u64, running: bool) {
    let lift = if running {
        // A soft upstroke and a brisk downstroke. Slight drag behind takeoff.
        let a = angle(ms, 475);
        (5.4 * a.sin() - 0.6 * (2. * a).sin()).round() as i32
    } else {
        (2.4 * angle(ms, 1480).sin()).round() as i32
    };
    if running {
        let k = (ms % 360) as i32 / 60;
        p(5 - k, 6, 6, 1, GOLD);
        p(5 - k, 27, 7, 1, RED);
        p(5 - k, 29, 4, 1, IVORY);
    }
    // Stopwatch crown, winding button, bezel with a lit top edge.
    p(15, 1, 10, 5, INK);
    p(16, 2, 8, 3, RED);
    p(16, 2, 7, 1, GOLD);
    p(16, 2, 3, 1, IVORY);
    p(17, 5, 6, 4, INK);
    p(18, 5, 4, 3, GOLD);
    p(18, 6, 1, 2, IVORY);
    p(26, 5, 3, 7, INK);
    p(25, 7, 6, 4, INK);
    p(26, 7, 3, 3, RED);
    p(27, 6, 1, 2, GOLD);
    for &(left, top, right, bottom) in &[
        (7, 16, 32, 23), (8, 14, 31, 25), (9, 12, 30, 27),
        (11, 10, 28, 29), (13, 9, 26, 30), (16, 7, 23, 31),
    ] {
        p(left, top, right - left, bottom - top, INK);
    }
    for &(l, t, r, b) in &[
        (8, 16, 31, 23), (9, 14, 30, 25), (10, 13, 29, 26),
        (11, 12, 28, 27), (12, 11, 27, 28), (14, 10, 25, 29), (16, 8, 23, 30),
    ] {
        p(l, t, r - l, b - t, 0xc04438ff);
        p(l, t, r - l, b - t - 2, GOLD);
    }
    p(16, 8, 7, 1, IVORY);
    p(14, 9, 11, 1, IVORY);
    p(12, 10, 4, 1, IVORY);
    p(11, 11, 3, 1, IVORY);
    p(29, 16, 2, 4, IVORY);
    // Recessed dial.
    for &(l, t, r, b) in &[
        (10, 17, 29, 21), (11, 15, 28, 23), (12, 13, 27, 24),
        (13, 12, 26, 25), (15, 11, 24, 26), (17, 10, 22, 27),
    ] {
        p(l, t, r - l, b - t, 0x211e32ff);
    }
    for &(x, y, w, h) in &[(19, 11, 1, 3), (26, 18, 2, 1), (19, 24, 1, 2),
                            (14, 14, 1, 1), (24, 23, 1, 1)] {
        p(x, y, w, h, IVORY);
    }
    let a = angle(ms, if running { 1150 } else { 6700 }) + 0.72;
    hand(p, 19, 18, a, 6., RED);
    p(17, 18, 5, 2, GOLD);
    p(18, 17, 3, 4, GOLD);
    p(18, 18, 2, 2, IVORY);
    let frame = &FLAPS[(lift + 6) as usize];
    for &(x, y, w, col) in &frame.runs[..frame.count] {
        p(i32::from(x), i32::from(y), i32::from(w), 1, match col {
            b'W' => IVORY, b'o' => 0xf69445ff, _ => INK,
        });
    }
}
