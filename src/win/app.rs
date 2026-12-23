use super::layer::{text_mask, text_width, Layer};
use super::shell::{self, Item, Tray};
use super::wide;
use ghost::race::{Course, Phase, Race};
use ghost::sprite::{self, GHOST_TIP, GOLD, PALE, RING_REACH};
use ghost::store::{self, Day};
use ghost::track::{ghost_at, next_move, position, recent_click, Sample, SAMPLE_GAP_MS};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, POINT, SYSTEMTIME};
use windows_sys::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTONULL};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const FIRST_DAY_DELAY_MS: f64 = 60_000.0;
const SAVE_EVERY: Duration = Duration::from_secs(5);
const TIP_EVERY: Duration = Duration::from_secs(1);
const RIPPLE_MS: f64 = 400.0;
const TRAIL: usize = 5;
const TRAIL_STEP_MS: f64 = 35.0;
const RINGS_APART: f32 = 120.0;
const RESULT_FOR: Duration = Duration::from_secs(5);

const RACE: usize = 1;
const SHOW: usize = 2;
const RECORD: usize = 3;
const AUTOSTART: usize = 4;
const FOLDER: usize = 5;
const QUIT: usize = 6;

const PAUSED: &str = "recording-off";
const HIDDEN: &str = "ghost-hidden";

struct Banner {
    _layer: Layer,
    text: String,
    until: Option<Instant>,
}

struct RaceView {
    race: Race,
    rings: Vec<Layer>,
    lit: usize,
    over: Option<Instant>,
}

pub struct App {
    pub tray: Tray,
    pub taskbar_created: u32,
    dir: PathBuf,
    scale: f32,
    has_key: bool,
    started: Instant,
    today: Day,
    samples: Vec<Sample>,
    saved: usize,
    save_failed: bool,
    past: Option<(Day, Vec<Sample>)>,
    recording: bool,
    showing: bool,
    held: [bool; 2],
    ghost: Layer,
    trail: Vec<Layer>,
    ripple: Layer,
    banner: Option<Banner>,
    race: Option<RaceView>,
    next_save: Instant,
    next_tip: Instant,
}

fn local_now() -> (Day, u32) {
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    let day = Day { year: t.wYear, month: t.wMonth as u8, day: t.wDay as u8 };
    let minutes = t.wHour as u32 * 60 + t.wMinute as u32;
    let ms = (minutes * 60 + t.wSecond as u32) * 1000 + t.wMilliseconds as u32;
    (day, ms)
}

fn clock(ms: u32) -> String {
    let minutes = ms / 60_000;
    let hour = minutes / 60;
    let half = if hour < 12 { "AM" } else { "PM" };
    format!("{}:{:02} {half}", (hour + 11) % 12 + 1, minutes % 60)
}

fn on_a_screen(s: &Sample) -> bool {
    let at = POINT { x: s.x as i32, y: s.y as i32 };
    !unsafe { MonitorFromPoint(at, MONITOR_DEFAULTTONULL) }.is_null()
}

impl App {
    pub fn new(hwnd: HWND, scale: f32, has_key: bool) -> App {
        let dir = store::default_dir();
        store::forget_old(&dir);
        let (today, _) = local_now();
        let samples = store::load(&dir, today);
        let ghost = sprite::ghost(scale);
        let mut app = App {
            tray: Tray::new(hwnd, &ghost),
            taskbar_created: unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) },
            scale,
            has_key,
            started: Instant::now(),
            today,
            saved: samples.len(),
            samples,
            save_failed: false,
            past: store::last_day_before(&dir, today),
            recording: !dir.join(PAUSED).exists(),
            showing: !dir.join(HIDDEN).exists(),
            held: [false; 2],
            ghost: Layer::new(&ghost),
            trail: (0..TRAIL).map(|_| Layer::new(&sprite::dot(scale))).collect(),
            ripple: Layer::new(&sprite::ripple(scale)),
            banner: None,
            race: None,
            next_save: Instant::now() + SAVE_EVERY,
            next_tip: Instant::now(),
            dir,
        };
        let hello = app.status();
        app.say(&hello, Some(Duration::from_secs(6)));
        app
    }

    pub fn tick(&mut self) {
        let (day, ms) = local_now();
        if day != self.today {
            self.save();
            self.today = day;
            self.samples = store::load(&self.dir, day);
            self.saved = self.samples.len();
            self.past = store::last_day_before(&self.dir, day);
            store::forget_old(&self.dir);
        }
        let mut at = POINT { x: 0, y: 0 };
        let mouse = (unsafe { GetCursorPos(&mut at) } != 0).then_some(at);
        if let Some(at) = mouse {
            self.record(ms, at);
        }
        let now = Instant::now();
        if now >= self.next_save {
            self.next_save = now + SAVE_EVERY;
            self.save();
        }
        if now >= self.next_tip {
            self.next_tip = now + TIP_EVERY;
            let status = self.status();
            self.tray.tip(&status);
        }
        if self.race.is_some() {
            self.run_race(mouse);
        } else {
            self.haunt(ms);
        }
        if self.banner.as_ref().is_some_and(|b| b.until.is_some_and(|u| now >= u)) {
            self.banner = None;
        }
    }

    fn record(&mut self, t: u32, at: POINT) {
        let mut click = false;
        for (held, key) in self.held.iter_mut().zip([VK_LBUTTON, VK_RBUTTON]) {
            let state = unsafe { GetAsyncKeyState(key as i32) };
            let down = state < 0;
            click |= !*held && (down || state & 1 != 0);
            *held = down;
        }
        let limit = i16::MIN as i32..=i16::MAX as i32;
        if !self.recording || !limit.contains(&at.x) || !limit.contains(&at.y) {
            return;
        }
        let new = Sample { t, x: at.x as i16, y: at.y as i16, click };
        let wanted = self.samples.last().is_none_or(|last| {
            let moved = (last.x, last.y) != (new.x, new.y);
            t >= last.t && (click || moved && t - last.t >= SAMPLE_GAP_MS)
        });
        if wanted {
            self.samples.push(new);
        }
    }

    pub fn save(&mut self) {
        match store::append(&self.dir, self.today, &self.samples[self.saved..]) {
            Ok(()) => {
                self.saved = self.samples.len();
                self.save_failed = false;
            }
            Err(_) => self.save_failed = true,
        }
    }

    fn source(&self, ms: u32) -> (&[Sample], f64) {
        match &self.past {
            Some((_, samples)) => (samples, ms as f64),
            None => (&self.samples, ms as f64 - FIRST_DAY_DELAY_MS),
        }
    }

    fn haunt(&mut self, ms: u32) {
        let (samples, t) = self.source(ms);
        let spot = ghost_at(samples, t).filter(|_| self.showing);
        let Some(spot) = spot else {
            return self.vanish();
        };
        let trail: Vec<_> = (1..=TRAIL)
            .filter_map(|i| position(samples, t - i as f64 * TRAIL_STEP_MS))
            .collect();
        let click = recent_click(samples, t, RIPPLE_MS).copied();
        self.draw_ghost((spot.x, spot.y), spot.alpha);
        for (i, (layer, at)) in self.trail.iter_mut().zip(trail).enumerate() {
            let moving = (at.0 - spot.x).hypot(at.1 - spot.y) > 4.0 * self.scale;
            let fade = 1.0 - (i + 1) as f32 / (TRAIL + 1) as f32;
            layer.center(at.0, at.1, if moving { spot.alpha * fade } else { 0.0 });
        }
        match click {
            Some(c) => {
                let fade = 1.0 - (t - c.t as f64) / RIPPLE_MS;
                self.ripple.center(c.x as f32, c.y as f32, fade as f32);
            }
            None => self.ripple.hide(),
        }
    }

    fn draw_ghost(&mut self, (x, y): (f32, f32), alpha: f32) {
        let tip = (GHOST_TIP.0 * self.scale, GHOST_TIP.1 * self.scale);
        self.ghost.place(x - tip.0, y - tip.1, alpha);
    }

    fn vanish(&mut self) {
        self.ghost.hide();
        self.ripple.hide();
        self.trail.iter_mut().for_each(Layer::hide);
    }

    pub fn toggle_race(&mut self) {
        self.vanish();
        self.banner = None;
        if self.race.take().is_some() {
            return;
        }
        let samples = self.past.as_ref().map_or(&self.samples, |(_, s)| s);
        let course = Course::build(samples, RINGS_APART * self.scale, on_a_screen)
            .or_else(|| Course::build(&self.samples, RINGS_APART * self.scale, on_a_screen));
        let Some(course) = course else {
            let text = "Not enough clicks to race yet. Use your PC for a bit, then try again.";
            return self.say(text, Some(RESULT_FOR));
        };
        let rings = (0..course.rings.len()).map(|i| self.ring(i, i == 0)).collect();
        self.race = Some(RaceView { race: Race::new(course), rings, lit: 0, over: None });
    }

    fn ring(&self, index: usize, lit: bool) -> Layer {
        let mut image = sprite::ring(self.scale, if lit { GOLD } else { PALE });
        let (text, size) = match index {
            0 => ("Start".to_string(), 15.0),
            n => (n.to_string(), 24.0),
        };
        let mask = text_mask(&text, size * self.scale, image.w, image.h);
        sprite::stamp(&mut image, &mask, (1.0, 1.0, 1.0));
        Layer::new(&image)
    }

    fn run_race(&mut self, mouse: Option<POINT>) {
        let Some(mut view) = self.race.take() else {
            return;
        };
        let now = self.started.elapsed().as_millis() as u64;
        if let Some(at) = mouse {
            view.race.update(now, (at.x as f32, at.y as f32), RING_REACH * self.scale);
        }
        let next = view.race.next;
        if view.lit != next {
            view.lit = next;
            if next < view.rings.len() {
                view.rings[next] = self.ring(next, true);
            }
        }
        for (i, (layer, at)) in view.rings.iter_mut().zip(&view.race.course.rings).enumerate().rev() {
            let alpha = match i.checked_sub(next) {
                None => 0.0,
                Some(0) => 1.0,
                Some(1) => 0.75,
                Some(_) => 0.45,
            };
            layer.center(at.0, at.1, alpha);
        }
        self.draw_ghost(view.race.ghost(now), 1.0);

        let who = if self.past.is_some() { "Past you" } else { "Earlier you" };
        match view.race.phase {
            Phase::Ready => self.say("Rest your mouse on Start", None),
            Phase::Countdown { .. } => {
                let left = view.race.seconds_to_go(now).unwrap_or(0).max(1);
                self.say(&format!("Touch the rings in order. {left}"), None);
            }
            Phase::Running { .. } => self.banner = None,
            Phase::Won { ahead_ms } => {
                let text = format!("You beat {} by {:.1} s", who.to_lowercase(), ahead_ms as f32 / 1000.0);
                self.say(&text, None);
            }
            Phase::Lost { rings_left: 1 } => self.say(&format!("{who} won. 1 ring to go"), None),
            Phase::Lost { rings_left } => self.say(&format!("{who} won. {rings_left} rings to go"), None),
        }
        if matches!(view.race.phase, Phase::Won { .. } | Phase::Lost { .. }) {
            let over = *view.over.get_or_insert_with(Instant::now);
            if over.elapsed() >= RESULT_FOR {
                self.banner = None;
                self.vanish();
                return;
            }
        }
        self.race = Some(view);
    }

    fn say(&mut self, text: &str, lasts: Option<Duration>) {
        if self.banner.as_ref().is_some_and(|b| b.text == text) {
            return;
        }
        let height = 20.0 * self.scale;
        let mut image = sprite::pill(text_width(text, height) / self.scale + 56.0, 48.0, self.scale);
        let mask = text_mask(text, height, image.w, image.h);
        sprite::stamp(&mut image, &mask, (1.0, 1.0, 1.0));
        let mut layer = Layer::new(&image);
        let middle = unsafe { GetSystemMetrics(SM_CXSCREEN) } as f32 / 2.0;
        layer.center(middle, 72.0 * self.scale, 1.0);
        let until = lasts.map(|d| Instant::now() + d);
        self.banner = Some(Banner { _layer: layer, text: text.into(), until });
    }

    fn status(&self) -> String {
        if self.save_failed {
            return "Can't save recordings. Is the disk full?".into();
        }
        let (_, ms) = local_now();
        let Some((day, samples)) = &self.past else {
            return match self.recording {
                true => "No yesterday yet, so your ghost is you one minute ago".into(),
                false => "Recording is off".into(),
            };
        };
        let name = day.name_from(self.today);
        let off = if self.recording { "" } else { ". Recording is off" };
        let here = ghost_at(samples, ms as f64).is_some();
        match next_move(samples, ms as f64) {
            _ if here => format!("Your ghost from {name} is here{off}"),
            Some(t) => format!("Your ghost from {name} is back at {}{off}", clock(t)),
            None => format!("Your ghost from {name} is done for today{off}"),
        }
    }

    pub fn menu(&self) -> Vec<Item> {
        let race = match (self.race.is_some(), self.has_key) {
            (true, true) => "Stop the race\tCtrl+Alt+G",
            (true, false) => "Stop the race",
            (false, true) => "Race your ghost\tCtrl+Alt+G",
            (false, false) => "Race your ghost",
        };
        let item = |id, text, ticked| Item { id, text, ticked };
        vec![
            item(RACE, race, false),
            item(SHOW, "Show the ghost", self.showing),
            item(RECORD, "Record my mouse", self.recording),
            item(AUTOSTART, "Start with Windows", shell::starts_with_windows()),
            item(FOLDER, "Open recordings folder", false),
            item(QUIT, "Quit", false),
        ]
    }

    pub fn pick(&mut self, id: usize) -> bool {
        match id {
            RACE => self.toggle_race(),
            SHOW => {
                self.showing = !self.showing;
                self.remember(HIDDEN, !self.showing);
            }
            RECORD => {
                self.recording = !self.recording;
                self.remember(PAUSED, !self.recording);
            }
            AUTOSTART => shell::start_with_windows(!shell::starts_with_windows()),
            FOLDER => shell::open_folder(&self.dir),
            _ => {}
        }
        id == QUIT
    }

    fn remember(&self, name: &str, set: bool) {
        let path = self.dir.join(name);
        let _ = std::fs::create_dir_all(&self.dir);
        let _ = if set { std::fs::write(path, "") } else { std::fs::remove_file(path) };
    }
}
