use std::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion};
use mrml::prelude::render::RenderOptions;

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("../resources/compare/success/", $name, ".mjml")),
        )
    };
}

/// One small template per component, so a regression in a single component
/// shows up in its own benchmark.
const FIXTURES: &[(&str, &str)] = &[
    fixture!("mj-accordion"),
    fixture!("mj-attributes"),
    fixture!("mj-button"),
    fixture!("mj-carousel"),
    fixture!("mj-column"),
    fixture!("mj-divider"),
    fixture!("mj-group"),
    fixture!("mj-hero"),
    fixture!("mj-image"),
    fixture!("mj-navbar"),
    fixture!("mj-raw"),
    fixture!("mj-section"),
    fixture!("mj-social"),
    fixture!("mj-spacer"),
    fixture!("mj-style"),
    fixture!("mj-table"),
    fixture!("mj-text"),
    fixture!("mj-wrapper"),
];

fn render(input: &str, opts: &RenderOptions) -> String {
    let root = mrml::mjml::Mjml::parse(input).unwrap();
    root.element.render(opts).unwrap()
}

fn criterion_benchmark(c: &mut Criterion) {
    let opts = RenderOptions::default();
    let mut group = c.benchmark_group("component");
    for (name, data) in FIXTURES {
        group.bench_function(*name, |b| {
            b.iter(|| render(black_box(data), black_box(&opts)))
        });
    }
    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
