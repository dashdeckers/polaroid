//! A pass over any JSON that refuses a key used twice in one object; serde would keep the last.

use std::collections::HashSet;
use std::fmt;

use serde::Deserialize;
use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};

/// Any JSON in which no object has a key twice.
pub(super) struct Unique;

impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Unique, D::Error> {
        deserializer.deserialize_any(Unique)
    }
}

impl<'de> Visitor<'de> for Unique {
    type Value = Unique;

    fn expecting(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        f.write_str("JSON")
    }

    fn visit_map<A: MapAccess<'de>>(
        self,
        mut map: A,
    ) -> Result<Unique, A::Error> {
        let mut keys = HashSet::new();
        while let Some(key) = map.next_key::<String>()? {
            if !keys.insert(key.clone()) {
                return Err(de::Error::custom(format!("the key `{key}` is there twice")));
            }
            map.next_value::<Unique>()?;
        }
        Ok(Unique)
    }

    fn visit_seq<A: SeqAccess<'de>>(
        self,
        mut seq: A,
    ) -> Result<Unique, A::Error> {
        while seq
            .next_element::<Unique>()?
            .is_some()
        {}
        Ok(Unique)
    }

    fn visit_unit<E>(self) -> Result<Unique, E> {
        Ok(Unique)
    }

    fn visit_bool<E>(
        self,
        _: bool,
    ) -> Result<Unique, E> {
        Ok(Unique)
    }

    fn visit_i64<E>(
        self,
        _: i64,
    ) -> Result<Unique, E> {
        Ok(Unique)
    }

    fn visit_u64<E>(
        self,
        _: u64,
    ) -> Result<Unique, E> {
        Ok(Unique)
    }

    fn visit_f64<E>(
        self,
        _: f64,
    ) -> Result<Unique, E> {
        Ok(Unique)
    }

    fn visit_str<E>(
        self,
        _: &str,
    ) -> Result<Unique, E> {
        Ok(Unique)
    }
}
