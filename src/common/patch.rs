use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Patch<T> {
    #[default]
    Missing,
    Null,
    Value(T),
}

impl<'de, T> Deserialize<'de> for Patch<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Option::<T>::deserialize(deserializer).map(|value| match value {
            Some(value) => Self::Value(value),
            None => Self::Null,
        })
    }
}

impl<T> Patch<T> {
    pub fn as_ref(&self) -> Patch<&T> {
        match self {
            Self::Missing => Patch::Missing,
            Self::Null => Patch::Null,
            Self::Value(value) => Patch::Value(value),
        }
    }

    pub fn as_deref(&self) -> Patch<&T::Target>
    where
        T: std::ops::Deref,
    {
        match self {
            Self::Missing => Patch::Missing,
            Self::Null => Patch::Null,
            Self::Value(value) => Patch::Value(std::ops::Deref::deref(value)),
        }
    }

    pub fn value(&self) -> Option<&T> {
        match self {
            Self::Value(value) => Some(value),
            Self::Missing | Self::Null => None,
        }
    }

    pub fn is_missing(&self) -> bool {
        matches!(self, Self::Missing)
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::Patch;

    #[derive(Debug, Deserialize)]
    struct Payload {
        #[serde(default)]
        title: Patch<String>,
        #[serde(default)]
        count: Patch<i32>,
    }

    #[test]
    fn patch_distinguishes_missing_null_and_value() {
        let missing: Payload = serde_json::from_str("{}").expect("payload should parse");
        assert!(matches!(missing.title, Patch::Missing));
        assert!(matches!(missing.count, Patch::Missing));

        let nulls: Payload =
            serde_json::from_str(r#"{"title":null,"count":null}"#).expect("payload should parse");
        assert!(matches!(nulls.title, Patch::Null));
        assert!(matches!(nulls.count, Patch::Null));

        let values: Payload =
            serde_json::from_str(r#"{"title":"A","count":3}"#).expect("payload should parse");
        assert_eq!(values.title, Patch::Value("A".to_string()));
        assert_eq!(values.count, Patch::Value(3));
    }
}
