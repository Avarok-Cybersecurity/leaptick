use super::Epoch;
use crate::HifitimeError;

impl Epoch {
    /// The system clock, in UTC.
    ///
    /// # Errors
    /// If the clock is before 1970, and always on `wasm32-unknown-unknown`, where `std` has no
    /// clock: pass the time in there, for instance from `Date.now()` through
    /// [`Epoch::from_unix_milliseconds`].
    pub fn now() -> Result<Self, HifitimeError> {
        if cfg!(all(target_family = "wasm", target_os = "unknown")) {
            return Err(HifitimeError::SystemTimeError);
        }
        let since_1970 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| HifitimeError::SystemTimeError)?;
        Ok(Self::from_unix_duration(since_1970.into()))
    }
}
