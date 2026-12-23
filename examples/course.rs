use ghost::race::Course;
use ghost::store::{days_before, Day};

fn main() {
    let dir = std::env::args().nth(1).expect("recordings folder");
    let today = Day {
        year: 9999,
        month: 1,
        day: 1,
    };
    let past = days_before(dir.as_ref(), today, &[]);
    let samples = &past.first().expect("a recording").1;
    let course = Course::build(samples, 120.0, |_| true).expect("enough clicks");
    for (x, y) in course.rings {
        println!("{x} {y}");
    }
}
