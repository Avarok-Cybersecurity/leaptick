//! `leaptick-bench list` prints the workloads, `leaptick-bench <workload> <library>` one JSON line
//! with the time per item in this process, and `leaptick-bench <workload> same` fails unless both
//! libraries give the same results. See docs/design/05-bench.md.
#![forbid(unsafe_code)]

mod inputs;
mod names;
mod workloads;

use std::time::{Duration, Instant};

use names::NAMES;
use workloads::{ours, theirs, Task, ITEMS};

/// The manifest of the library as it was built: its version is the one that is measured.
const MANIFEST: &str = include_str!("../../Cargo.toml");
const SAMPLES: usize = 51;
/// A sample takes about this long, far above the resolution of the clock.
const SAMPLE: Duration = Duration::from_millis(4);

fn time(task: &mut Task, rounds: u32) -> Duration {
    let start = Instant::now();
    (0..rounds).for_each(|_| (task.run)());
    start.elapsed()
}

/// Nanoseconds per item: the median of the samples, after as much time to warm up.
fn measure(mut task: Task) -> f64 {
    let mut rounds = 1;
    while time(&mut task, rounds) < SAMPLE {
        rounds *= 2;
    }
    time(&mut task, rounds * SAMPLES as u32 / 4);
    let mut samples: Vec<Duration> = (0..SAMPLES).map(|_| time(&mut task, rounds)).collect();
    samples.sort();
    samples[SAMPLES / 2].as_secs_f64() * 1e9 / f64::from(rounds) / ITEMS as f64
}

fn compare(name: &str) {
    let [a, b] = [ours::find(name), theirs::find(name)].map(|task| task.expect(name).results);
    if let Some((index, (a, b))) = a.iter().zip(&b).enumerate().find(|(_, (a, b))| a != b) {
        panic!("{name} differs in item {index}: {a} and {b}");
    }
    println!("{name}: the same {} results, e.g. {}", a.len(), a[ITEMS / 2]);
}

fn version() -> &'static str {
    let line =
        MANIFEST.lines().find_map(|line| line.strip_prefix("version = ")).expect("a version");
    line.trim_matches('"')
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let (name, library, version, task) = match arguments[..] {
        ["list"] => return NAMES.iter().for_each(|name| println!("{name}")),
        [name, "same"] => return compare(name),
        [name, library @ "leaptick"] => (name, library, version(), ours::find(name)),
        [name, library @ "hifitime"] => (name, library, "4.3.3", theirs::find(name)),
        _ => panic!("usage: leaptick-bench list | <workload> leaptick | hifitime | same"),
    };
    let ns = measure(task.expect("a workload"));
    println!(
        "{{\"workload\":\"{name}\",\"library\":\"{library}\",\"version\":\"{version}\",\
         \"ns\":{ns:.3},\"items\":{ITEMS},\"samples\":{SAMPLES}}}"
    );
}
