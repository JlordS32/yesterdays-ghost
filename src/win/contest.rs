use super::layer::{text_mask, Layer};
use super::spirit::Spirit;
use ghost::race::{Course, Phase, Race};
use ghost::screens::{nearest, Screen};
use ghost::sprite::{self, Rgb, GOLD, INK, PALE, RING_REACH, WHITE};
use std::time::{Duration, Instant};

const RESULT_FOR: Duration = Duration::from_secs(8);
const GIVE_UP_AFTER: Duration = Duration::from_secs(60);
const BREATH_MS: f32 = 900.0;

pub struct Contest {
    race: Race,
    rings: Vec<Layer>,
    halo: Layer,
    scales: Vec<f32>,
    lit: usize,
    spirit: Spirit,
    rival: String,
    escape: bool,
    began: Instant,
    waiting_since: Instant,
    over_since: Option<Instant>,
}

pub enum Step {
    Say(String),
    Quiet,
    Won { best: Course, news: String },
    Lost(String),
    Done,
}

fn ring(index: usize, scale: f32, lit: bool) -> sprite::Image {
    let mut image = sprite::ring(scale, if lit { GOLD } else { PALE }, lit);
    let (text, size) = match index {
        0 => ("Start".to_string(), if lit { 17.0 } else { 15.0 }),
        n => (n.to_string(), if lit { 30.0 } else { 24.0 }),
    };
    let mask = text_mask(&text, size * scale, image.w, image.h);
    sprite::stamp(&mut image, &mask, if lit { INK } else { WHITE });
    image
}

impl Contest {
    pub fn new(
        course: Course,
        rival: String,
        color: Rgb,
        screens: &[Screen],
        escape: bool,
    ) -> Contest {
        let scales: Vec<f32> = course
            .rings
            .iter()
            .map(|r| nearest(screens, r.0 as i32, r.1 as i32).map_or(1.0, |s| s.scale))
            .collect();
        let reach = scales.iter().map(|s| s * RING_REACH).collect();
        Contest {
            rings: scales
                .iter()
                .enumerate()
                .map(|(i, s)| Layer::new(&ring(i, *s, i == 0)))
                .collect(),
            halo: Layer::new(&sprite::halo(scales[0])),
            scales,
            race: Race::new(course, reach),
            lit: 0,
            spirit: Spirit::new(color, false),
            rival,
            escape,
            began: Instant::now(),
            waiting_since: Instant::now(),
            over_since: None,
        }
    }

    pub fn spots(&self) -> &[(f32, f32)] {
        &self.race.course.rings
    }

    pub fn over(&self) -> bool {
        self.over_since.is_some()
    }

    pub fn tick(&mut self, mouse: Option<(f32, f32)>) -> Step {
        let now = self.began.elapsed().as_millis() as u64;
        if let Some(over) = self.over_since {
            return if over.elapsed() >= RESULT_FOR {
                Step::Done
            } else {
                Step::Quiet
            };
        }
        if let Some(mouse) = mouse {
            self.race.update(now, mouse);
        }
        self.draw(now);
        match self.race.phase {
            Phase::Ready if self.waiting_since.elapsed() >= GIVE_UP_AFTER => Step::Done,
            Phase::Ready if self.escape => {
                Step::Say("Rest your mouse on Start. Esc to leave".into())
            }
            Phase::Ready => Step::Say("Rest your mouse on Start".into()),
            Phase::Countdown { .. } => {
                self.waiting_since = Instant::now();
                let left = self.race.seconds_to_go(now).unwrap_or(0).max(1);
                Step::Say(format!("Touch the rings in order. {left}"))
            }
            Phase::Running { .. } => Step::Say(String::new()),
            Phase::Won { ahead_ms } => {
                self.over_since = Some(Instant::now());
                match self.race.winning_run() {
                    Some(best) => Step::Won {
                        best,
                        news: format!(
                            "You beat {} by {:.1} s",
                            self.rival,
                            ahead_ms as f32 / 1000.0
                        ),
                    },
                    None => Step::Done,
                }
            }
            Phase::Lost { rings_left } => {
                self.over_since = Some(Instant::now());
                let mut name = self.rival.clone();
                name[..1].make_ascii_uppercase();
                let rings = if rings_left == 1 { "ring" } else { "rings" };
                Step::Lost(format!("{name} won. {rings_left} {rings} to go"))
            }
        }
    }

    fn draw(&mut self, now: u64) {
        let next = self.race.next;
        if self.lit != next {
            self.lit = next;
            if next < self.rings.len() {
                self.rings[next].set(&ring(next, self.scales[next], true));
                self.halo.set(&sprite::halo(self.scales[next]));
            }
        }
        for (i, (layer, at)) in self
            .rings
            .iter_mut()
            .zip(&self.race.course.rings)
            .enumerate()
            .rev()
        {
            let alpha = match i.checked_sub(next) {
                None => 0.0,
                Some(0) => 1.0,
                Some(1) => 0.8,
                Some(_) => 0.5,
            };
            layer.center(at.0, at.1, alpha);
        }
        match self.race.course.rings.get(next) {
            Some(at) => {
                let breath = (now as f32 / BREATH_MS * std::f32::consts::TAU).sin();
                self.halo.center(at.0, at.1, 0.6 + 0.4 * breath);
            }
            None => self.halo.hide(),
        }
        let waiting = matches!(self.race.phase, Phase::Ready | Phase::Countdown { .. });
        let alpha = if waiting { 0.6 } else { 1.0 };
        self.spirit
            .place(self.race.ghost(now), alpha, self.scales[0]);
    }
}
