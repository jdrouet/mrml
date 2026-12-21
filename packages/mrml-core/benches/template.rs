use std::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion};
use mrml::mjml::Mjml;
use mrml::prelude::print::Printable;
use mrml::prelude::render::RenderOptions;

const TEMPLATES: &[(&str, &str)] = &[
    (
        "air-astana",
        include_str!("../resources/template/air-astana.mjml"),
    ),
    ("amario", include_str!("../resources/template/amario.mjml")),
];

const AMARIO_JSON: &str = include_str!("../resources/template/amario.json");

fn parse(input: &str) -> Mjml {
    mrml::parse(input).unwrap().element
}

fn bench_parse_and_render(c: &mut Criterion) {
    let opts = RenderOptions::default();
    let mut group = c.benchmark_group("parse_and_render");
    for (name, data) in TEMPLATES {
        group.bench_function(*name, |b| {
            b.iter(|| parse(black_box(data)).render(black_box(&opts)).unwrap())
        });
    }
    group.finish();
}

fn bench_parse(c: &mut Criterion) {
    let mut group = c.benchmark_group("parse");
    for (name, data) in TEMPLATES {
        group.bench_function(*name, |b| b.iter(|| parse(black_box(data))));
    }
    group.finish();
}

fn bench_render(c: &mut Criterion) {
    let opts = RenderOptions::default();
    let mut group = c.benchmark_group("render");
    for (name, data) in TEMPLATES {
        let root = parse(data);
        group.bench_function(*name, |b| {
            b.iter(|| black_box(&root).render(black_box(&opts)).unwrap())
        });
    }
    group.finish();
}

fn bench_print(c: &mut Criterion) {
    let mut group = c.benchmark_group("print");
    for (name, data) in TEMPLATES {
        let root = parse(data);
        group.bench_function(*name, |b| {
            b.iter(|| black_box(&root).print_pretty().unwrap())
        });
    }
    group.finish();
}

fn bench_json(c: &mut Criterion) {
    let mut group = c.benchmark_group("json");
    group.bench_function("amario/deserialize", |b| {
        b.iter(|| serde_json::from_str::<Mjml>(black_box(AMARIO_JSON)).unwrap())
    });
    let root: Mjml = serde_json::from_str(AMARIO_JSON).unwrap();
    group.bench_function("amario/serialize", |b| {
        b.iter(|| serde_json::to_string(black_box(&root)).unwrap())
    });
    group.finish();
}

criterion_group!(
    benches,
    bench_parse_and_render,
    bench_parse,
    bench_render,
    bench_print,
    bench_json
);
criterion_main!(benches);
