use crate::track::{position, Sample};

const RINGS: usize = 9;
const FEWEST_RINGS: usize = 4;
const LONGEST_PAUSE_MS: u32 = 250;
const COUNTDOWN_MS: u64 = 3000;

pub struct Course {
    pub rings: Vec<(f32, f32)>,
    pub path: Vec<Sample>,
}

impl Course {
    pub fn build(samples: &[Sample], apart: f32, visible: impl Fn(&Sample) -> bool) -> Option<Course> {
        let mut clock = 0;
        let mut last_t = samples.first()?.t;
        let path: Vec<Sample> = samples
            .iter()
            .map(|s| {
                clock += (s.t - last_t).min(LONGEST_PAUSE_MS);
                last_t = s.t;
                Sample { t: clock, ..*s }
            })
            .collect();

        let mut stops: Vec<usize> = Vec::new();
        for (i, s) in path.iter().enumerate().filter(|(_, s)| s.click && visible(s)) {
            let far = stops.last().is_none_or(|&p| {
                let p = &path[p];
                (p.x as f32 - s.x as f32).hypot(p.y as f32 - s.y as f32) >= apart
            });
            if far {
                stops.push(i);
            }
        }
        if stops.len() < FEWEST_RINGS {
            return None;
        }
        let best = stops
            .windows(stops.len().min(RINGS))
            .min_by_key(|w| path[w[w.len() - 1]].t - path[w[0]].t)?;
        let (first, last) = (best[0], best[best.len() - 1]);
        let start = path[first].t;
        Some(Course {
            rings: best.iter().map(|&i| (path[i].x as f32, path[i].y as f32)).collect(),
            path: path[first..=last]
                .iter()
                .map(|s| Sample { t: s.t - start, ..*s })
                .collect(),
        })
    }

    fn ghost_time(&self) -> u64 {
        self.path.last().map_or(0, |s| s.t as u64)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Ready,
    Countdown { since: u64 },
    Running { since: u64 },
    Won { ahead_ms: u64 },
    Lost { rings_left: usize },
}

pub struct Race {
    pub course: Course,
    pub phase: Phase,
    pub next: usize,
    player: Option<(f32, f32)>,
}

impl Race {
    pub fn new(course: Course) -> Race {
        Race { course, phase: Phase::Ready, next: 0, player: None }
    }

    pub fn update(&mut self, now: u64, player: (f32, f32), reach: f32) {
        let from = self.player.replace(player).unwrap_or(player);
        let on_start = distance(self.course.rings[0], player, player) <= reach;
        match self.phase {
            Phase::Ready if on_start => self.phase = Phase::Countdown { since: now },
            Phase::Countdown { .. } if !on_start => self.phase = Phase::Ready,
            Phase::Countdown { since } if now - since >= COUNTDOWN_MS => {
                self.phase = Phase::Running { since: now };
                self.next = 1;
            }
            Phase::Running { since } => {
                while self.next < self.course.rings.len()
                    && distance(self.course.rings[self.next], from, player) <= reach
                {
                    self.next += 1;
                }
                let left = self.course.rings.len() - self.next;
                let (ghost, ran) = (self.course.ghost_time(), now - since);
                if left == 0 {
                    self.phase = Phase::Won { ahead_ms: ghost.saturating_sub(ran) };
                } else if ran >= ghost {
                    self.phase = Phase::Lost { rings_left: left };
                }
            }
            _ => {}
        }
    }

    pub fn seconds_to_go(&self, now: u64) -> Option<u64> {
        match self.phase {
            Phase::Countdown { since } => Some((COUNTDOWN_MS - (now - since).min(COUNTDOWN_MS)).div_ceil(1000)),
            _ => None,
        }
    }

    pub fn ghost(&self, now: u64) -> (f32, f32) {
        let ran = match self.phase {
            Phase::Running { since } => now - since,
            Phase::Won { .. } | Phase::Lost { .. } => self.course.ghost_time(),
            _ => 0,
        };
        position(&self.course.path, ran as f64).unwrap_or(self.course.rings[0])
    }
}
fn distance(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx * dx + dy * dy;
    let f = if len == 0.0 {
        0.0
    } else {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len).clamp(0.0, 1.0)
    };
    (p.0 - a.0 - dx * f).hypot(p.1 - a.1 - dy * f)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn click(t: u32, x: i16) -> Sample {
        Sample { t, x, y: 0, click: true }
    }

    fn course() -> Course {
        let clicks: Vec<_> = (0..4).map(|i| click(i * 200, i as i16 * 200)).collect();
        Course::build(&clicks, 100.0, |_| true).unwrap()
    }

    fn started() -> Race {
        let mut r = Race::new(course());
        r.update(0, (0.0, 0.0), 30.0);
        r.update(3000, (0.0, 0.0), 30.0);
        assert_eq!(r.phase, Phase::Running { since: 3000 });
        r
    }

    #[test]
    fn picks_the_fastest_streak_and_cuts_pauses() {
        let mut s: Vec<_> = (0..9).map(|i| click(i * 240, i as i16 * 200)).collect();
        s.extend((0..9).map(|i| click(900_000 + i * 100, 3000 + i as i16 * 200)));
        let c = Course::build(&s, 100.0, |_| true).unwrap();
        assert_eq!(c.rings.len(), 9);
        assert_eq!(c.rings[0], (3000.0, 0.0));
        assert_eq!(c.ghost_time(), 800);

        let slow: Vec<_> = (0..4).map(|i| click(i * 60_000, i as i16 * 200)).collect();
        assert_eq!(Course::build(&slow, 100.0, |_| true).unwrap().ghost_time(), 750);
    }

    #[test]
    fn needs_enough_visible_spread_out_clicks() {
        let same: Vec<_> = (0..20).map(|i| click(i * 100, 5)).collect();
        assert!(Course::build(&same, 100.0, |_| true).is_none());
        let s: Vec<_> = (0..5).map(|i| click(i * 100, i as i16 * 200)).collect();
        assert!(Course::build(&s, 100.0, |s| s.x < 600).is_none());
        assert!(Course::build(&[], 100.0, |_| true).is_none());
    }

    #[test]
    fn leaving_the_start_resets_the_countdown() {
        let mut r = Race::new(course());
        r.update(0, (0.0, 0.0), 30.0);
        assert_eq!(r.seconds_to_go(0), Some(3));
        assert_eq!(r.seconds_to_go(2500), Some(1));
        r.update(2500, (90.0, 0.0), 30.0);
        assert_eq!(r.phase, Phase::Ready);
    }

    #[test]
    fn a_fast_swipe_wins() {
        let mut r = started();
        r.update(3100, (600.0, 0.0), 30.0);
        assert_eq!(r.phase, Phase::Won { ahead_ms: 500 });
    }

    #[test]
    fn rings_only_count_in_order_and_the_ghost_can_win() {
        let mut r = started();
        r.update(3050, (0.0, 300.0), 30.0);
        r.update(3060, (400.0, 300.0), 30.0);
        r.update(3070, (400.0, 0.0), 30.0);
        assert_eq!(r.next, 1);
        assert_eq!(r.ghost(3300), (200.0, 0.0));
        assert_eq!(r.ghost(3385), (350.0, 0.0));
        r.update(3600, (400.0, 0.0), 30.0);
        assert_eq!(r.phase, Phase::Lost { rings_left: 3 });
    }
}
