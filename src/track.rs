#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub t: u32,
    pub x: i16,
    pub y: i16,
    pub click: bool,
}

pub const SAMPLE_GAP_MS: u32 = 30;
const REST_MS: f32 = 4000.0;
const FADE_OUT_MS: f32 = 1000.0;
const FADE_IN_MS: f32 = 300.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub alpha: f32,
}
pub fn position(samples: &[Sample], t: f64) -> Option<(f32, f32)> {
    let next = samples.partition_point(|s| s.t as f64 <= t);
    let to = |s: &Sample| (s.x as f32, s.y as f32);
    match (next.checked_sub(1).map(|i| &samples[i]), samples.get(next)) {
        (Some(a), Some(b)) => {
            let glide = ((b.t - a.t) as f32).min(SAMPLE_GAP_MS as f32 * 2.0);
            let f = (1.0 - (b.t as f64 - t) as f32 / glide).clamp(0.0, 1.0);
            let ((ax, ay), (bx, by)) = (to(a), to(b));
            Some((ax + (bx - ax) * f, ay + (by - ay) * f))
        }
        (Some(only), None) | (None, Some(only)) => Some(to(only)),
        (None, None) => None,
    }
}
pub fn ghost_at(samples: &[Sample], t: f64) -> Option<Spot> {
    let (x, y) = position(samples, t)?;
    let next = samples.partition_point(|s| s.t as f64 <= t);
    let leaving = next.checked_sub(1).map_or(0.0, |i| {
        1.0 - ((t - samples[i].t as f64) as f32 - REST_MS) / FADE_OUT_MS
    });
    let arriving = samples
        .get(next)
        .map_or(0.0, |s| 1.0 - (s.t as f64 - t) as f32 / FADE_IN_MS);
    let alpha = leaving.max(arriving).clamp(0.0, 1.0);
    (alpha > 0.0).then_some(Spot { x, y, alpha })
}
pub fn recent_click(samples: &[Sample], t: f64, within: f64) -> Option<&Sample> {
    let end = samples.partition_point(|s| s.t as f64 <= t);
    samples[..end]
        .iter()
        .rev()
        .take_while(|s| t - s.t as f64 <= within)
        .find(|s| s.click)
}
pub fn next_move(samples: &[Sample], t: f64) -> Option<u32> {
    samples
        .get(samples.partition_point(|s| s.t as f64 <= t))
        .map(|s| s.t)
}

pub fn active_near(samples: &[Sample], t: f64, within: f64) -> bool {
    let next = samples.partition_point(|s| (s.t as f64) < t - within);
    samples.get(next).is_some_and(|s| s.t as f64 <= t + within)
}

pub fn push_in_order(samples: &mut Vec<Sample>, new: Sample) {
    if samples.last().is_some_and(|last| last.t > new.t) {
        samples.truncate(samples.partition_point(|s| s.t <= new.t));
    }
    samples.push(new);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(t: u32, x: i16) -> Sample {
        Sample {
            t,
            x,
            y: 0,
            click: false,
        }
    }

    #[test]
    fn moves_smoothly_between_samples() {
        let s = [at(1000, 0), at(1030, 30)];
        assert_eq!(position(&s, 1015.0), Some((15.0, 0.0)));
    }

    #[test]
    fn holds_still_through_a_pause_then_glides() {
        let s = [at(0, 0), at(3000, 100)];
        assert_eq!(position(&s, 1500.0), Some((0.0, 0.0)));
        assert_eq!(position(&s, 2970.0), Some((50.0, 0.0)));
        assert_eq!(position(&s, 3000.0), Some((100.0, 0.0)));
    }

    #[test]
    fn fades_when_the_mouse_was_left_alone() {
        let s = [at(0, 5), at(60_000, 9)];
        assert_eq!(ghost_at(&s, 2000.0).unwrap().alpha, 1.0);
        assert_eq!(ghost_at(&s, 4500.0).unwrap().alpha, 0.5);
        assert!(ghost_at(&s, 30_000.0).is_none());
        assert_eq!(ghost_at(&s, 59_850.0).unwrap().alpha, 0.5);
        assert!(ghost_at(&s, 70_000.0).is_none());
        assert!(ghost_at(&[], 5.0).is_none());
    }

    #[test]
    fn finds_clicks_and_the_next_move() {
        let mut s = [at(100, 1), at(200, 2), at(900, 3)];
        s[1].click = true;
        assert_eq!(recent_click(&s, 400.0, 350.0).unwrap().x, 2);
        assert!(recent_click(&s, 600.0, 350.0).is_none());
        assert_eq!(next_move(&s, 200.0), Some(900));
        assert_eq!(next_move(&s, 900.0), None);
    }

    #[test]
    fn a_clock_that_steps_back_replaces_what_came_after() {
        let mut s = vec![at(100, 1), at(200, 2), at(300, 3)];
        push_in_order(&mut s, at(200, 9));
        push_in_order(&mut s, at(250, 10));
        assert_eq!(s.iter().map(|s| s.x).collect::<Vec<_>>(), [1, 2, 9, 10]);
    }

    #[test]
    fn knows_if_a_day_has_something_near_a_time() {
        let s = [at(1000, 0), at(9000, 0)];
        assert!(active_near(&s, 1500.0, 500.0));
        assert!(!active_near(&s, 5000.0, 500.0));
        assert!(active_near(&s, 8600.0, 500.0));
        assert!(!active_near(&[], 0.0, 500.0));
    }
}
