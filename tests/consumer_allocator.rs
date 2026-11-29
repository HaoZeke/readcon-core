//! A program that links readcon-core chooses its own allocator.
//!
//! This test is that program: it installs a global allocator of its own and
//! reads a frame. Two global allocators in one program are a build error, so
//! the test builds only while readcon-core, with its default features,
//! installs none. With the `global-allocator` feature the crate installs
//! mimalloc, and the test is left out.

#![cfg(not(feature = "global-allocator"))]

use readcon_core::iterators::ConFrameIterator;
use readcon_core::types::ConFrameBuilder;
use readcon_core::writer::write_frames_to_string;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counting;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is passed to the system allocator unchanged.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

#[test]
fn the_consumer_s_allocator_serves_the_library() {
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    let mut builder = ConFrameBuilder::new([10.0, 10.0, 10.0], [90.0, 90.0, 90.0]);
    builder.add_atom("Cu", 0.0, 0.0, 0.0, [false; 3], 0, 63.546);
    builder.add_atom("H", 1.2, 0.0, 0.0, [false; 3], 1, 1.008);
    let frame = builder.build().expect("frame");
    let text = write_frames_to_string(&[frame]).expect("write");
    let back = ConFrameIterator::from_bytes(text.as_bytes())
        .next()
        .expect("one frame")
        .expect("parse");
    assert_eq!(back.atom_data.len(), 2);
    // The library allocated, and it allocated through this program's
    // allocator: there is no other one in the process.
    assert!(ALLOCATIONS.load(Ordering::Relaxed) > before);
}
