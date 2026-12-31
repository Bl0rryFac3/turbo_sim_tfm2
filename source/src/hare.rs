// Night Relay. Hand-drawn parts on a 36 x 36 grid. The compiler bakes the
// articulated poses into solid rectangles. The render path only picks a pose.
use mod_api_stable::StableClient;

const N: usize = 36;
const CAP: usize = 320;
const PALETTE: [u32;11] = [
    0, 0x11122cff, 0x443071ff, 0x7650c7ff, 0xac87f7ff, 0xd4bcffff, 0xf4eeffff,
    0xffffffff, 0x3263adff, 0x32cbe8ff, 0xa1ffffff
];
type Bitmap = [[u8;N];N];
struct Canvas(Bitmap);
impl Canvas {
    const fn put(&mut self, x: i32, y: i32, color: u8) {
        assert!(x>=0 && x<N as i32 && y>=0 && y<N as i32);
        self.0[y as usize][x as usize] = color;
    }
    const fn stamp(&mut self, x: i32, y: i32, rows: &[&[u8]]) {
        let mut r = 0;
        while r<rows.len() {
            let mut c = 0;
            while c<rows[r].len() {
                let glyph = rows[r][c];
                if glyph!=b'.'{
                    self.put(x+c as i32, y+r as i32, match glyph {
                        b'#' => 1, b'd' => 2, b'p' => 3, b'v' => 4, b'l' => 5, b'w' => 6, b'W' => 7,
                        b'b' => 8, b'c' => 9, b'a' => 10, _ => panic!("invalid hare palette")
                    });
                }
                c += 1;
            }
            r += 1;
        }
    }
    const fn ear(&mut self, near: bool, root: i32, top: i32, tilt: i32) {
        // Each column shifts by a whole pixel. The attachment stays fixed.
        let rows: &[&[u8]] = if near { &[
            b"wwwwww.............",
            b".lvvllwwww.........",
            b"..vdddccllwww......",
            b"...vdddccccvllww...",
            b"....pvvdddcccvvll..",
            b"......ppvvddddvvll.",
            b"........pppvvvvvvl.",
            b"...........ddppvvv.",
            b"..............ddpv.",
        ] } else { &[
            b"llll........",
            b".vvvvll.....",
            b"..vppvvll...",
            b"...vddpvvv..",
            b"....vpddvvv.",
            b".....ppddvvv",
            b"......ppdpvv",
            b".......dpppv",
            b"........dppp",
            b".........dpp",
        ]};
        let width = if near {18} else {12};
        let mut i = 0;
        while i<width {
            let shift = ((width-i)*tilt+width*10+width/2)/width-10;
            let mut r = 0;
            while r<rows.len() {
                if i<rows[r].len() as i32 && rows[r][i as usize]!=b'.'{
                    let ink = match rows[r][i as usize] {b'w' => 6, b'l' => 5, b'v' => 4, b'p' => 3, b'd' => 2, _ => 9};
                    self.put(root-width+i, top+r as i32+shift, ink);
                }
                r += 1;
            }
            i += 1;
        }
    }
    const fn limb(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, far: bool) {
        let dx = x1-x0;
        let dy = y1-y0;
        let steps = if dx.abs()>dy.abs() {dx.abs()} else {dy.abs()};
        let mut i = 0;
        while i<=steps {
            let x = x0+dx*i/steps;
            let y = y0+dy*i/steps;
            self.stamp(x-1, y-1, if far {&[b"pp", b"pp", b"dd"]} else {&[b"ll", b"vv", b"pp"]});
            i += 1;
        }
        self.stamp(x1-1, y1-1, if far {&[b"pvvl", b"pppv"]} else {&[b"wwww", b"llww"]});
    }
    const fn pack(self) -> Pose {
        // Add a single-pixel keyline only around the silhouette.
        let mut pixels = self.0;
        let mut y = 1;
        while y<N-1 {
            let mut x = 1;
            while x<N-1 {
                if self.0[y][x]!=0 {
                    if pixels[y-1][x]==0 {pixels[y-1][x] = 1;}
                    if pixels[y+1][x]==0 {pixels[y+1][x] = 1;}
                    if pixels[y][x-1]==0 {pixels[y][x-1] = 1;}
                    if pixels[y][x+1]==0 {pixels[y][x+1] = 1;}
                }
                x += 1;
            }
            y += 1;
        }
        let mut pose = Pose {rects: [[0;5]; CAP], count: 0};
        y = 0;
        while y<N {
            let mut x = 0;
            while x<N {
                let ink = pixels[y][x];
                let start = x;
                x += 1;
                if ink!=0 {
                    while x<N && pixels[y][x]==ink {x += 1;}
                    let mut bottom = y+1;
                    while bottom<N {
                        let mut j = start;
                        while j<x && pixels[bottom][j]==ink {j += 1;}
                        if j<x {break;}
                        j = start;
                        while j<x {pixels[bottom][j] = 0;j += 1;}
                        bottom += 1;
                    }
                    pose.rects[pose.count as usize] = [start as u8, y as u8, (x-start) as u8, (bottom-y) as u8, ink];
                    pose.count += 1;
                }
            }
            y += 1;
        }
        pose
    }
}
struct Pose {
    rects: [[u8; 5]; CAP],
    count: u16,
}

// A bound moves from extension to forepaw contact, compression, the hind
// paws passing the forepaws and finally push-off. Far limbs lead the near pair.
const STRIDE: [[i32;10];8] = [
    // lift, ear, near hind, far hind, near fore, far fore
    [3, 4, 2, 26, 5, 29, 30, 26, 32, 24],
    [2, 4, 2, 28, 6, 30, 30, 29, 29, 31],
    [0, 3, 6, 30, 15, 29, 27, 33, 23, 33],
    [0, 2, 13, 31, 21, 30, 20, 33, 17, 31],
    [1, 0, 20, 31, 23, 32, 17, 29, 18, 28],
    [0, 1, 17, 33, 19, 33, 20, 29, 23, 29],
    [1, 2, 10, 33, 12, 33, 24, 29, 26, 28],
    [2, 3, 4, 31, 6, 30, 28, 27, 31, 26],
];

const fn bake(run: bool, index: usize) -> Pose {
    let mut c = Canvas([[0;N];N]);
    let [lift, tilt, hx, hy, fx, fy, px, py, qx, qy] = if run {STRIDE[index]} else {
        [if index>=3 && index<8 {1} else {0}, 0, 12, 33, 16, 33, 21, 33, 24, 33]
    };
    let y = 20-lift;
    let front = if run {1} else {0};
    c.limb(12, y+5, fx, fy, true);
    c.limb(20, y+5, qx, qy, true);
    c.stamp(2, y+if run {1} else {2}, &[
        b".wwl.", b"wWWwl", b"wwllv", b".lvvp", b"..pp."
    ]);
    c.stamp(6, y-2, &[
        b".....lllllll.......",
        b"...lwlllllllvv.....",
        b"..lllvvvvvvvvvv....",
        b".lvvvvvvvvvvvvpp...",
        b".vvvvvvvvvvvvvvpp..",
        b"vvvvvvvpppvvvvvvpp.",
        b"vvvvvvvvpppllvvvpp.",
        b"pvvvvvvvpppllllllp.",
        b".ppvvvvppplwwwwll..",
        b"..pppppppdllllll...",
        b"....ddddddddpp.....",
    ]);
    let hip = if run && index>=3 && index<6 {12} else {10};
    c.limb(hip, y+7, hx, hy, false);
    c.stamp(hip-4, y+3, &[
        b"..llllvv..", b".llvvvvvp.", b"lvvvvvvvvp", b"lvvvvvvvvp",
        b"vvvvvvvvpp", b"pvvvvvvpp.", b".ppppppp..", b"...dddd..."
    ]);
    // Keep the near paw legible through the gather and extension.
    if run && (index <= 2 || index == 7) {
        c.stamp(hx-1, hy-1, &[b"wwwl", b"llvv"]);
    }
    c.limb(21, y+6, px, py, false);
    // Two-tone ribbon with a white clasp. Keep the tip clear of the tail.
    let mut j = 0;
    while j<16 {
        let wave = [0, 1, 1, 0, 0, -1, -1, 0][(index+8-j/2)%8];
        let dy = if run {wave} else {wave*j as i32/12};
        let t = y+2-j as i32/4+dy;
        c.stamp(17-j as i32, t, if j>12 {&[b"c", b"b"]} else {&[b"a", b"c", b"b"]});
        j += 1;
    }
    c.stamp(15+front, y+1, &[
        b"bcaaaaaa..", b"bcccccaaaa", b".bccccccc.", b"...bbbbb.."
    ]);
    let top = y-10;
    c.ear(false, 27+front, top-8, if run {tilt-1}else if index==9 {2} else {0});
    c.stamp(15+front, top, &[
        b"......wwwww.......",
        b"....wllllllww.....",
        b"..wlllvvvvvllw....",
        b".llvvvvvvvvvvlw...",
        b".lvvvvvvvvvvvvl...",
        b"lvvvvvvvvvvvvvl...",
        b"vvvvvvvvvvvvvvl...",
        b"vvvvvvvvvvvvvvll..",
        b"pvvvvvvvvvvvvwwwl.",
        b"ppvvvvvvvwwwwww##.",
        b".pvvvvvwwwwwwwww#.",
        b"..ppvvlwwwwwwwww..",
        b"...ppllllwwww#ll..",
        b"......ppllllll...."
    ]);
    c.ear(true, 22+front, top-4, if run {tilt-1}else if index==8 {-2} else {0});
    if !run && index==10 {
        c.stamp(23+front, top+6, &[b"#....", b".####"]);
    } else {
        c.stamp(23+front, top+4, &[
            b"##....", b".#####", b"..#Wc#", b"..#cc#", b"...##."
        ]);
    }
    c.pack()
}
const fn poses<const K: usize>(run: bool) -> [Pose;K] {
    let mut values = [const {Pose {rects: [[0;5]; CAP], count: 0}};K];
    let mut i = 0;
    while i<K {
        values[i] = bake(run, i);
        i += 1;
    }
    values
}
static IDLE: [Pose;11] = poses(false);
static RUN: [Pose;8] = poses(true);
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(
    ctx: &mut StableClient<'_>, x: f32, y: f32, size: f32, z: i32,
    ms: u64, running: bool, active: bool,
) {
    let pose = if !active {
        &IDLE[0]
    } else if running {
        &RUN[((ms % 560) / 70) as usize]
    } else {
        let tick = ms % 3600;
        let index = match tick {
            2370..=2469 => 8, // ear flick
            2470..=2529 => 9,
            3070..=3189 => 10, // blink
            _ => ((tick / 245) % 8) as usize,
        };
        &IDLE[index]
    };
    let px = size/N as f32;
    for &[i, j, w, h, ink] in &pose.rects[..pose.count as usize] {
        let l = (x+i as f32*px).round();
        let t = (y+j as f32*px).round();
        let r = (x+(i+w) as f32*px).round();
        let b = (y+(j+h) as f32*px).round();
        if r>l && b>t {
            ctx.draw_rect("UI", l, t, r-l, b-t, z, 0., PALETTE[ink as usize]);
        }
    }
}
