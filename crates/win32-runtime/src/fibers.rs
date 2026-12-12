//! Fiber Local Storage (FLS) — the `FlsAlloc` family.
//!
//! The CRT and the game use FLS to attach per-thread data to a process-wide
//! slot. This is a real implementation: a 128-slot callback table shared by the
//! process, plus a per-thread value array whose destructor runs the registered
//! callbacks, as Windows does on thread exit.
//!
//! provenance: reimplemented — evidence: Win32 FLS API semantics and the
//! `FlsAlloc` import observed at the CRT entry.

use std::cell::RefCell;
use std::sync::Mutex;

/// `FLS_MAXIMUM_AVAILABLE`.
pub const FLS_MAX: usize = 128;
/// `FLS_OUT_OF_INDEXES`.
pub const FLS_OUT_OF_INDEXES: u32 = u32::MAX;

type FlsCallback = unsafe extern "win64" fn(*mut std::ffi::c_void);

static CALLBACKS: Mutex<[Option<usize>; FLS_MAX]> = Mutex::new([None; FLS_MAX]);

struct FlsState {
    values: [usize; FLS_MAX],
}

impl Drop for FlsState {
    fn drop(&mut self) {
        let callbacks = CALLBACKS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for (index, value) in self.values.iter().copied().enumerate() {
            if value == 0 {
                continue;
            }
            if let Some(callback) = callbacks[index] {
                // SAFETY: the callback was registered by the PE and is called
                // with the value that was stored for this thread.
                let callback: FlsCallback = unsafe { std::mem::transmute(callback) };
                unsafe { callback(value as *mut std::ffi::c_void) };
            }
        }
    }
}

thread_local! {
    static STATE: RefCell<FlsState> = const { RefCell::new(FlsState { values: [0; FLS_MAX] }) };
}

/// `DWORD FlsAlloc(PFLS_CALLBACK_FUNCTION callback)`
pub extern "win64" fn fls_alloc(callback: usize) -> u32 {
    let mut callbacks = CALLBACKS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    for (index, slot) in callbacks.iter_mut().enumerate() {
        if slot.is_none() {
            *slot = Some(callback);
            return index as u32;
        }
    }
    FLS_OUT_OF_INDEXES
}

/// `BOOL FlsFree(DWORD index)`
pub extern "win64" fn fls_free(index: u32) -> i32 {
    if index as usize >= FLS_MAX {
        return 0;
    }
    let mut callbacks = CALLBACKS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if callbacks[index as usize].take().is_some() {
        STATE.with(|state| state.borrow_mut().values[index as usize] = 0);
        1
    } else {
        0
    }
}

/// `PVOID FlsGetValue(DWORD index)`
pub extern "win64" fn fls_get_value(index: u32) -> usize {
    if index as usize >= FLS_MAX {
        return 0;
    }
    STATE.with(|state| state.borrow().values[index as usize])
}

/// `BOOL FlsSetValue(DWORD index, PVOID value)`
pub extern "win64" fn fls_set_value(index: u32, value: usize) -> i32 {
    if index as usize >= FLS_MAX {
        return 0;
    }
    let valid = CALLBACKS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())[index as usize]
        .is_some();
    if !valid {
        return 0;
    }
    STATE.with(|state| state.borrow_mut().values[index as usize] = value);
    1
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static SEEN: AtomicUsize = AtomicUsize::new(0);
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    extern "win64" fn callback(value: *mut std::ffi::c_void) {
        SEEN.store(value as usize, Ordering::SeqCst);
    }

    #[test]
    fn alloc_set_get_free_roundtrip() {
        let _guard = TEST_LOCK.lock().unwrap();
        let index = fls_alloc(callback as *const () as usize);
        assert_ne!(index, FLS_OUT_OF_INDEXES);
        assert_eq!(fls_get_value(index), 0);
        assert_eq!(fls_set_value(index, 0x1234), 1);
        assert_eq!(fls_get_value(index), 0x1234);
        // Clearing the value means no callback on thread exit.
        assert_eq!(fls_set_value(index, 0), 1);
        assert_eq!(fls_free(index), 1);
        assert_eq!(fls_free(index), 0);
    }

    #[test]
    fn invalid_index_is_refused() {
        let _guard = TEST_LOCK.lock().unwrap();
        assert_eq!(fls_get_value(FLS_MAX as u32), 0);
        assert_eq!(fls_set_value(FLS_MAX as u32, 1), 0);
        assert_eq!(fls_free(FLS_MAX as u32), 0);
    }

    #[test]
    fn callback_table_exhaustion_reports_out_of_indexes() {
        let _guard = TEST_LOCK.lock().unwrap();
        // Do not disturb other tests: allocate everything, then free it.
        let mut allocated = Vec::new();
        loop {
            let index = fls_alloc(0);
            if index == FLS_OUT_OF_INDEXES {
                break;
            }
            allocated.push(index);
        }
        assert!(allocated.len() + 1 >= FLS_MAX);
        for index in allocated {
            fls_free(index);
        }
    }
}
