mod children;
#[cfg(feature = "json")]
mod json;
#[cfg(feature = "parse")]
mod parse;
#[cfg(feature = "print")]
mod print;
#[cfg(feature = "render")]
mod render;

use std::marker::PhantomData;

pub use children::MjBodyChild;
#[cfg(feature = "render")]
pub(crate) use children::MjBodyChildRenderer;

use crate::prelude::{Component, StaticTag};

pub const NAME: &str = "mj-body";

pub struct MjBodyTag;

impl StaticTag for MjBodyTag {
    fn static_tag() -> &'static str {
        NAME
    }
}

pub type MjBody = Component<PhantomData<MjBodyTag>, crate::prelude::AttributeMap, Vec<MjBodyChild>>;
