use crate::screens::{carry, Screen};
use crate::track::{push_in_order, Sample};
use std::fs::{self, OpenOptions};
use std::io::{self, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const RECORD: usize = 9;
const KEEP_DAYS: usize = 7;

const MOVE: u8 = 0;
const CLICK: u8 = 1;
const FIRST_SCREEN: u8 = 2;
const NEXT_SCREEN: u8 = 3;
const SCREEN_SIZE: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl Day {
    pub fn text(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    pub fn parse(text: &str) -> Option<Day> {
        let mut parts = text.split('-');
        let day = Day {
            year: parts.next()?.parse().ok()?,
            month: parts.next()?.parse().ok()?,
            day: parts.next()?.parse().ok()?,
        };
        let real = (1..=12).contains(&day.month) && (1..=31).contains(&day.day);
        (real && day.text() == text).then_some(day)
    }

    fn file(self, dir: &Path) -> PathBuf {
        dir.join(self.text() + ".ghost")
    }

    pub fn number(self) -> i64 {
        let (m, d) = (self.month as i64, self.day as i64);
        let y = self.year as i64 - (m <= 2) as i64;
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
        era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
    }

    pub fn name_from(self, today: Day) -> String {
        const WEEK: [&str; 7] = [
            "Thursday",
            "Friday",
            "Saturday",
            "Sunday",
            "Monday",
            "Tuesday",
            "Wednesday",
        ];
        match today.number() - self.number() {
            0 => "today".into(),
            1 => "yesterday".into(),
            2..=6 => WEEK[self.number().rem_euclid(7) as usize].into(),
            n => format!("{n} days ago"),
        }
    }
}

fn record(t: u32, x: i16, y: i16, kind: u8) -> [u8; RECORD] {
    let mut b = [kind; RECORD];
    b[..4].copy_from_slice(&t.to_le_bytes());
    b[4..6].copy_from_slice(&x.to_le_bytes());
    b[6..8].copy_from_slice(&y.to_le_bytes());
    b
}

pub fn encode_sample(s: &Sample) -> [u8; RECORD] {
    record(s.t, s.x, s.y, if s.click { CLICK } else { MOVE })
}

pub fn encode_screens(t: u32, screens: &[Screen]) -> Vec<u8> {
    let small = |v: i32| v.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
    screens
        .iter()
        .enumerate()
        .flat_map(|(i, s)| {
            let kind = if i == 0 { FIRST_SCREEN } else { NEXT_SCREEN };
            [
                record(t, small(s.x), small(s.y), kind),
                record(t, small(s.w), small(s.h), SCREEN_SIZE),
            ]
        })
        .flatten()
        .collect()
}

pub fn decode(bytes: &[u8], now: &[Screen]) -> Vec<Sample> {
    let mut samples = Vec::with_capacity(bytes.len() / RECORD);
    let mut before: Vec<Screen> = Vec::new();
    for b in bytes.as_chunks::<RECORD>().0 {
        let t = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        let x = i16::from_le_bytes([b[4], b[5]]);
        let y = i16::from_le_bytes([b[6], b[7]]);
        match b[8] {
            MOVE | CLICK => {
                let (x, y) = carry(&before, now, x, y);
                push_in_order(
                    &mut samples,
                    Sample {
                        t,
                        x,
                        y,
                        click: b[8] == CLICK,
                    },
                );
            }
            kind @ (FIRST_SCREEN | NEXT_SCREEN) => {
                if kind == FIRST_SCREEN {
                    before.clear();
                }
                before.push(Screen {
                    x: x as i32,
                    y: y as i32,
                    w: 0,
                    h: 0,
                    scale: 1.0,
                });
            }
            SCREEN_SIZE => {
                if let Some(last) = before.last_mut() {
                    (last.w, last.h) = (x as i32, y as i32);
                }
            }
            _ => {}
        }
    }
    samples
}

pub fn load(dir: &Path, day: Day, now: &[Screen]) -> Vec<Sample> {
    decode(&fs::read(day.file(dir)).unwrap_or_default(), now)
}

pub fn append(dir: &Path, day: Day, bytes: &[u8]) -> io::Result<()> {
    if bytes.is_empty() {
        return Ok(());
    }
    fs::create_dir_all(dir)?;
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(day.file(dir))?;
    let len = file.metadata()?.len();
    let whole = len - len % RECORD as u64;
    if whole != len {
        file.set_len(whole)?;
    }
    file.seek(SeekFrom::End(0))?;
    file.write_all(bytes).inspect_err(|_| {
        let _ = file.set_len(whole);
    })
}

fn days(dir: &Path) -> Vec<Day> {
    let mut days: Vec<Day> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Day::parse(e.file_name().to_str()?.strip_suffix(".ghost")?))
        .collect();
    days.sort();
    days
}

pub fn days_before(dir: &Path, today: Day, now: &[Screen]) -> Vec<(Day, Vec<Sample>)> {
    days(dir)
        .into_iter()
        .rev()
        .filter(|d| *d < today)
        .map(|d| (d, load(dir, d, now)))
        .filter(|(_, s)| !s.is_empty())
        .collect()
}

pub fn forget_old(dir: &Path, today: Day) {
    let past = days(dir).into_iter().rev().filter(|d| *d < today);
    for day in past.skip(KEEP_DAYS - 1) {
        let _ = fs::remove_file(day.file(dir));
    }
}

pub fn forget_all(dir: &Path) -> io::Result<()> {
    let results: Vec<_> = days(dir)
        .into_iter()
        .map(|day| fs::remove_file(day.file(dir)))
        .collect();
    results.into_iter().collect()
}

pub fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let draft = path.with_extension("new");
    let mut file = fs::File::create(&draft)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(draft, path)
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

    const TODAY: Day = Day {
        year: 2026,
        month: 3,
        day: 1,
    };

    fn day(month: u8, day: u8) -> Day {
        Day {
            year: 2026,
            month,
            day,
        }
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ghost-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn sample(t: u32) -> Sample {
        Sample {
            t,
            x: -1920,
            y: 700,
            click: t % 2 == 1,
        }
    }

    fn save(dir: &Path, day: Day, t: u32) {
        append(dir, day, &encode_sample(&sample(t))).unwrap();
    }

    #[test]
    fn saves_and_loads_across_restarts() {
        let dir = temp("roundtrip");
        (1..=3).for_each(|t| save(&dir, TODAY, t));
        assert_eq!(load(&dir, TODAY, &[]), [sample(1), sample(2), sample(3)]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn survives_a_half_written_record() {
        let dir = temp("torn");
        save(&dir, TODAY, 1);
        let mut torn = fs::read(TODAY.file(&dir)).unwrap();
        torn.extend([7; 4]);
        fs::write(TODAY.file(&dir), torn).unwrap();
        save(&dir, TODAY, 2);
        assert_eq!(load(&dir, TODAY, &[]), [sample(1), sample(2)]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn lists_past_days_newest_first() {
        let dir = temp("pick");
        for d in [day(2, 20), day(2, 27), TODAY] {
            save(&dir, d, 1);
        }
        let past: Vec<_> = days_before(&dir, TODAY, &[])
            .into_iter()
            .map(|d| d.0)
            .collect();
        assert_eq!(past, [day(2, 27), day(2, 20)]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn keeps_seven_days_with_today_and_never_touches_other_files() {
        let dir = temp("forget");
        (1..=28).for_each(|d| save(&dir, day(2, d), 1));
        fs::write(dir.join("notes.txt"), "mine").unwrap();
        fs::write(dir.join("0-1-1.ghost"), "mine").unwrap();
        forget_old(&dir, TODAY);
        assert_eq!(days(&dir), (23..=28).map(|d| day(2, d)).collect::<Vec<_>>());
        for wrong in [
            Day {
                year: 2020,
                ..TODAY
            },
            Day {
                year: 2031,
                ..TODAY
            },
        ] {
            forget_old(&dir, wrong);
            assert_eq!(days(&dir).len(), 6);
        }
        assert!(dir.join("notes.txt").exists() && dir.join("0-1-1.ghost").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn forgets_everything_when_asked() {
        let dir = temp("all");
        save(&dir, TODAY, 1);
        save(&dir, day(2, 1), 1);
        forget_all(&dir).unwrap();
        assert!(days(&dir).is_empty());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn recordings_follow_the_screens() {
        let old = Screen {
            x: 1000,
            y: 0,
            w: 1001,
            h: 1001,
            scale: 1.0,
        };
        let new = Screen {
            x: 0,
            y: 0,
            w: 501,
            h: 501,
            scale: 2.0,
        };
        let mut bytes = encode_screens(0, &[old]);
        bytes.extend(encode_sample(&Sample {
            t: 5,
            x: 2000,
            y: 500,
            click: true,
        }));
        bytes.extend(encode_screens(6, &[new]));
        bytes.extend(encode_sample(&Sample {
            t: 7,
            x: 30,
            y: 40,
            click: false,
        }));
        let samples = decode(&bytes, &[new]);
        assert_eq!((samples[0].x, samples[0].y), (500, 250));
        assert_eq!((samples[1].x, samples[1].y), (30, 40));
    }

    #[test]
    fn names_days() {
        assert_eq!(day(2, 28).name_from(TODAY), "yesterday");
        assert_eq!(day(2, 27).name_from(TODAY), "Friday");
        assert_eq!(day(2, 20).name_from(TODAY), "9 days ago");
    }
}
