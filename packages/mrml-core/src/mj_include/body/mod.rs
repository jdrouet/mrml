#[cfg(feature = "json")]
mod json;
#[cfg(feature = "parse")]
mod parse;
#[cfg(feature = "print")]
mod print;
#[cfg(feature = "render")]
mod render;

use std::marker::PhantomData;

use crate::prelude::{Component, StaticTag};

#[derive(Clone, Debug)]
#[cfg_attr(feature = "json", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "json", serde(untagged))]
pub enum MjIncludeBodyChild {
    Comment(crate::comment::Comment),
    MjAccordion(crate::mj_accordion::MjAccordion),
    MjButton(crate::mj_button::MjButton),
    MjCarousel(crate::mj_carousel::MjCarousel),
    MjColumn(crate::mj_column::MjColumn),
    MjDivider(crate::mj_divider::MjDivider),
    MjGroup(crate::mj_group::MjGroup),
    MjHero(crate::mj_hero::MjHero),
    MjImage(crate::mj_image::MjImage),
    /// An include nested in an included fragment, like `MjBodyChild`.
    MjInclude(MjIncludeBody),
    MjNavbar(crate::mj_navbar::MjNavbar),
    MjRaw(crate::mj_raw::MjRaw),
    MjSection(crate::mj_section::MjSection),
    MjSocial(crate::mj_social::MjSocial),
    MjSpacer(crate::mj_spacer::MjSpacer),
    MjTable(crate::mj_table::MjTable),
    MjText(crate::mj_text::MjText),
    MjWrapper(crate::mj_wrapper::MjWrapper),
    Node(crate::node::Node<crate::mj_body::MjBodyChild>),
    Text(crate::text::Text),
}

#[cfg(feature = "render")]
use crate::prelude::hash::Map;
#[cfg(feature = "render")]
use crate::prelude::render::{render_dispatch, Renderer};

#[cfg(feature = "render")]
render_dispatch! {
    MjIncludeBodyChildRenderer,
    MjIncludeBodyChild,
    Comment(crate::comment::Comment, ()) => |c, e| Renderer::new(c, e, ()),
    MjAccordion(crate::mj_accordion::MjAccordion, ()) => |c, e| Renderer::new(c, e, ()),
    MjButton(crate::mj_button::MjButton, ()) => |c, e| Renderer::new(c, e, ()),
    MjCarousel(crate::mj_carousel::MjCarousel, crate::mj_carousel::render::MjCarouselExtra) => |c, e| Renderer::new(c, e, crate::mj_carousel::render::MjCarouselExtra { id: c.generator.next_id() }),
    MjColumn(crate::mj_column::MjColumn, crate::mj_column::render::MjColumnExtra<'root>) => |c, e| Renderer::new(c, e, crate::mj_column::render::MjColumnExtra { attributes: Map::default() }),
    MjDivider(crate::mj_divider::MjDivider, ()) => |c, e| Renderer::new(c, e, ()),
    MjGroup(crate::mj_group::MjGroup, ()) => |c, e| Renderer::new(c, e, ()),
    MjHero(crate::mj_hero::MjHero, ()) => |c, e| Renderer::new(c, e, ()),
    MjImage(crate::mj_image::MjImage, ()) => |c, e| Renderer::new(c, e, ()),
    MjInclude(crate::mj_include::body::MjIncludeBody, ()) => |c, e| Renderer::new(c, e, ()),
    MjNavbar(crate::mj_navbar::MjNavbar, crate::mj_navbar::render::MjNavbarExtra) => |c, e| Renderer::new(c, e, crate::mj_navbar::render::MjNavbarExtra { id: c.generator.next_id() }),
    MjRaw(crate::mj_raw::MjRaw, ()) => |c, e| Renderer::new(c, e, ()),
    MjSection(crate::mj_section::MjSection, ()) => |c, e| Renderer::new(c, e, ()),
    MjSocial(crate::mj_social::MjSocial, ()) => |c, e| Renderer::new(c, e, ()),
    MjSpacer(crate::mj_spacer::MjSpacer, ()) => |c, e| Renderer::new(c, e, ()),
    MjTable(crate::mj_table::MjTable, ()) => |c, e| Renderer::new(c, e, ()),
    MjText(crate::mj_text::MjText, ()) => |c, e| Renderer::new(c, e, ()),
    MjWrapper(crate::mj_wrapper::MjWrapper, ()) => |c, e| Renderer::new(c, e, ()),
    Node(crate::node::Node<crate::mj_body::MjBodyChild>, ()) => |c, e| Renderer::new(c, e, ()),
    Text(crate::text::Text, ()) => |c, e| Renderer::new(c, e, ()),
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "json", serde(rename_all = "snake_case"))]
#[derive(Default)]
pub enum MjIncludeBodyKind {
    #[default]
    Mjml,
    Html,
}

impl AsRef<str> for MjIncludeBodyKind {
    fn as_ref(&self) -> &str {
        match self {
            Self::Html => "html",
            Self::Mjml => "mjml",
        }
    }
}

#[cfg(any(feature = "json", feature = "print"))]
impl MjIncludeBodyKind {
    fn is_default(&self) -> bool {
        matches!(self, Self::Mjml)
    }
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "json", derive(serde::Deserialize, serde::Serialize))]
pub struct MjIncludeBodyAttributes {
    pub path: String,
    #[cfg_attr(
        feature = "json",
        serde(
            default,
            rename = "type",
            skip_serializing_if = "MjIncludeBodyKind::is_default"
        )
    )]
    pub kind: MjIncludeBodyKind,
}

#[cfg(test)]
impl MjIncludeBodyAttributes {
    pub fn new<P: Into<String>>(path: P) -> Self {
        Self {
            path: path.into(),
            kind: Default::default(),
        }
    }

    pub fn with_kind(mut self, kind: MjIncludeBodyKind) -> Self {
        self.kind = kind;
        self
    }
}

pub struct MjIncludeBodyTag;

impl StaticTag for MjIncludeBodyTag {
    fn static_tag() -> &'static str {
        super::NAME
    }
}

pub type MjIncludeBodyInner =
    Component<PhantomData<MjIncludeBodyTag>, MjIncludeBodyAttributes, Vec<MjIncludeBodyChild>>;

#[derive(Debug, Clone)]
#[cfg_attr(feature = "json", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "json", serde(transparent))]
pub struct MjIncludeBody(pub MjIncludeBodyInner);

impl MjIncludeBody {
    #[inline]
    pub fn new(attributes: MjIncludeBodyAttributes, children: Vec<MjIncludeBodyChild>) -> Self {
        Self(MjIncludeBodyInner::new(attributes, children))
    }
}

#[cfg(test)]
mod tests {
    use crate::mj_include::body::{MjIncludeBody, MjIncludeBodyAttributes, MjIncludeBodyKind};

    #[test]
    fn should_debug() {
        let element = MjIncludeBody::new(
            MjIncludeBodyAttributes::new("partial.mjml").with_kind(MjIncludeBodyKind::Mjml),
            Default::default(),
        );
        let _ = format!("{element:?}");
    }
}
