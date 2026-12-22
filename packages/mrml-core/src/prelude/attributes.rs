//! Ordered attribute collection carried by every parsed element.

use smallvec::SmallVec;

/// Number of entries stored inline, before spilling to the heap.
///
/// Elements carry very few attributes, so a couple of inline entries keep
/// the common elements allocation-free without fattening the element
/// structs too much (the inline capacity is part of every element struct).
const INLINE_CAPACITY: usize = 2;

/// The attributes of a parsed element, kept in document order.
///
/// This is an ordered collection with linear-scan lookups rather than a
/// hashed map: elements carry so few attributes that scanning the entries
/// with string equality is as fast as hashing and probing a bucket table,
/// while sparing the per-element bucket allocation, the rehashes and the
/// entry growth of an [`indexmap::IndexMap`] built from scratch (see
/// issue #752). The first entries live inline in the element struct, so
/// elements with one or two attributes allocate no map storage at all.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AttributeMap {
    entries: SmallVec<[(String, Option<String>); INLINE_CAPACITY]>,
}

impl AttributeMap {
    /// An empty attribute map.
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The value stored under `key`, or `None` when the key is absent.
    ///
    /// A `Some(None)` entry means the attribute is present without a
    /// value, like the `hidden` in `<mj-foo hidden>`.
    #[inline]
    pub fn get(&self, key: &str) -> Option<&Option<String>> {
        self.entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }

    /// Whether `key` is present, with or without a value.
    #[inline]
    pub fn contains_key(&self, key: &str) -> bool {
        self.entries.iter().any(|(name, _)| name == key)
    }

    /// Removes `key`, shifting the following entries to keep the order.
    /// Returns the removed value.
    pub fn shift_remove(&mut self, key: &str) -> Option<Option<String>> {
        let index = self.entries.iter().position(|(name, _)| name == key)?;
        Some(self.entries.remove(index).1)
    }

    /// Inserts `value` under `key`, replacing the previous value if any and
    /// keeping the original position. Returns the previous value.
    pub fn insert(&mut self, key: String, value: Option<String>) -> Option<Option<String>> {
        match self.entries.iter_mut().find(|(name, _)| name == &key) {
            Some((_, slot)) => Some(std::mem::replace(slot, value)),
            None => {
                self.entries.push((key, value));
                None
            }
        }
    }

    /// Appends an entry at the end, keeping document order.
    ///
    /// Parsing code should check [`AttributeMap::contains_key`] first to
    /// warn about duplicate attributes, as `parse_attributes_map` does.
    #[inline]
    pub fn push(&mut self, entry: (String, Option<String>)) {
        self.entries.push(entry);
    }

    /// Iterates over the `(name, value)` pairs, in document order.
    #[inline]
    pub fn iter(&self) -> impl Iterator<Item = (&String, &Option<String>)> + '_ {
        self.entries.iter().map(|(name, value)| (name, value))
    }

    /// Iterates over the attribute names, in document order.
    #[inline]
    pub fn keys(&self) -> impl Iterator<Item = &String> + '_ {
        self.entries.iter().map(|(name, _)| name)
    }

    /// The number of attributes.
    #[inline]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the element carries no attribute at all.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl FromIterator<(String, Option<String>)> for AttributeMap {
    fn from_iter<I: IntoIterator<Item = (String, Option<String>)>>(iter: I) -> Self {
        let iter = iter.into_iter();
        let mut result = AttributeMap {
            entries: SmallVec::with_capacity(iter.size_hint().0),
        };
        for (name, value) in iter {
            result.insert(name, value);
        }
        result
    }
}

#[cfg(feature = "json")]
impl serde::Serialize for AttributeMap {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(self.entries.len()))?;
        for (name, value) in self.entries.iter() {
            map.serialize_entry(name, value)?;
        }
        map.end()
    }
}

#[cfg(feature = "json")]
impl<'de> serde::Deserialize<'de> for AttributeMap {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct AttributeMapVisitor;

        impl<'de> serde::de::Visitor<'de> for AttributeMapVisitor {
            type Value = AttributeMap;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a map of attributes")
            }

            fn visit_map<V: serde::de::MapAccess<'de>>(
                self,
                mut map: V,
            ) -> Result<Self::Value, V::Error> {
                let capacity = map.size_hint().unwrap_or(0);
                let mut entries = SmallVec::with_capacity(capacity);
                while let Some((name, value)) = map.next_entry()? {
                    // Replacing in place keeps the first position and lets the
                    // last value win on duplicate keys, matching the
                    // `IndexMap` deserialization this replaces.
                    match entries.iter_mut().find(|(existing, _)| existing == &name) {
                        Some((_, slot)) => *slot = value,
                        None => entries.push((name, value)),
                    }
                }
                Ok(AttributeMap { entries })
            }
        }

        deserializer.deserialize_map(AttributeMapVisitor)
    }
}

#[cfg(feature = "json")]
impl super::json::JsonAttributes for AttributeMap {
    #[inline]
    fn has_attributes(&self) -> bool {
        !self.is_empty()
    }

    #[inline]
    fn try_from_serde<Err: serde::de::Error>(this: Option<Self>) -> Result<Self, Err> {
        Ok(this.unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::AttributeMap;

    fn entry(name: &str, value: Option<&str>) -> (String, Option<String>) {
        (name.to_owned(), value.map(str::to_owned))
    }

    #[test]
    fn empty() {
        let map = AttributeMap::new();
        assert!(map.is_empty());
        assert_eq!(map.len(), 0);
        assert_eq!(map.get("src"), None);
        assert!(!map.contains_key("src"));
    }

    #[test]
    fn get_distinguishes_valueless_attributes() {
        let mut map = AttributeMap::new();
        map.push(entry("src", Some("logo.png")));
        map.push(entry("hidden", None));

        assert_eq!(map.get("src"), Some(&Some("logo.png".to_owned())));
        assert_eq!(map.get("hidden"), Some(&None));
        assert!(map.contains_key("hidden"));
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn keeps_document_order() {
        let map: AttributeMap = [entry("b", None), entry("a", None), entry("c", None)]
            .into_iter()
            .collect();

        let names: Vec<_> = map.keys().map(String::as_str).collect();
        assert_eq!(names, ["b", "a", "c"]);
    }

    #[test]
    fn insert_replaces_in_place() {
        let mut map = AttributeMap::new();
        map.push(entry("first", Some("1")));
        map.push(entry("second", Some("2")));

        let previous = map.insert("first".to_owned(), Some("one".to_owned()));
        assert_eq!(previous, Some(Some("1".to_owned())));
        assert_eq!(map.get("first"), Some(&Some("one".to_owned())));

        let names: Vec<_> = map.keys().map(String::as_str).collect();
        assert_eq!(names, ["first", "second"]);

        assert_eq!(map.insert("third".to_owned(), None), None);
        assert_eq!(map.len(), 3);
    }

    #[test]
    fn shift_remove_keeps_order() {
        let mut map: AttributeMap = [entry("a", None), entry("name", Some("x")), entry("b", None)]
            .into_iter()
            .collect();

        assert_eq!(map.shift_remove("name"), Some(Some("x".to_owned())));
        assert_eq!(map.shift_remove("missing"), None);

        let names: Vec<_> = map.keys().map(String::as_str).collect();
        assert_eq!(names, ["a", "b"]);
    }

    #[test]
    fn spills_past_inline_capacity() {
        let mut map = AttributeMap::new();
        for i in 0..8 {
            map.push(entry(&format!("attr-{i}"), Some("v")));
        }
        assert_eq!(map.len(), 8);
        assert_eq!(map.get("attr-0"), Some(&Some("v".to_owned())));
        assert_eq!(map.get("attr-7"), Some(&Some("v".to_owned())));
    }

    #[cfg(feature = "json")]
    #[test]
    fn deserialize_duplicate_keys_keep_first_position_last_value() {
        let json = r#"{"a": "1", "b": "2", "a": "3"}"#;
        let map: AttributeMap = serde_json::from_str(json).unwrap();

        let names: Vec<_> = map.keys().map(String::as_str).collect();
        assert_eq!(names, ["a", "b"]);
        assert_eq!(map.get("a"), Some(&Some("3".to_owned())));
        assert_eq!(map.len(), 2);
    }

    #[cfg(feature = "json")]
    #[test]
    fn serde_roundtrip() {
        let map: AttributeMap = [entry("src", Some("x.png")), entry("hidden", None)]
            .into_iter()
            .collect();
        let json = serde_json::to_string(&map).unwrap();
        let back: AttributeMap = serde_json::from_str(&json).unwrap();
        assert_eq!(back, map);
    }
}
