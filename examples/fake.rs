use ghost::screens::Screen;
use ghost::store::{append, encode_sample, encode_screens, Day};
use ghost::track::Sample;

struct Dice(u32);

impl Dice {
    fn roll(&mut self, from: i32, to: i32) -> i32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        from + (self.0 % (to - from + 1) as u32) as i32
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dir, day, from, minutes, w, h] = &args[..] else {
        panic!("fake <folder> <date> <start in ms since midnight> <minutes> <width> <height>");
    };
    let day = Day::parse(day).expect("a date like 2026-12-23");
    let number = |s: &String| s.parse::<i32>().expect("a number");
    let (from, minutes, w, h) = (number(from), number(minutes), number(w), number(h));
    let mut dice = Dice(day.day as u32 * 7919 + 17);
    let screen = Screen {
        x: 0,
        y: 0,
        w,
        h,
        scale: 1.0,
    };
    let mut bytes = encode_screens(from as u32, &[screen]);
    let (mut t, end) = (from, (from + minutes * 60_000).min(86_399_000));
    let (mut x, mut y) = (w / 3, h / 2);
    while t < end {
        let far = dice.roll(0, 9) < 4;
        let (nx, ny) = if far {
            (dice.roll(w / 16, w - w / 16), dice.roll(h / 8, h - h / 8))
        } else {
            let near = |v: i32, size: i32, d: i32| (v + d).clamp(size / 16, size - size / 16);
            (
                near(x, w, dice.roll(-w / 6, w / 6)),
                near(y, h, dice.roll(-h / 6, h / 6)),
            )
        };
        let distance = ((nx - x) as f32).hypot((ny - y) as f32);
        let steps = 6 + (distance / 70.0) as i32 + dice.roll(0, 5);
        let bend = dice.roll(-20, 20) as f32 / 100.0;
        for i in 1..=steps {
            let f = i as f32 / steps as f32;
            let f = f * f * (3.0 - 2.0 * f);
            let side = (f * std::f32::consts::PI).sin() * bend;
            let sample = Sample {
                t: t as u32,
                x: (x as f32 + (nx - x) as f32 * f - (ny - y) as f32 * side)
                    .clamp(0.0, w as f32 - 1.0) as i16,
                y: (y as f32 + (ny - y) as f32 * f + (nx - x) as f32 * side)
                    .clamp(0.0, h as f32 - 1.0) as i16,
                click: i == steps,
            };
            bytes.extend(encode_sample(&sample));
            t += 32;
        }
        (x, y) = (nx, ny);
        t += if dice.roll(0, 9) < 8 {
            dice.roll(80, 700)
        } else {
            dice.roll(1500, 6000)
        };
    }
    append(dir.as_ref(), day, &bytes).expect("a folder to write to");
}
