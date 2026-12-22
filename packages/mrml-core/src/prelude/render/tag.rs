use std::borrow::Cow;

use super::RenderBuffer;

#[derive(Default)]
pub(super) struct Styles<'a>(Vec<(Cow<'a, str>, Cow<'a, str>)>);

impl Styles<'_> {
    fn render(&self, b: &mut RenderBuffer) {
        b.push_str(" style=\"");
        for (key, value) in self.0.iter() {
            b.push_str(key);
            b.push(':');
            b.push_str(value);
            b.push(';');
        }
        b.push('"');
    }
}

#[derive(Default)]
pub(super) struct Classes<'a>(Vec<Cow<'a, str>>);

impl Classes<'_> {
    fn render(&self, b: &mut RenderBuffer) {
        b.push_str(" class=\"");
        for (index, class) in self.0.iter().enumerate() {
            if index > 0 {
                b.push(' ');
            }
            b.push_str(class);
        }
        b.push('"');
    }
}

pub(crate) struct Tag<'a> {
    name: &'a str,
    // insertion-ordered, values replaced in place on duplicate keys (same as
    // IndexMap)
    attributes: Vec<(Cow<'a, str>, Cow<'a, str>)>,
    classes: Classes<'a>,
    // in order to keep the style in the same order the've been added
    styles: Styles<'a>,
}

impl<'a> Tag<'a> {
    pub fn table() -> Self {
        Self::new("table")
    }
    pub fn table_borderless() -> Self {
        Self::table()
            .add_attribute("border", "0")
            .add_attribute("cellpadding", "0")
            .add_attribute("cellspacing", "0")
    }
    pub fn table_presentation() -> Self {
        Self::table_borderless().add_attribute("role", "presentation")
    }
    pub fn tbody() -> Self {
        Self::new("tbody")
    }
    pub fn tr() -> Self {
        Self::new("tr")
    }
    pub fn td() -> Self {
        Self::new("td")
    }
    pub fn div() -> Self {
        Self::new("div")
    }

    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            attributes: Vec::new(),
            classes: Default::default(),
            styles: Default::default(),
        }
    }

    pub fn add_class<C: Into<Cow<'a, str>>>(mut self, value: C) -> Self {
        let value = value.into();
        // linear scan: class lists are tiny
        if !self.classes.0.contains(&value) {
            self.classes.0.push(value);
        }
        self
    }

    pub fn add_suffixed_class<T: AsRef<str>>(self, value: T, suffix: &str) -> Self {
        self.add_class(format!("{}-{suffix}", value.as_ref()))
    }

    pub fn maybe_add_suffixed_class<T: AsRef<str>>(self, value: Option<T>, suffix: &str) -> Self {
        if let Some(value) = value {
            self.add_suffixed_class(value, suffix)
        } else {
            self
        }
    }

    pub fn maybe_add_class<C: Into<Cow<'a, str>>>(self, value: Option<C>) -> Self {
        if let Some(value) = value {
            self.add_class(value)
        } else {
            self
        }
    }

    pub fn add_attribute<K: Into<Cow<'a, str>>, V: Into<Cow<'a, str>>>(
        mut self,
        name: K,
        value: V,
    ) -> Self {
        let name = name.into();
        // linear scan: a tag carries a handful of attributes at most, cheaper
        // than hashing and bucket allocation
        match self.attributes.iter_mut().find(|entry| entry.0 == name) {
            Some(entry) => entry.1 = value.into(),
            None => self.attributes.push((name, value.into())),
        }
        self
    }

    pub fn maybe_add_attribute<K: Into<Cow<'a, str>>, V: Into<Cow<'a, str>>>(
        self,
        name: K,
        value: Option<V>,
    ) -> Self {
        if let Some(value) = value {
            self.add_attribute(name, value)
        } else {
            self
        }
    }

    pub fn add_style<N: Into<Cow<'a, str>>, V: Into<Cow<'a, str>>>(
        mut self,
        name: N,
        value: V,
    ) -> Self {
        self.styles.0.push((name.into(), value.into()));
        self
    }

    pub fn maybe_add_style<N: Into<Cow<'a, str>>, V: Into<Cow<'a, str>>>(
        self,
        name: N,
        value: Option<V>,
    ) -> Self {
        if let Some(value) = value {
            self.add_style(name, value)
        } else {
            self
        }
    }
}

impl Tag<'_> {
    fn render_opening(&self, b: &mut RenderBuffer) {
        b.push('<');
        b.push_str(self.name);
        for (key, value) in self.attributes.iter() {
            b.push_tag_attribute(key, value);
        }
        if !self.classes.0.is_empty() {
            self.classes.render(b);
        }
        if !self.styles.0.is_empty() {
            self.styles.render(b);
        }
    }

    pub fn render_open(&self, b: &mut RenderBuffer) -> std::fmt::Result {
        self.render_opening(b);
        b.push('>');
        Ok(())
    }

    pub fn render_close(&self, b: &mut RenderBuffer) {
        b.push_str("</");
        b.push_str(self.name);
        b.push('>');
    }

    pub fn render_closed(&self, b: &mut RenderBuffer) -> std::fmt::Result {
        self.render_opening(b);
        b.push_str(" />");
        Ok(())
    }

    pub fn render_with<F>(&self, buf: &mut RenderBuffer, cb: F) -> std::fmt::Result
    where
        F: FnOnce(&mut RenderBuffer) -> std::fmt::Result,
    {
        self.render_open(buf)?;
        cb(buf)?;
        self.render_close(buf);
        Ok(())
    }

    pub fn render_text(&self, buf: &mut RenderBuffer, value: &str) -> std::fmt::Result {
        self.render_open(buf)?;
        buf.push_str(value);
        self.render_close(buf);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_attribute_replaces_value_in_place() {
        let tag = Tag::new("div")
            .add_attribute("a", "1")
            .add_attribute("b", "2")
            .add_attribute("a", "3");
        let mut buf = RenderBuffer::default();
        tag.render_open(&mut buf).unwrap();
        assert_eq!(buf.as_ref(), "<div a=\"3\" b=\"2\">");
    }

    #[test]
    fn duplicate_class_is_deduped() {
        let tag = Tag::new("div").add_class("a").add_class("b").add_class("a");
        let mut buf = RenderBuffer::default();
        tag.render_open(&mut buf).unwrap();
        assert_eq!(buf.as_ref(), "<div class=\"a b\">");
    }
}
