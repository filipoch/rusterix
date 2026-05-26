#![allow(dead_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use rusterix::binding::Binding;
use rusterix::decode::DecodeEventSink;
use rusterix::error::DecodeError;

pub use rusterix::typed::cat048 as latest;

pub fn cat048_binding() -> Binding {
    latest::binding()
}

pub fn fixed_block_one_record() -> Vec<u8> {
    vec![48, 0, 9, 0xC0, 0xAA, 0xBB, 0x01, 0x02, 0x03]
}

pub fn cat048_block_with_invalid_nested_fspec() -> Vec<u8> {
    vec![
        48, 0, 12, 0x01, 0x01, 0x01, 0x02, 0x05, 0x01, 0xDE, 0xAD, 0xBE,
    ]
}

struct CountingGlobalAlloc;

thread_local! {
    static ALLOC_PROBE_ENABLED: Cell<bool> = const { Cell::new(false) };
    static ALLOC_CALLS: Cell<u64> = const { Cell::new(0) };
    static REALLOC_CALLS: Cell<u64> = const { Cell::new(0) };
}

#[global_allocator]
static GLOBAL_ALLOCATOR: CountingGlobalAlloc = CountingGlobalAlloc;

unsafe impl GlobalAlloc for CountingGlobalAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if ALLOC_PROBE_ENABLED.with(Cell::get) {
            ALLOC_CALLS.with(|calls| calls.set(calls.get().saturating_add(1)));
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if ALLOC_PROBE_ENABLED.with(Cell::get) {
            REALLOC_CALLS.with(|calls| calls.set(calls.get().saturating_add(1)));
        }
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

struct AllocProbeGuard {
    prev_enabled: bool,
    alloc_calls_start: u64,
    realloc_calls_start: u64,
}

impl AllocProbeGuard {
    fn new() -> Self {
        let prev_enabled = ALLOC_PROBE_ENABLED.with(Cell::get);
        let alloc_calls_start = ALLOC_CALLS.with(Cell::get);
        let realloc_calls_start = REALLOC_CALLS.with(Cell::get);
        ALLOC_PROBE_ENABLED.with(|enabled| enabled.set(true));
        Self {
            prev_enabled,
            alloc_calls_start,
            realloc_calls_start,
        }
    }

    fn calls_total(&self) -> u64 {
        ALLOC_CALLS
            .with(Cell::get)
            .saturating_sub(self.alloc_calls_start)
            + REALLOC_CALLS
                .with(Cell::get)
                .saturating_sub(self.realloc_calls_start)
    }
}

impl Drop for AllocProbeGuard {
    fn drop(&mut self) {
        ALLOC_PROBE_ENABLED.with(|enabled| enabled.set(self.prev_enabled));
    }
}

pub fn with_alloc_probe<R>(f: impl FnOnce() -> R) -> (R, u64) {
    let guard = AllocProbeGuard::new();
    let out = f();
    let calls = guard.calls_total();
    drop(guard);
    (out, calls)
}

#[derive(Default)]
pub struct CountingSink {
    pub records: usize,
}

impl DecodeEventSink for CountingSink {
    type Error = DecodeError;

    fn on_record_end(&mut self, _record_idx: u32) -> Result<(), DecodeError> {
        self.records += 1;
        Ok(())
    }
}
