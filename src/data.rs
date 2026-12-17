use chrono::{Datelike, Duration, Local, NaiveDate};

/// Les 5 niveaux d'intensité d'une case (case vide + 4 quartiles).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    None,
    First,
    Second,
    Third,
    Fourth,
}

#[derive(Debug, Clone)]
pub struct Day {
    pub date: NaiveDate,
    pub count: u32,
    pub level: Level,
}

/// Semaines dans l'ordre chronologique; chaque semaine va du dimanche au samedi.
/// La dernière semaine peut être incomplète (elle s'arrête à aujourd'hui).
#[derive(Debug, Clone)]
pub struct Calendar {
    pub weeks: Vec<Vec<Day>>,
}

impl Calendar {
    pub fn today(&self) -> Option<&Day> {
        self.weeks.last().and_then(|w| w.last())
    }
}

/// Calendrier factice et déterministe, pour développer l'affichage sans réseau.
pub fn demo_calendar(weeks: usize) -> Calendar {
    let today = Local::now().date_naive();
    let days_since_sunday = today.weekday().num_days_from_sunday() as i64;
    let first_sunday = today - Duration::days(days_since_sunday + 7 * (weeks as i64 - 1));

    let mut seed: u32 = 7;
    let mut next = || {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) % 100
    };

    let mut out = Vec::with_capacity(weeks);
    let mut date = first_sunday;
    for _ in 0..weeks {
        let mut week = Vec::with_capacity(7);
        for _ in 0..7 {
            if date > today {
                break;
            }
            let (count, level) = match next() {
                0..=61 => (0, Level::None),
                62..=77 => (1, Level::First),
                78..=88 => (3, Level::Second),
                89..=95 => (6, Level::Third),
                _ => (11, Level::Fourth),
            };
            week.push(Day { date, count, level });
            date += Duration::days(1);
        }
        out.push(week);
    }
    Calendar { weeks: out }
}
