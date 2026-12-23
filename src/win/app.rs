use super::banner::Banner;
use super::contest::{Contest, Step};
use super::layer::text_mask;
use super::monitors::screens;
use super::shell::{self, Entry, Tray};
use super::spirit::Spirit;
use super::{wide, LEAVE_KEY, RACE_KEY};
use ghost::haunt::{choose, describe, Source, MINUTE_MS};
use ghost::race::Course;
use ghost::recorder::Recorder;
use ghost::screens::{nearest, Screen};
use ghost::settings::{Choice, Haunt, Keys, Look, Settings, Size};
use ghost::sprite::{self, GOLD, GREY, WHITE};
use ghost::store::{self, Day};
use ghost::track::Sample;
use ghost::trail;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, POINT, SYSTEMTIME};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const SAVE_EVERY: Duration = Duration::from_secs(5);
const LOOK_AROUND_EVERY: Duration = Duration::from_secs(1);
const SNOOZE_FOR: Duration = Duration::from_secs(60 * 60);
const NOTE_FOR: Duration = Duration::from_secs(6);
const BUSY_FOR: Duration = Duration::from_secs(3);
const RINGS_APART: f32 = 120.0;

const BEST_RUN: &str = "your best run";

const FAST_MS: u32 = 10;
const CALM_MS: u32 = 50;
const SLEEPY_MS: u32 = 500;

#[derive(Clone, Copy)]
pub enum Act {
    Race,
    Show,
    Snooze,
    HauntedBy(Haunt),
    Wear(Look),
    Resize(Size),
    LeaveTrail,
    Record,
    Picture(Source),
    Folder,
    Forget,
    RaceKeys(Keys),
    Autostart,
    Quit,
}

type Drawn = Result<PathBuf, &'static str>;

pub struct App {
    drawing: Option<Receiver<Drawn>>,
    pub tray: Tray,
    pub taskbar_created: u32,
    hwnd: HWND,
    dir: PathBuf,
    started: Instant,
    screens: Vec<Screen>,
    settings: Settings,
    keys_taken: bool,
    recorder: Recorder,
    past: Vec<(Day, Vec<Sample>)>,
    sources: Vec<Source>,
    spirits: Vec<Spirit>,
    snoozed_until: Option<Instant>,
    full_screen: bool,
    held: [bool; 2],
    mouse: Option<(i32, i32)>,
    mouse_moved: Instant,
    banner: Banner,
    contest: Option<Contest>,
    contest_day: Option<Day>,
    next_save: Instant,
    next_look: Instant,
    pause: u32,
}

fn local_now() -> (Day, u32) {
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    let day = Day {
        year: t.wYear,
        month: t.wMonth as u8,
        day: t.wDay as u8,
    };
    let minutes = t.wHour as u32 * 60 + t.wMinute as u32;
    (
        day,
        (minutes * 60 + t.wSecond as u32) * 1000 + t.wMilliseconds as u32,
    )
}

fn day_owner(day: Day, today: Day) -> String {
    match day.name_from(today) {
        name if name.ends_with("ago") => format!("you from {name}"),
        name => format!("{name}'s you"),
    }
}

fn item(act: Act, text: impl Into<String>, ticked: bool) -> Entry<Act> {
    Entry::Item {
        act,
        text: text.into(),
        ticked,
    }
}

fn choices<T: Choice>(current: T, act: fn(T) -> Act) -> impl Iterator<Item = Entry<Act>> {
    T::ALL
        .iter()
        .map(move |c| item(act(c.0), c.2, c.0 == current))
}

impl App {
    pub fn new(hwnd: HWND) -> App {
        let dir = store::default_dir();
        let (today, _) = local_now();
        store::forget_old(&dir, today);
        let screens = screens();
        let saved = Settings::load(&dir);
        let first_time = saved.is_none();
        let settings = saved.unwrap_or_default();
        let now = Instant::now();
        let mut app = App {
            drawing: None,
            tray: Tray::new(hwnd, &sprite::ghost(1.0, GREY, true)),
            taskbar_created: unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) },
            hwnd,
            started: now,
            recorder: Recorder::new(dir.clone(), today, screens.clone()),
            past: store::days_before(&dir, today, &screens),
            screens,
            settings,
            keys_taken: false,
            sources: Vec::new(),
            spirits: Vec::new(),
            snoozed_until: None,
            full_screen: false,
            held: [false; 2],
            mouse: None,
            mouse_moved: now,
            banner: Banner::default(),
            contest: None,
            contest_day: None,
            next_save: now + SAVE_EVERY,
            next_look: now,
            pause: 0,
            dir,
        };
        app.settings.save(&app.dir);
        app.dress();
        app.grab_race_keys();
        app.look_around();
        if first_time {
            let keys = app.settings.keys.label();
            for text in [
                "Hi, I'm your ghost. I copy your mouse, one minute late",
                "My menu is by the clock. I may be behind the ^ arrow",
                "Tomorrow I'll be you from today. Turn on Start with Windows in my menu",
            ] {
                app.banner.queue(text, NOTE_FOR);
            }
            if !app.keys_taken {
                app.banner
                    .queue(&format!("Press {keys} to race me"), NOTE_FOR);
            }
        } else {
            let status = app.status();
            app.banner.queue(&status, NOTE_FOR);
        }
        if app.keys_taken {
            app.explain_taken_keys();
        }
        app
    }

    fn explain_taken_keys(&mut self) {
        let keys = self.settings.keys.label();
        let text =
            format!("Another app uses {keys}. Pick other race keys from my menu by the clock");
        self.banner.queue(&text, NOTE_FOR);
    }

    fn main_screen(&self) -> Screen {
        let fallback = Screen {
            x: 0,
            y: 0,
            w: 1280,
            h: 720,
            scale: 1.0,
        };
        self.screens.first().copied().unwrap_or(fallback)
    }

    fn dress(&mut self) {
        self.spirits.clear();
        let color = if self.settings.recording {
            sprite::tint(self.settings.look)
        } else {
            GREY
        };
        self.tray
            .draw(&sprite::ghost(1.0, color, self.settings.recording));
    }

    fn grab_race_keys(&mut self) {
        let (extra, key) = match self.settings.keys {
            Keys::CtrlAltG => (MOD_ALT, b'G' as u32),
            Keys::CtrlShiftG => (MOD_SHIFT, b'G' as u32),
            Keys::CtrlAltF9 => (MOD_ALT, VK_F9 as u32),
            Keys::Off => (0, 0),
        };
        unsafe {
            UnregisterHotKey(self.hwnd, RACE_KEY);
            self.keys_taken = key != 0
                && RegisterHotKey(self.hwnd, RACE_KEY, MOD_CONTROL | extra | MOD_NOREPEAT, key)
                    == 0;
        }
    }

    pub fn tick(&mut self) -> Option<u32> {
        let (day, ms) = local_now();
        let now = Instant::now();
        if day != self.recorder.day {
            self.recorder.turn_to(day);
            store::forget_old(&self.dir, day);
            self.past = store::days_before(&self.dir, day, &self.screens);
            self.next_look = now;
        }
        if now >= self.next_look {
            self.next_look = now + LOOK_AROUND_EVERY;
            self.look_around();
        }
        self.watch_mouse(ms);
        self.collect_picture();
        if now >= self.next_save {
            self.next_save = now + SAVE_EVERY;
            self.save();
        }
        let main = self.main_screen();
        let haunting = if self.contest.is_some() {
            self.run_contest();
            true
        } else {
            self.banner.tick(&main);
            self.haunt(ms)
        };
        let pause = if haunting || self.banner.busy() || self.mouse_moved.elapsed() < BUSY_FOR {
            FAST_MS
        } else if self.settings.recording || self.settings.showing {
            CALM_MS
        } else {
            SLEEPY_MS
        };
        (std::mem::replace(&mut self.pause, pause) != pause).then_some(pause)
    }

    fn look_around(&mut self) {
        let screens = screens();
        if screens != self.screens && !screens.is_empty() {
            self.leave_race();
            self.recorder.use_screens(screens.clone());
            self.past = store::days_before(&self.dir, self.recorder.day, &screens);
            self.screens = screens;
        }
        self.full_screen = shell::full_screen();
        if self
            .snoozed_until
            .is_some_and(|until| Instant::now() >= until)
        {
            self.snoozed_until = None;
        }
        let (_, ms) = local_now();
        self.sources = choose(self.settings.haunt, &self.past, ms as f64);
        let status = self.status();
        self.tray.tip(&status);
    }

    fn watch_mouse(&mut self, t: u32) {
        let mut at = POINT { x: 0, y: 0 };
        let seen = unsafe { GetCursorPos(&mut at) } != 0;
        let mouse = seen.then_some((at.x, at.y));
        if mouse != self.mouse {
            self.mouse = mouse;
            self.mouse_moved = Instant::now();
        }
        let mut click = false;
        for (held, key) in self.held.iter_mut().zip([VK_LBUTTON, VK_RBUTTON]) {
            let state = unsafe { GetAsyncKeyState(key as i32) };
            let down = state < 0;
            click |= !*held && (down || state & 1 != 0);
            *held = down;
        }
        let fits = i16::try_from(at.x).ok().zip(i16::try_from(at.y).ok());
        if let Some((x, y)) = fits.filter(|_| seen && self.settings.recording && !self.full_screen)
        {
            let uptime = self.started.elapsed().as_millis() as u64;
            self.recorder.see(Sample { t, x, y, click }, uptime);
        }
    }

    pub fn save(&mut self) {
        self.recorder.save();
    }

    fn hidden(&self) -> bool {
        !self.settings.showing || self.full_screen || self.snoozed_until.is_some()
    }

    fn haunt(&mut self, ms: u32) -> bool {
        if self.hidden() {
            self.spirits.clear();
            return false;
        }
        while self.spirits.len() > self.sources.len() {
            self.spirits.pop();
        }
        while self.spirits.len() < self.sources.len() {
            let mine = Look::ALL
                .iter()
                .position(|c| c.0 == self.settings.look)
                .unwrap_or(0);
            let look = Look::ALL[(mine + self.spirits.len()) % Look::ALL.len()].0;
            self.spirits
                .push(Spirit::new(sprite::tint(look), self.settings.trail));
        }
        let (screens, size) = (&self.screens, self.settings.size.factor());
        let scale =
            |x: f32, y: f32| nearest(screens, x as i32, y as i32).map_or(1.0, |s| s.scale) * size;
        let mut anyone = false;
        for (spirit, source) in self.spirits.iter_mut().zip(&self.sources) {
            anyone |= match *source {
                Source::Past(i) => spirit.follow(&self.past[i].1, ms as f64, scale),
                Source::Today => {
                    spirit.follow(&self.recorder.samples, ms as f64 - MINUTE_MS, scale)
                }
            };
        }
        anyone
    }

    fn best_file(&self) -> PathBuf {
        self.dir.join("best.run")
    }

    fn pick_course(&self) -> (Course, String, Day) {
        let apart = RINGS_APART * self.main_screen().scale;
        let seen = |s: &Sample| {
            self.screens
                .iter()
                .any(|m| m.contains(s.x as i32, s.y as i32))
        };
        let today = self.recorder.day;
        let build = |samples| Course::build(samples, apart, seen);
        let (course, rival, day) = self
            .past
            .iter()
            .find_map(|(day, samples)| Some((build(samples)?, day_owner(*day, today), *day)))
            .or_else(|| Some((build(&self.recorder.samples)?, "today's you".into(), today)))
            .unwrap_or_else(|| {
                let practice = Course::practice(&self.main_screen());
                (practice, "the practice ghost".into(), today)
            });
        let best = std::fs::read(self.best_file())
            .ok()
            .and_then(|b| Course::read(&b));
        match best {
            Some((d, best)) if d == day && best.rings == course.rings => {
                (best, BEST_RUN.into(), day)
            }
            _ => (course, rival, day),
        }
    }

    pub fn race_key(&mut self) {
        if self.contest.as_ref().is_some_and(|c| !c.over()) {
            return self.leave_race();
        }
        self.leave_race();
        self.spirits.clear();
        let (course, rival, day) = self.pick_course();
        let color = if rival == BEST_RUN {
            GOLD
        } else {
            sprite::tint(self.settings.look)
        };
        self.contest_day = Some(day);
        let escape =
            unsafe { RegisterHotKey(self.hwnd, LEAVE_KEY, MOD_NOREPEAT, VK_ESCAPE as u32) != 0 };
        self.contest = Some(Contest::new(course, rival, color, &self.screens, escape));
    }

    pub fn leave_race(&mut self) {
        if self.contest.take().is_some() {
            self.banner.clear();
            unsafe { UnregisterHotKey(self.hwnd, LEAVE_KEY) };
        }
    }

    fn run_contest(&mut self) {
        let Some(contest) = &mut self.contest else {
            return;
        };
        let step = contest.tick(self.mouse.map(|(x, y)| (x as f32, y as f32)));
        let text = match step {
            Step::Quiet => return,
            Step::Done => return self.leave_race(),
            Step::Say(text) => text,
            Step::Lost(news) => news + &self.rematch(),
            Step::Won { best, news } => {
                if let Some(day) = self.contest_day {
                    let _ = store::write_whole(&self.best_file(), &best.write(day));
                }
                let streak = self.settings.won(self.recorder.day);
                self.settings.save(&self.dir);
                let row = if streak > 1 {
                    format!(". {streak} days in a row")
                } else {
                    String::new()
                };
                news + &row + &self.rematch()
            }
        };
        if text.is_empty() {
            return self.banner.clear();
        }
        if let Some(contest) = &self.contest {
            let spots = contest.spots();
            let screen = nearest(&self.screens, spots[0].0 as i32, spots[0].1 as i32)
                .copied()
                .unwrap_or(self.main_screen());
            self.banner.hold(&text, &screen, spots);
        }
    }

    fn rematch(&self) -> String {
        if self.keys_taken || self.settings.keys == Keys::Off {
            return String::new();
        }
        format!(". {} for a rematch", self.settings.keys.label())
    }

    fn status(&self) -> String {
        if self.recorder.failed {
            return "Can't save recordings. Is the disk full?".into();
        }
        let (_, ms) = local_now();
        let ghost = if !self.settings.showing {
            "Your ghost is hidden".into()
        } else if self.snoozed_until.is_some() {
            "Your ghost is hidden for an hour".into()
        } else if self.full_screen {
            "Your ghost hides while an app is full screen".into()
        } else {
            describe(&self.sources, &self.past, self.recorder.day, ms as f64)
        };
        let off = if self.settings.recording {
            ""
        } else {
            ". Recording is off"
        };
        ghost + off
    }

    pub fn menu(&self) -> Vec<Entry<Act>> {
        let s = &self.settings;
        let racing = self.contest.as_ref().is_some_and(|c| !c.over());
        let race = if racing {
            "Leave the race"
        } else {
            "Race your ghost"
        };
        let keys = match s.keys {
            Keys::Off => String::new(),
            _ if self.keys_taken => String::new(),
            keys => format!("\t{}", keys.label()),
        };
        let snooze = if self.snoozed_until.is_some() {
            "Come back now"
        } else {
            "Hide for an hour"
        };
        let mut pictures = vec![item(Act::Picture(Source::Today), "Today so far", false)];
        pictures.extend(self.past.iter().enumerate().map(|(i, (day, _))| {
            let mut name = day.name_from(self.recorder.day);
            name[..1].make_ascii_uppercase();
            item(Act::Picture(Source::Past(i)), name, false)
        }));
        let mut looks: Vec<_> = choices(s.look, Act::Wear).collect();
        looks.push(Entry::Line);
        looks.extend(choices(s.size, Act::Resize));
        looks.push(Entry::Line);
        looks.push(item(Act::LeaveTrail, "Leave a trail", s.trail));
        vec![
            item(Act::Race, format!("{race}{keys}"), false),
            Entry::Line,
            item(Act::Show, "Show the ghost", s.showing),
            item(Act::Snooze, snooze, false),
            Entry::Group {
                text: "Haunted by",
                entries: choices(s.haunt, Act::HauntedBy).collect(),
            },
            Entry::Group {
                text: "Looks",
                entries: looks,
            },
            Entry::Group {
                text: "Save a mouse trail picture",
                entries: pictures,
            },
            Entry::Line,
            item(Act::Record, "Record my mouse", s.recording),
            item(Act::Folder, "Open the recordings folder", false),
            item(Act::Forget, "Delete all recordings...", false),
            Entry::Line,
            Entry::Group {
                text: "Race keys",
                entries: choices(s.keys, Act::RaceKeys).collect(),
            },
            item(
                Act::Autostart,
                "Start with Windows",
                shell::starts_with_windows(),
            ),
            item(Act::Quit, "Quit", false),
        ]
    }

    pub fn pick(&mut self, act: Act) {
        match act {
            Act::Race => return self.race_key(),
            Act::Show => {
                self.settings.showing = !self.settings.showing;
                self.snoozed_until = None;
            }
            Act::Snooze => {
                self.snoozed_until = match self.snoozed_until {
                    Some(_) => None,
                    None => Some(Instant::now() + SNOOZE_FOR),
                }
            }
            Act::HauntedBy(haunt) => self.settings.haunt = haunt,
            Act::Wear(look) => self.settings.look = look,
            Act::Resize(size) => self.settings.size = size,
            Act::LeaveTrail => self.settings.trail = !self.settings.trail,
            Act::Record => self.settings.recording = !self.settings.recording,
            Act::Picture(source) => return self.save_picture(source),
            Act::Folder => return shell::open(&self.dir),
            Act::RaceKeys(keys) => {
                self.settings.keys = keys;
                self.grab_race_keys();
                if self.keys_taken {
                    self.explain_taken_keys();
                }
            }
            Act::Autostart => shell::start_with_windows(!shell::starts_with_windows()),
            Act::Forget | Act::Quit => {}
        }
        self.settings.save(&self.dir);
        self.dress();
        self.look_around();
    }

    pub fn forget(&mut self) {
        self.leave_race();
        self.recorder.forget();
        self.past.clear();
        self.sources.clear();
        self.spirits.clear();
        let _ = std::fs::remove_file(self.best_file());
        let text = match store::forget_all(&self.dir) {
            Ok(()) => "All recordings are deleted",
            Err(_) => "Some recordings could not be deleted. Open the folder to see them",
        };
        self.settings.streak = 0;
        self.settings.last_win = None;
        self.settings.save(&self.dir);
        self.banner.queue(text, NOTE_FOR);
    }

    fn save_picture(&mut self, source: Source) {
        if self.drawing.is_some() {
            return;
        }
        let (day, samples) = match source {
            Source::Past(i) => match self.past.get(i) {
                Some((day, samples)) => (*day, samples.clone()),
                None => return,
            },
            Source::Today => (self.recorder.day, self.recorder.samples.clone()),
        };
        let testing = std::env::var_os("GHOST_DIR").is_some();
        let folder = shell::pictures_dir()
            .filter(|_| !testing)
            .unwrap_or(self.dir.clone());
        let path = folder.join(format!("Mouse trail {}.png", day.text()));
        let screens = self.screens.clone();
        let (done, drawing) = channel();
        std::thread::spawn(move || {
            let _ = done.send(draw_picture(day, &samples, &screens, path));
        });
        self.drawing = Some(drawing);
        self.banner.queue("Drawing your mouse trail", BUSY_FOR);
    }

    fn collect_picture(&mut self) {
        let result = match self.drawing.as_ref().map(Receiver::try_recv) {
            None | Some(Err(TryRecvError::Empty)) => return,
            Some(Ok(result)) => result,
            Some(Err(TryRecvError::Disconnected)) => Err("Couldn't draw the picture"),
        };
        self.drawing = None;
        match result {
            Ok(path) => shell::open(&path),
            Err(text) => self.banner.queue(text, NOTE_FOR),
        }
    }
}

fn draw_picture(day: Day, samples: &[Sample], screens: &[Screen], path: PathBuf) -> Drawn {
    let mut image = trail::picture(samples, screens).ok_or("No mouse trail to draw yet")?;
    let line = format!("{}   {}", day.text(), trail::stats(samples, screens).text());
    let top = ((image.h - trail::FOOTER) * image.w) as usize;
    let mut footer = sprite::Image {
        w: image.w,
        h: trail::FOOTER,
        px: image.px.split_off(top),
    };
    let mask = text_mask(&line, 46.0, footer.w, footer.h);
    sprite::stamp(&mut footer, &mask, WHITE);
    image.px.extend(footer.px);
    trail::write_png(&image, &path).map_err(|_| "Couldn't save the picture")?;
    Ok(path)
}
