//! Static dispatch over child enums.
//!
//! Every component used to expose its renderer through
//! `Renderable::renderer`, i.e. a `Box<dyn Render<'root>>` allocated per
//! node. Child containers are enums, so the call sites can instead build a
//! monomorphic enum of renderers and dispatch statically — no per-node
//! allocation, no vtable indirect call.
//!
//! `render_dispatch!` generates, for one child enum:
//! - an enum with one `Renderer<'root, Element, Extra>` variant per child;
//! - a `new(child, context)` constructor (the per-variant expression builds the
//!   extra the same way the boxed `Renderable::renderer` did);
//! - a `Render<'root>` impl forwarding every overridden method, so the enum can
//!   be used anywhere a `dyn Render` was (setters, attributes, fragments).
//!   Methods with default bodies (`attribute_as_pixel`, `get_padding_*`, …) are
//!   inherited and go through the forwarded primitives.

macro_rules! render_dispatch {
    ($name:ident, $child:ident, $($variant:ident($ty:ty, $extra:ty) => $ctor:expr),+ $(,)?) => {
        #[doc = concat!("Static dispatch over `", stringify!($child), "` children: one renderer variant per child, no box per node.")]
        pub(crate) enum $name<'root> {
            $($variant($crate::prelude::render::Renderer<'root, $ty, $extra>),)+
        }

        impl<'root> $name<'root> {
            pub fn new(
                child: &'root $child,
                context: &'root $crate::prelude::render::RenderContext<'root>,
            ) -> Self {
                match child {
                    $($child::$variant(elt) => Self::$variant($ctor(context, elt)),)+
                }
            }
        }

        impl<'root> $crate::prelude::render::Render<'root> for $name<'root> {
            fn context(&self) -> &'root $crate::prelude::render::RenderContext<'root> {
                match self {
                    $(Self::$variant(r) => r.context()),+
                }
            }

            fn tag(&self) -> Option<&str> {
                match self {
                    $(Self::$variant(r) => r.tag()),+
                }
            }

            fn raw_attribute(&self, key: &str) -> Option<&'root str> {
                match self {
                    $(Self::$variant(r) => r.raw_attribute(key)),+
                }
            }

            fn raw_extra_attribute(&self, key: &str) -> Option<&'root str> {
                match self {
                    $(Self::$variant(r) => r.raw_extra_attribute(key)),+
                }
            }

            fn default_attribute(&self, key: &str) -> Option<&'static str> {
                match self {
                    $(Self::$variant(r) => r.default_attribute(key)),+
                }
            }

            fn attribute<'a>(&'a self, key: &str) -> Option<&'a str>
            where
                'root: 'a,
            {
                match self {
                    $(Self::$variant(r) => r.attribute(key)),+
                }
            }

            fn set_style<'a, 't>(
                &'a self,
                name: &str,
                tag: $crate::prelude::render::Tag<'t>,
            ) -> $crate::prelude::render::Tag<'t>
            where
                'root: 'a,
                'a: 't,
            {
                match self {
                    $(Self::$variant(r) => r.set_style(name, tag)),+
                }
            }

            fn get_width(&self) -> Option<$crate::helper::size::Size> {
                match self {
                    $(Self::$variant(r) => r.get_width()),+
                }
            }

            fn set_container_width(&mut self, width: Option<$crate::helper::size::Pixel>) {
                match self {
                    $(Self::$variant(r) => r.set_container_width(width)),+
                }
            }

            fn set_index(&mut self, index: usize) {
                match self {
                    $(Self::$variant(r) => r.set_index(index)),+
                }
            }

            fn set_siblings(&mut self, count: usize) {
                match self {
                    $(Self::$variant(r) => r.set_siblings(count)),+
                }
            }

            fn set_raw_siblings(&mut self, count: usize) {
                match self {
                    $(Self::$variant(r) => r.set_raw_siblings(count)),+
                }
            }

            fn add_extra_attribute(&mut self, key: &'root str, value: &'root str) {
                match self {
                    $(Self::$variant(r) => r.add_extra_attribute(key, value)),+
                }
            }

            fn render_fragment(
                &self,
                name: &str,
                cursor: &mut $crate::prelude::render::RenderCursor,
            ) -> Result<(), $crate::prelude::render::Error> {
                match self {
                    $(Self::$variant(r) => r.render_fragment(name, cursor)),+
                }
            }

            fn render(
                &self,
                cursor: &mut $crate::prelude::render::RenderCursor,
            ) -> Result<(), $crate::prelude::render::Error> {
                match self {
                    $(Self::$variant(r) => r.render(cursor)),+
                }
            }
        }
    };
}

pub(crate) use render_dispatch;
