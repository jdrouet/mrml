//! Regression tests for https://github.com/jdrouet/mrml/issues/739
//! `<mj-include>` should not change how its content renders compared to
//! the same content written inline.
#![cfg(all(feature = "parse", feature = "render"))]

use mrml::prelude::parser::memory_loader::MemoryIncludeLoader;
use mrml::prelude::parser::ParserOptions;
use mrml::prelude::render::RenderOptions;

const HEADER_SECTION: &str = r##"<mj-section background-color="#234057">
  <mj-column>
    <mj-text align="center" color="white" font-size="28px" font-weight="bold">
      Header Text
    </mj-text>
  </mj-column>
</mj-section>"##;

fn render_with(entries: Vec<(&str, &str)>, template: &str) -> String {
    let options = ParserOptions {
        include_loader: Box::new(MemoryIncludeLoader::from(entries)),
    };
    mrml::parse_with_options(template, &options)
        .expect("should parse")
        .element
        .render(&RenderOptions::default())
        .expect("should render")
}

/// The `mj-column-per-*` classes carried by the rendered column divs, in
/// document order (the head CSS rules mention them too but without the
/// `mj-outlook-group-fix` prefix and the closing quote).
fn column_classes(html: &str) -> Vec<String> {
    const PREFIX: &str = "mj-outlook-group-fix mj-column-per-";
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
}

/// The exact reproduction of the issue: an `<mj-section>` included directly
/// inside `<mj-body>` must render like the same section written inline
/// (constrained to the 600px body width, not full-width). Characterization
/// guard for the original report (the width part was fixed by #696); the
/// tests below guard the sibling context forwarding fixed here.
#[test]
fn included_section_renders_like_inline() {
    let included = render_with(
        vec![("./partial/_test_top.mjml", HEADER_SECTION)],
        r##"<mjml>
  <mj-head>
    <mj-title>Title text</mj-title>
  </mj-head>
  <mj-body background-color="#e7f0f7">
    <mj-include path="./partial/_test_top.mjml" />

    <mj-section background-color="white">
      <mj-column>
        <mj-text color="#526077" font-size="16px" align="center">
          Body text
        </mj-text>
      </mj-column>
    </mj-section>
  </mj-body>
</mjml>"##,
    );

    let inline = render_with(
        vec![],
        r##"<mjml>
  <mj-head>
    <mj-title>Title text</mj-title>
  </mj-head>
  <mj-body background-color="#e7f0f7">
    <mj-section background-color="#234057">
      <mj-column>
        <mj-text align="center" color="white" font-size="28px" font-weight="bold">
          Header Text
        </mj-text>
      </mj-column>
    </mj-section>

    <mj-section background-color="white">
      <mj-column>
        <mj-text color="#526077" font-size="16px" align="center">
          Body text
        </mj-text>
      </mj-column>
    </mj-section>
  </mj-body>
</mjml>"##,
    );

    html_compare::assert_similar(&inline, &included);
}

/// A column included inside a section shares the section child list with
/// its inline siblings: it must get the same width class it would have if
/// written inline, not believe it is the section's only column.
#[test]
fn included_column_in_section_gets_section_width() {
    let included = render_with(
        vec![("col.mjml", r#"<mj-column><mj-text>a</mj-text></mj-column>"#)],
        r##"<mjml><mj-body>
  <mj-section>
    <mj-include path="col.mjml" />
    <mj-column><mj-text>b</mj-text></mj-column>
  </mj-section>
</mj-body></mjml>"##,
    );

    let inline = render_with(
        vec![],
        r##"<mjml><mj-body>
  <mj-section>
    <mj-column><mj-text>a</mj-text></mj-column>
    <mj-column><mj-text>b</mj-text></mj-column>
  </mj-section>
</mj-body></mjml>"##,
    );

    // two columns at 50% each, whether included or written inline
    assert_eq!(column_classes(&included), column_classes(&inline));
    assert_eq!(column_classes(&included).len(), 2);
    assert!(column_classes(&included)
        .iter()
        .all(|c| c == "mj-column-per-50"));
}

/// The parent counts the include slot as many slots as the fragment has
/// children, so the parent's own inline siblings share the same total: an
/// included two-column fragment next to one inline column renders three
/// columns of a third, like the same three columns written inline.
#[test]
fn parent_counts_fragment_children_in_sibling_counts() {
    let included = render_with(
        vec![(
            "cols.mjml",
            r#"<mj-column><mj-text>a</mj-text></mj-column><mj-column><mj-text>b</mj-text></mj-column>"#,
        )],
        r##"<mjml><mj-body>
  <mj-section>
    <mj-include path="cols.mjml" />
    <mj-column><mj-text>c</mj-text></mj-column>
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

    assert_eq!(column_classes(&included), column_classes(&inline));
    assert_eq!(column_classes(&included).len(), 3);
}

/// A parent that sets no sibling context (`mj-table` sets only the index,
/// `mj-button` nothing) must forward the same defaults to the fragment
/// children they would get written inline: a fragment of two columns under
/// a table is no more two columns of the table than the same columns
/// written inline.
#[test]
fn included_columns_under_table_match_inline() {
    let included = render_with(
        vec![(
            "cols.mjml",
            r#"<mj-column><mj-text>a</mj-text></mj-column><mj-column><mj-text>b</mj-text></mj-column>"#,
        )],
        r##"<mjml><mj-body>
  <mj-table>
    <mj-include path="cols.mjml" />
  </mj-table>
</mj-body></mjml>"##,
    );

    let inline = render_with(
        vec![],
        r##"<mjml><mj-body>
  <mj-table>
    <mj-column><mj-text>a</mj-text></mj-column>
    <mj-column><mj-text>b</mj-text></mj-column>
  </mj-table>
</mj-body></mjml>"##,
    );

    assert_eq!(column_classes(&included), column_classes(&inline));
    assert!(column_classes(&included)
        .iter()
        .all(|c| c == "mj-column-per-100"));
}

/// Guard for the raw gating (#743): under a context-less parent, a fragment
/// raw child (a comment is raw) must not eat the column slot and render it
/// at `per-inf`. Main happened to render `per-100` here by forwarding the
/// fragment-internal counts, so this guards the fix rather than the old bug.
#[test]
fn included_raw_child_under_table_match_inline() {
    let included = render_with(
        vec![(
            "col.mjml",
            "<mj-column><mj-text>a</mj-text></mj-column><!-- a comment -->",
        )],
        r##"<mjml><mj-body>
  <mj-table>
    <mj-include path="col.mjml" />
  </mj-table>
</mj-body></mjml>"##,
    );

    let inline = render_with(
        vec![],
        r##"<mjml><mj-body>
  <mj-table>
    <mj-column><mj-text>a</mj-text></mj-column>
    <!-- a comment -->
  </mj-table>
</mj-body></mjml>"##,
    );

    assert_eq!(column_classes(&included), column_classes(&inline));
    assert_eq!(column_classes(&included), vec!["mj-column-per-100"]);
}

/// An empty fragment removes the include slot without confusing the
/// sibling counts of the remaining children.
#[test]
fn empty_fragment() {
    let included = render_with(
        vec![("empty.mjml", "")],
        r##"<mjml><mj-body>
  <mj-section>
    <mj-include path="empty.mjml" />
    <mj-column><mj-text>b</mj-text></mj-column>
  </mj-section>
</mj-body></mjml>"##,
    );

    // the remaining column is the section's only column
    assert_eq!(column_classes(&included), vec!["mj-column-per-100"]);
}
