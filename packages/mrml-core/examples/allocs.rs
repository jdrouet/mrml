//! Throwaway dhat profiling harness: one phase per process.
//! usage: cargo run --release -p mrml --example allocs -- [render|parse]
use std::alloc::{GlobalAlloc, Layout};
use std::sync::atomic::{AtomicU64, Ordering};

use dhat::Alloc;

static COUNT: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);

struct CountingAlloc {
    inner: Alloc,
}

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        COUNT.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(layout.size() as u64, Ordering::Relaxed);
        self.inner.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        self.inner.dealloc(ptr, layout)
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        COUNT.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(layout.size() as u64, Ordering::Relaxed);
        self.inner.alloc_zeroed(layout)
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        self.inner.realloc(ptr, layout, new_size)
    }
}

#[global_allocator]
static ALLOC: CountingAlloc = CountingAlloc { inner: Alloc };

fn main() {
    let phase = std::env::args().nth(1).unwrap_or_else(|| "render".into());
    let input = include_str!("../resources/template/amario.mjml");
    let opts = mrml::prelude::render::RenderOptions::default();

    let profiler = dhat::Profiler::builder()
        .file_name(format!("dhat-{phase}.out"))
        .build();

    match phase.as_str() {
        "parse" => {
            for _ in 0..1 {
                let _ = mrml::parse(input).unwrap();
            }
        }
        _ => {
            // parse once (warm, counted too — attribute by backtrace later)
            let root = mrml::parse(input).unwrap().element;
            let _ = root.render(&opts).unwrap();
        }
    }
    drop(profiler);
    println!(
        "{} allocs, {} bytes",
        COUNT.load(Ordering::Relaxed),
        BYTES.load(Ordering::Relaxed)
    );
}
