use crate::screens::Screen;
use crate::store::{decode, encode_sample, Day};
use crate::track::{position, Sample};

const RINGS: usize = 9;
const FEWEST_RINGS: usize = 4;
const LONGEST_PAUSE_MS: u32 = 250;
const COUNTDOWN_MS: u64 = 3000;

#[derive(Clone, Debug, PartialEq)]
pub struct Course {
    pub rings: Vec<(f32, f32)>,
    pub path: Vec<Sample>,
}

impl Course {
    pub fn build(
        samples: &[Sample],
        apart: f32,
        visible: impl Fn(&Sample) -> bool,
    ) -> Option<Course> {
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
        for (i, s) in path
            .iter()
            .enumerate()
            .filter(|(_, s)| s.click && visible(s))
        {
            if stops.last().is_none_or(|&p| gap(&path[p], s) >= apart) {
                stops.push(i);
            }
        }
        if stops.len() < FEWEST_RINGS {
            return None;
        }
        let best = stops.windows(stops.len().min(RINGS)).min_by_key(|w| {
            let covered = w.iter().enumerate().any(|(n, &a)| {
                w[n + 1..]
                    .iter()
                    .any(|&b| gap(&path[a], &path[b]) < apart / 2.0)
            });
            (covered, path[w[w.len() - 1]].t - path[w[0]].t)
        })?;
        let (first, last) = (best[0], best[best.len() - 1]);
        let start = path[first].t;
        Some(Course {
            rings: best
                .iter()
                .map(|&i| (path[i].x as f32, path[i].y as f32))
                .collect(),
            path: path[first..=last]
                .iter()
                .map(|s| Sample {
                    t: s.t - start,
                    ..*s
                })
                .collect(),
        })
    }

    pub fn practice(screen: &Screen) -> Course {
        const SPOTS: [(f32, f32); 7] = [
            (0.50, 0.50),
            (0.25, 0.30),
            (0.75, 0.30),
            (0.75, 0.70),
            (0.25, 0.70),
            (0.50, 0.25),
            (0.50, 0.75),
        ];
        const LEG_MS: u32 = 700;
        const STEPS: u32 = 20;
        let rings: Vec<(f32, f32)> = SPOTS
            .iter()
            .map(|(x, y)| {
                let (w, h) = (screen.w as f32, screen.h as f32);
                (
                    (screen.x as f32 + x * w).round(),
                    (screen.y as f32 + y * h).round(),
                )
            })
            .collect();
        let mut path = Vec::new();
        for (leg, ends) in rings.windows(2).enumerate() {
            for step in 0..STEPS {
                let f = step as f32 / STEPS as f32;
                let f = f * f * (3.0 - 2.0 * f);
                path.push(Sample {
                    t: leg as u32 * LEG_MS + step * LEG_MS / STEPS,
                    x: (ends[0].0 + (ends[1].0 - ends[0].0) * f) as i16,
                    y: (ends[0].1 + (ends[1].1 - ends[0].1) * f) as i16,
                    click: false,
                });
            }
        }
        let last = rings[rings.len() - 1];
        path.push(Sample {
            t: (rings.len() as u32 - 1) * LEG_MS,
            x: last.0 as i16,
            y: last.1 as i16,
            click: false,
        });
        Course { rings, path }
    }

    pub fn write(&self, day: Day) -> Vec<u8> {
        let rings: Vec<String> = self.rings.iter().map(|(x, y)| format!("{x},{y}")).collect();
        let mut bytes = format!("{}\n{}\n", day.text(), rings.join(" ")).into_bytes();
        bytes.extend(self.path.iter().flat_map(encode_sample));
        bytes
    }

    pub fn read(bytes: &[u8]) -> Option<(Day, Course)> {
        let mut parts = bytes.splitn(3, |b| *b == b'\n');
        let day = Day::parse(std::str::from_utf8(parts.next()?).ok()?)?;
        let rings = std::str::from_utf8(parts.next()?)
            .ok()?
            .split(' ')
            .map(|ring| {
                let (x, y) = ring.split_once(',')?;
                Some((x.parse().ok()?, y.parse().ok()?))
            })
            .collect::<Option<Vec<_>>>()?;
        let path = decode(parts.next()?, &[]);
        (!path.is_empty()).then_some((day, Course { rings, path }))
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
    reach: Vec<f32>,
    player: Option<(f32, f32)>,
    run: Vec<Sample>,
}

impl Race {
    pub fn new(course: Course, reach: Vec<f32>) -> Race {
        Race {
            course,
            phase: Phase::Ready,
            next: 0,
            reach,
            player: None,
            run: Vec::new(),
        }
    }

    pub fn update(&mut self, now: u64, player: (f32, f32)) {
        let from = self.player.replace(player).unwrap_or(player);
        let on_start = distance(self.course.rings[0], player, player) <= self.reach[0];
        match self.phase {
            Phase::Ready if on_start => self.phase = Phase::Countdown { since: now },
            Phase::Countdown { .. } if !on_start => self.phase = Phase::Ready,
            Phase::Countdown { since } if now - since >= COUNTDOWN_MS => {
                self.phase = Phase::Running { since: now };
                self.next = 1;
                self.run = vec![at(0, player)];
            }
            Phase::Running { since } => {
                while self.next < self.course.rings.len()
                    && distance(self.course.rings[self.next], from, player) <= self.reach[self.next]
                {
                    self.next += 1;
                }
                let left = self.course.rings.len() - self.next;
                let (ghost, ran) = (self.course.ghost_time(), now - since);
                self.run.push(at(ran, player));
                if left == 0 && ran < ghost {
                    self.phase = Phase::Won {
                        ahead_ms: ghost.saturating_sub(ran),
                    };
                } else if ran >= ghost {
                    self.phase = Phase::Lost {
                        rings_left: left.max(1),
                    };
                }
            }
            _ => {}
        }
    }

    pub fn winning_run(&self) -> Option<Course> {
        matches!(self.phase, Phase::Won { .. }).then(|| Course {
            rings: self.course.rings.clone(),
            path: self.run.clone(),
        })
    }

    pub fn seconds_to_go(&self, now: u64) -> Option<u64> {
        match self.phase {
            Phase::Countdown { since } => {
                Some((COUNTDOWN_MS - (now - since).min(COUNTDOWN_MS)).div_ceil(1000))
            }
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
fn at(t: u64, player: (f32, f32)) -> Sample {
    Sample {
        t: t as u32,
        x: player.0 as i16,
        y: player.1 as i16,
        click: false,
    }
}

fn gap(a: &Sample, b: &Sample) -> f32 {
    (a.x as f32 - b.x as f32).hypot(a.y as f32 - b.y as f32)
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
        Sample {
            t,
            x,
            y: 0,
            click: true,
        }
    }

    fn course() -> Course {
        let clicks: Vec<_> = (0..4).map(|i| click(i * 200, i as i16 * 200)).collect();
        Course::build(&clicks, 100.0, |_| true).unwrap()
    }

    fn started() -> Race {
        let mut r = Race::new(course(), vec![30.0; 4]);
        r.update(0, (0.0, 0.0));
        r.update(3000, (0.0, 0.0));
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
        assert_eq!(
            Course::build(&slow, 100.0, |_| true).unwrap().ghost_time(),
            750
        );
    }

    #[test]
    fn prefers_a_streak_whose_rings_do_not_cover_each_other() {
        let mut s: Vec<_> = (0..9)
            .map(|i| click(i * 50, (i % 3) as i16 * 200))
            .collect();
        s.extend((0..9).map(|i| click(900_000 + i * 200, 3000 + i as i16 * 200)));
        let c = Course::build(&s, 100.0, |_| true).unwrap();
        for (n, a) in c.rings.iter().enumerate() {
            assert!(c.rings[n + 1..].iter().all(|b| (a.0 - b.0).abs() >= 50.0));
        }
        let only: Vec<_> = (0..9)
            .map(|i| click(i * 50, (i % 3) as i16 * 200))
            .collect();
        assert!(Course::build(&only, 100.0, |_| true).is_some());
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
        let mut r = Race::new(course(), vec![30.0; 4]);
        r.update(0, (0.0, 0.0));
        assert_eq!(r.seconds_to_go(0), Some(3));
        assert_eq!(r.seconds_to_go(2500), Some(1));
        r.update(2500, (90.0, 0.0));
        assert_eq!(r.phase, Phase::Ready);
    }

    #[test]
    fn a_fast_swipe_wins() {
        let mut r = started();
        r.update(3100, (600.0, 0.0));
        assert_eq!(r.phase, Phase::Won { ahead_ms: 500 });
    }

    #[test]
    fn rings_only_count_in_order_and_the_ghost_can_win() {
        let mut r = started();
        r.update(3050, (0.0, 300.0));
        r.update(3060, (400.0, 300.0));
        r.update(3070, (400.0, 0.0));
        assert_eq!(r.next, 1);
        assert_eq!(r.ghost(3300), (200.0, 0.0));
        assert_eq!(r.ghost(3385), (350.0, 0.0));
        r.update(3600, (400.0, 0.0));
        assert_eq!(r.phase, Phase::Lost { rings_left: 3 });
    }

    #[test]
    fn a_winning_run_becomes_a_course_that_survives_saving() {
        let day = Day {
            year: 2026,
            month: 12,
            day: 23,
        };
        let mut r = started();
        assert!(r.winning_run().is_none());
        r.update(3100, (600.0, 0.0));
        let best = r.winning_run().unwrap();
        assert_eq!(best.ghost_time(), 100);
        assert_eq!(Course::read(&best.write(day)), Some((day, best)));
        assert_eq!(Course::read(b"rubbish"), None);
        assert_eq!(Course::read(b"2026-12-23\n1,x\n"), None);
    }

    #[test]
    fn practice_stays_on_its_screen_and_passes_every_ring() {
        let screen = Screen {
            x: -1000,
            y: 50,
            w: 800,
            h: 600,
            scale: 1.0,
        };
        let c = Course::practice(&screen);
        assert!(c
            .rings
            .iter()
            .all(|r| screen.contains(r.0 as i32, r.1 as i32)));
        for (i, ring) in c.rings.iter().enumerate() {
            assert_eq!(position(&c.path, i as f64 * 700.0), Some(*ring));
        }
    }

    #[test]
    fn finishing_after_the_ghost_is_not_a_win() {
        let mut r = started();
        r.update(4500, (600.0, 0.0));
        assert!(matches!(r.phase, Phase::Lost { .. }));
        assert!(r.winning_run().is_none());
    }
}
