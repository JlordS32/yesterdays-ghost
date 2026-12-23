use crate::settings::Look;

pub struct Image {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

pub type Rgb = (f32, f32, f32);
type Point = (f32, f32);

pub const INK: Rgb = (0.086, 0.102, 0.227);
pub const NIGHT: Rgb = (0.055, 0.063, 0.141);
pub const GOLD: Rgb = (1.0, 0.773, 0.239);
pub const PALE: Rgb = (0.69, 0.84, 1.0);
pub const GREY: Rgb = (0.72, 0.73, 0.78);
pub const WHITE: Rgb = (1.0, 1.0, 1.0);
const BLUSH: Rgb = (1.0, 0.49, 0.6);

pub fn tint(look: Look) -> Rgb {
    match look {
        Look::Frost => PALE,
        Look::Mint => (0.60, 0.95, 0.78),
        Look::Peach => (1.0, 0.74, 0.58),
        Look::Grape => (0.81, 0.69, 1.0),
    }
}

impl Image {
    fn draw(w: f32, h: f32, scale: f32, shade: impl Fn(Point) -> (Rgb, f32)) -> Image {
        let (iw, ih) = ((w * scale).ceil() as i32, (h * scale).ceil() as i32);
        let mut px = Vec::with_capacity((iw * ih) as usize);
        for y in 0..ih {
            for x in 0..iw {
                let (c, a) = shade(((x as f32 + 0.5) / scale, (y as f32 + 0.5) / scale));
                px.push(pack(c, a));
            }
        }
        Image { w: iw, h: ih, px }
    }
}

pub fn pack((r, g, b): Rgb, a: f32) -> u32 {
    let a = a.clamp(0.0, 1.0);
    let byte = |v: f32| (v * a * 255.0).round() as u32;
    (byte(1.0) << 24) | (byte(r) << 16) | (byte(g) << 8) | byte(b)
}

fn mix(a: Rgb, b: Rgb, f: f32) -> Rgb {
    (
        a.0 + (b.0 - a.0) * f,
        a.1 + (b.1 - a.1) * f,
        a.2 + (b.2 - a.2) * f,
    )
}
fn cover(distance: f32, scale: f32) -> f32 {
    (0.5 - distance * scale).clamp(0.0, 1.0)
}

fn outline_distance(shape: &[Point], (x, y): Point) -> f32 {
    let (mut near, mut inside) = (f32::MAX, false);
    let mut a = shape[shape.len() - 1];
    for &b in shape {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let f = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        near = near.min((x - a.0 - dx * f).hypot(y - a.1 - dy * f));
        if (a.1 > y) != (b.1 > y) && x < a.0 + dx * (y - a.1) / dy {
            inside = !inside;
        }
        a = b;
    }
    if inside {
        -near
    } else {
        near
    }
}
pub const GHOST_TIP: Point = (3.0, 3.0);
pub const GHOST_W: f32 = 38.0;
pub const GHOST_H: f32 = 48.0;
const LEAN: Point = (0.47, 0.883);
const HEAD: f32 = 34.0;
const HALF: f32 = 12.6;
const TAILS: [f32; 3] = [4.6, 6.0, 8.0];

fn leaning(along: f32, across: f32) -> Point {
    (
        GHOST_TIP.0 + LEAN.0 * along + LEAN.1 * across,
        GHOST_TIP.1 + LEAN.1 * along - LEAN.0 * across,
    )
}

fn along((x, y): Point) -> f32 {
    (x - GHOST_TIP.0) * LEAN.0 + (y - GHOST_TIP.1) * LEAN.1
}

fn ghost_outline() -> Vec<Point> {
    const STEPS: usize = 34;
    const HEM: usize = 60;
    let side = |i: usize, sign: f32| {
        let along = HEAD * i as f32 / STEPS as f32;
        let across = HALF * (1.0 - (1.0 - along / 26.0).max(0.0).powf(1.45));
        leaning(along, across * sign)
    };
    let hem = (1..HEM).map(|i| {
        let f = i as f32 / HEM as f32;
        let tail = (f * 3.0).min(2.999);
        let wave = (tail.fract() * std::f32::consts::PI).sin().max(0.0).sqrt();
        leaning(HEAD + wave * TAILS[tail as usize], HALF - 2.0 * HALF * f)
    });
    let right = (0..=STEPS).map(|i| side(i, 1.0));
    let left = (1..=STEPS).rev().map(|i| side(i, -1.0));
    right.chain(hem).chain(left).collect()
}

fn oval((x, y): Point, (cx, cy): Point, wide: f32, tall: f32) -> f32 {
    let (dx, dy) = (x - cx, y - cy);
    let up = dx * LEAN.0 + dy * LEAN.1;
    let side = dx * LEAN.1 - dy * LEAN.0;
    ((side / wide).hypot(up / tall) - 1.0) * wide.min(tall)
}

fn closed_eye((x, y): Point, (cx, cy): Point) -> f32 {
    let (dx, dy) = (x - cx, y - cy);
    let up = dx * LEAN.0 + dy * LEAN.1 + 1.6;
    let side = dx * LEAN.1 - dy * LEAN.0;
    let arc = (side.hypot(up) - 2.6).abs() - 0.7;
    arc.max(1.1 - up)
}

fn over(under: (Rgb, f32), color: Rgb, a: f32) -> (Rgb, f32) {
    let alpha = a + under.1 * (1.0 - a);
    if alpha <= 0.0 {
        return (color, 0.0);
    }
    (mix(under.0, color, a / alpha), alpha)
}

fn ghost_shade(body: Rgb, awake: bool, scale: f32) -> impl Fn(Point) -> (Rgb, f32) {
    let shape = ghost_outline();
    move |p| {
        let d = outline_distance(&shape, p) - 0.9;
        let far = along(p);
        let tail = ((far - 14.0) / 28.0).clamp(0.0, 1.0);
        let inside = cover(d, scale);
        let rim = cover(-(d + 1.7), scale);
        let halo = (1.0 - d.max(0.0) / 4.0).max(0.0).powi(2) * 0.34;
        let glow = if awake {
            halo * ((far - 6.0) / 14.0).clamp(0.0, 1.0) * (p.0 / 3.0).clamp(0.0, 1.0)
        } else {
            0.0
        };

        let mut skin = mix(mix(WHITE, body, 0.35), body, (far / 24.0).clamp(0.0, 1.0));
        skin = mix(skin, mix(body, INK, 0.06), tail);
        let lit = cover(oval(p, leaning(14.0, 7.0), 2.2, 6.0), scale * 0.6);
        skin = mix(skin, WHITE, lit * 0.8);
        if awake {
            for across in [7.6, -7.6] {
                let cheek = -oval(p, leaning(25.0, across), 2.6, 2.0);
                skin = mix(skin, BLUSH, (cheek / 1.6).clamp(0.0, 1.0) * 0.6);
            }
        }

        let mut face = f32::MAX;
        for across in [4.7, -4.7] {
            let at = leaning(20.0, across);
            face = face.min(if awake {
                oval(p, at, 2.5, 3.4)
            } else {
                closed_eye(p, at)
            });
        }
        if awake {
            face = face.min(oval(p, leaning(27.2, 0.0), 1.5, 1.9));
        }
        let dark = cover(face, scale);
        let mut color = mix(mix(skin, INK, rim), INK, dark);
        if awake {
            for across in [4.7, -4.7] {
                let (x, y) = leaning(20.0, across);
                let spark = (p.0 - x + 0.5).hypot(p.1 - y + 1.3) - 1.05;
                color = mix(color, WHITE, cover(spark, scale) * dark);
            }
        }

        let thin = 0.94 - 0.16 * tail;
        let solid = thin + (0.96 - thin) * rim.max(dark);
        over((body, glow * (1.0 - inside)), color, inside * solid)
    }
}

pub fn ghost(scale: f32, body: Rgb, awake: bool) -> Image {
    Image::draw(GHOST_W, GHOST_H, scale, ghost_shade(body, awake, scale))
}

pub const DOT: f32 = 14.0;

pub fn dot(scale: f32, color: Rgb, size: f32) -> Image {
    let (middle, r) = (DOT / 2.0, DOT / 2.0 * size);
    Image::draw(DOT, DOT, scale, |(x, y)| {
        let d = (x - middle).hypot(y - middle);
        let core = cover(d - r * 0.55, scale);
        let edge = cover(d - r * 0.55 - 1.1, scale);
        let halo = (1.0 - d / (r + 1.5)).max(0.0) * 0.45;
        over(
            (color, halo),
            mix(mix(color, INK, 0.65), color, core),
            edge * 0.85,
        )
    })
}

pub const RIPPLE: f32 = 56.0;
pub const RIPPLE_STEPS: [f32; 3] = [9.0, 16.0, 22.0];

pub fn ripple(scale: f32, color: Rgb, step: usize) -> Image {
    let radius = RIPPLE_STEPS[step];
    let thick = 2.2 - 0.5 * step as f32;
    Image::draw(RIPPLE, RIPPLE, scale, |(x, y)| {
        let d = (x - RIPPLE / 2.0).hypot(y - RIPPLE / 2.0);
        let line = cover((d - radius).abs() - thick, scale);
        let edge = cover((d - radius).abs() - thick - 1.1, scale);
        (mix(INK, color, line), edge * 0.9)
    })
}

pub const RING: f32 = 64.0;
pub const RING_REACH: f32 = 26.0;
pub const HALO: f32 = 96.0;

pub fn ring(scale: f32, color: Rgb, next: bool) -> Image {
    Image::draw(RING, RING, scale, |(x, y)| {
        let d = (x - RING / 2.0).hypot(y - RING / 2.0);
        let disc = cover(d - RING_REACH, scale);
        if next {
            let glow = (1.0 - (d - RING_REACH).max(0.0) / 6.0).max(0.0).powi(2) * 0.8;
            let key = cover(d - RING_REACH - 2.0, scale);
            let band = cover((d - RING_REACH + 2.0).abs() - 2.0, scale);
            let base = over((GOLD, glow), WHITE, key);
            over(base, mix(color, INK, band), disc)
        } else {
            let key = cover(d - RING_REACH - 1.2, scale);
            let band = cover((d - RING_REACH + 2.0).abs() - 1.6, scale);
            let base = over((INK, 0.0), WHITE, key * 0.7);
            over(base, mix(INK, color, band), disc * (0.9 + 0.1 * band))
        }
    })
}

pub fn halo(scale: f32) -> Image {
    Image::draw(HALO, HALO, scale, |(x, y)| {
        let d = (x - HALO / 2.0).hypot(y - HALO / 2.0);
        let soft = (1.0 - (d - 37.0).abs() / 10.0).max(0.0).powi(2) * 0.65;
        let line = cover((d - 37.0).abs() - 1.6, scale);
        let edge = cover((d - 37.0).abs() - 2.4, scale);
        over(
            (GOLD, soft),
            mix(mix(GOLD, INK, 0.45), GOLD, line),
            edge * 0.85,
        )
    })
}

pub const MARK: f32 = 30.0;
const MARK_SIZE: f32 = 0.68;

pub fn pill(w: f32, h: f32, scale: f32) -> Image {
    let mark = ghost_shade(PALE, true, scale * MARK_SIZE);
    Image::draw(w, h, scale, |(x, y)| {
        let r = h / 2.0;
        let d = (x - x.clamp(r, w - r)).hypot(y - r) - r;
        let rim = cover(-(d + 1.6), scale);
        let base = (
            mix(NIGHT, mix(PALE, INK, 0.35), rim),
            cover(d, scale) * 0.95,
        );
        let at = ((x - 17.0) / MARK_SIZE, (y - 8.0) / MARK_SIZE);
        if at.0 < 0.0 || at.0 >= GHOST_W || at.1 < 0.0 || at.1 >= GHOST_H {
            return base;
        }
        let (color, a) = mark(at);
        over(base, color, a)
    })
}

pub fn stamp(image: &mut Image, mask: &[u32], (r, g, b): Rgb) {
    for (px, m) in image.px.iter_mut().zip(mask) {
        let f = (m >> 8 & 255) as f32 / 255.0;
        let blend = |shift: u32, over: f32| {
            let under = (*px >> shift & 255) as f32;
            ((under + (over * 255.0 - under) * f).round() as u32) << shift
        };
        *px = blend(24, 1.0) | blend(16, r) | blend(8, g) | blend(0, b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_are_premultiplied() {
        for image in [
            ghost(1.5, PALE, false),
            dot(1.0, PALE, 0.6),
            ripple(2.0, PALE, 2),
            ring(1.0, GOLD, true),
            ring(1.0, PALE, false),
            halo(1.0),
            pill(200.0, 44.0, 1.0),
        ] {
            assert_eq!(image.px.len(), (image.w * image.h) as usize);
            for p in &image.px {
                let a = p >> 24;
                assert!((p >> 16 & 255) <= a && (p >> 8 & 255) <= a && (p & 255) <= a);
            }
        }
    }

    #[test]
    fn the_ghost_points_at_its_tip() {
        let g = ghost(1.0, PALE, true);
        let first = g.px.iter().position(|p| p >> 24 > 100).unwrap() as i32;
        let (x, y) = (first % g.w, first / g.w);
        assert!((x - 3).abs() <= 1 && (y - 3).abs() <= 1, "{x},{y}");
    }

    #[test]
    fn stamping_covers_fully_where_the_mask_is_white() {
        let mut image = Image {
            w: 2,
            h: 1,
            px: vec![0, pack(INK, 0.5)],
        };
        let before = image.px[1];
        stamp(&mut image, &[0x00ff_ffff, 0], (1.0, 1.0, 1.0));
        assert_eq!(image.px, [0xffff_ffff, before]);
    }
}
