use super::layer::{text_mask, text_width, Layer};
use ghost::screens::Screen;
use ghost::sprite::{self, MARK, WHITE};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const HEIGHT: f32 = 48.0;
const TEXT: f32 = 20.0;
const PLACES: [f32; 5] = [0.08, 0.92, 0.5, 0.25, 0.75];

struct Shown {
    _layer: Layer,
    text: String,
    until: Option<Instant>,
}

#[derive(Default)]
pub struct Banner {
    shown: Option<Shown>,
    waiting: VecDeque<(String, Duration)>,
}

impl Banner {
    pub fn queue(&mut self, text: &str, lasts: Duration) {
        self.waiting.push_back((text.into(), lasts));
    }

    pub fn clear(&mut self) {
        self.shown = None;
        self.waiting.clear();
    }

    pub fn busy(&self) -> bool {
        self.shown.is_some() || !self.waiting.is_empty()
    }

    pub fn tick(&mut self, screen: &Screen) {
        let now = Instant::now();
        if self
            .shown
            .as_ref()
            .is_some_and(|s| s.until.is_some_and(|u| now >= u))
        {
            self.shown = None;
        }
        if self.shown.is_none() {
            if let Some((text, lasts)) = self.waiting.pop_front() {
                self.show(&text, screen, &[], Some(now + lasts));
            }
        }
    }

    pub fn hold(&mut self, text: &str, screen: &Screen, avoid: &[(f32, f32)]) {
        if self.shown.as_ref().is_none_or(|s| s.text != text) {
            self.waiting.clear();
            self.show(text, screen, avoid, None);
        }
    }

    fn show(&mut self, text: &str, screen: &Screen, avoid: &[(f32, f32)], until: Option<Instant>) {
        let room = screen.w as f32 / screen.scale - 40.0;
        let wide = text_width(text, TEXT * screen.scale) / screen.scale + MARK + 56.0;
        let scale = screen.scale * (room / wide).min(1.0);
        let mut image = sprite::pill(wide, HEIGHT, scale);
        let skip = (MARK * scale).round() as i32;
        let words = text_mask(text, TEXT * scale, image.w - skip, image.h);
        let mut mask = Vec::with_capacity(image.px.len());
        for row in words.chunks((image.w - skip) as usize) {
            mask.extend(std::iter::repeat_n(0, skip as usize));
            mask.extend_from_slice(row);
        }
        sprite::stamp(&mut image, &mask, WHITE);
        let x = screen.x as f32 + screen.w as f32 / 2.0;
        let clear = 40.0 * screen.scale;
        let free = |y: f32| {
            avoid.iter().all(|ring| {
                (ring.0 - x).abs() > image.w as f32 / 2.0 + clear
                    || (ring.1 - y).abs() > image.h as f32 / 2.0 + clear
            })
        };
        let places = PLACES.map(|f| screen.y as f32 + screen.h as f32 * f);
        let y = places.into_iter().find(|y| free(*y)).unwrap_or(places[0]);
        let mut layer = Layer::new(&image);
        layer.center(x, y, 1.0);
        self.shown = Some(Shown {
            _layer: layer,
            text: text.into(),
            until,
        });
    }
}
