//! Golden cases of docs/spec/02-duration.md and 02b-duration-parse.md.
mod common;
use common::*;
use leaptick::Duration;

fn run(row: &[String]) -> String {
    let [op, a, b, ..] = row else { panic!("{row:?}") };
    let d = || duration(a);
    let e = || duration(b);
    match op.as_str() {
        "neg" => show(-d()),
        "abs" => show(d().abs()),
        "signum" => d().signum().to_string(),
        "isneg" => d().is_negative().to_string(),
        "total" => d().total_nanoseconds().to_string(),
        "trunc" => d().truncated_nanoseconds().to_string(),
        "trytrunc" => format!("{:?}", d().try_truncated_nanoseconds()),
        "tosec" => bits(d().to_seconds()),
        "tounit" => bits(d().to_unit(unit(b))),
        "dec" => format!("{:?}", d().decompose()),
        "subdiv" => match d().subdivision(unit(b)) {
            Some(part) => show(part),
            None => "None".into(),
        },
        "approx" => show(d().approx()),
        "disp" => d().to_string(),
        "lexp" => format!("{:e}", d()),
        "add" => show(d() + e()),
        "sub" => show(d() - e()),
        "cmp" => format!("{:?} {:?}", d().cmp(&e()), d().partial_cmp(&e())),
        "eq" => (d() == e()).to_string(),
        "muli" => show(d() * b.parse::<i64>().unwrap()),
        "divi" => show(d() / b.parse::<i64>().unwrap()),
        "mulf" => show(d() * float(b)),
        "divf" => show(d() / float(b)),
        "floor" => show(d().floor(e())),
        "ceil" => show(d().ceil(e())),
        "round" => show(d().round(e())),
        "unitf" => show(unit(a) * float(b)),
        "uniti" => show(unit(a) * b.parse::<i64>().unwrap()),
        "freqf" => show(freq(a) * float(b)),
        "freqi" => show(freq(a) * b.parse::<i64>().unwrap()),
        "tz" => {
            let (hours, minutes) = (b.parse().unwrap(), row[3].parse().unwrap());
            show(Duration::from_tz_offset(a.parse().unwrap(), hours, minutes))
        }
        other => panic!("operation {other}"),
    }
}

fn expected(row: &[String]) -> String {
    row.last().unwrap().clone()
}

#[test]
fn boundary_values() {
    check("duration_boundary.csv", |row| (outcome(|| run(row)), expected(row)));
}

#[test]
fn random_values() {
    check("duration_random.csv", |row| (outcome(|| run(row)), expected(row)));
}

#[test]
fn composed_from_parts() {
    check("duration_compose.csv", |row| {
        let sign = row[1].parse();
        let ours = outcome(|| match row[0].as_str() {
            "compose" => {
                let [d, h, m, s, ms, us, ns] = std::array::from_fn(|i| row[i + 2].parse().unwrap());
                show(Duration::compose(sign.unwrap(), d, h, m, s, ms, us, ns))
            }
            "composef" => {
                let [d, h, m, s, ms, us, ns] = std::array::from_fn(|i| float(&row[i + 2]));
                show(Duration::compose_f64(sign.unwrap(), d, h, m, s, ms, us, ns))
            }
            _ => run(row),
        });
        (ours, expected(row))
    });
}

#[test]
fn read_from_text() {
    check("duration_parse.csv", |row| {
        let text = row[1].replace('⇥', "\t").replace('⏎', "\n");
        (outcome(|| result(text.parse::<Duration>(), show)), expected(row))
    });
}
