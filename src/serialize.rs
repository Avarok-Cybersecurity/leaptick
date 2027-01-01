//! serde, with the same form as hifitime: durations and epochs as their text, the enums as the
//! names of their variants. Written out, because deriving it would bring five more packages.
use core::fmt;
use core::marker::PhantomData;
use core::str::FromStr;

use serde_core::de::{self, Deserialize, Deserializer, EnumAccess, VariantAccess, Visitor};
use serde_core::ser::{Serialize, SerializeStruct, Serializer};

use crate::{Duration, Epoch, MonthName, Polynomial, TimeScale, Weekday};

struct Text<T>(PhantomData<T>);

impl<T: FromStr> Visitor<'_> for Text<T> {
    type Value = Result<T, T::Err>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a string")
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Self::Value, E> {
        Ok(text.parse())
    }
}

macro_rules! as_text {
    ($($type:ident)*) => {$(
        impl Serialize for $type {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.collect_str(self)
            }
        }

        impl<'de> Deserialize<'de> for $type {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let read: Result<Self, _> = deserializer.deserialize_str(Text(PhantomData))?;
                read.map_err(de::Error::custom)
            }
        }
    )*};
}

as_text!(Duration Epoch);

/// The position of a name in a fixed list: a field or a variant.
struct Position {
    names: &'static [&'static str],
    unknown: Unknown,
}

enum Unknown {
    Variant,
    Skip,
}

impl<'de> de::DeserializeSeed<'de> for Position {
    type Value = usize;
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<usize, D::Error> {
        deserializer.deserialize_identifier(self)
    }
}

impl Visitor<'_> for Position {
    type Value = usize;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.unknown {
            Unknown::Variant => "variant identifier",
            Unknown::Skip => "field identifier",
        })
    }

    fn visit_u64<E: de::Error>(self, position: u64) -> Result<usize, E> {
        match (usize::try_from(position), self.unknown) {
            (Ok(position), _) if position < self.names.len() => Ok(position),
            (_, Unknown::Skip) => Ok(self.names.len()),
            (_, Unknown::Variant) => Err(E::invalid_value(
                de::Unexpected::Unsigned(position),
                &"the number of a variant",
            )),
        }
    }

    fn visit_str<E: de::Error>(self, name: &str) -> Result<usize, E> {
        match (self.names.iter().position(|known| *known == name), self.unknown) {
            (Some(position), _) => Ok(position),
            (None, Unknown::Skip) => Ok(self.names.len()),
            (None, Unknown::Variant) => Err(E::unknown_variant(name, self.names)),
        }
    }

    fn visit_bytes<E: de::Error>(self, name: &[u8]) -> Result<usize, E> {
        match core::str::from_utf8(name) {
            Ok(name) => self.visit_str(name),
            Err(_) => Err(E::invalid_value(de::Unexpected::Bytes(name), &self)),
        }
    }
}

macro_rules! as_variant {
    ($($type:ident: $($variant:ident)*;)*) => {$(
        impl $type {
            const VARIANTS: &'static [Self] = &[$(Self::$variant),*];
            const VARIANT_NAMES: &'static [&'static str] = &[$(stringify!($variant)),*];
        }

        impl Serialize for $type {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let index = *self as u32;
                let name = Self::VARIANT_NAMES[index as usize];
                serializer.serialize_unit_variant(stringify!($type), index, name)
            }
        }

        impl<'de> Deserialize<'de> for $type {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                struct Variant;
                impl<'de> Visitor<'de> for Variant {
                    type Value = $type;
                    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                        f.write_str(concat!("enum ", stringify!($type)))
                    }
                    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<$type, A::Error> {
                        let names = $type::VARIANT_NAMES;
                        let seed = Position { names, unknown: Unknown::Variant };
                        let (position, variant) = data.variant_seed(seed)?;
                        variant.unit_variant()?;
                        Ok($type::VARIANTS[position])
                    }
                }
                deserializer.deserialize_enum(stringify!($type), Self::VARIANT_NAMES, Variant)
            }
        }
    )*};
}

as_variant! {
    TimeScale: TAI TT ET TDB UTC GPST GST BDT QZSST IRNSST TCG TCB TL TCL;
    Weekday: Monday Tuesday Wednesday Thursday Friday Saturday Sunday;
    MonthName: January February March April May June July August September October November December;
}

const FIELDS: &[&str] = &["constant", "rate", "accel"];

impl Serialize for Polynomial {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("Polynomial", FIELDS.len())?;
        state.serialize_field(FIELDS[0], &self.constant)?;
        state.serialize_field(FIELDS[1], &self.rate)?;
        state.serialize_field(FIELDS[2], &self.accel)?;
        state.end()
    }
}

impl<'de> Deserialize<'de> for Polynomial {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_struct("Polynomial", FIELDS, Fields)
    }
}

struct Fields;

impl<'de> Visitor<'de> for Fields {
    type Value = Polynomial;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("struct Polynomial")
    }

    fn visit_seq<A: de::SeqAccess<'de>>(self, mut data: A) -> Result<Polynomial, A::Error> {
        let mut parts = [Duration::ZERO; 3];
        for (read, part) in parts.iter_mut().enumerate() {
            *part = data.next_element()?.ok_or_else(|| {
                de::Error::invalid_length(read, &"struct Polynomial with 3 elements")
            })?;
        }
        let [constant, rate, accel] = parts;
        Ok(Polynomial { constant, rate, accel })
    }

    fn visit_map<A: de::MapAccess<'de>>(self, mut data: A) -> Result<Polynomial, A::Error> {
        let mut parts = [None; 3];
        while let Some(position) =
            data.next_key_seed(Position { names: FIELDS, unknown: Unknown::Skip })?
        {
            match parts.get_mut(position) {
                Some(Some(_)) => return Err(de::Error::duplicate_field(FIELDS[position])),
                Some(part) => *part = Some(data.next_value::<Duration>()?),
                None => {
                    data.next_value::<de::IgnoredAny>()?;
                }
            }
        }
        let part = |i: usize| parts[i].ok_or_else(|| de::Error::missing_field(FIELDS[i]));
        Ok(Polynomial { constant: part(0)?, rate: part(1)?, accel: part(2)? })
    }
}
