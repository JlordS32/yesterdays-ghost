use crate::screens::Screen;
use crate::store::{append, encode_sample, encode_screens, load, Day};
use crate::track::{push_in_order, Sample, SAMPLE_GAP_MS};
use std::path::PathBuf;

pub struct Recorder {
    dir: PathBuf,
    pub day: Day,
    pub samples: Vec<Sample>,
    screens: Vec<Screen>,
    screens_noted: bool,
    kept_at: Option<u64>,
    unsaved: Vec<(Day, Vec<u8>)>,
    pub failed: bool,
}

impl Recorder {
    pub fn new(dir: PathBuf, day: Day, screens: Vec<Screen>) -> Recorder {
        Recorder {
            samples: load(&dir, day, &screens),
            dir,
            day,
            screens,
            screens_noted: false,
            kept_at: None,
            unsaved: Vec::new(),
            failed: false,
        }
    }

    pub fn see(&mut self, new: Sample, uptime: u64) {
        let rested = self
            .kept_at
            .is_none_or(|at| uptime - at >= SAMPLE_GAP_MS as u64);
        let moved = self
            .samples
            .last()
            .is_none_or(|last| (last.x, last.y) != (new.x, new.y));
        if !(new.click || moved && rested) {
            return;
        }
        if !self.screens_noted {
            self.screens_noted = true;
            self.keep(encode_screens(new.t, &self.screens));
        }
        self.kept_at = Some(uptime);
        self.keep(encode_sample(&new).to_vec());
        push_in_order(&mut self.samples, new);
    }

    fn keep(&mut self, bytes: Vec<u8>) {
        match self.unsaved.last_mut() {
            Some((day, waiting)) if *day == self.day => waiting.extend(bytes),
            _ => self.unsaved.push((self.day, bytes)),
        }
    }

    pub fn save(&mut self) {
        while let Some((day, bytes)) = self.unsaved.first() {
            self.failed = append(&self.dir, *day, bytes).is_err();
            if self.failed {
                return;
            }
            self.unsaved.remove(0);
        }
        self.failed = false;
    }

    pub fn turn_to(&mut self, day: Day) {
        self.save();
        self.day = day;
        self.samples = load(&self.dir, day, &self.screens);
        self.screens_noted = false;
    }

    pub fn use_screens(&mut self, screens: Vec<Screen>) {
        self.screens = screens;
        self.turn_to(self.day);
    }

    pub fn forget(&mut self) {
        self.unsaved.clear();
        self.samples.clear();
        self.screens_noted = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const DAY: Day = Day {
        year: 2026,
        month: 10,
        day: 25,
    };

    fn recorder(name: &str) -> Recorder {
        let dir = std::env::temp_dir().join(format!("ghost-rec-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        Recorder::new(
            dir,
            DAY,
            vec![Screen {
                x: 0,
                y: 0,
                w: 800,
                h: 600,
                scale: 1.0,
            }],
        )
    }

    fn at(t: u32, x: i16, click: bool) -> Sample {
        Sample { t, x, y: 0, click }
    }

    #[test]
    fn keeps_moves_apart_but_never_misses_a_click() {
        let mut r = recorder("apart");
        r.see(at(100, 1, false), 100);
        r.see(at(110, 2, false), 110);
        r.see(at(115, 2, true), 115);
        r.see(at(150, 2, false), 150);
        r.see(at(160, 3, false), 160);
        assert_eq!(
            r.samples,
            [at(100, 1, false), at(115, 2, true), at(160, 3, false)]
        );
    }

    #[test]
    fn keeps_recording_when_the_clock_steps_back() {
        let mut r = recorder("clock");
        r.see(at(7_000_000, 1, false), 1000);
        r.see(at(3_400_000, 2, false), 2000);
        r.see(at(3_401_000, 3, false), 3000);
        let expected = [at(3_400_000, 2, false), at(3_401_000, 3, false)];
        assert_eq!(r.samples, expected);
        r.save();
        assert_eq!(load(&r.dir, DAY, &[]), expected);
        fs::remove_dir_all(&r.dir).unwrap();
    }

    #[test]
    fn a_failed_save_at_midnight_is_tried_again() {
        let mut r = recorder("midnight");
        fs::write(&r.dir, "in the way").unwrap();
        r.see(at(86_399_000, 1, false), 1000);
        let next = Day { day: 26, ..DAY };
        r.turn_to(next);
        assert!(r.failed);
        r.see(at(5, 2, false), 2000);
        fs::remove_file(&r.dir).unwrap();
        r.save();
        assert!(!r.failed);
        assert_eq!(load(&r.dir, DAY, &[]).len(), 1);
        assert_eq!(load(&r.dir, next, &[]).len(), 1);
        fs::remove_dir_all(&r.dir).unwrap();
    }
}
