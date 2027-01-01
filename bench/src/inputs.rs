//! The inputs, as plain numbers and text that both libraries read.
use crate::workloads::ITEMS;

/// Year, month, day, hour, minute, second, nanosecond, and the number of the time scale.
pub type Date = ((i32, u8, u8, u8, u8, u8, u32), u8);

const EPHEMERIS: &str = include_str!("../inputs/iss-ephemeris.txt");
const NAVIGATION: &str = include_str!("../inputs/navigation.txt");
const CLOCKS: &str = include_str!("../inputs/clocks.txt");

pub fn ephemeris() -> Vec<&'static str> {
    full(EPHEMERIS.lines().collect())
}

fn full<T>(items: Vec<T>) -> Vec<T> {
    assert_eq!(items.len(), ITEMS);
    items
}

/// `G01 2024 02 14 18 30 00`: the letter is the satellite system, which has its own clock.
pub fn navigation() -> Vec<Date> {
    let read = |line: &str| {
        let scale = match &line[..1] {
            "R" => 4,
            "E" => 6,
            "C" => 7,
            "J" => 8,
            "I" => 13,
            _ => 5,
        };
        date(&line[4..], scale)
    };
    full(NAVIGATION.lines().map(read).collect())
}

/// `G24  2024 02 04 00 55  0.000000`, in GPS time.
pub fn clocks() -> Vec<Date> {
    full(CLOCKS.lines().map(|line| date(&line[5..], 5)).collect())
}

fn date(text: &str, scale: u8) -> Date {
    let parts: Vec<&str> = text.split_whitespace().collect();
    let [year, month, day, hour, minute, second] = parts[..] else { panic!("{text}") };
    let n = |text: &str| text.parse::<u8>().unwrap();
    let second = second.parse::<f64>().unwrap() as u8;
    ((year.parse().unwrap(), n(month), n(day), n(hour), n(minute), second, 0), scale)
}

/// Nanoseconds since the zero of a scale, spread over 1980 to 2035: a third each in whole seconds,
/// milliseconds and nanoseconds.
pub fn moments(scale: u8) -> Vec<(i128, u8)> {
    const ZEROS: [i128; 9] = [
        0,
        0,
        3_155_716_800,
        3_155_716_800,
        0,
        2_524_953_600,
        3_144_268_800,
        3_345_062_400,
        2_524_953_600,
    ];
    let zero = ZEROS[usize::from(scale)];
    let (start, end) = (2_524_953_600_i128, 4_260_211_200_i128);
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        i128::from(state >> 1)
    };
    let fraction = |kind: usize, random: i128| match kind % 3 {
        0 => 0,
        1 => random % 1_000 * 1_000_000,
        _ => random % 1_000_000_000,
    };
    (0..ITEMS)
        .map(|index| {
            let seconds = start + next() % (end - start) - zero;
            (seconds * 1_000_000_000 + fraction(index, next()), scale)
        })
        .collect()
}

/// The same moments as dates.
pub fn dates(scale: u8) -> Vec<Date> {
    let at = |(count, scale): (i128, u8)| {
        let epoch = leaptick::Epoch::from_duration(
            leaptick::Duration::from_total_nanoseconds(count),
            leaptick::TimeScale::from(scale),
        );
        (epoch.to_gregorian(epoch.time_scale), scale)
    };
    moments(scale).into_iter().map(at).collect()
}
