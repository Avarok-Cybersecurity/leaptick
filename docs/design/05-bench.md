# Benchmarks

`bench/` is a program that runs one workload with one library in one process:

```sh
cd bench
cargo run --release -- list
cargo run --release -- real-navigation-to-gps-week leaptick
cargo run --release -- real-navigation-to-gps-week same
```

Each workload is a list of 4,096 different items. A sample goes over the list until 4 ms have passed, and the result is the
median of 51 samples after a warm-up, divided by the number of items. The workloads are written once, in a macro that is compiled
for each library, so both get the same calls. `same` compares all 4,096 results and fails on a difference. Results of TDB and ET are
compared to 10 µs and 1 µs, because hifitime's last bit depends on the platform.

`scripts/bench/drive.mjs` checks `same` for every workload, then runs every combination in five fresh processes, in
random order, waits while the machine is busy and records the load on every line. Published numbers come from the workflow
`Benchmarks`, which runs on a machine of GitHub that anyone can use. `scripts/bench-charts.mjs` writes the tables and charts in the
README from the raw lines, and CI fails if they do not match.

| Workload | What is timed, per item |
|---|---|
| `real-ephemeris-read` | a state line's time of NASA's space station ephemeris, as text, to an epoch |
| `real-ephemeris-to-et` | the same, and then to ET seconds, which is what a planetary ephemeris is asked with |
| `real-ephemeris-write` | the epoch to text in the format of such a file |
| `real-navigation-to-gps-week` | the clock time of a broadcast navigation record, in the time of its satellite system, to an epoch, to GPS time, to week and nanoseconds |
| `real-navigation-to-utc-text` | the same record to UTC, written as text |
| `real-clocks-build` | the time of a satellite clock record to an epoch in GPS time |
| the other names | one call each, for moments spread over 1980 to 2035: a third in whole seconds, a third in milliseconds, a third in nanoseconds |

What the real files are, and where they come from, is in [`bench/inputs/README.md`](../../bench/inputs/README.md). Text is written into one
`String` that is used again, except for functions that return a new `String`.
