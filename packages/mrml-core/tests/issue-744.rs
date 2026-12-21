//! Regression test for https://github.com/jdrouet/mrml/issues/744
//! An `<mj-include>` inside an included fragment must parse and render like
//! the same include written inline.
#![cfg(all(feature = "parse", feature = "render"))]

use mrml::prelude::parser::memory_loader::MemoryIncludeLoader;
use mrml::prelude::parser::ParserOptions;
use mrml::prelude::render::RenderOptions;

const SECTION: &str = r#"<mj-section>
  <mj-column>
    <mj-text>included section</mj-text>
  </mj-column>
</mj-section>"#;

fn render_with(entries: Vec<(&str, &str)>, template: &str) -> String {
    let options = ParserOptions {
        include_loader: Box::new(MemoryIncludeLoader::from(entries)),
    };
    let mjml = mrml::parse_with_options(template, &options)
        .expect("should parse")
        .element;
    mjml.render(&RenderOptions::default())
        .expect("should render")
}

/// The include of a fragment that itself includes must render like the same
/// content written inline (it used to fail at parse time: the fragment child
/// enum had no include variant).
#[test]
fn nested_include_renders_like_inline() {
    let nested = render_with(
        vec![
            ("outer.mjml", r#"<mj-include path="inner.mjml" />"#),
            ("inner.mjml", SECTION),
        ],
        r##"<mjml><mj-body>
  <mj-include path="outer.mjml" />
</mj-body></mjml>"##,
    );

    let inline = render_with(
        vec![],
        &format!("<mjml><mj-body>{SECTION}</mj-body></mjml>"),
    );

    html_compare::assert_similar(&inline, &nested);
}

/// The nested include keeps the sibling context of its parent fragment: a
/// nested column under an included section still shares the section width
/// with its inline siblings. Compared on column classes only: the Outlook
/// `<td>` wrapping is per fragment child, a known gap of the include slot
/// since #696, not of the sibling context.
#[test]
fn nested_include_shares_sibling_context() {
    let nested = render_with(
        vec![
            (
                "outer.mjml",
                r#"<mj-include path="cols.mjml" /><mj-column><mj-text>c</mj-text></mj-column>"#,
            ),
            (
                "cols.mjml",
                r#"<mj-column><mj-text>a</mj-text></mj-column><mj-column><mj-text>b</mj-text></mj-column>"#,
            ),
        ],
        r##"<mjml><mj-body>
  <mj-section>
    <mj-include path="outer.mjml" />
  </mj-section>
</mj-body></mjml>"##,
    );

    let inline = render_with(
        vec![],
        r##"<mjml><mj-body>
  <mj-section>
    <mj-column><mj-text>a</mj-text></mj-column>
    <mj-column><mj-text>b</mj-text></mj-column>
    <mj-column><mj-text>c</mj-text></mj-column>
  </mj-section>
</mj-body></mjml>"##,
    );

    const PREFIX: &str = "mj-outlook-group-fix mj-column-per-";
    let column_classes = |html: &str| -> Vec<String> {
        let mut classes = vec![];
        let mut rest = html;
        while let Some(index) = rest.find(PREFIX) {
            let after = &rest[index + PREFIX.len()..];
            match after.find('"') {
                Some(quote) => {
                    classes.push(format!("mj-column-per-{}", &after[..quote]));
                    rest = &after[quote + 1..];
                }
                None => break,
            }
        }
        classes
    };

    assert_eq!(column_classes(&nested), column_classes(&inline));
    assert_eq!(column_classes(&nested).len(), 3);
}
