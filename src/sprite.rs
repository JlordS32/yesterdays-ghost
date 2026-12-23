use crate::settings::Look;

pub struct Image {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

pub type Rgb = (f32, f32, f32);
type Point = (f32, f32);

pub const INK: Rgb = (0.10, 0.12, 0.27);
pub const GOLD: Rgb = (1.0, 0.78, 0.2);
pub const PALE: Rgb = (0.72, 0.84, 1.0);
pub const GREY: Rgb = (0.72, 0.73, 0.76);
pub const WHITE: Rgb = (1.0, 1.0, 1.0);

pub fn tint(look: Look) -> Rgb {
    match look {
        Look::Frost => (0.80, 0.90, 1.0),
        Look::Mint => (0.72, 0.96, 0.82),
        Look::Peach => (1.0, 0.82, 0.70),
        Look::Grape => (0.86, 0.78, 1.0),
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
const LEAN: Point = (0.47, 0.883);

fn leaning(along: f32, across: f32) -> Point {
    (
        GHOST_TIP.0 + LEAN.0 * along + LEAN.1 * across,
        GHOST_TIP.1 + LEAN.1 * along - LEAN.0 * across,
    )
}

fn ghost_outline() -> Vec<Point> {
    const STEPS: usize = 34;
    const HEM: usize = 36;
    let side = |i: usize, sign: f32| {
        let along = 34.0 * i as f32 / STEPS as f32;
        let across = 12.0 * (1.0 - (1.0 - along / 25.0).max(0.0).powf(1.5));
        leaning(along, across * sign)
    };
    let hem = (1..HEM).map(|i| {
        let f = i as f32 / HEM as f32;
        let wave = (f * 3.0 * std::f32::consts::PI).sin().abs().sqrt() * 6.0;
        leaning(34.0 + wave, 12.0 - 24.0 * f)
    });
    let right = (0..=STEPS).map(|i| side(i, 1.0));
    let left = (1..=STEPS).rev().map(|i| side(i, -1.0));
    right.chain(hem).chain(left).collect()
}

pub fn ghost(scale: f32, body: Rgb, awake: bool) -> Image {
    let shape = ghost_outline();
    let eye = |(x, y): Point, across: f32| {
        let (cx, cy) = leaning(20.0, across);
        let (dx, dy) = (x - cx, y - cy);
        let (up, side) = (dx * LEAN.0 + dy * LEAN.1, dx * LEAN.1 - dy * LEAN.0);
        if awake {
            side.hypot(up / 1.5) - 2.1
        } else {
            (side - side.clamp(-2.4, 2.4)).hypot(up) - 0.8
        }
    };
    Image::draw(38.0, 48.0, scale, |p| {
        let d = outline_distance(&shape, p) - 1.0;
        let eyes = cover(eye(p, 4.6).min(eye(p, -4.6)), scale);
        let rim = cover(-(d + 1.6), scale);
        let color = mix(mix(body, INK, rim), INK, eyes);
        let solid = 0.72 + 0.2 * rim.max(eyes);
        (color, cover(d, scale) * solid)
    })
}

pub fn dot(scale: f32, color: Rgb) -> Image {
    Image::draw(14.0, 14.0, scale, |(x, y)| {
        let d = (x - 7.0).hypot(y - 7.0) / 7.0;
        (mix(color, INK, 0.3), (1.0 - d).max(0.0).sqrt() * 0.7)
    })
}

pub fn ripple(scale: f32) -> Image {
    Image::draw(48.0, 48.0, scale, |(x, y)| {
        let d = (x - 24.0).hypot(y - 24.0);
        let line = cover((d - 19.0).abs() - 1.5, scale);
        let edge = cover((d - 19.0).abs() - 2.7, scale);
        (mix(INK, PALE, line), edge)
    })
}

pub const RING: f32 = 64.0;
pub const RING_REACH: f32 = 26.0;

pub fn ring(scale: f32, color: Rgb) -> Image {
    Image::draw(RING, RING, scale, |(x, y)| {
        let d = (x - RING / 2.0).hypot(y - RING / 2.0);
        let line = cover((d - RING_REACH).abs() - 2.0, scale);
        let edge = cover((d - RING_REACH).abs() - 3.4, scale);
        let fill = cover(d - RING_REACH, scale) * 0.8;
        (mix(INK, color, line), edge.max(fill))
    })
}

pub fn pill(w: f32, h: f32, scale: f32) -> Image {
    Image::draw(w, h, scale, |(x, y)| {
        let r = h / 2.0;
        let d = (x - x.clamp(r, w - r)).hypot(y - r) - r;
        (INK, cover(d, scale) * 0.92)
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
            dot(1.0, PALE),
            ripple(2.0),
            ring(1.0, GOLD),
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
