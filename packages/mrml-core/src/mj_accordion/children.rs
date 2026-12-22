use crate::comment::Comment;
use crate::mj_accordion_element::MjAccordionElement;

#[derive(Clone, Debug)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "json", serde(untagged))]
#[cfg_attr(feature = "print", enum_dispatch::enum_dispatch)]
// The element variant carries an inline attribute map, much larger than
// `Comment`; boxing it would cost an allocation per element.
#[allow(clippy::large_enum_variant)]
pub enum MjAccordionChild {
    Comment(Comment),
    MjAccordionElement(MjAccordionElement),
}
