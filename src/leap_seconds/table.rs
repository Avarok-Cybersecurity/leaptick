//! The built-in table and the constant-time lookup made from it.
use super::LeapSecond;
use crate::{Duration, DAYS_PER_CENTURY_U64, NANOSECONDS_PER_DAY};

const fn old(timestamp: u64, delta: f64) -> LeapSecond {
    LeapSecond::new(timestamp as f64, delta, false)
}

const fn iers(timestamp: u64, delta: f64) -> LeapSecond {
    LeapSecond::new(timestamp as f64, delta, true)
}

/// Before 1972: the offsets of 1960 to 1968 without their daily drift, for
/// `Epoch::leap_seconds(false)` only. From 1972: IERS Bulletin C. Sources: docs/spec/15.
pub(super) const TABLE: [LeapSecond; 42] = [
    old(1_893_369_600, 1.417818),
    old(1_924_992_000, 1.422818),
    old(1_943_308_800, 1.372818),
    old(1_956_528_000, 1.845858),
    old(2_014_329_600, 1.945858),
    old(2_019_600_000, 3.24013),
    old(2_027_462_400, 3.34013),
    old(2_040_681_600, 3.44013),
    old(2_051_222_400, 3.54013),
    old(2_056_320_000, 3.64013),
    old(2_066_860_800, 3.74013),
    old(2_072_217_600, 3.84013),
    old(2_082_758_400, 4.31317),
    old(2_148_508_800, 4.21317),
    iers(2_272_060_800, 10.0),
    iers(2_287_785_600, 11.0),
    iers(2_303_683_200, 12.0),
    iers(2_335_219_200, 13.0),
    iers(2_366_755_200, 14.0),
    iers(2_398_291_200, 15.0),
    iers(2_429_913_600, 16.0),
    iers(2_461_449_600, 17.0),
    iers(2_492_985_600, 18.0),
    iers(2_524_521_600, 19.0),
    iers(2_571_782_400, 20.0),
    iers(2_603_318_400, 21.0),
    iers(2_634_854_400, 22.0),
    iers(2_698_012_800, 23.0),
    iers(2_776_982_400, 24.0),
    iers(2_840_140_800, 25.0),
    iers(2_871_676_800, 26.0),
    iers(2_918_937_600, 27.0),
    iers(2_950_473_600, 28.0),
    iers(2_982_009_600, 29.0),
    iers(3_029_443_200, 30.0),
    iers(3_076_704_000, 31.0),
    iers(3_124_137_600, 32.0),
    iers(3_345_062_400, 33.0),
    iers(3_439_756_800, 34.0),
    iers(3_550_089_600, 35.0),
    iers(3_644_697_600, 36.0),
    iers(3_692_217_600, 37.0),
];

const FIRST_IERS: usize = 14;
const STEPS: usize = TABLE.len() - FIRST_IERS;

/// The day, counted from 1900-01-01, on which each step since 1972 starts.
const DAYS: [u32; STEPS] = {
    let mut days = [0; STEPS];
    let mut i = 0;
    while i < STEPS {
        days[i] = (TABLE[FIRST_IERS + i].timestamp_tai_s / 86_400.0) as u32;
        i += 1;
    }
    days
};
const FIRST_DAY: u32 = DAYS[0];
const LAST_DAY: u32 = DAYS[STEPS - 1];
const FIRST_OFFSET: u32 = TABLE[FIRST_IERS].delta_at as u32;
const LAST_OFFSET: u32 = TABLE[TABLE.len() - 1].delta_at as u32;

/// Steps are at least half a year apart, so 128 days hold one at most.
const BLOCK: u32 = 7;
const BLOCKS: usize = ((LAST_DAY - FIRST_DAY) >> BLOCK) as usize + 1;
/// How many steps have happened on the first day of each block.
const DONE: [u8; BLOCKS] = {
    let mut done = [0; BLOCKS];
    let mut block = 0;
    while block < BLOCKS {
        let day = FIRST_DAY + ((block as u32) << BLOCK);
        let mut steps = 0;
        while steps < STEPS && DAYS[steps] <= day {
            steps += 1;
        }
        done[block] = steps as u8;
        block += 1;
    }
    done
};

/// TAI - UTC for a count since 1900, as in docs/spec/11-leap-seconds.md, 11.2: zero before 1972.
#[inline]
pub(crate) const fn tai_minus_utc(count: Duration) -> Duration {
    let (centuries, nanoseconds) = count.to_parts();
    let seconds = if centuries < 0 {
        0
    } else if centuries > 1 {
        LAST_OFFSET
    } else {
        let day = centuries as u32 * DAYS_PER_CENTURY_U64 as u32
            + (nanoseconds / NANOSECONDS_PER_DAY) as u32;
        if day >= LAST_DAY {
            LAST_OFFSET
        } else if day < FIRST_DAY {
            0
        } else {
            let done = DONE[((day - FIRST_DAY) >> BLOCK) as usize] as usize;
            (done + (day >= DAYS[done]) as usize) as u32 + FIRST_OFFSET - 1
        }
    };
    Duration::from_truncated_nanoseconds(seconds as i64 * 1_000_000_000)
}

/// Whether the last minute of this day, counted from 1900-01-01, may have a second 60.
pub(crate) const fn utc_second_60_allowed(day: i64) -> bool {
    let mut step = 0;
    while step < STEPS {
        if DAYS[step] as i64 == day + 1 {
            return true;
        }
        step += 1;
    }
    false
}
