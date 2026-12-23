use crate::store::{write_whole, Day};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub trait Choice: Copy + PartialEq + Sized + 'static {
    const ALL: &'static [(Self, &'static str, &'static str)];

    fn label(self) -> &'static str {
        Self::ALL.iter().find(|c| c.0 == self).map_or("", |c| c.2)
    }

    fn key(self) -> &'static str {
        Self::ALL.iter().find(|c| c.0 == self).map_or("", |c| c.1)
    }

    fn read(text: &str) -> Option<Self> {
        Self::ALL.iter().find(|c| c.1 == text).map(|c| c.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Haunt {
    Latest,
    Minute,
    Week,
}

impl Choice for Haunt {
    const ALL: &'static [(Self, &'static str, &'static str)] = &[
        (
            Haunt::Latest,
            "latest",
            "Yesterday, or the last day you were here",
        ),
        (Haunt::Minute, "minute", "You, one minute ago"),
        (Haunt::Week, "week", "The whole week at once"),
    ];
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Look {
    Frost,
    Mint,
    Peach,
    Grape,
}

impl Choice for Look {
    const ALL: &'static [(Self, &'static str, &'static str)] = &[
        (Look::Frost, "frost", "Frost"),
        (Look::Mint, "mint", "Mint"),
        (Look::Peach, "peach", "Peach"),
        (Look::Grape, "grape", "Grape"),
    ];
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Size {
    Small,
    Normal,
    Large,
}

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.75,
            Size::Normal => 1.0,
            Size::Large => 1.6,
        }
    }
}

impl Choice for Size {
    const ALL: &'static [(Self, &'static str, &'static str)] = &[
        (Size::Small, "small", "Small"),
        (Size::Normal, "normal", "Normal"),
        (Size::Large, "large", "Large"),
    ];
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Keys {
    CtrlAltG,
    CtrlShiftG,
    CtrlAltF9,
    Off,
}

impl Choice for Keys {
    const ALL: &'static [(Self, &'static str, &'static str)] = &[
        (Keys::CtrlAltG, "ctrl+alt+g", "Ctrl+Alt+G"),
        (Keys::CtrlShiftG, "ctrl+shift+g", "Ctrl+Shift+G"),
        (Keys::CtrlAltF9, "ctrl+alt+f9", "Ctrl+Alt+F9"),
        (Keys::Off, "off", "None"),
    ];
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub recording: bool,
    pub showing: bool,
    pub trail: bool,
    pub haunt: Haunt,
    pub look: Look,
    pub size: Size,
    pub keys: Keys,
    pub streak: u32,
    pub last_win: Option<Day>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            recording: true,
            showing: true,
            trail: true,
            haunt: Haunt::Latest,
            look: Look::Frost,
            size: Size::Normal,
            keys: Keys::CtrlAltG,
            streak: 0,
            last_win: None,
        }
    }
}

fn path(dir: &Path) -> PathBuf {
    dir.join("settings.txt")
}

impl Settings {
    pub fn load(dir: &Path) -> Option<Settings> {
        match fs::read(path(dir)) {
            Ok(bytes) => Some(Settings::read(&String::from_utf8_lossy(&bytes))),
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Err(_) => Some(Settings::read("")),
        }
    }

    pub fn save(&self, dir: &Path) {
        let _ = write_whole(&path(dir), self.write().as_bytes());
    }

    fn read(text: &str) -> Settings {
        fn set<T>(slot: &mut T, value: Option<T>) {
            if let Some(value) = value {
                *slot = value;
            }
        }
        let on = |v: &str| match v {
            "on" => Some(true),
            "off" => Some(false),
            _ => None,
        };
        let mut s = Settings {
            recording: false,
            ..Settings::default()
        };
        for (name, value) in text.lines().filter_map(|l| l.split_once('=')) {
            let value = value.trim();
            match name.trim() {
                "recording" => set(&mut s.recording, on(value)),
                "ghost" => set(&mut s.showing, on(value)),
                "trail" => set(&mut s.trail, on(value)),
                "haunted-by" => set(&mut s.haunt, Haunt::read(value)),
                "look" => set(&mut s.look, Look::read(value)),
                "size" => set(&mut s.size, Size::read(value)),
                "race-keys" => set(&mut s.keys, Keys::read(value)),
                "win-streak" => set(&mut s.streak, value.parse().ok()),
                "last-win" => s.last_win = Day::parse(value),
                _ => {}
            }
        }
        s
    }

    fn write(&self) -> String {
        let on = |v| if v { "on" } else { "off" };
        format!(
            "recording={}\nghost={}\ntrail={}\nhaunted-by={}\nlook={}\nsize={}\nrace-keys={}\nwin-streak={}\nlast-win={}\n",
            on(self.recording),
            on(self.showing),
            on(self.trail),
            self.haunt.key(),
            self.look.key(),
            self.size.key(),
            self.keys.key(),
            self.streak,
            self.last_win.map(Day::text).unwrap_or_default(),
        )
    }

    pub fn won(&mut self, today: Day) -> u32 {
        let gap = self.last_win.map(|d| today.number() - d.number());
        self.streak = match gap {
            Some(0) => self.streak.max(1),
            Some(1) => self.streak + 1,
            _ => 1,
        };
        self.last_win = Some(today);
        self.streak
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_a_restart() {
        let s = Settings {
            recording: false,
            haunt: Haunt::Week,
            look: Look::Peach,
            size: Size::Large,
            keys: Keys::Off,
            streak: 4,
            last_win: Day::parse("2026-12-23"),
            ..Settings::default()
        };
        assert_eq!(Settings::read(&s.write()), s);
    }

    #[test]
    fn nonsense_falls_back_to_the_defaults() {
        assert_eq!(
            Settings::read("recording=on\nlook=plaid\nsize\nwin-streak=-3\n=\n"),
            Settings::default()
        );
    }

    #[test]
    fn a_damaged_file_never_turns_recording_on() {
        let dir = std::env::temp_dir().join(format!("ghost-damaged-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(Settings::load(&dir), None);
        for damaged in [&b""[..], &[0; 40], &[0xff, 0xfe], b"look=mint\n"] {
            fs::write(path(&dir), damaged).unwrap();
            assert!(!Settings::load(&dir).unwrap().recording);
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_streak_counts_days_not_wins() {
        let day = |d| Day {
            year: 2026,
            month: 12,
            day: d,
        };
        let mut s = Settings::default();
        assert_eq!(
            [s.won(day(1)), s.won(day(1)), s.won(day(2)), s.won(day(4))],
            [1, 1, 2, 1]
        );
    }
}
