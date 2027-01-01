//! `oracle <all | part> <rounds> <seed>`: see docs/design/04-proof.md.
mod counts;
mod duration;
mod epoch;
mod formatted;
mod inputs;
mod report;
mod rest;
mod text;

use inputs::Random;
use report::Report;

/// Both crates under the names `o` (ours) and `h` (hifitime), for code that is written once.
#[macro_export]
macro_rules! both {
    ($report:expr, $what:expr, $input:expr, |$lib:ident| $body:expr) => {
        $report.same(
            $what,
            &$input,
            || {
                #[allow(unused_imports)]
                use leaptick as $lib;
                $body
            },
            || {
                #[allow(unused_imports)]
                use hifitime as $lib;
                $body
            },
        )
    };
}

/// The same for a body that reads text: see `Report::same_reading`.
#[macro_export]
macro_rules! reading {
    ($report:expr, $what:expr, $input:expr, |$lib:ident| $body:expr) => {
        $report.same_reading(
            $what,
            &$input,
            || {
                use leaptick as $lib;
                $body.map_err(|error| format!("{error} {error:?}"))
            },
            || {
                use hifitime as $lib;
                $body.map_err(|error| format!("{error} {error:?}"))
            },
        )
    };
}

type Part = (&'static str, fn(&mut Random, &mut Report));

const PARTS: [Part; 6] = [
    ("duration", duration::round),
    ("epoch", epoch::round),
    ("counts", counts::round),
    ("text", text::round),
    ("formatted", formatted::round),
    ("rest", rest::round),
];

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [part, rounds, seed] = arguments.as_slice() else {
        panic!("oracle <all | part> <rounds> <seed>")
    };
    let rounds: u64 = rounds.parse().expect("rounds");
    let mut random = Random::new(seed.parse().expect("seed"));
    let mut report = Report::default();
    // Panics of the two libraries are results; one of this program is not.
    std::panic::set_hook(Box::new(|panic| {
        if panic.location().is_some_and(|at| at.file().starts_with("src/")) {
            eprintln!("{panic}");
        }
    }));
    for (name, round) in PARTS.iter().filter(|(name, _)| part == "all" || part == name) {
        for _ in 0..rounds {
            round(&mut random, &mut report);
        }
        println!("{name}: {rounds} rounds");
    }
    std::process::exit(i32::from(!report.finish()));
}
