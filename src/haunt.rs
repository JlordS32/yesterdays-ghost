use crate::settings::Haunt;
use crate::store::Day;
use crate::track::{active_near, ghost_at, next_move, Sample};

pub const MINUTE_MS: f64 = 60_000.0;
const NEARBY_MS: f64 = 5.0 * MINUTE_MS;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Past(usize),
    Today,
}

pub type Past = [(Day, Vec<Sample>)];

pub fn choose(haunt: Haunt, past: &Past, ms: f64) -> Vec<Source> {
    let mut near = (0..past.len())
        .filter(|&i| active_near(&past[i].1, ms, NEARBY_MS))
        .map(Source::Past);
    let picked: Vec<Source> = match haunt {
        Haunt::Latest => near.next().into_iter().collect(),
        Haunt::Minute => Vec::new(),
        Haunt::Week => near.collect(),
    };
    if picked.is_empty() {
        vec![Source::Today]
    } else {
        picked
    }
}

pub fn clock(ms: u32) -> String {
    let minutes = ms / 60_000;
    let hour = minutes / 60;
    let half = if hour < 12 { "AM" } else { "PM" };
    format!("{}:{:02} {half}", (hour + 11) % 12 + 1, minutes % 60)
}

pub fn describe(sources: &[Source], past: &Past, today: Day, ms: f64) -> String {
    match sources {
        [Source::Past(i)] => {
            let (day, samples) = &past[*i];
            let name = day.name_from(today);
            match next_move(samples, ms) {
                Some(t) if ghost_at(samples, ms).is_none() => {
                    format!("Your ghost is you from {name}, resting until {}", clock(t))
                }
                _ => format!("Your ghost is you from {name}"),
            }
        }
        [Source::Today] | [] => "Your ghost is you, one minute ago".into(),
        many => format!("Haunted by {} of your past days", many.len()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: u32 = 3_600_000;

    fn day(day: u8, hours: &[u32]) -> (Day, Vec<Sample>) {
        let at = |h: &u32| Sample {
            t: h * HOUR,
            x: 0,
            y: 0,
            click: false,
        };
        (
            Day {
                year: 2026,
                month: 12,
                day,
            },
            hours.iter().map(at).collect(),
        )
    }

    #[test]
    fn falls_back_to_a_day_with_something_to_show_and_then_to_today() {
        let past = [day(22, &[16]), day(21, &[9, 16])];
        let at = |h: u32| choose(Haunt::Latest, &past, (h * HOUR) as f64);
        assert_eq!(at(16), [Source::Past(0)]);
        assert_eq!(at(9), [Source::Past(1)]);
        assert_eq!(at(12), [Source::Today]);
        assert_eq!(
            choose(Haunt::Minute, &past, (16 * HOUR) as f64),
            [Source::Today]
        );
        assert_eq!(choose(Haunt::Week, &past, (16 * HOUR) as f64).len(), 2);
    }

    #[test]
    fn says_who_is_here() {
        let past = [day(22, &[16]), day(21, &[16])];
        let today = Day {
            year: 2026,
            month: 12,
            day: 23,
        };
        let say = |s: &[Source], ms| describe(s, &past, today, ms);
        let four = (16 * HOUR) as f64;
        assert_eq!(
            say(&[Source::Past(0)], four),
            "Your ghost is you from yesterday"
        );
        assert_eq!(
            say(&[Source::Past(1)], four - MINUTE_MS),
            "Your ghost is you from Monday, resting until 4:00 PM"
        );
        assert_eq!(
            say(&[Source::Past(0), Source::Past(1)], four),
            "Haunted by 2 of your past days"
        );
        assert_eq!(clock(0), "12:00 AM");
        assert_eq!(clock(12 * HOUR + 5 * 60_000), "12:05 PM");
    }
}
