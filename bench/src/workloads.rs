//! The workloads, written once and compiled for each library: `$lib` is leaptick or hifitime.

/// Items of every workload.
pub const ITEMS: usize = 4_096;

/// What a workload gives its caller: `run` handles every item once, `same` describes the results.
pub struct Task {
    pub run: Box<dyn FnMut()>,
    pub results: Vec<String>,
}

macro_rules! library {
    ($module:ident, $lib:ident) => {
        pub mod $module {
            use std::hint::black_box;
            use std::str::FromStr;

            use $lib::efmt::{consts, Format, Formatter};
            use $lib::{Duration, Epoch, TimeScale, TimeSeries, Unit};

            use super::Task;
            use crate::inputs::{self, Date};

            type At = (i128, u8);

            fn epoch((count, scale): At) -> Epoch {
                Epoch::from_duration(
                    Duration::from_total_nanoseconds(count),
                    TimeScale::from(scale),
                )
            }

            fn built((date, scale): Date) -> Epoch {
                let (y, m, d, h, min, s, ns) = date;
                Epoch::maybe_from_gregorian(y, m, d, h, min, s, ns, TimeScale::from(scale)).unwrap()
            }

            fn show(epoch: Epoch) -> String {
                format!("{:?} {}", epoch.duration.to_parts(), epoch.time_scale)
            }

            /// Times `run`; `describe` turns its result into what both libraries must agree on.
            fn task<I: 'static, O>(
                items: Vec<I>,
                run: impl Fn(&I) -> O + 'static,
                describe: impl Fn(O) -> String,
            ) -> Option<Task> {
                let results = items.iter().map(|item| describe(run(item))).collect();
                let run = Box::new(move || {
                    for item in &items {
                        black_box(run(black_box(item)));
                    }
                });
                Some(Task { run, results })
            }

            /// Text goes into a `String` that is used again, as a program would write a file.
            fn written<I: 'static, T: std::fmt::Display>(
                items: Vec<I>,
                make: impl Fn(&I) -> T + 'static,
            ) -> Option<Task> {
                use std::fmt::Write;
                let results = items.iter().map(|item| make(item).to_string()).collect();
                let mut line = String::with_capacity(128);
                let run = Box::new(move || {
                    for item in &items {
                        line.clear();
                        write!(line, "{}", make(black_box(item))).unwrap();
                        black_box(&line);
                    }
                });
                Some(Task { run, results })
            }

            fn epochs(scale: u8) -> Vec<Epoch> {
                inputs::moments(scale).into_iter().map(epoch).collect()
            }

            fn pairs(left: u8, right: u8) -> Vec<(Epoch, Epoch)> {
                let right = inputs::moments(right).into_iter().rev().map(epoch);
                epochs(left).into_iter().zip(right).collect()
            }

            pub fn find(name: &str) -> Option<Task> {
                let bits = |number: f64| format!("{:016x}", number.to_bits());
                let same = |duration: Duration| format!("{:?}", duration.to_parts());
                let (tai, tt, utc, gpst) = (0, 1, 4, 5);
                match name {
                    // From published files.
                    "real-ephemeris-read" => {
                        task(inputs::ephemeris(), |text| Epoch::from_str(text).unwrap(), show)
                    }
                    "real-ephemeris-to-et" => {
                        // The last bit depends on the sine: hifitime takes the one of the platform.
                        let micro = |seconds: f64| format!("{seconds:.5}");
                        task(
                            inputs::ephemeris(),
                            |text| Epoch::from_str(text).unwrap().to_et_seconds(),
                            micro,
                        )
                    }
                    "real-ephemeris-write" => written(
                        inputs::ephemeris()
                            .into_iter()
                            .map(|text| Epoch::from_str(text).unwrap())
                            .collect(),
                        |epoch| Formatter::new(*epoch, consts::ISO8601_STD),
                    ),
                    "real-navigation-to-gps-week" => task(
                        inputs::navigation(),
                        |date| built(*date).to_time_scale(TimeScale::GPST).to_time_of_week(),
                        |week| format!("{week:?}"),
                    ),
                    "real-navigation-to-utc-text" => written(inputs::navigation(), |date| {
                        built(*date).to_time_scale(TimeScale::UTC)
                    }),
                    "real-clocks-build" => task(inputs::clocks(), |date| built(*date), show),

                    // Calendar.
                    "date-to-epoch" => task(inputs::dates(utc), |date| built(*date), show),
                    "epoch-to-date" => {
                        task(epochs(utc), Epoch::to_gregorian_utc, |date| format!("{date:?}"))
                    }
                    "gps-epoch-to-utc-date" => {
                        task(epochs(gpst), Epoch::to_gregorian_utc, |date| format!("{date:?}"))
                    }
                    "day-of-year" => task(epochs(utc), Epoch::day_of_year, bits),

                    // Text.
                    "write" => written(epochs(utc), |epoch| *epoch),
                    "write-rfc3339" => task(epochs(utc), Epoch::to_rfc3339, |text| text),
                    "write-format" => {
                        written(epochs(utc), |epoch| Formatter::new(*epoch, consts::RFC2822))
                    }
                    "read" => task(
                        epochs(tai).iter().map(ToString::to_string).collect(),
                        |text: &String| Epoch::from_str(text).unwrap(),
                        show,
                    ),
                    "read-rfc3339" => task(
                        epochs(utc).iter().map(Epoch::to_rfc3339).collect(),
                        |text: &String| Epoch::from_str(text).unwrap(),
                        show,
                    ),
                    "read-format" => {
                        let format = Format::from_str("%d %B %Y %H:%M:%S").unwrap();
                        let texts =
                            epochs(utc).into_iter().map(|e| Formatter::new(e, format).to_string());
                        task(
                            texts.collect(),
                            move |text: &String| Epoch::from_str_with_format(text, format).unwrap(),
                            show,
                        )
                    }
                    "write-duration" => written(
                        pairs(utc, utc).into_iter().map(|(a, b)| a - b).collect(),
                        |duration: &Duration| *duration,
                    ),

                    // Scales.
                    "utc-to-tai" => task(epochs(utc), Epoch::to_tai_duration, same),
                    "gpst-to-utc" => task(epochs(gpst), Epoch::to_utc_duration, same),
                    "utc-to-gpst" => task(epochs(utc), |e| e.to_time_scale(TimeScale::GPST), show),
                    "utc-to-unix" => task(epochs(utc), Epoch::to_unix_seconds, bits),
                    "utc-to-tdb" => {
                        task(epochs(utc), Epoch::to_tdb_seconds, |seconds| format!("{seconds:.5}"))
                    }
                    "et-to-utc" => task(
                        inputs::moments(utc)
                            .into_iter()
                            .map(|at| epoch(at).to_time_scale(TimeScale::ET))
                            .collect(),
                        |e: &Epoch| e.to_time_scale(TimeScale::UTC),
                        |e| ((e.duration.total_nanoseconds() + 500) / 1_000).to_string(),
                    ),
                    "compare-utc-tt" => {
                        task(pairs(utc, tt), |(a, b)| a < b, |less| less.to_string())
                    }
                    "subtract-utc-tt" => task(pairs(utc, tt), |(a, b)| *a - *b, same),

                    "series" => {
                        let start = epochs(gpst)[0];
                        let length = Unit::Second * (30 * super::ITEMS as i64);
                        let series =
                            TimeSeries::exclusive(start, start + length, Unit::Second * 30);
                        let results = series.clone().map(show).collect();
                        let run = Box::new(move || {
                            for epoch in black_box(&series).clone() {
                                black_box(epoch);
                            }
                        });
                        Some(Task { run, results })
                    }

                    // Arithmetic on one scale: a few additions, where there is little to gain.
                    "add" => task(epochs(utc), |e| *e + Unit::Second * 30, show),
                    "compare" => task(pairs(utc, utc), |(a, b)| a < b, |less| less.to_string()),
                    "subtract" => task(pairs(utc, utc), |(a, b)| *a - *b, same),
                    "to-seconds" => task(epochs(tai), Epoch::to_tai_seconds, bits),
                    "from-seconds" => task(
                        epochs(tai).iter().map(Epoch::to_tai_seconds).collect(),
                        |seconds: &f64| Epoch::from_tai_seconds(*seconds),
                        show,
                    ),
                    "round" => task(epochs(utc), |e| e.round(Unit::Minute * 1), show),
                    "gps-week" => {
                        task(epochs(gpst), Epoch::to_time_of_week, |week| format!("{week:?}"))
                    }
                    "weekday" => task(epochs(utc), Epoch::weekday_utc, |day| day.to_string()),
                    _ => None,
                }
            }
        }
    };
}

library!(ours, leaptick);
library!(theirs, hifitime);
