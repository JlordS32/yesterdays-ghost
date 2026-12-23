#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub scale: f32,
}

impl Screen {
    pub fn contains(&self, x: i32, y: i32) -> bool {
        (self.x..self.x + self.w).contains(&x) && (self.y..self.y + self.h).contains(&y)
    }

    fn same_place(&self, other: &Screen) -> bool {
        (self.x, self.y, self.w, self.h) == (other.x, other.y, other.w, other.h)
    }

    fn distance(&self, x: i32, y: i32) -> i64 {
        let dx = (x - x.clamp(self.x, self.x + self.w - 1)) as i64;
        let dy = (y - y.clamp(self.y, self.y + self.h - 1)) as i64;
        dx * dx + dy * dy
    }
}

pub fn nearest(screens: &[Screen], x: i32, y: i32) -> Option<&Screen> {
    screens.iter().min_by_key(|s| s.distance(x, y))
}

pub fn carry(before: &[Screen], now: &[Screen], x: i16, y: i16) -> (i16, i16) {
    let at = (x as i32, y as i32);
    let Some(from) = nearest(before, at.0, at.1).filter(|s| s.w > 1 && s.h > 1) else {
        return (x, y);
    };
    if now.is_empty() || now.iter().any(|s| s.same_place(from)) {
        return (x, y);
    }
    let middle = (from.x + from.w / 2, from.y + from.h / 2);
    let to = now
        .iter()
        .find(|s| s.contains(middle.0, middle.1))
        .unwrap_or(&now[0]);
    let slide = |v: i32, from: i32, size: i32, to: i32, new: i32| {
        let share = (v - from).clamp(0, size - 1) as f32 / (size - 1) as f32;
        to + (share * (new - 1) as f32).round() as i32
    };
    (
        slide(at.0, from.x, from.w, to.x, to.w) as i16,
        slide(at.1, from.y, from.h, to.y, to.h) as i16,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(x: i32, y: i32, w: i32, h: i32) -> Screen {
        Screen {
            x,
            y,
            w,
            h,
            scale: 1.0,
        }
    }

    #[test]
    fn a_screen_that_is_still_there_changes_nothing() {
        let laptop = screen(0, 0, 1920, 1080);
        let desk = screen(1920, 0, 2560, 1440);
        assert_eq!(carry(&[laptop, desk], &[laptop], 500, 600), (500, 600));
    }

    #[test]
    fn a_missing_screen_moves_onto_the_main_one() {
        let laptop = screen(0, 0, 1920, 1080);
        let desk = screen(-2560, 0, 2560, 1440);
        assert_eq!(carry(&[laptop, desk], &[laptop], -2560, 0), (0, 0));
        assert_eq!(carry(&[laptop, desk], &[laptop], -1, 1439), (1919, 1079));
    }

    #[test]
    fn a_new_resolution_stretches_the_recording() {
        let (small, big) = (screen(0, 0, 1001, 501), screen(0, 0, 2001, 1001));
        assert_eq!(carry(&[small], &[big], 500, 250), (1000, 500));
        assert_eq!(carry(&[], &[big], 500, 250), (500, 250));
    }
}
