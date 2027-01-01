use core::ops::Index;
use std::path::Path;
use std::string::String;
use std::vec::Vec;

use super::{LeapSecond, LeapSecondProvider};
use crate::{HifitimeError, ParsingError};

/// Leap seconds read from a file in the format of the IETF and IANA `leap-seconds.list`.
#[derive(Clone, Debug, Default)]
pub struct LeapSecondsFile {
    /// The rows, in the order of the file.
    pub data: Vec<LeapSecond>,
    taken_front: usize,
    taken_back: usize,
}

const fn fail(source: ParsingError, details: &'static str) -> HifitimeError {
    HifitimeError::Parse { source, details }
}

impl LeapSecondsFile {
    /// Reads a file.
    ///
    /// # Errors
    /// If it cannot be read, or as [`LeapSecondsFile::from_content`].
    pub fn from_path<P: AsRef<Path>>(path: P) -> Result<Self, HifitimeError> {
        let io = |details| {
            move |error: std::io::Error| fail(ParsingError::InOut { err: error.kind() }, details)
        };
        let mut file = std::fs::File::open(path).map_err(io("opening leap seconds file"))?;
        let mut content = String::new();
        std::io::Read::read_to_string(&mut file, &mut content)
            .map_err(io("reading leap seconds file"))?;
        Self::from_content(content)
    }

    /// Reads the text of such a file: on each line the seconds since 1900 and TAI - UTC, except on
    /// empty lines and lines that start with `#`. The order, the expiry date and the hash are not
    /// checked.
    ///
    /// # Errors
    /// If a line has fewer than two columns, or if one of these is not a whole number.
    pub fn from_content(content: String) -> Result<Self, HifitimeError> {
        let mut data = Vec::new();
        for line in content.lines() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut columns = line.split_whitespace();
            let (Some(timestamp), Some(delta)) = (columns.next(), columns.next()) else {
                return Err(fail(
                    ParsingError::UnknownFormat,
                    "leap seconds file should have two columns exactly",
                ));
            };
            let timestamp: u64 = timestamp
                .parse()
                .map_err(|_| fail(ParsingError::ValueError, "first column value is not numeric"))?;
            let delta: u8 = delta.parse().map_err(|_| {
                fail(ParsingError::ValueError, "second column value is not numeric")
            })?;
            data.push(LeapSecond::new(timestamp as f64, f64::from(delta), true));
        }
        Ok(Self { data, taken_front: 0, taken_back: 0 })
    }

    fn left(&self) -> usize {
        self.data.len().saturating_sub(self.taken_front + self.taken_back)
    }
}

impl Iterator for LeapSecondsFile {
    type Item = LeapSecond;

    fn next(&mut self) -> Option<LeapSecond> {
        if self.left() == 0 {
            return None;
        }
        self.taken_front += 1;
        Some(self.data[self.taken_front - 1])
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left(), Some(self.left()))
    }
}

impl DoubleEndedIterator for LeapSecondsFile {
    fn next_back(&mut self) -> Option<LeapSecond> {
        if self.left() == 0 {
            return None;
        }
        self.taken_back += 1;
        Some(self.data[self.data.len() - self.taken_back])
    }
}

impl Index<usize> for LeapSecondsFile {
    type Output = LeapSecond;
    fn index(&self, index: usize) -> &LeapSecond {
        &self.data[index]
    }
}

impl LeapSecondProvider for LeapSecondsFile {}
