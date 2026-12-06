//! `HotKeyTriggers::read` must not allocate for more triggers than its input holds.
//!
//! A test binary of its own: it replaces the global allocator with one that records
//! the largest single request, the way libFuzzer's `-malloc_limit_mb` watches
//! allocations (fuzz/).

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use xim_parser::{HotKeyTriggers, read};

struct RecordLargest;

static LARGEST: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for RecordLargest {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LARGEST.fetch_max(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: RecordLargest = RecordLargest;

/// A count of 2^20 triggers and nothing after it. Before the fix, read reserved
/// 16 MiB for the triggers and only then hit the end of the input; for a count of
/// `u32::MAX` it asked for 64 GiB, which libFuzzer reports as out-of-memory.
#[test]
fn hot_key_triggers_count_past_input_end_allocates_nothing_for_it() {
    let input = (1u32 << 20).to_ne_bytes();
    LARGEST.store(0, Ordering::Relaxed);
    let result = read::<HotKeyTriggers>(&input);
    let largest = LARGEST.load(Ordering::Relaxed);
    assert!(result.is_err());
    assert!(
        largest < 1 << 20,
        "read of 4 bytes asked for {largest} bytes at once"
    );
}
