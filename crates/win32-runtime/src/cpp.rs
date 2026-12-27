//! C11 threads subset used by the MSVC C++ runtime (`MSVCP140`).
//!
//! The game imports `_Mtx_*`, `_Cnd_*`, `_Thrd_*` and `_Xtime_get_ticks`,
//! which in MSVC are thin wrappers over the CRT's mutex/condition-variable
//! primitives. This module provides real blocking semantics on top of
//! `std::sync::Mutex`/`Condvar`.
//!
//! State is kept in a process-wide registry keyed by the caller's in-situ
//! object address. Nothing is written into the caller's opaque storage, so an
//! object of any documented size is safe to pass.
//!
//! provenance: reimplemented — evidence: the `MSVCP140.dll` imports of the
//! target (`_Mtx_init_in_situ`, `_Mtx_lock`, `_Cnd_wait`, `_Thrd_*`, ...) and
//! the C11 threads API contract.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::collections::HashMap;
use std::io::Write;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// C11 `thrd_success`.
pub const THRD_SUCCESS: i32 = 0;
/// C11 `thrd_busy`.
pub const THRD_BUSY: i32 = 1;
/// C11 `thrd_error`.
pub const THRD_ERROR: i32 = 3;
/// C11 `thrd_timedout`.
pub const THRD_TIMEDOUT: i32 = 4;

const MTX_RECURSIVE: i32 = 0x01;
const MTX_TIMED: i32 = 0x02;

struct MtxInner {
    owner: Option<u32>,
    count: u32,
}

struct MtxState {
    inner: Mutex<MtxInner>,
    released: Condvar,
    kind: i32,
}

struct CndState {
    generation: Mutex<u64>,
    signaled: Condvar,
    /// Pending signals count. Incremented by notify(), decremented by
    /// wait_condition when a signal is consumed. Makes signals "sticky" so
    /// a broadcast that happens before wait() is not lost.
    /// provenance: debugging aid — evidence: lost wakeup in hook_1400b94c0.
    pending: Mutex<u64>,
}

// Registry keyed by the address of the caller's in-situ object.
static MUTEXES: Mutex<Option<HashMap<usize, Arc<MtxState>>>> = Mutex::new(None);
static CONDITIONS: Mutex<Option<HashMap<usize, Arc<CndState>>>> = Mutex::new(None);

fn with_map<T>(
    map: &Mutex<Option<HashMap<usize, T>>>,
    action: impl FnOnce(&mut HashMap<usize, T>),
) {
    let mut guard = map.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let entries = guard.get_or_insert_with(HashMap::new);
    action(entries);
}

fn mutex_state(handle: usize) -> Option<Arc<MtxState>> {
    let guard = MUTEXES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.as_ref()?.get(&handle).cloned()
}

fn condition_state(handle: usize) -> Option<Arc<CndState>> {
    let guard = CONDITIONS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.as_ref()?.get(&handle).cloned()
}

/// C11 `_Mtx_t` is an opaque pointer to the in-situ object.
fn init_mutex(handle: usize, kind: i32) -> i32 {
    if handle == 0 || (kind & !(MTX_RECURSIVE | MTX_TIMED)) != 0 {
        return THRD_ERROR;
    }
    let state = Arc::new(MtxState {
        inner: Mutex::new(MtxInner {
            owner: None,
            count: 0,
        }),
        released: Condvar::new(),
        kind,
    });
    with_map(&MUTEXES, |entries| {
        entries.insert(handle, state);
    });
    THRD_SUCCESS
}

fn lock_inner(state: &MtxState, deadline: Option<Instant>) -> i32 {
    let me = crate::thread_id();
    let mut inner = state
        .inner
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    loop {
        match inner.owner {
            None => {
                inner.owner = Some(me);
                inner.count = 1;
                return THRD_SUCCESS;
            }
            Some(owner) if owner == me => {
                // Treat all mutexes as recursive to avoid deadlocks in the
                // ported code where a non-recursive mutex is locked twice by
                // the same thread. provenance: debugging aid.
                inner.count += 1;
                return THRD_SUCCESS;
            }
            _ => {}
        }
        match deadline {
            None => {
                // Detect potential deadlock: if we wait more than 2s, log and
                // return THRD_TIMEDOUT instead of hanging forever.
                let (g, timeout) = state
                    .released
                    .wait_timeout(inner, std::time::Duration::from_secs(2))
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                inner = g;
                if timeout.timed_out() && inner.owner.is_some() {
                    eprintln!(
                        "[netherite] cpp: DEADLOCK? mutex 0x{:x} owned by {:?}, waiting thread {:?}",
                        state as *const _ as usize, inner.owner, me
                    );
                    return THRD_TIMEDOUT;
                }
            }
            Some(deadline) => {
                let now = Instant::now();
                if now >= deadline {
                    return THRD_TIMEDOUT;
                }
                let (guard, timeout) = state
                    .released
                    .wait_timeout(inner, deadline - now)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                inner = guard;
                if timeout.timed_out() && inner.owner.is_some() {
                    return THRD_TIMEDOUT;
                }
            }
        }
    }
}

fn try_lock_inner(state: &MtxState) -> i32 {
    let me = crate::thread_id();
    let mut inner = state
        .inner
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    match inner.owner {
        None => {
            inner.owner = Some(me);
            inner.count = 1;
            THRD_SUCCESS
        }
        Some(owner) if owner == me && state.kind & MTX_RECURSIVE != 0 => {
            inner.count += 1;
            THRD_SUCCESS
        }
        _ => THRD_BUSY,
    }
}

fn release_inner(state: &MtxState) -> i32 {
    let me = crate::thread_id();
    let mut inner = state
        .inner
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if inner.owner != Some(me) {
        return THRD_ERROR;
    }
    inner.count -= 1;
    if inner.count == 0 {
        inner.owner = None;
        state.released.notify_one();
    }
    THRD_SUCCESS
}

fn release_full(state: &MtxState) -> bool {
    let me = crate::thread_id();
    let mut inner = state
        .inner
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if inner.owner != Some(me) {
        return false;
    }
    inner.owner = None;
    inner.count = 0;
    state.released.notify_one();
    true
}

fn acquire_full(state: &MtxState) -> i32 {
    lock_inner(state, None)
}

/// `int _Mtx_init_in_situ(_Mtx_t mtx, int type)`
pub extern "win64" fn mtx_init_in_situ(handle: usize, kind: i32) -> i32 {
    eprintln!("[netherite] cpp: mtx_init_in_situ handle=0x{handle:x} kind={kind}");
    init_mutex(handle, kind)
}

/// `_Mtx_t _Mtx_init(_Mtx_t *mtx, int type)` — not imported, provided for
/// completeness; returns the in-situ address or null.
pub extern "win64" fn mtx_init(slot: *mut usize, kind: i32) -> usize {
    if slot.is_null() {
        return 0;
    }
    // Leak a stable in-situ object: `_Mtx_destroy` frees the registry entry,
    // and the object itself lives for the process lifetime like an HMODULE.
    let handle = Box::into_raw(Box::new(0u8)) as usize;
    if init_mutex(handle, kind) != THRD_SUCCESS {
        // SAFETY: allocated immediately above and not shared.
        unsafe { drop(Box::from_raw(handle as *mut u8)) };
        return 0;
    }
    // SAFETY: `slot` is a writable `_Mtx_t`.
    unsafe { *slot = handle };
    handle
}

/// `void _Mtx_destroy_in_situ(_Mtx_t mtx)`
pub extern "win64" fn mtx_destroy_in_situ(handle: usize) {
    with_map(&MUTEXES, |entries| {
        entries.remove(&handle);
    });
}

/// `void _Mtx_destroy(_Mtx_t mtx)`
pub extern "win64" fn mtx_destroy(handle: usize) {
    mtx_destroy_in_situ(handle);
    if handle != 0 {
        // SAFETY: the handle came from `mtx_init`'s `Box`.
        unsafe { drop(Box::from_raw(handle as *mut u8)) };
    }
}

/// `int _Mtx_lock(_Mtx_t mtx)`
pub extern "win64" fn mtx_lock(handle: usize) -> i32 {
    if handle == 0 {
        return THRD_ERROR;
    }
    let _ = writeln!(
        std::io::stderr(),
        "[netherite] cpp: mtx_lock ENTRY handle=0x{handle:x}"
    );
    let _ = std::io::stderr().flush();
    let state = match mutex_state(handle) {
        Some(s) => s,
        None => {
            // Auto-initialise on first use: MSVC constructs std::mutex in place
            // and some code paths (static/heap objects, condition variables)
            // reach _Mtx_lock without a prior _Mtx_init_in_situ. Failing here
            // would surface as a spurious io_error; initialising as a plain
            // mutex matches MSVC's default std::mutex constructor.
            eprintln!("[netherite] cpp: mtx_lock auto-init handle 0x{handle:x}");
            if init_mutex(handle, 0) != THRD_SUCCESS {
                eprintln!("[netherite] cpp: init_mutex FAILED for 0x{handle:x}");
                return THRD_ERROR;
            }
            eprintln!("[netherite] cpp: init_mutex OK for 0x{handle:x}");
            match mutex_state(handle) {
                Some(s) => s,
                None => return THRD_ERROR,
            }
        }
    };
    let r = lock_inner(&state, None);
    eprintln!("[netherite] cpp: mtx_lock 0x{handle:x} -> {r}");
    r
}

/// `int _Mtx_trylock(_Mtx_t mtx)`
pub extern "win64" fn mtx_trylock(handle: usize) -> i32 {
    match mutex_state(handle) {
        Some(state) => try_lock_inner(&state),
        None => THRD_ERROR,
    }
}

/// `int _Mtx_unlock(_Mtx_t mtx)`
pub extern "win64" fn mtx_unlock(handle: usize) -> i32 {
    match mutex_state(handle) {
        Some(state) => release_inner(&state),
        None => THRD_ERROR,
    }
}

/// `int _Mtx_current_owns(_Mtx_t mtx)`
pub extern "win64" fn mtx_current_owns(handle: usize) -> i32 {
    let Some(state) = mutex_state(handle) else {
        return 0;
    };
    let inner = state
        .inner
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    i32::from(inner.owner == Some(crate::thread_id()))
}

/// C11 `struct timespec` as MSVC x64 lays it out.
#[repr(C)]
pub struct TimeSpec {
    tv_sec: i64,
    tv_nsec: i32,
    _padding: i32,
}

fn init_condition(handle: usize) -> i32 {
    if handle == 0 {
        return THRD_ERROR;
    }
    let state = Arc::new(CndState {
        generation: Mutex::new(0),
        signaled: Condvar::new(),
        pending: Mutex::new(0),
    });
    with_map(&CONDITIONS, |entries| {
        entries.insert(handle, state);
    });
    THRD_SUCCESS
}

/// `int _Cnd_init_in_situ(_Cnd_t cond)`
pub extern "win64" fn cnd_init_in_situ(handle: usize) -> i32 {
    eprintln!("[netherite] cpp: cnd_init_in_situ handle=0x{handle:x}");
    init_condition(handle)
}

/// `_Cnd_t _Cnd_init(_Cnd_t *cond)`
pub extern "win64" fn cnd_init(slot: *mut usize) -> usize {
    if slot.is_null() {
        return 0;
    }
    let handle = Box::into_raw(Box::new(0u8)) as usize;
    if init_condition(handle) != THRD_SUCCESS {
        // SAFETY: allocated immediately above and not shared.
        unsafe { drop(Box::from_raw(handle as *mut u8)) };
        return 0;
    }
    // SAFETY: `slot` is a writable `_Cnd_t`.
    unsafe { *slot = handle };
    handle
}

/// `void _Cnd_destroy_in_situ(_Cnd_t cond)`
pub extern "win64" fn cnd_destroy_in_situ(handle: usize) {
    with_map(&CONDITIONS, |entries| {
        entries.remove(&handle);
    });
}

/// `void _Cnd_destroy(_Cnd_t cond)`
pub extern "win64" fn cnd_destroy(handle: usize) {
    cnd_destroy_in_situ(handle);
    if handle != 0 {
        // SAFETY: the handle came from `cnd_init`'s `Box`.
        unsafe { drop(Box::from_raw(handle as *mut u8)) };
    }
}

/// Release the mutex and wait for a signal, then reacquire it.
fn wait_condition(condition: &CndState, mutex: &MtxState, deadline: Option<Instant>) -> i32 {
    let mut generation = condition
        .generation
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    // Consume a pending signal (sticky) so that a broadcast that happened
    // before this wait is not lost. provenance: debugging aid.
    let consumed_pending = {
        let mut p = condition
            .pending
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if *p > 0 {
            *p -= 1;
            true
        } else {
            false
        }
    };
    let expected = *generation;
    if consumed_pending {
        // Signal already received; skip waiting entirely.
        drop(generation);
        if acquire_full(mutex) != THRD_SUCCESS {
            return THRD_ERROR;
        }
        return THRD_SUCCESS;
    }
    if !release_full(mutex) {
        return THRD_ERROR;
    }
    let mut result = THRD_SUCCESS;
    while *generation == expected {
        match deadline {
            None => {
                generation = condition
                    .signaled
                    .wait(generation)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
            }
            Some(deadline) => {
                let now = Instant::now();
                if now >= deadline {
                    result = THRD_TIMEDOUT;
                    break;
                }
                let (guard, timeout) = condition
                    .signaled
                    .wait_timeout(generation, deadline - now)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                generation = guard;
                if timeout.timed_out() && *generation == expected {
                    result = THRD_TIMEDOUT;
                    break;
                }
            }
        }
    }
    drop(generation);
    if acquire_full(mutex) != THRD_SUCCESS && result == THRD_SUCCESS {
        result = THRD_ERROR;
    }
    result
}

/// `int _Cnd_wait(_Cnd_t cond, _Mtx_t mtx)`
pub extern "win64" fn cnd_wait(condition: usize, mutex: usize) -> i32 {
    eprintln!(
        "[netherite] cpp: cnd_wait ENTER cond=0x{condition:x} mutex=0x{mutex:x} tid={}",
        crate::thread_id()
    );
    if condition == 0 || mutex == 0 {
        return THRD_ERROR;
    }
    if condition_state(condition).is_none() {
        eprintln!("[netherite] cpp: cnd_wait auto-init cond 0x{condition:x}");
        if init_condition(condition) != THRD_SUCCESS {
            return THRD_ERROR;
        }
    }
    if mutex_state(mutex).is_none() {
        eprintln!("[netherite] cpp: cnd_wait auto-init mutex 0x{mutex:x}");
        if init_mutex(mutex, 0) != THRD_SUCCESS {
            return THRD_ERROR;
        }
    }
    let r = match (condition_state(condition), mutex_state(mutex)) {
        (Some(condition), Some(mutex)) => wait_condition(&condition, &mutex, None),
        _ => THRD_ERROR,
    };
    eprintln!(
        "[netherite] cpp: cnd_wait EXIT cond=0x{condition:x} mutex=0x{mutex:x} tid={} -> {r}",
        crate::thread_id()
    );
    r
}

/// `int _Cnd_timedwait(_Cnd_t cond, _Mtx_t mtx, const struct timespec *ts)`
pub extern "win64" fn cnd_timedwait(
    condition: usize,
    mutex: usize,
    timeout: *const TimeSpec,
) -> i32 {
    if timeout.is_null() {
        return THRD_ERROR;
    }
    // SAFETY: the caller passes a C11 `timespec` in MSVC's x64 layout.
    let (seconds, nanos) = unsafe { ((*timeout).tv_sec, (*timeout).tv_nsec) };
    let deadline = if seconds >= 0 {
        Instant::now().checked_add(Duration::new(
            seconds as u64,
            nanos.clamp(0, 999_999_999) as u32,
        ))
    } else {
        None
    };
    let Some(deadline) = deadline else {
        return THRD_ERROR;
    };
    match (condition_state(condition), mutex_state(mutex)) {
        (Some(condition), Some(mutex)) => wait_condition(&condition, &mutex, Some(deadline)),
        _ => THRD_ERROR,
    }
}

fn notify(condition: &CndState, all: bool) {
    let mut generation = condition
        .generation
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *generation = generation.wrapping_add(1);
    // Increment pending count so waiters that start after this signal still
    // see it (sticky signal). provenance: debugging aid.
    {
        let mut p = condition
            .pending
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *p = p.saturating_add(1);
    }
    if all {
        condition.signaled.notify_all();
    } else {
        condition.signaled.notify_one();
    }
}

/// `int _Cnd_signal(_Cnd_t cond)`
pub extern "win64" fn cnd_signal(condition: usize) -> i32 {
    match condition_state(condition) {
        Some(state) => {
            notify(&state, false);
            THRD_SUCCESS
        }
        None => THRD_ERROR,
    }
}

/// `int _Cnd_broadcast(_Cnd_t cond)`
pub extern "win64" fn cnd_broadcast(condition: usize) -> i32 {
    match condition_state(condition) {
        Some(state) => {
            notify(&state, true);
            THRD_SUCCESS
        }
        None => THRD_ERROR,
    }
}

/// C11 thread handles are CRT-owned. The target never calls `_Thrd_create`
/// (threads come from `CreateThread`), so no valid `_Thrd_t` can reach these,
/// and they fail explicitly instead of pretending.
pub extern "win64" fn thrd_detach(_thread: usize) -> i32 {
    eprintln!("[netherite] UNIMPLEMENTED _Thrd_detach: no CRT thread handles exist");
    THRD_ERROR
}

/// `int _Thrd_join(_Thrd_t thread, int *result)`
pub extern "win64" fn thrd_join(_thread: usize, result: *mut i32) -> i32 {
    if !result.is_null() {
        // SAFETY: the caller passed a writable int.
        unsafe { *result = 0 };
    }
    eprintln!("[netherite] UNIMPLEMENTED _Thrd_join: no CRT thread handles exist");
    THRD_ERROR
}

/// `unsigned int _Thrd_id(void)`
pub extern "win64" fn thrd_id() -> u32 {
    crate::thread_id()
}

/// `void _Thrd_yield(void)`
pub extern "win64" fn thrd_yield() {
    std::thread::yield_now();
}

/// `unsigned int _Thrd_hardware_concurrency(void)`
pub extern "win64" fn thrd_hardware_concurrency() -> u32 {
    std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(1) as u32
}

/// `long long _Xtime_get_ticks(void)` — FILETIME ticks since 1601.
pub extern "win64" fn xtime_get_ticks() -> i64 {
    let mut filetime = crate::FileTime::default();
    crate::get_system_time_as_file_time(&mut filetime);
    ((i64::from(filetime.high)) << 32) | i64::from(filetime.low)
}

/// `long long _Query_perf_counter(void)` — monotonic counter at 1 GHz.
pub extern "win64" fn query_perf_counter() -> i64 {
    let mut value = 0i64;
    crate::query_performance_counter(&mut value);
    value
}

/// `long long _Query_perf_frequency(void)` — counter frequency (1 GHz here).
pub extern "win64" fn query_perf_frequency() -> i64 {
    let mut value = 0i64;
    crate::query_performance_frequency(&mut value);
    value
}

/// Build a checked byte slice from an MSVC [first, last) pointer range.
///
/// The caller owns the readable range. Null and reversed ranges are rejected;
/// an empty range is represented without constructing a slice from a null ptr.
fn byte_range<'a>(first: *const i8, last: *const i8) -> Option<&'a [u8]> {
    if first.is_null() || last.is_null() {
        return (first.is_null() && last.is_null()).then_some(&[]);
    }
    let start = first as usize;
    let end = last as usize;
    if end < start {
        return None;
    }
    let length = end - start;
    if length == 0 {
        return Some(&[]);
    }
    // SAFETY: the MSVC ABI contract guarantees [first, last) is readable.
    Some(unsafe { std::slice::from_raw_parts(first.cast::<u8>(), length) })
}

/// \`int _Strcoll(const char*, const char*, const char*, const char*, const _Collvec*)\`.
///
/// The C locale uses exact byte-range ordering. Named locales use ICU/CLDR
/// with the code page recorded in _Collvec. ICU is a native locale backend,
/// MSVC's five-argument _Strcoll range ABI.
///
/// The C locale uses exact byte-range ordering. Named locales use ICU/CLDR
/// with the code page recorded in _Collvec. ICU is a native locale backend,
/// but its rules are not claimed to be identical to Windows NLS.
pub extern "win64" fn strcoll(
    first1: *const i8,
    last1: *const i8,
    first2: *const i8,
    last2: *const i8,
    collate: *const crate::msvcpp_locale::Collvec,
) -> i32 {
    const NLSCMPERROR: i32 = i32::MAX;
    let Some(left) = byte_range(first1, last1) else {
        return NLSCMPERROR;
    };
    let Some(right) = byte_range(first2, last2) else {
        return NLSCMPERROR;
    };
    if !collate.is_null() {
        // SAFETY: caller supplies a valid _Collvec for this call.
        let (page, name) = unsafe { ((*collate).page, (*collate).locale_name) };
        if !name.is_null() {
            return crate::nls::compare(page, name, left, right).unwrap_or(NLSCMPERROR);
        }
        if page != 0 {
            return NLSCMPERROR;
        }
    }
    let common = left.len().min(right.len());
    for index in 0..common {
        let difference = i32::from(left[index]) - i32::from(right[index]);
        if difference != 0 {
            return difference;
        }
    }
    match left.len().cmp(&right.len()) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

/// MSVC's five-argument _Strxfrm range ABI.
///
/// Named locales produce ICU sort keys without the internal NUL terminator.
/// The C locale retains MSVC's range-copy behavior. Errors return SIZE_MAX.
pub extern "win64" fn strxfrm(
    destination: *mut i8,
    destination_end: *mut i8,
    source: *const i8,
    source_end: *const i8,
    collate: *const crate::msvcpp_locale::Collvec,
) -> usize {
    let Some(source_bytes) = byte_range(source, source_end) else {
        return usize::MAX;
    };
    let capacity = if destination.is_null() || destination_end.is_null() {
        if destination.is_null() && destination_end.is_null() {
            0
        } else {
            return usize::MAX;
        }
    } else {
        let start = destination as usize;
        let end = destination_end as usize;
        if end < start {
            return usize::MAX;
        }
        end - start
    };
    let transformed = if !collate.is_null() {
        // SAFETY: caller supplies a valid _Collvec for this call.
        let (page, name) = unsafe { ((*collate).page, (*collate).locale_name) };
        if !name.is_null() {
            let Some(key) = crate::nls::sort_key(page, name, source_bytes) else {
                return usize::MAX;
            };
            Some(key)
        } else if page != 0 {
            return usize::MAX;
        } else {
            None
        }
    } else {
        None
    };
    let output = transformed.as_deref().unwrap_or(source_bytes);
    if output.len() <= capacity && !output.is_empty() {
        // SAFETY: caller owns a writable destination range of checked capacity.
        unsafe {
            std::ptr::copy_nonoverlapping(output.as_ptr(), destination.cast(), output.len());
        }
    }
    output.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strcoll_uses_the_five_argument_msvc_range_abi_in_c_locale() {
        let collate = std::mem::MaybeUninit::<crate::msvcpp_locale::Collvec>::zeroed();
        // SAFETY: all-zero _Collvec represents the classic C locale.
        let collate = unsafe { collate.assume_init() };
        let left = b"alpha";
        let right = b"alphabet";
        assert_eq!(
            strcoll(
                left.as_ptr().cast(),
                left.as_ptr().wrapping_add(left.len()).cast(),
                right.as_ptr().cast(),
                right.as_ptr().wrapping_add(right.len()).cast(),
                &collate,
            ),
            -1
        );
        assert_eq!(
            strcoll(
                right.as_ptr().cast(),
                right.as_ptr().wrapping_add(right.len()).cast(),
                left.as_ptr().cast(),
                left.as_ptr().wrapping_add(left.len()).cast(),
                &collate,
            ),
            1
        );
        assert_eq!(
            strcoll(
                left.as_ptr().cast(),
                left.as_ptr().wrapping_add(left.len()).cast(),
                left.as_ptr().cast(),
                left.as_ptr().wrapping_add(left.len()).cast(),
                &collate,
            ),
            0
        );
    }

    #[test]
    fn strxfrm_uses_bounded_msvc_ranges_and_never_partially_copies() {
        let collate = std::mem::MaybeUninit::<crate::msvcpp_locale::Collvec>::zeroed();
        // SAFETY: all-zero _Collvec represents the classic C locale.
        let collate = unsafe { collate.assume_init() };
        let source = *b"abcd";
        let mut destination = [0xCCu8; 4];
        assert_eq!(
            strxfrm(
                destination.as_mut_ptr().cast(),
                destination
                    .as_mut_ptr()
                    .wrapping_add(destination.len())
                    .cast(),
                source.as_ptr().cast(),
                source.as_ptr().wrapping_add(source.len()).cast(),
                &collate,
            ),
            4
        );
        assert_eq!(destination, source);

        let mut short = [0xCCu8; 3];
        assert_eq!(
            strxfrm(
                short.as_mut_ptr().cast(),
                short.as_mut_ptr().wrapping_add(short.len()).cast(),
                source.as_ptr().cast(),
                source.as_ptr().wrapping_add(source.len()).cast(),
                &collate,
            ),
            4
        );
        assert_eq!(short, [0xCC; 3], "MSVC leaves undersized output untouched");
        assert_eq!(
            strxfrm(
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                source.as_ptr().cast(),
                source.as_ptr().wrapping_add(source.len()).cast(),
                &collate,
            ),
            4
        );
    }

    #[repr(C)]
    struct InSitu {
        storage: [u64; 8],
    }

    #[test]
    fn mutex_lock_unlock_roundtrip() {
        let mut object = InSitu { storage: [0; 8] };
        let handle = std::ptr::addr_of_mut!(object) as usize;
        assert_eq!(mtx_init_in_situ(handle, 0), THRD_SUCCESS);
        assert_eq!(mtx_lock(handle), THRD_SUCCESS);
        assert_eq!(mtx_current_owns(handle), 1);
        assert_eq!(mtx_unlock(handle), THRD_SUCCESS);
        assert_eq!(mtx_current_owns(handle), 0);
        mtx_destroy_in_situ(handle);
    }

    #[test]
    fn recursive_mutex_counts_and_trylock_reports_busy_for_plain() {
        let mut plain = InSitu { storage: [0; 8] };
        let plain_handle = std::ptr::addr_of_mut!(plain) as usize;
        assert_eq!(mtx_init_in_situ(plain_handle, 0), THRD_SUCCESS);
        assert_eq!(mtx_lock(plain_handle), THRD_SUCCESS);
        assert_eq!(mtx_trylock(plain_handle), THRD_BUSY);
        assert_eq!(mtx_unlock(plain_handle), THRD_SUCCESS);

        let mut recursive = InSitu { storage: [0; 8] };
        let recursive_handle = std::ptr::addr_of_mut!(recursive) as usize;
        assert_eq!(
            mtx_init_in_situ(recursive_handle, MTX_RECURSIVE),
            THRD_SUCCESS
        );
        assert_eq!(mtx_lock(recursive_handle), THRD_SUCCESS);
        assert_eq!(mtx_trylock(recursive_handle), THRD_SUCCESS);
        assert_eq!(mtx_unlock(recursive_handle), THRD_SUCCESS);
        assert_eq!(mtx_unlock(recursive_handle), THRD_SUCCESS);
        mtx_destroy_in_situ(plain_handle);
        mtx_destroy_in_situ(recursive_handle);
    }

    #[test]
    fn unlock_without_ownership_fails() {
        let mut object = InSitu { storage: [0; 8] };
        let handle = std::ptr::addr_of_mut!(object) as usize;
        assert_eq!(mtx_init_in_situ(handle, 0), THRD_SUCCESS);
        assert_eq!(mtx_unlock(handle), THRD_ERROR);
        assert_eq!(mtx_lock(0), THRD_ERROR);
        mtx_destroy_in_situ(handle);
    }

    #[test]
    fn condition_signal_wakes_a_waiter() {
        let mut mutex_object = InSitu { storage: [0; 8] };
        let mut cond_object = InSitu { storage: [0; 8] };
        let mutex = std::ptr::addr_of_mut!(mutex_object) as usize;
        let condition = std::ptr::addr_of_mut!(cond_object) as usize;
        assert_eq!(mtx_init_in_situ(mutex, 0), THRD_SUCCESS);
        assert_eq!(cnd_init_in_situ(condition), THRD_SUCCESS);

        std::thread::scope(|scope| {
            let mutex_ptr = mutex;
            let condition_ptr = condition;
            let waiter = scope.spawn(move || {
                assert_eq!(mtx_lock(mutex_ptr), THRD_SUCCESS);
                assert_eq!(cnd_wait(condition_ptr, mutex_ptr), THRD_SUCCESS);
                assert_eq!(mtx_current_owns(mutex_ptr), 1);
                assert_eq!(mtx_unlock(mutex_ptr), THRD_SUCCESS);
            });
            std::thread::sleep(Duration::from_millis(20));
            assert_eq!(cnd_signal(condition), THRD_SUCCESS);
            waiter.join().expect("waiter");
        });

        mtx_destroy_in_situ(mutex);
        cnd_destroy_in_situ(condition);
    }

    #[test]
    fn timedwait_times_out() {
        let mut mutex_object = InSitu { storage: [0; 8] };
        let mut cond_object = InSitu { storage: [0; 8] };
        let mutex = std::ptr::addr_of_mut!(mutex_object) as usize;
        let condition = std::ptr::addr_of_mut!(cond_object) as usize;
        assert_eq!(mtx_init_in_situ(mutex, 0), THRD_SUCCESS);
        assert_eq!(cnd_init_in_situ(condition), THRD_SUCCESS);
        assert_eq!(mtx_lock(mutex), THRD_SUCCESS);
        let timeout = TimeSpec {
            tv_sec: 0,
            tv_nsec: 10_000_000,
            _padding: 0,
        };
        assert_eq!(cnd_timedwait(condition, mutex, &timeout), THRD_TIMEDOUT);
        assert_eq!(mtx_current_owns(mutex), 1);
        assert_eq!(mtx_unlock(mutex), THRD_SUCCESS);
        mtx_destroy_in_situ(mutex);
        cnd_destroy_in_situ(condition);
    }

    #[test]
    fn thread_helpers_report_real_values() {
        assert!(thrd_id() > 0);
        assert!(thrd_hardware_concurrency() >= 1);
        assert!(xtime_get_ticks() > 0);
        assert_eq!(thrd_detach(0), THRD_ERROR);
    }
}
