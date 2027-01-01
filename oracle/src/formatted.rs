//! Reading text with a format, and formats as constants.
use crate::duration::mutate;
use crate::inputs::Random;
use crate::report::Report;
use crate::text::format_text;
use crate::{parts, reading};

const SCALES: [&str; 7] = ["UTC", "TAI", "GPST", "ET", "TT", "BDT", "XX"];

pub fn round(random: &mut Random, report: &mut Report) {
    let format = format_text(random);
    let written = value_text(random, &format);
    let text = mutate(random, written);
    let text = if random.one_in(3) { mutate(random, text) } else { text };
    read(random, report, &text, &format);
}

fn read(random: &mut Random, report: &mut Report, text: &str, format: &str) {
    reading!(report, "epoch from text in a format", (text, format), |x| {
        x::Epoch::from_format_str(text, format).map(|epoch| parts!(epoch))
    });
    let constant = random.below(9);
    reading!(report, "epoch from text in a named format", (text, constant), |x| {
        use x::efmt::consts::*;
        let format = match constant {
            0 => ISO8601,
            1 => ISO8601_FLEX,
            2 => ISO8601_STD,
            3 => ISO8601_DATE,
            4 => ISO8601_ORDINAL,
            5 => RFC3339,
            6 => RFC3339_FLEX,
            7 => RFC2822,
            _ => RFC2822_LONG,
        };
        x::Epoch::from_str_with_format(text, format).map(|epoch| parts!(epoch))
    });
}

/// A text that mostly follows the format.
fn value_text(random: &mut Random, format: &str) -> String {
    let mut text = String::new();
    for piece in format.split('%').filter(|piece| !piece.is_empty()) {
        let mut characters = piece.chars();
        let letter = characters.next().unwrap();
        let value = match letter {
            'Y' => format!("{:04}", 1_850 + random.below(400)),
            'm' => format!("{:02}", 1 + random.below(12)),
            'd' => format!("{:02}", 1 + random.below(29)),
            'H' => format!("{:02}", random.below(24)),
            'y' | 'M' | 'S' => format!("{:02}", random.below(61)),
            'j' => format!("{:03}", 1 + random.below(367)),
            'J' | 'w' => random.below(9).to_string(),
            'f' => (random.bits() >> random.below(64)).to_string(),
            'a' | 'A' => random.pick(&["Mon", "Tuesday", "Wed", "Sunday", "Fri"]).to_string(),
            'b' | 'B' => random.pick(&["Jan", "February", "Mar", "May", "Dec"]).to_string(),
            'T' => random.pick(&SCALES).to_string(),
            'z' => random.pick(&["+01:00", "-05:30", "Z", "+02", "-0100", "+23:59"]).to_string(),
            _ => "x".into(),
        };
        text.push_str(&value);
        text.extend(characters.filter(|character| *character != '?').take(2));
    }
    text
}
