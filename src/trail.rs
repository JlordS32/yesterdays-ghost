use crate::screens::{nearest, Screen};
use crate::sprite::{ghost, pack, Image, Rgb, GHOST_TIP, GOLD, NIGHT};
use crate::track::Sample;
use std::io;
use std::path::Path;

pub const FOOTER: i32 = 130;
const WIDTH: i32 = 1920;
const JOIN_MS: u32 = 200;
const JOIN_PX: f32 = 80.0;
const GHOST_ZOOM: f32 = 2.2;
const KEY_WIDE: i32 = 420;
const HOURS: [Rgb; 4] = [
    (0.35, 0.65, 1.0),
    (0.62, 0.48, 1.0),
    (1.0, 0.45, 0.62),
    (1.0, 0.68, 0.32),
];
const METRES_PER_POINT: f32 = 0.0254 / 96.0;

pub struct Stats {
    pub metres: f32,
    pub clicks: usize,
}

pub fn stats(samples: &[Sample], screens: &[Screen]) -> Stats {
    let metres = samples
        .windows(2)
        .map(|w| {
            let scale = nearest(screens, w[1].x as i32, w[1].y as i32).map_or(1.0, |s| s.scale);
            gap(&w[0], &w[1]) / scale * METRES_PER_POINT
        })
        .sum();
    Stats {
        metres,
        clicks: samples.iter().filter(|s| s.click).count(),
    }
}

impl Stats {
    pub fn text(&self) -> String {
        let far = match self.metres {
            m if m >= 1000.0 => format!("{:.1} km", m / 1000.0),
            m => format!("{m:.0} m"),
        };
        let clicks = if self.clicks == 1 { "click" } else { "clicks" };
        format!("{far} of mouse, {} {clicks}", self.clicks)
    }
}

fn gap(a: &Sample, b: &Sample) -> f32 {
    (b.x as f32 - a.x as f32).hypot(b.y as f32 - a.y as f32)
}

fn hour_color(f: f32) -> Rgb {
    let place = f.clamp(0.0, 1.0) * (HOURS.len() - 1) as f32;
    let i = (place as usize).min(HOURS.len() - 2);
    let (a, b, f) = (HOURS[i], HOURS[i + 1], place - i as f32);
    (
        a.0 + (b.0 - a.0) * f,
        a.1 + (b.1 - a.1) * f,
        a.2 + (b.2 - a.2) * f,
    )
}

struct Light {
    w: i32,
    h: i32,
    px: Vec<[f32; 3]>,
}

impl Light {
    fn add(&mut self, x: f32, y: f32, radius: f32, power: f32, color: Rgb) {
        let r = radius.ceil() as i32;
        for py in (y as i32 - r).max(0)..=(y as i32 + r).min(self.h - 1) {
            for px in (x as i32 - r).max(0)..=(x as i32 + r).min(self.w - 1) {
                let d = (px as f32 + 0.5 - x).hypot(py as f32 + 0.5 - y) / radius;
                let glow = (1.0 - d * d).max(0.0) * power;
                let cell = &mut self.px[(py * self.w + px) as usize];
                cell[0] += color.0 * glow;
                cell[1] += color.1 * glow;
                cell[2] += color.2 * glow;
            }
        }
    }
}

pub fn picture(samples: &[Sample], screens: &[Screen]) -> Option<Image> {
    let left = screens.iter().map(|s| s.x).min()?;
    let top = screens.iter().map(|s| s.y).min()?;
    let right = screens.iter().map(|s| s.x + s.w).max()?;
    let bottom = screens.iter().map(|s| s.y + s.h).max()?;
    let zoom = WIDTH as f32 / (right - left) as f32;
    let h = ((bottom - top) as f32 * zoom) as i32;
    let mut light = Light {
        w: WIDTH,
        h,
        px: vec![[0.0; 3]; (WIDTH * h) as usize],
    };
    let spot = |s: &Sample| {
        (
            (s.x as f32 - left as f32) * zoom,
            (s.y as f32 - top as f32) * zoom,
        )
    };

    let (first, last) = (samples.first()?.t as f32, samples.last()?.t as f32);
    let color = |s: &Sample| hour_color((s.t as f32 - first) / (last - first).max(1.0));
    for pair in samples.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if b.t - a.t > JOIN_MS && gap(a, b) > JOIN_PX {
            continue;
        }
        let ((ax, ay), (bx, by)) = (spot(a), spot(b));
        let steps = ((bx - ax).hypot(by - ay) / 0.8).ceil().max(1.0);
        for i in 0..steps as i32 {
            let f = i as f32 / steps;
            let (x, y) = (ax + (bx - ax) * f, ay + (by - ay) * f);
            light.add(x, y, 7.0, 0.012, color(b));
            light.add(x, y, 2.0, 0.28, color(b));
        }
    }
    for s in samples.iter().filter(|s| s.click) {
        let (x, y) = spot(s);
        light.add(x, y, 14.0, 0.1, GOLD);
        light.add(x, y, 3.0, 1.2, GOLD);
    }

    let mut px: Vec<u32> = light
        .px
        .iter()
        .map(|c| {
            let tone = |under: f32, light: f32| under + (1.0 - under) * (1.0 - (-light).exp());
            opaque((
                tone(NIGHT.0, c[0]),
                tone(NIGHT.1, c[1]),
                tone(NIGHT.2, c[2]),
            ))
        })
        .collect();
    px.resize((WIDTH * (h + FOOTER)) as usize, opaque(NIGHT));
    let mut image = Image {
        w: WIDTH,
        h: h + FOOTER,
        px,
    };
    let left_at = (WIDTH - KEY_WIDE) / 2;
    for x in 0..KEY_WIDE {
        for y in h + 14..h + 19 {
            let color = hour_color(x as f32 / KEY_WIDE as f32);
            image.px[(y * WIDTH + left_at + x) as usize] = opaque(color);
        }
    }
    let end = spot(samples.last()?);
    lay(&mut image, &ghost(GHOST_ZOOM, hour_color(1.0), true), end);
    Some(image)
}

fn lay(under: &mut Image, mark: &Image, (x, y): (f32, f32)) {
    let left = (x - GHOST_TIP.0 * GHOST_ZOOM).round() as i32;
    let top = (y - GHOST_TIP.1 * GHOST_ZOOM).round() as i32;
    for my in 0..mark.h {
        for mx in 0..mark.w {
            let (px, py) = (left + mx, top + my);
            if px < 0 || py < 0 || px >= under.w || py >= under.h {
                continue;
            }
            let over = mark.px[(my * mark.w + mx) as usize];
            let keep = 255 - (over >> 24);
            let pixel = &mut under.px[(py * under.w + px) as usize];
            let blend = |shift: u32| {
                ((over >> shift & 255) + (*pixel >> shift & 255) * keep / 255).min(255) << shift
            };
            *pixel = blend(24) | blend(16) | blend(8) | blend(0);
        }
    }
}

fn opaque(color: Rgb) -> u32 {
    pack(color, 1.0)
}

pub fn write_png(image: &Image, path: &Path) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let file = io::BufWriter::new(std::fs::File::create(path)?);
    let mut encoder = png::Encoder::new(file, image.w as u32, image.h as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let bytes: Vec<u8> = image
        .px
        .iter()
        .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
        .collect();
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&bytes)?;
    writer.finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Screen = Screen {
        x: -960,
        y: 0,
        w: 960,
        h: 540,
        scale: 2.0,
    };

    fn at(t: u32, x: i16, click: bool) -> Sample {
        Sample {
            t,
            x,
            y: 270,
            click,
        }
    }

    #[test]
    fn draws_the_path_where_it_happened() {
        let image = picture(&[at(0, -900, false), at(30, -800, true)], &[SCREEN]).unwrap();
        assert_eq!((image.w, image.h), (1920, 1080 + FOOTER));
        let bright = |x: i32, y: i32| image.px[(y * image.w + x) as usize] != opaque(NIGHT);
        assert!(bright(200, 540) && bright(320, 540));
        assert!(!bright(200, 700) && !bright(600, 540));
        assert!(picture(&[], &[SCREEN]).is_none());
    }

    #[test]
    fn measures_the_mouse() {
        let s = stats(&[at(0, -960, false), at(30, -768, true)], &[SCREEN]);
        assert!((s.metres - 0.0254).abs() < 1e-4);
        assert_eq!(s.text(), "0 m of mouse, 1 click");
        assert_eq!(
            Stats {
                metres: 1234.0,
                clicks: 20
            }
            .text(),
            "1.2 km of mouse, 20 clicks"
        );
    }
}
