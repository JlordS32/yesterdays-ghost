use ghost::race::Course;
use ghost::store::{last_day_before, Day};

fn main() {
    let dir = std::env::args().nth(1).expect("recordings folder");
    let today = Day { year: 9999, month: 1, day: 1 };
    let (_, samples) = last_day_before(dir.as_ref(), today).expect("a recording");
    let course = Course::build(&samples, 120.0, |_| true).expect("enough clicks");
    for (x, y) in course.rings {
        println!("{x} {y}");
    }
}
