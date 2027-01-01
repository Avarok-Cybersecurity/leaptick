//! One number that depends on every bit of a lot of results. The program in main.rs prints it as
//! the computer gets it, and check.mjs compares that with what WebAssembly gets.
use std::fmt::Write;

use leaptick::efmt::{consts, Formatter};
use leaptick::{Duration, Epoch, TimeScale, Unit};

/// FNV-1a over the text of the results.
struct Digest(u64);

impl Write for Digest {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        for byte in text.bytes() {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01B3);
        }
        Ok(())
    }
}

/// `count` moments between 1800 and 2200 in all 14 scales: converted, written and read.
pub fn digest(count: u32) -> u64 {
    let mut digest = Digest(0xCBF2_9CE4_8422_2325);
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    for index in 0..count {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let scale = TimeScale::from((index % 14) as u8);
        let count = Duration::from_total_nanoseconds(i128::from(state as i64) * 2 / 3);
        let epoch = Epoch::from_duration(count, scale);
        let target = TimeScale::from((state % 14) as u8);
        let other = epoch.to_time_scale(target);
        let text = epoch.to_string();
        write!(digest, "{text} {other:?} {other:o} {:?}", text.parse::<Epoch>()).unwrap();
        write!(
            digest,
            "{:016x}",
            epoch.to_et_seconds().to_bits() ^ epoch.to_tdb_seconds().to_bits()
        )
        .unwrap();
        write!(digest, "{} {}", Formatter::new(other, consts::RFC2822), epoch - other).unwrap();
        write!(digest, "{:?} {:?}", epoch.round(Unit::Hour * 1), epoch.day_of_year()).unwrap();
    }
    digest.0
}

/// [`digest`] for JavaScript.
#[no_mangle]
pub extern "C" fn leaptick_digest(count: u32) -> u64 {
    digest(count)
}
