//! One moment on the clocks of science and of navigation: `cargo run --example time_scales`.
use leaptick::{Epoch, TimeScale, Unit};

fn main() -> Result<(), leaptick::HifitimeError> {
    let pass: Epoch = "2024-02-14T12:30:00 UTC".parse()?;
    for scale in [TimeScale::TAI, TimeScale::TT, TimeScale::TDB, TimeScale::GPST, TimeScale::BDT] {
        println!("{}", pass.to_time_scale(scale));
    }

    let (week, nanoseconds) = pass.to_time_scale(TimeScale::GPST).to_time_of_week();
    println!("GPS week {week}, {} s into it", nanoseconds / 1_000_000_000);
    println!("{:.9} s past J2000 in ET", pass.to_et_seconds());
    println!("Julian date {} (UTC)", pass.to_jde_utc_days());

    let day_later = pass + Unit::Day * 1;
    println!("{} later: {}", day_later - pass, day_later.to_rfc3339());
    Ok(())
}
