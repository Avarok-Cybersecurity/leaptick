//! Series, polynomials, UT1, and the files with leap seconds and earth orientation.
use crate::duration::mutate;
use crate::epoch::at;
use crate::inputs::Random;
use crate::report::Report;
use crate::{both, epoch, parts};

pub fn round(random: &mut Random, report: &mut Report) {
    series(random, report);
    polynomial(random, report);
    files(random, report);
    if random.one_in(16) {
        names(random, report);
    }
}

fn series(random: &mut Random, report: &mut Report) {
    let start = at(random);
    let (step, steps, over) = (random.nanoseconds(), random.below(12), random.below(3));
    let length = if random.one_in(2) {
        step * i128::from(steps) + i128::from(over)
    } else {
        random.nanoseconds()
    };
    let (calls, inclusive) = (random.bits(), random.one_in(2));
    both!(report, "series", (start, length, step, calls, inclusive), |x| {
        let start = epoch!(x, start);
        let end = start + x::Duration::from_total_nanoseconds(length);
        let step = x::Duration::from_total_nanoseconds(step);
        let mut series = if inclusive {
            x::TimeSeries::inclusive(start, end, step)
        } else {
            x::TimeSeries::exclusive(start, end, step)
        };
        let elements: Vec<_> = (0..8)
            .map(|call| if calls >> call & 1 == 0 { series.next() } else { series.next_back() })
            .map(|epoch| epoch.map(|epoch| parts!(epoch)))
            .collect();
        (
            elements,
            parts!(series.first_epoch()),
            parts!(series.last_epoch()),
            series.len(),
            format!("{series}"),
        )
    });
}

fn polynomial(random: &mut Random, report: &mut Report) {
    let (a, b) = (at(random), at(random));
    let parts = [0; 3].map(|_| random.nanoseconds() >> random.below(90));
    let (target, forward) = (random.below(13) as u8, random.one_in(2));
    both!(report, "polynomial", (a, b, parts, target, forward), |x| {
        let [constant, rate, accel] = parts.map(x::Duration::from_total_nanoseconds);
        let polynomial = x::Polynomial { constant, rate, accel };
        let (from, reference) = (epoch!(x, a), epoch!(x, b));
        let moved =
            from.precise_timescale_conversion(forward, reference, polynomial, target.into());
        (
            polynomial.to_string(),
            polynomial.correction_duration(from - reference).to_parts(),
            moved.map(|epoch| parts!(epoch)).map_err(|error| error.to_string()),
        )
    });
}

fn files(random: &mut Random, report: &mut Report) {
    let lines: Vec<String> = (0..random.below(6))
        .map(|_| {
            let line = match random.below(8) {
                0 => "# comment".into(),
                1 => String::new(),
                2 => format!("{} 10.5", random.below(1 << 33)),
                _ => format!("{}\t{} # x", random.below(1 << 33), random.below(300)),
            };
            mutate(random, line)
        })
        .collect();
    let list = lines.join(random.pick(&["\n", "\r\n"]));
    let when = at(random);
    both!(report, "leap seconds from a file", (&list, when), |x| {
        x::leap_seconds::LeapSecondsFile::from_content(list.clone())
            .map(|file| {
                let offset = epoch!(x, when).leap_seconds_with(true, file.clone());
                (format!("{:?}", file.rev().collect::<Vec<_>>()), offset)
            })
            .map_err(|error| format!("{error} {error:?}"))
    });
    let mut table = String::from("x\nEOP2=\n");
    for _ in 0..random.below(6) {
        let day = 41_317 + random.below(20_000);
        let row = format!(" {day}.00, 1.0, -2, {}.{}, 0", random.below(60_000), random.below(999));
        table += &(mutate(random, row) + "\n");
    }
    table += random.pick(&["$END\nafter", "", "$END"]);
    both!(report, "UT1 from a file", (&table, when), |x| {
        x::ut1::Ut1Provider::from_eop_data(table.clone())
            .map(|provider| {
                let e = epoch!(x, when);
                (
                    e.ut1_offset(&provider).map(|offset| offset.to_parts()),
                    parts!(e.to_ut1(&provider)),
                    e.to_ut1_duration(&provider).to_parts(),
                    parts!(x::Epoch::from_ut1_duration(e.duration, &provider)),
                    format!("{provider:?}").contains("nan"),
                )
            })
            .map_err(|error| error.to_string())
    });
}

fn names(random: &mut Random, report: &mut Report) {
    let (code, value) = (random.below(256) as u8, random.float());
    both!(report, "numbers of names, and frequencies", (code, value), |x| {
        use x::{Freq, Frequencies, MonthName, TimeScale, Unit, Weekday};
        let scale = TimeScale::from(code);
        let day = Weekday::from(code);
        (
            format!("{:?} {scale:?} {day:?}", Unit::from(code)),
            format!("{:?} {:?}", MonthName::from(code), Weekday::from(code as i8)),
            (scale.is_gnss(), parts!(scale.reference_epoch())),
            format!("{}", serde_json::to_string(&(scale, day)).unwrap()),
            [value.GHz(), value.MHz(), value.kHz(), value.Hz(), Freq::GigaHertz * value]
                .map(|d| d.to_parts()),
        )
    });
}
