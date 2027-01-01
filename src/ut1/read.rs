//! The EOP2 format: lines of comma-separated columns between `EOP2=` and `$END`.
use std::string::String;
use std::vec::Vec;

use super::{DeltaTaiUt1, Ut1Provider};
use crate::errors::NumberError;
use crate::{Epoch, HifitimeError, ParsingError, Unit};

const fn fail(source: ParsingError, details: &'static str) -> HifitimeError {
    HifitimeError::Parse { source, details }
}

impl Ut1Provider {
    /// Reads a file.
    ///
    /// # Errors
    /// If it cannot be read, or as [`Ut1Provider::from_eop_data`].
    pub fn from_eop_file(path: &str) -> Result<Self, HifitimeError> {
        let io = |details| {
            move |error: std::io::Error| fail(ParsingError::InOut { err: error.kind() }, details)
        };
        let mut file = std::fs::File::open(path).map_err(io("when opening EOP file"))?;
        let mut text = String::new();
        std::io::Read::read_to_string(&mut file, &mut text).map_err(io("when reading EOP file"))?;
        Self::from_eop_data(text)
    }

    /// Reads the text of such a file: the modified Julian date in TAI and, in the fourth column,
    /// TAI - UT1 in milliseconds. A text without a line `EOP2=` gives an empty table.
    ///
    /// # Errors
    /// If a line has fewer than four columns, or if one of the two is not a number.
    pub fn from_eop_data(contents: String) -> Result<Self, HifitimeError> {
        let mut data = Vec::new();
        let rows = contents
            .lines()
            .map(str::trim_start)
            .skip_while(|line| *line != "EOP2=")
            .skip(1)
            .take_while(|line| *line != "$END");
        for (row, raw) in rows.zip(contents_after_header(&contents)) {
            if raw.is_empty() {
                continue;
            }
            let mut columns = row.split(',');
            let (Some(date), Some(delta)) = (columns.next(), columns.nth(2)) else {
                return Err(fail(ParsingError::UnknownFormat, "missing ΔUT1 column (3)"));
            };
            let date = number(date).map_err(|err| {
                fail(ParsingError::Lexical { err }, "when parsing MJD TAI days (column 0)")
            })?;
            let delta = number(delta).map_err(|err| {
                fail(ParsingError::Lexical { err }, "when parsing ΔUT1 in ms (column 3)")
            })?;
            data.push(DeltaTaiUt1 {
                epoch: Epoch::from_mjd_tai(date),
                delta_tai_minus_ut1: delta * Unit::Millisecond,
            });
        }
        data.sort_by_key(|record| record.epoch);
        Ok(Self { data, taken: 0 })
    }
}

/// The same lines with their leading blanks, which tell an empty line from a blank one.
fn contents_after_header(contents: &str) -> impl Iterator<Item = &str> {
    contents.lines().skip_while(|line| line.trim_start() != "EOP2=").skip(1)
}

fn number(text: &str) -> Result<f64, NumberError> {
    let text = text.trim();
    let value: Result<f64, _> = text.parse();
    if value.as_ref().is_ok_and(|value| value.is_infinite()) {
        return Err(NumberError::Overflow(0));
    }
    value.ok().filter(|value| value.is_finite()).ok_or_else(|| {
        let digits = text.trim_start_matches(['+', '-']);
        let bad = text
            .bytes()
            .position(|byte| !matches!(byte, b'0'..=b'9' | b'+' | b'-' | b'.' | b'e' | b'E'));
        match bad {
            _ if digits.is_empty() => NumberError::Empty(text.len()),
            Some(position) => NumberError::InvalidDigit(position),
            None => NumberError::InvalidDigit(text.len()),
        }
    })
}
