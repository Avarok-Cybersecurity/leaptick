use core::ops::Mul;

use crate::Duration;

/// A frequency. Multiplied by a number it gives the period, cut to whole nanoseconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Freq {
    /// A period of 1 ns.
    GigaHertz,
    /// A period of 1 µs.
    MegaHertz,
    /// A period of 1 ms.
    KiloHertz,
    /// A period of 1 s, and the default.
    #[default]
    Hertz,
}

impl Freq {
    const fn period_ns(self) -> f64 {
        match self {
            Self::GigaHertz => 1.0,
            Self::MegaHertz => 1e3,
            Self::KiloHertz => 1e6,
            Self::Hertz => 1e9,
        }
    }
}

impl Mul<f64> for Freq {
    type Output = Duration;
    /// The period of that frequency: one second is 1 Hz, and 2 Hz are half a second.
    #[allow(clippy::suspicious_arithmetic_impl)] // A higher frequency has a shorter period.
    fn mul(self, rhs: f64) -> Duration {
        Duration::from_total_nanoseconds((self.period_ns() / rhs) as i128)
    }
}

impl Mul<i64> for Freq {
    type Output = Duration;
    fn mul(self, rhs: i64) -> Duration {
        self * rhs as f64
    }
}

impl Mul<Freq> for f64 {
    type Output = Duration;
    fn mul(self, rhs: Freq) -> Duration {
        rhs * self
    }
}

impl Mul<Freq> for i64 {
    type Output = Duration;
    fn mul(self, rhs: Freq) -> Duration {
        rhs * self
    }
}

/// `10.Hz()`, `2.4.GHz()`: the period of a frequency.
#[allow(non_snake_case)]
pub trait Frequencies: Copy + Mul<Freq, Output = Duration> {
    /// The period of this many gigahertz.
    fn GHz(self) -> Duration {
        self * Freq::GigaHertz
    }
    /// The period of this many megahertz.
    fn MHz(self) -> Duration {
        self * Freq::MegaHertz
    }
    /// The period of this many kilohertz.
    fn kHz(self) -> Duration {
        self * Freq::KiloHertz
    }
    /// The period of this many hertz.
    fn Hz(self) -> Duration {
        self * Freq::Hertz
    }
}

impl Frequencies for i64 {}
impl Frequencies for f64 {}
