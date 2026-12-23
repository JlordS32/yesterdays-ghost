use crate::track::Sample;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const RECORD: usize = 9;
const KEEP_DAYS: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl Day {
    fn file_name(self) -> String {
        format!("{:04}-{:02}-{:02}.ghost", self.year, self.month, self.day)
    }

    fn from_file_name(name: &str) -> Option<Day> {
        let stem = name.strip_suffix(".ghost")?;
        let mut parts = stem.split('-');
        let day = Day {
            year: parts.next()?.parse().ok()?,
            month: parts.next()?.parse().ok()?,
            day: parts.next()?.parse().ok()?,
        };
        let real = (1..=12).contains(&day.month) && (1..=31).contains(&day.day);
        (real && day.file_name() == name).then_some(day)
    }
    fn number(self) -> i64 {
        let (m, d) = (self.month as i64, self.day as i64);
        let y = self.year as i64 - (m <= 2) as i64;
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
        era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
    }
    pub fn name_from(self, today: Day) -> String {
        const WEEK: [&str; 7] = [
            "Thursday", "Friday", "Saturday", "Sunday", "Monday", "Tuesday", "Wednesday",
        ];
        match today.number() - self.number() {
            1 => "yesterday".into(),
            2..=6 => WEEK[self.number().rem_euclid(7) as usize].into(),
            n => format!("{n} days ago"),
        }
    }
}

fn encode(s: &Sample) -> [u8; RECORD] {
    let mut b = [0; RECORD];
    b[..4].copy_from_slice(&s.t.to_le_bytes());
    b[4..6].copy_from_slice(&s.x.to_le_bytes());
    b[6..8].copy_from_slice(&s.y.to_le_bytes());
    b[8] = s.click as u8;
    b
}

fn decode(b: &[u8]) -> Sample {
    Sample {
        t: u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        x: i16::from_le_bytes([b[4], b[5]]),
        y: i16::from_le_bytes([b[6], b[7]]),
        click: b[8] == 1,
    }
}

pub fn load(dir: &Path, day: Day) -> Vec<Sample> {
    let mut samples: Vec<Sample> = fs::read(dir.join(day.file_name()))
        .unwrap_or_default()
        .chunks_exact(RECORD)
        .map(decode)
        .collect();
    samples.sort_by_key(|s| s.t);
    samples
}

pub fn append(dir: &Path, day: Day, samples: &[Sample]) -> io::Result<()> {
    if samples.is_empty() {
        return Ok(());
    }
    fs::create_dir_all(dir)?;
    let mut file: File = OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join(day.file_name()))?;
    let len = file.metadata()?.len();
    let whole = len - len % RECORD as u64;
    if whole != len {
        file.set_len(whole)?;
    }
    file.write_all(&samples.iter().flat_map(encode).collect::<Vec<u8>>())
}

fn days(dir: &Path) -> Vec<Day> {
    let mut days: Vec<Day> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Day::from_file_name(e.file_name().to_str()?))
        .collect();
    days.sort();
    days
}
pub fn last_day_before(dir: &Path, today: Day) -> Option<(Day, Vec<Sample>)> {
    days(dir)
        .into_iter()
        .rev()
        .filter(|d| *d < today)
        .map(|d| (d, load(dir, d)))
        .find(|(_, s)| !s.is_empty())
}
pub fn forget_old(dir: &Path) {
    let days = days(dir);
    let extra = days.len().saturating_sub(KEEP_DAYS);
    for day in &days[..extra] {
        let _ = fs::remove_file(dir.join(day.file_name()));
    }
}

pub fn default_dir() -> PathBuf {
    let set = |name| std::env::var_os(name).map(PathBuf::from);
    set("GHOST_DIR").unwrap_or_else(|| {
        set("LOCALAPPDATA")
            .unwrap_or_else(std::env::temp_dir)
            .join("YesterdaysGhost")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: Day = Day { year: 2026, month: 3, day: 1 };

    fn day(month: u8, day: u8) -> Day {
        Day { year: 2026, month, day }
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ghost-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn sample(t: u32) -> Sample {
        Sample { t, x: -1920, y: 700, click: t % 2 == 1 }
    }

    #[test]
    fn saves_and_loads_across_restarts() {
        let dir = temp("roundtrip");
        append(&dir, TODAY, &[sample(1), sample(2)]).unwrap();
        append(&dir, TODAY, &[sample(3)]).unwrap();
        assert_eq!(load(&dir, TODAY), [sample(1), sample(2), sample(3)]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn survives_a_half_written_record() {
        let dir = temp("torn");
        append(&dir, TODAY, &[sample(1)]).unwrap();
        let path = dir.join(TODAY.file_name());
        OpenOptions::new().append(true).open(path).unwrap().write_all(&[7; 4]).unwrap();
        append(&dir, TODAY, &[sample(2)]).unwrap();
        assert_eq!(load(&dir, TODAY), [sample(1), sample(2)]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn picks_the_last_day_and_never_today() {
        let dir = temp("pick");
        for d in [day(2, 20), day(2, 27), TODAY] {
            append(&dir, d, &[sample(1)]).unwrap();
        }
        assert_eq!(last_day_before(&dir, TODAY).unwrap().0, day(2, 27));
        assert!(last_day_before(&dir, day(2, 20)).is_none());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn forgets_old_days_but_leaves_other_files() {
        let dir = temp("forget");
        for d in 1..=10 {
            append(&dir, day(2, d), &[sample(1)]).unwrap();
        }
        fs::write(dir.join("notes.txt"), "mine").unwrap();
        fs::write(dir.join("0-1-1.ghost"), "mine").unwrap();
        forget_old(&dir);
        assert_eq!(days(&dir), (4..=10).map(|d| day(2, d)).collect::<Vec<_>>());
        assert!(dir.join("notes.txt").exists() && dir.join("0-1-1.ghost").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn names_days() {
        assert_eq!(day(2, 28).name_from(TODAY), "yesterday");
        assert_eq!(day(2, 27).name_from(TODAY), "Friday");
        assert_eq!(day(2, 20).name_from(TODAY), "9 days ago");
    }
}
