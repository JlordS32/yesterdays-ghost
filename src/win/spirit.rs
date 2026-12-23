use super::layer::Layer;
use ghost::sprite::{self, Rgb, GHOST_TIP, RIPPLE_STEPS};
use ghost::track::{ghost_at, position, recent_click, Sample};

const RIPPLE_MS: f64 = 400.0;
const TRAIL: usize = 5;
const TRAIL_STEP_MS: f64 = 35.0;

fn taper(dot: usize) -> f32 {
    1.0 - 0.6 * dot as f32 / TRAIL as f32
}

pub struct Spirit {
    color: Rgb,
    scale: f32,
    ghost: Layer,
    trail: Vec<Layer>,
    ripples: Vec<Layer>,
}

impl Spirit {
    pub fn new(color: Rgb, trail: bool) -> Spirit {
        let dots = if trail { TRAIL } else { 0 };
        Spirit {
            color,
            scale: 1.0,
            ghost: Layer::new(&sprite::ghost(1.0, color, true)),
            trail: (0..dots)
                .map(|i| Layer::new(&sprite::dot(1.0, color, taper(i))))
                .collect(),
            ripples: (0..RIPPLE_STEPS.len())
                .map(|i| Layer::new(&sprite::ripple(1.0, color, i)))
                .collect(),
        }
    }

    fn fit(&mut self, scale: f32) {
        if self.scale == scale {
            return;
        }
        self.scale = scale;
        self.ghost.set(&sprite::ghost(scale, self.color, true));
        for (i, layer) in self.ripples.iter_mut().enumerate() {
            layer.set(&sprite::ripple(scale, self.color, i));
        }
        for (i, layer) in self.trail.iter_mut().enumerate() {
            layer.set(&sprite::dot(scale, self.color, taper(i)));
        }
    }

    pub fn place(&mut self, (x, y): (f32, f32), alpha: f32, scale: f32) {
        self.fit(scale);
        self.ghost
            .place(x - GHOST_TIP.0 * scale, y - GHOST_TIP.1 * scale, alpha);
    }

    pub fn follow(&mut self, samples: &[Sample], t: f64, scale: impl Fn(f32, f32) -> f32) -> bool {
        let Some(spot) = ghost_at(samples, t) else {
            self.hide();
            return false;
        };
        self.place((spot.x, spot.y), spot.alpha, scale(spot.x, spot.y));
        for (i, layer) in self.trail.iter_mut().enumerate() {
            let at =
                position(samples, t - (i + 1) as f64 * TRAIL_STEP_MS).unwrap_or((spot.x, spot.y));
            let moving = (at.0 - spot.x).hypot(at.1 - spot.y) > 4.0 * self.scale;
            let fade = 1.0 - (i + 1) as f32 / (TRAIL + 1) as f32;
            layer.center(at.0, at.1, if moving { spot.alpha * fade } else { 0.0 });
        }
        self.splash(recent_click(samples, t, RIPPLE_MS), t);
        true
    }

    fn splash(&mut self, click: Option<&Sample>, t: f64) {
        let age = click.map_or(1.0, |c| (t - c.t as f64) / RIPPLE_MS);
        let step = (age * self.ripples.len() as f64) as usize;
        for (i, layer) in self.ripples.iter_mut().enumerate() {
            match click {
                Some(c) if i == step => {
                    layer.center(c.x as f32, c.y as f32, 1.0 - 0.7 * age as f32)
                }
                _ => layer.hide(),
            }
        }
    }

    pub fn hide(&mut self) {
        self.ghost.hide();
        self.ripples.iter_mut().for_each(Layer::hide);
        self.trail.iter_mut().for_each(Layer::hide);
    }
}
