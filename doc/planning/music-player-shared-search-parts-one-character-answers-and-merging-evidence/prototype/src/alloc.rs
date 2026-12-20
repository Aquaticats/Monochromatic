//! Counting allocator for live and peak heap bytes in the measuring program.

// What: `GlobalAlloc` methods let this wrapper count bytes while still using the system allocator.
// Why: peak bytes during a merge must come from the real allocations, not an estimate.
/// Import an item used by this module.
use std::alloc::{
    GlobalAlloc,
    Layout,
    System,
};
// What: `AtomicUsize` holds live and peak counters shared by every thread.
// Why: search threads and a merge thread allocate at the same time.
/// Import an item used by this module.
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// Current live heap bytes allocated through the counting wrapper.
static LIVE: AtomicUsize = AtomicUsize::new(0);
/// Highest live heap bytes seen since the last reset.
static PEAK: AtomicUsize = AtomicUsize::new(0);

/// A global allocator that records live and peak bytes around the system allocator.
pub struct CountingAllocator;

/// Record a new live value and raise the peak when it grows.
fn note_alloc(size: usize) {
    let now: usize = LIVE.fetch_add(size, Ordering::SeqCst) + size;
    let mut peak: usize = PEAK.load(Ordering::SeqCst);
    while now > peak {
        match PEAK.compare_exchange(peak, now, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => break,
            Err(seen) => peak = seen,
        }
    }
}

/// Low the live value after a free without lower than zero.
fn note_free(size: usize) {
    let _previous: usize = LIVE.fetch_sub(size, Ordering::SeqCst);
}

/// What:
/// `unsafe impl GlobalAlloc` wires the counting wrapper into Rust's allocator calls.
/// Why:
/// the measuring program reads live and peak bytes from these counters.
unsafe impl GlobalAlloc for CountingAllocator {
    /// Allocate through the system allocator and count the requested size.
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer: *mut u8 = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            note_alloc(layout.size());
        }
        return pointer;
    }

    /// Free through the system allocator and remove the requested size.
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        note_free(layout.size());
        unsafe { System.dealloc(pointer, layout) };
    }

    /// Reallocate through the system allocator and adjust the live bytes by the size change.
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let next: *mut u8 = unsafe { System.realloc(pointer, layout, new_size) };
        if !next.is_null() {
            if new_size >= layout.size() {
                note_alloc(new_size - layout.size());
            } else {
                note_free(layout.size() - new_size);
            }
        }
        return next;
    }
}

/// Current live heap bytes.
pub fn live_bytes() -> usize {
    return LIVE.load(Ordering::SeqCst);
}

/// Highest live heap bytes since the last reset.
pub fn peak_bytes() -> usize {
    return PEAK.load(Ordering::SeqCst);
}

/// Reset the peak to the current live bytes before a measured section.
pub fn reset_peak() {
    PEAK.store(live_bytes(), Ordering::SeqCst);
}
