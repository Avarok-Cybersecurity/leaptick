use core::fmt;
use std::string::{String, ToString};
use std::vec::Vec;

use super::Ut1Provider;

const HEADERS: [&str; 2] = ["epoch", "delta_tai_minus_ut1"];

impl fmt::Display for Ut1Provider {
    /// A table of both columns.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let rows: Vec<[String; 2]> = self
            .data
            .iter()
            .map(|record| [record.epoch.to_string(), record.delta_tai_minus_ut1.to_string()])
            .collect();
        let width = |column: usize| {
            let cells = rows.iter().map(|row| row[column].chars().count());
            cells.max().unwrap_or(0).max(HEADERS[column].len())
        };
        let (left, right) = (width(0), width(1));
        let rule = |f: &mut fmt::Formatter<'_>, [start, middle, end]: [char; 3]| {
            write!(f, "{start}{0:─<1$}{middle}{0:─<2$}{end}", "", left + 2, right + 2)
        };
        rule(f, ['╭', '┬', '╮'])?;
        write!(f, "\n│ {:left$} │ {:right$} │\n", HEADERS[0], HEADERS[1])?;
        rule(f, ['├', '┼', '┤'])?;
        for [epoch, delta] in &rows {
            write!(f, "\n│ {epoch:left$} │ {delta:right$} │")?;
        }
        if !rows.is_empty() {
            f.write_str("\n")?;
            rule(f, ['╰', '┴', '╯'])?;
        }
        Ok(())
    }
}
