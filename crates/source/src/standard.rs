use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum Standard {
    #[serde(rename = "c++20")]
    Cpp20,
    #[serde(rename = "c++23")]
    Cpp23,
}

impl Standard {
    pub const ALL: [Self; 2] = [Self::Cpp20, Self::Cpp23];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Cpp20 => "c++20",
            Self::Cpp23 => "c++23",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::de::IntoDeserializer;
    use serde::de::value::{Error, StrDeserializer};

    #[test]
    fn a_standard_is_called_the_same_wherever_it_goes() {
        for standard in Standard::ALL {
            let name: StrDeserializer<'_, Error> = standard.name().into_deserializer();
            assert_eq!(Standard::deserialize(name), Ok(standard));
        }
    }
}
