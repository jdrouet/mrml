use crate::comment::Comment;
use crate::mj_accordion::MjAccordion;
use crate::mj_button::MjButton;
#[cfg(feature = "render")]
use crate::mj_carousel::render::MjCarouselExtra;
use crate::mj_carousel::MjCarousel;
#[cfg(feature = "render")]
use crate::mj_column::render::MjColumnExtra;
use crate::mj_column::MjColumn;
use crate::mj_divider::MjDivider;
use crate::mj_group::MjGroup;
use crate::mj_hero::MjHero;
use crate::mj_image::MjImage;
use crate::mj_include::body::MjIncludeBody;
#[cfg(feature = "render")]
use crate::mj_navbar::render::MjNavbarExtra;
use crate::mj_navbar::MjNavbar;
use crate::mj_raw::MjRaw;
use crate::mj_section::MjSection;
use crate::mj_social::MjSocial;
use crate::mj_spacer::MjSpacer;
use crate::mj_table::MjTable;
use crate::mj_text::MjText;
use crate::mj_wrapper::MjWrapper;
use crate::node::Node;
#[cfg(feature = "render")]
use crate::prelude::hash::Map;
#[cfg(feature = "render")]
use crate::prelude::render::{render_dispatch, Render, RenderContext, Renderable, Renderer};
use crate::text::Text;

#[derive(Clone, Debug)]
#[cfg_attr(feature = "json", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "json", serde(untagged))]
#[cfg_attr(feature = "print", enum_dispatch::enum_dispatch)]
pub enum MjBodyChild {
    Comment(Comment),
    MjAccordion(MjAccordion),
    MjButton(MjButton),
    MjCarousel(MjCarousel),
    MjColumn(MjColumn),
    MjDivider(MjDivider),
    MjGroup(MjGroup),
    MjHero(MjHero),
    MjInclude(MjIncludeBody),
    MjImage(MjImage),
    MjNavbar(MjNavbar),
    MjRaw(MjRaw),
    MjSection(MjSection),
    MjSocial(MjSocial),
    MjSpacer(MjSpacer),
    MjTable(MjTable),
    MjText(MjText),
    MjWrapper(MjWrapper),
    Node(Node<MjBodyChild>),
    Text(Text),
}

#[cfg(feature = "render")]
impl MjBodyChild {
    /// Number of child slots the child takes in its parent child list: an
    /// `mj-include` is replaced by the children of its fragment, so it
    /// occupies as many slots as the fragment has children.
    /// Mirrors `MjIncludeBodyChild::slot_count`.
    pub(crate) fn slot_count(&self) -> usize {
        match self {
            Self::MjInclude(include) => include
                .0
                .children
                .iter()
                .map(|child| child.slot_count())
                .sum(),
            _ => 1,
        }
    }

    /// Same as [`slot_count`](Self::slot_count), counting only the raw
    /// slots: the raw children of an included fragment are raw slots of the
    /// parent.
    pub(crate) fn raw_slot_count(&self) -> usize {
        match self {
            Self::MjInclude(include) => include
                .0
                .children
                .iter()
                .map(|child| child.raw_slot_count())
                .sum(),
            _ => usize::from(self.is_raw()),
        }
    }
}

#[cfg(feature = "render")]
impl<'render, 'root: 'render> Renderable<'render, 'root> for MjBodyChild {
    fn is_raw(&self) -> bool {
        match self {
            Self::Comment(elt) => elt.is_raw(),
            Self::MjAccordion(elt) => elt.is_raw(),
            Self::MjButton(elt) => elt.is_raw(),
            Self::MjCarousel(elt) => elt.is_raw(),
            Self::MjColumn(elt) => elt.is_raw(),
            Self::MjDivider(elt) => elt.is_raw(),
            Self::MjGroup(elt) => elt.is_raw(),
            Self::MjHero(elt) => elt.is_raw(),
            Self::MjInclude(elt) => elt.is_raw(),
            Self::MjImage(elt) => elt.is_raw(),
            Self::MjNavbar(elt) => elt.is_raw(),
            Self::MjRaw(elt) => elt.is_raw(),
            Self::MjSection(elt) => elt.is_raw(),
            Self::MjSocial(elt) => elt.is_raw(),
            Self::MjSpacer(elt) => elt.is_raw(),
            Self::MjTable(elt) => elt.is_raw(),
            Self::MjText(elt) => elt.is_raw(),
            Self::MjWrapper(elt) => elt.is_raw(),
            Self::Node(elt) => elt.is_raw(),
            Self::Text(elt) => elt.is_raw(),
        }
    }

    fn renderer(
        &'root self,
        context: &'root RenderContext<'root>,
    ) -> Box<dyn Render<'root> + 'render> {
        match self {
            Self::Comment(elt) => elt.renderer(context),
            Self::MjAccordion(elt) => elt.renderer(context),
            Self::MjButton(elt) => elt.renderer(context),
            Self::MjCarousel(elt) => elt.renderer(context),
            Self::MjColumn(elt) => elt.renderer(context),
            Self::MjDivider(elt) => elt.renderer(context),
            Self::MjGroup(elt) => elt.renderer(context),
            Self::MjHero(elt) => elt.renderer(context),
            Self::MjInclude(elt) => elt.renderer(context),
            Self::MjImage(elt) => elt.renderer(context),
            Self::MjNavbar(elt) => elt.renderer(context),
            Self::MjRaw(elt) => elt.renderer(context),
            Self::MjSection(elt) => elt.renderer(context),
            Self::MjSocial(elt) => elt.renderer(context),
            Self::MjSpacer(elt) => elt.renderer(context),
            Self::MjTable(elt) => elt.renderer(context),
            Self::MjText(elt) => elt.renderer(context),
            Self::MjWrapper(elt) => elt.renderer(context),
            Self::Node(elt) => elt.renderer(context),
            Self::Text(elt) => elt.renderer(context),
        }
    }
}

#[cfg(feature = "render")]
render_dispatch! {
    MjBodyChildRenderer,
    MjBodyChild,
    Comment(Comment, ()) => |c, e| Renderer::new(c, e, ()),
    MjAccordion(MjAccordion, ()) => |c, e| Renderer::new(c, e, ()),
    MjButton(MjButton, ()) => |c, e| Renderer::new(c, e, ()),
    MjCarousel(MjCarousel, MjCarouselExtra) => |c, e| Renderer::new(c, e, MjCarouselExtra { id: c.generator.next_id() }),
    MjColumn(MjColumn, MjColumnExtra<'root>) => |c, e| Renderer::new(c, e, MjColumnExtra { attributes: Map::default() }),
    MjDivider(MjDivider, ()) => |c, e| Renderer::new(c, e, ()),
    MjGroup(MjGroup, ()) => |c, e| Renderer::new(c, e, ()),
    MjHero(MjHero, ()) => |c, e| Renderer::new(c, e, ()),
    MjInclude(MjIncludeBody, ()) => |c, e| Renderer::new(c, e, ()),
    MjImage(MjImage, ()) => |c, e| Renderer::new(c, e, ()),
    MjNavbar(MjNavbar, MjNavbarExtra) => |c, e| Renderer::new(c, e, MjNavbarExtra { id: c.generator.next_id() }),
    MjRaw(MjRaw, ()) => |c, e| Renderer::new(c, e, ()),
    MjSection(MjSection, ()) => |c, e| Renderer::new(c, e, ()),
    MjSocial(MjSocial, ()) => |c, e| Renderer::new(c, e, ()),
    MjSpacer(MjSpacer, ()) => |c, e| Renderer::new(c, e, ()),
    MjTable(MjTable, ()) => |c, e| Renderer::new(c, e, ()),
    MjText(MjText, ()) => |c, e| Renderer::new(c, e, ()),
    MjWrapper(MjWrapper, ()) => |c, e| Renderer::new(c, e, ()),
    Node(Node<MjBodyChild>, ()) => |c, e| Renderer::new(c, e, ()),
    Text(Text, ()) => |c, e| Renderer::new(c, e, ()),
}
