//! Every constructor from a number and every getter of one.
use crate::inputs::Random;
use crate::report::Report;
use crate::{both, epoch, parts};

pub fn round(random: &mut Random, report: &mut Report) {
    let float = random.float();
    both!(report, "epoch from a number", float, |x| {
        [
            x::Epoch::from_tai_seconds(float),
            x::Epoch::from_tai_days(float),
            x::Epoch::from_utc_seconds(float),
            x::Epoch::from_utc_days(float),
            x::Epoch::from_tt_seconds(float),
            x::Epoch::from_et_seconds(float),
            x::Epoch::from_tdb_seconds(float),
            x::Epoch::from_gpst_seconds(float),
            x::Epoch::from_gpst_days(float),
            x::Epoch::from_qzsst_seconds(float),
            x::Epoch::from_qzsst_days(float),
            x::Epoch::from_gst_seconds(float),
            x::Epoch::from_gst_days(float),
            x::Epoch::from_bdt_seconds(float),
            x::Epoch::from_bdt_days(float),
            x::Epoch::from_unix_seconds(float),
            x::Epoch::from_unix_milliseconds(float),
            x::Epoch::from_ptp_seconds(float),
        ]
        .map(|epoch| parts!(epoch))
    });
    both!(report, "epoch from a Julian date", float, |x| {
        [
            x::Epoch::from_mjd_tai(float),
            x::Epoch::from_mjd_utc(float),
            x::Epoch::from_mjd_gpst(float),
            x::Epoch::from_mjd_qzsst(float),
            x::Epoch::from_mjd_gst(float),
            x::Epoch::from_mjd_bdt(float),
            x::Epoch::from_jde_tai(float),
            x::Epoch::from_jde_utc(float),
            x::Epoch::from_jde_gpst(float),
            x::Epoch::from_jde_qzsst(float),
            x::Epoch::from_jde_gst(float),
            x::Epoch::from_jde_bdt(float),
            x::Epoch::from_jde_et(float),
            x::Epoch::from_jde_tdb(float),
        ]
        .map(|epoch| parts!(epoch))
    });
    let scale = random.below(15) as u8;
    both!(report, "epoch from a Julian date in a scale", (float, scale), |x| {
        let scale = x::TimeScale::from(scale);
        [
            x::Epoch::from_mjd_in_time_scale(float, scale),
            x::Epoch::from_jde_in_time_scale(float, scale),
        ]
        .map(|epoch| parts!(epoch))
    });
    let whole = random.bits() >> random.below(64);
    both!(report, "epoch from nanoseconds", whole, |x| {
        [
            x::Epoch::from_gpst_nanoseconds(whole),
            x::Epoch::from_qzsst_nanoseconds(whole),
            x::Epoch::from_gst_nanoseconds(whole),
            x::Epoch::from_bdt_nanoseconds(whole),
            x::Epoch::from_ptp_nanoseconds(whole),
            x::Epoch::from_tai_parts(scale.into(), whole),
        ]
        .map(|epoch| parts!(epoch))
    });
    getters(random, report);
}

fn getters(random: &mut Random, report: &mut Report) {
    let a = crate::epoch::at(random);
    let periodic = crate::epoch::periodic(a.0);
    if !periodic {
        both!(report, "numbers of an epoch", a, |x| {
            let e = epoch!(x, a);
            [
                e.to_tai_seconds(),
                e.to_tai_days(),
                e.to_utc_seconds(),
                e.to_utc_days(),
                e.to_tt_seconds(),
                e.to_tt_days(),
                e.to_gpst_seconds(),
                e.to_gpst_days(),
                e.to_qzsst_seconds(),
                e.to_qzsst_days(),
                e.to_irnss_seconds(),
                e.to_irnss_days(),
                e.to_gst_seconds(),
                e.to_gst_days(),
                e.to_bdt_seconds(),
                e.to_bdt_days(),
                e.to_tcg_seconds(),
                e.to_tcb_seconds(),
                e.to_unix_seconds(),
                e.to_unix_milliseconds(),
                e.to_unix_days(),
                e.to_mjd_tai_days(),
                e.to_mjd_tai_seconds(),
                e.to_mjd_utc_days(),
                e.to_mjd_utc_seconds(),
                e.to_mjd_tt_days(),
                e.to_jde_tai_days(),
                e.to_jde_tai_seconds(),
                e.to_jde_utc_days(),
                e.to_jde_utc_seconds(),
                e.to_jde_tt_days(),
                e.to_tt_centuries_j2k(),
            ]
            .map(f64::to_bits)
        });
        both!(report, "durations of an epoch", a, |x| {
            let e = epoch!(x, a);
            [
                e.to_tai_duration(),
                e.to_utc_duration(),
                e.to_tt_duration(),
                e.to_gpst_duration(),
                e.to_qzsst_duration(),
                e.to_irnss_duration(),
                e.to_gst_duration(),
                e.to_bdt_duration(),
                e.to_tcg_duration(),
                e.to_tcb_duration(),
                e.to_unix_duration(),
                e.to_mjd_tt_duration(),
                e.to_jde_tai_duration(),
                e.to_jde_utc_duration(),
                e.to_jde_tt_duration(),
                e.to_tt_since_j2k(),
                e.to_duration_since_j1900(),
            ]
            .map(|duration| duration.to_parts())
        });
        both!(report, "whole nanoseconds of an epoch", a, |x| {
            let e = epoch!(x, a);
            [
                e.to_gpst_nanoseconds(),
                e.to_qzsst_nanoseconds(),
                e.to_irnss_nanoseconds(),
                e.to_gst_nanoseconds(),
                e.to_bdt_nanoseconds(),
            ]
            .map(|count| count.map_err(|error| format!("{error:?}")))
        });
    }
    // Through the periodic term: within what one bit of the sine can do to a number.
    let ours = epoch!(leaptick, a);
    let theirs = epoch!(hifitime, a);
    for (ours, theirs) in [
        (ours.to_et_seconds(), theirs.to_et_seconds()),
        (ours.to_tdb_seconds(), theirs.to_tdb_seconds()),
        (ours.to_et_days_since_j2000(), theirs.to_et_days_since_j2000()),
        (ours.to_tdb_days_since_j2000(), theirs.to_tdb_days_since_j2000()),
        (ours.to_et_centuries_since_j2000(), theirs.to_et_centuries_since_j2000()),
        (ours.to_tdb_centuries_since_j2000(), theirs.to_tdb_centuries_since_j2000()),
        (ours.to_jde_et_days(), theirs.to_jde_et_days()),
        (ours.to_jde_tdb_days(), theirs.to_jde_tdb_days()),
    ] {
        if ours.to_bits() == theirs.to_bits() {
            report.compared("ET and TDB numbers");
        } else if (ours - theirs).abs() <= 2.1e-9_f64.max(theirs.abs() * f64::EPSILON) {
            report.named("ET and TDB as f64: last place, for the same reason", || {
                format!("{a:?}: {ours} {theirs}")
            });
        } else {
            report.same("ET and TDB numbers", &a, || ours.to_bits(), || theirs.to_bits());
        }
    }
}
