//! Regression tests for https://github.com/jdrouet/mrml/issues/739
//! `<mj-include>` should not change how its content renders compared to
//! the same content written inline.
#![cfg(all(feature = "parse", feature = "render"))]

use mrml::prelude::parser::memory_loader::MemoryIncludeLoader;
use mrml::prelude::parser::ParserOptions;
use mrml::prelude::render::RenderOptions;

fn render(template: &str) -> String {
    let resolver = MemoryIncludeLoader::from(vec![(
        "./partial/_test_top.mjml",
        r##"<mj-section background-color="#234057">
  <mj-column>
    <mj-text align="center" color="white" font-size="28px" font-weight="bold">
      Header Text
    </mj-text>
  </mj-column>
</mj-section>"##,
    )]);
    let options = ParserOptions {
        include_loader: Box::new(resolver),
    };
    let parsed = mrml::parse_with_options(template, &options).expect("should parse");
    parsed
        .element
        .render(&RenderOptions::default())
        .expect("should render")
}

/// The exact reproduction of the issue: an `<mj-section>` included directly
/// inside `<mj-body>` must render like the same section written inline
/// (constrained to the 600px body width, not full-width). Characterization
/// guard for the original report (the width part was fixed by #696); the
/// test below guards the sibling context forwarding fixed here.
#[test]
fn included_section_renders_like_inline() {
    let included = r##"<mjml>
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
</mjml>"##;

    let inline = r##"<mjml>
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
</mjml>"##;

    html_compare::assert_similar(&render(inline), &render(included));
}

/// count the `mj-column-per-*` classes carried by the rendered column
/// divs (the head CSS rules mention them too but without a `"` right
/// after the class name)
fn column_classes(html: &str) -> (usize, usize) {
    let per_50 = html.match_indices("mj-column-per-50\"").count();
    let per_100 = html.match_indices("mj-column-per-100\"").count();
    (per_50, per_100)
}

/// A column included inside a section shares the section child list with
/// its inline siblings: it must get the same width class it would have if
/// written inline, not believe it is the section's only column.
#[test]
fn included_column_in_section_gets_section_width() {
    let resolver = MemoryIncludeLoader::from(vec![(
        "col.mjml",
        r#"<mj-column><mj-text>a</mj-text></mj-column>"#,
    )]);
    let options = ParserOptions {
        include_loader: Box::new(resolver),
    };

    let render_with = |template: &str| {
        let parsed = mrml::parse_with_options(template, &options).expect("should parse");
        parsed
            .element
            .render(&RenderOptions::default())
            .expect("should render")
    };

    let included = render_with(
        r##"<mjml><mj-body>
  <mj-section>
    <mj-include path="col.mjml" />
    <mj-column><mj-text>b</mj-text></mj-column>
  </mj-section>
</mj-body></mjml>"##,
    );

    let inline = render_with(
        r##"<mjml><mj-body>
  <mj-section>
    <mj-column><mj-text>a</mj-text></mj-column>
    <mj-column><mj-text>b</mj-text></mj-column>
  </mj-section>
</mj-body></mjml>"##,
    );

    // two columns at 50% each, whether included or written inline
    assert_eq!(column_classes(&included), column_classes(&inline));
    assert_eq!(column_classes(&included), (2, 0));
}

/// A parent that sets no sibling context (`mj-table` sets only the index)
/// must forward the same default to the fragment children they would get
/// written inline: a fragment of two columns under a table is no more two
/// columns of the table than the same columns written inline.
#[test]
fn included_columns_under_table_match_inline() {
    let resolver = MemoryIncludeLoader::from(vec![(
        "cols.mjml",
        r#"<mj-column><mj-text>a</mj-text></mj-column><mj-column><mj-text>b</mj-text></mj-column>"#,
    )]);
    let options = ParserOptions {
        include_loader: Box::new(resolver),
    };
    let render_with = |template: &str| {
        mrml::parse_with_options(template, &options)
            .expect("should parse")
            .element
            .render(&RenderOptions::default())
            .expect("should render")
    };

    let included = render_with(
        r##"<mjml><mj-body>
  <mj-table>
    <mj-include path="cols.mjml" />
  </mj-table>
</mj-body></mjml>"##,
    );
    let inline = render_with(
        r##"<mjml><mj-body>
  <mj-table>
    <mj-column><mj-text>a</mj-text></mj-column>
    <mj-column><mj-text>b</mj-text></mj-column>
  </mj-table>
</mj-body></mjml>"##,
    );

    assert_eq!(column_classes(&included), column_classes(&inline));
    assert_eq!(column_classes(&included), (0, 2));
}

/// An empty fragment removes the include slot without confusing the
/// sibling counts of the remaining children.
#[test]
fn empty_fragment() {
    let resolver = MemoryIncludeLoader::from(vec![("empty.mjml", "")]);
    let options = ParserOptions {
        include_loader: Box::new(resolver),
    };

    let included = mrml::parse_with_options(
        r##"<mjml><mj-body>
  <mj-section>
    <mj-include path="empty.mjml" />
    <mj-column><mj-text>b</mj-text></mj-column>
  </mj-section>
</mj-body></mjml>"##,
        &options,
    )
    .expect("should parse")
    .element
    .render(&RenderOptions::default())
    .expect("should render");

    // the remaining column is the section's only column
    assert_eq!(column_classes(&included), (1, 0));
}
