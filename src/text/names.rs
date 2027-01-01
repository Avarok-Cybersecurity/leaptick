use core::fmt;
use core::str::FromStr;

use crate::{MonthName, ParsingError, Weekday};

macro_rules! names {
    ($($type:ident $unknown:ident;)*) => {$(
        impl fmt::Display for $type {
            /// The English name.
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.name())
            }
        }

        impl fmt::LowerHex for $type {
            /// The first three letters of the English name.
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.short_name())
            }
        }

        impl FromStr for $type {
            type Err = ParsingError;

            /// Reads the English name or its first three letters: `Monday`, `monday` or `MONDAY`.
            fn from_str(text: &str) -> Result<Self, Self::Err> {
                let text = text.trim();
                let initial = text.bytes().next().ok_or(ParsingError::$unknown)?;
                let one_case = !text.bytes().any(|byte| byte.is_ascii_uppercase())
                    || !text.bytes().any(|byte| byte.is_ascii_lowercase());
                let same = |value: &Self| {
                    let name = match text.len() {
                        3 => value.short_name(),
                        _ => value.name(),
                    };
                    name.as_bytes()[0].eq_ignore_ascii_case(&initial)
                        && (name == text || (one_case && name.eq_ignore_ascii_case(text)))
                };
                Self::ALL.into_iter().find(same).ok_or(ParsingError::$unknown)
            }
        }

        impl $type {
            pub(crate) fn short_name(self) -> &'static str {
                &self.name()[..3]
            }
        }
    )*};
}

names! {
    Weekday UnknownWeekday;
    MonthName UnknownMonthName;
}
