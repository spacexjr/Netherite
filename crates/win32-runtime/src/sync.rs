//! Win32 synchronization primitives used during startup.
//!
//! Implements the `api-ms-win-core-synch*` imports with real blocking
//! semantics on top of `std::sync`:
//!
//! - critical sections (recursive, owner-tracked) keyed by the caller's in-situ
//!   object address, so an object of any documented size is safe to pass;
//! - SRW locks (shared/exclusive) with the same registry approach;
//! - condition variables for `SleepConditionVariableSRW` / `Wake*ConditionVariable`;
//! - events and semaphores as heap-allocated handles returned to the caller;
//! - `WaitForSingleObject(Ex)` over those objects and the process/thread
//!   pseudo-handles;
//! - `InitOnce*` one-time initialisation.
//!
//! Named kernel objects are process-local: `OpenMutexA` never observes another
//! process, which is documented in `docs/limitations.md`.
//!
//! provenance: reimplemented — evidence: the 16 `api-ms-win-core-synch-l1-1-0`
//! and 5 `api-ms-win-core-synch-l1-2-0` imports of the target plus documented
//! Windows synchronization contracts.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// `WAIT_OBJECT_0`
pub const WAIT_OBJECT_0: u32 = 0;
/// `WAIT_TIMEOUT`
pub const WAIT_TIMEOUT: u32 = 258;
/// `WAIT_FAILED`
pub const WAIT_FAILED: u32 = 0xFFFF_FFFF;
/// `INFINITE`
pub const INFINITE: u32 = 0xFFFF_FFFF;

fn guard_of<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

// ---------------------------------------------------------------------------
// Critical sections
// ---------------------------------------------------------------------------

struct CsState {
    inner: Mutex<CsInner>,
    released: Condvar,
}

#[derive(Default)]
struct CsInner {
    owner: Option<u32>,
    count: u32,
}

static CRITICAL_SECTIONS: Mutex<Option<HashMap<usize, Arc<CsState>>>> = Mutex::new(None);

fn with_cs_map(action: impl FnOnce(&mut HashMap<usize, Arc<CsState>>)) {
    let mut guard = guard_of(&CRITICAL_SECTIONS);
    action(guard.get_or_insert_with(HashMap::new));
}

fn cs_state(handle: usize) -> Option<Arc<CsState>> {
    guard_of(&CRITICAL_SECTIONS)
        .as_ref()
        .and_then(|map| map.get(&handle).cloned())
}

fn enter_cs(state: &CsState) {
    let me = crate::thread_id();
    let mut inner = guard_of(&state.inner);
    loop {
        match inner.owner {
            None => {
                inner.owner = Some(me);
                inner.count = 1;
                return;
            }
            Some(owner) if owner == me => {
                inner.count += 1;
                return;
            }
            _ => {
                inner = state
                    .released
                    .wait(inner)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
            }
        }
    }
}

fn try_enter_cs(state: &CsState) -> bool {
    let me = crate::thread_id();
    let mut inner = guard_of(&state.inner);
    match inner.owner {
        None => {
            inner.owner = Some(me);
            inner.count = 1;
            true
        }
        Some(owner) if owner == me => {
            inner.count += 1;
            true
        }
        _ => false,
    }
}

fn leave_cs(state: &CsState) {
    let me = crate::thread_id();
    let mut inner = guard_of(&state.inner);
    if inner.owner != Some(me) {
        return;
    }
    inner.count -= 1;
    if inner.count == 0 {
        inner.owner = None;
        state.released.notify_one();
    }
}

/// `void InitializeCriticalSection(CRITICAL_SECTION *cs)`
///
/// Writes the documented in-situ layout (`DebugInfo`, `LockCount`,
/// `RecursionCount`, `OwningThread`, `LockSemaphore`, `SpinCount`) so callers
/// that read those fields see the Windows-initialized values instead of
/// uninitialized memory. The Rust-side state lives in `CRITICAL_SECTIONS`.
pub extern "win64" fn initialize_critical_section(cs: usize) {
    if cs != 0 {
        // SAFETY: `cs` points to a caller-owned CRITICAL_SECTION of at least
        // 0x28 bytes; writing the documented fields is the contract of this API.
        unsafe {
            let base = cs as *mut u64;
            base.add(0).write(0); // DebugInfo
            (base as *mut i32).add(2).write(0); // LockCount (offset 0x08)
            (base as *mut i32).add(3).write(0); // RecursionCount (offset 0x0c)
            base.add(2).write(0); // OwningThread (offset 0x10)
            base.add(3).write(0); // LockSemaphore (offset 0x18)
            base.add(4).write(0); // SpinCount (offset 0x20)
        }
    }
    let state = Arc::new(CsState {
        inner: Mutex::new(CsInner::default()),
        released: Condvar::new(),
    });
    with_cs_map(|map| {
        map.insert(cs, state);
    });
}

/// `BOOL InitializeCriticalSectionAndSpinCount(CRITICAL_SECTION *cs, DWORD spin)`
pub extern "win64" fn initialize_critical_section_and_spin_count(cs: usize, spin: u32) -> i32 {
    eprintln!("[win32] InitializeCriticalSectionAndSpinCount(cs=0x{cs:x}, spin={spin})");
    initialize_critical_section(cs);
    if cs != 0 {
        // SAFETY: see initialize_critical_section.
        unsafe {
            let base = cs as *mut u64;
            base.add(4).write(spin as u64); // SpinCount (offset 0x20)
        }
    }
    eprintln!("[win32] InitializeCriticalSectionAndSpinCount -> 1");
    1
}

/// `BOOL InitializeCriticalSectionEx(CRITICAL_SECTION *cs, DWORD spin, DWORD flags)`
pub extern "win64" fn initialize_critical_section_ex(cs: usize, spin: u32, _flags: u32) -> i32 {
    initialize_critical_section_and_spin_count(cs, spin);
    1
}

/// `void EnterCriticalSection(CRITICAL_SECTION *cs)`
pub extern "win64" fn enter_critical_section(cs: usize) {
    if let Some(state) = cs_state(cs) {
        enter_cs(&state);
    }
}

/// `BOOL TryEnterCriticalSection(CRITICAL_SECTION *cs)`
pub extern "win64" fn try_enter_critical_section(cs: usize) -> i32 {
    match cs_state(cs) {
        Some(state) => i32::from(try_enter_cs(&state)),
        None => 0,
    }
}

/// `void LeaveCriticalSection(CRITICAL_SECTION *cs)`
pub extern "win64" fn leave_critical_section(cs: usize) {
    if let Some(state) = cs_state(cs) {
        leave_cs(&state);
    }
}

/// `void DeleteCriticalSection(CRITICAL_SECTION *cs)`
pub extern "win64" fn delete_critical_section(cs: usize) {
    with_cs_map(|map| {
        map.remove(&cs);
    });
}

// ---------------------------------------------------------------------------
// SRW locks
// ---------------------------------------------------------------------------

struct SrwState {
    inner: Mutex<SrwInner>,
    changed: Condvar,
}

#[derive(Default)]
struct SrwInner {
    readers: u32,
    writer: bool,
}

static SRW_LOCKS: Mutex<Option<HashMap<usize, Arc<SrwState>>>> = Mutex::new(None);

fn srw_state(handle: usize) -> Arc<SrwState> {
    let mut guard = guard_of(&SRW_LOCKS);
    let map = guard.get_or_insert_with(HashMap::new);
    map.entry(handle)
        .or_insert_with(|| {
            Arc::new(SrwState {
                inner: Mutex::new(SrwInner::default()),
                changed: Condvar::new(),
            })
        })
        .clone()
}

fn acquire_exclusive(state: &SrwState) {
    let mut inner = guard_of(&state.inner);
    while inner.writer || inner.readers != 0 {
        inner = state
            .changed
            .wait(inner)
            .unwrap_or_else(|poisoned| poisoned.into_inner());
    }
    inner.writer = true;
}

fn release_exclusive(state: &SrwState) {
    let mut inner = guard_of(&state.inner);
    inner.writer = false;
    state.changed.notify_all();
}

fn acquire_shared(state: &SrwState) {
    let mut inner = guard_of(&state.inner);
    while inner.writer {
        inner = state
            .changed
            .wait(inner)
            .unwrap_or_else(|poisoned| poisoned.into_inner());
    }
    inner.readers += 1;
}

fn release_shared(state: &SrwState) {
    let mut inner = guard_of(&state.inner);
    if inner.readers > 0 {
        inner.readers -= 1;
    }
    state.changed.notify_all();
}

/// `void AcquireSRWLockExclusive(SRWLOCK *lock)`
pub extern "win64" fn acquire_srw_lock_exclusive(lock: usize) {
    acquire_exclusive(&srw_state(lock));
}

/// `void ReleaseSRWLockExclusive(SRWLOCK *lock)`
pub extern "win64" fn release_srw_lock_exclusive(lock: usize) {
    release_exclusive(&srw_state(lock));
}

/// `void AcquireSRWLockShared(SRWLOCK *lock)`
pub extern "win64" fn acquire_srw_lock_shared(lock: usize) {
    acquire_shared(&srw_state(lock));
}

/// `void ReleaseSRWLockShared(SRWLOCK *lock)`
pub extern "win64" fn release_srw_lock_shared(lock: usize) {
    release_shared(&srw_state(lock));
}

/// `BOOL TryAcquireSRWLockExclusive(SRWLOCK *lock)`
pub extern "win64" fn try_acquire_srw_lock_exclusive(lock: usize) -> i32 {
    let state = srw_state(lock);
    let mut inner = guard_of(&state.inner);
    if inner.writer || inner.readers != 0 {
        0
    } else {
        inner.writer = true;
        1
    }
}

/// `BOOL TryAcquireSRWLockShared(SRWLOCK *lock)`
pub extern "win64" fn try_acquire_srw_lock_shared(lock: usize) -> i32 {
    let state = srw_state(lock);
    let mut inner = guard_of(&state.inner);
    if inner.writer {
        0
    } else {
        inner.readers += 1;
        1
    }
}

// ---------------------------------------------------------------------------
// Condition variables (SRW)
// ---------------------------------------------------------------------------

struct CvState {
    generation: Mutex<u64>,
    signaled: Condvar,
}

static CONDITION_VARIABLES: Mutex<Option<HashMap<usize, Arc<CvState>>>> = Mutex::new(None);

fn cv_state(handle: usize) -> Arc<CvState> {
    let mut guard = guard_of(&CONDITION_VARIABLES);
    let map = guard.get_or_insert_with(HashMap::new);
    map.entry(handle)
        .or_insert_with(|| {
            Arc::new(CvState {
                generation: Mutex::new(0),
                signaled: Condvar::new(),
            })
        })
        .clone()
}

fn wake(state: &CvState, all: bool) {
    let mut generation = guard_of(&state.generation);
    *generation = generation.wrapping_add(1);
    if all {
        state.signaled.notify_all();
    } else {
        state.signaled.notify_one();
    }
}

/// `BOOL SleepConditionVariableSRW(CONDITION_VARIABLE *cv, SRWLOCK *lock, DWORD ms, ULONG flags)`
///
/// `flags & CONDITION_VARIABLE_LOCKMODE_SHARED (1)` reacquires the lock shared.
pub extern "win64" fn sleep_condition_variable_srw(
    condition: usize,
    lock_handle: usize,
    milliseconds: u32,
    flags: u32,
) -> i32 {
    let shared = flags & 1 != 0;
    let condition = cv_state(condition);
    let srw = srw_state(lock_handle);
    let mut generation = guard_of(&condition.generation);
    let expected = *generation;
    if shared {
        release_shared(&srw);
    } else {
        release_exclusive(&srw);
    }
    let infinite = milliseconds == INFINITE;
    let deadline =
        (!infinite).then(|| Instant::now() + Duration::from_millis(u64::from(milliseconds)));
    let mut result = 1;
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
                    result = 0;
                    break;
                }
                let (guard, timeout) = condition
                    .signaled
                    .wait_timeout(generation, deadline - now)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                generation = guard;
                if timeout.timed_out() && *generation == expected {
                    result = 0;
                    break;
                }
            }
        }
    }
    drop(generation);
    if shared {
        acquire_shared(&srw);
    } else {
        acquire_exclusive(&srw);
    }
    result
}

/// `void WakeAllConditionVariable(CONDITION_VARIABLE *cv)`
pub extern "win64" fn wake_all_condition_variable(condition: usize) {
    wake(&cv_state(condition), true);
}

/// `void WakeConditionVariable(CONDITION_VARIABLE *cv)`
pub extern "win64" fn wake_condition_variable(condition: usize) {
    wake(&cv_state(condition), false);
}

// ---------------------------------------------------------------------------
// Events and semaphores
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum ObjectKind {
    Event,
    Semaphore,
    Mutex,
}

struct ObjectState {
    kind: ObjectKind,
    manual_reset: bool,
    signaled: bool,
    count: i32,
    max_count: i32,
}

struct SyncObject {
    state: Mutex<ObjectState>,
    changed: Condvar,
}

fn make_object(
    kind: ObjectKind,
    manual_reset: bool,
    signaled: bool,
    count: i32,
    max: i32,
) -> usize {
    let object = Box::new(SyncObject {
        state: Mutex::new(ObjectState {
            kind,
            manual_reset,
            signaled,
            count,
            max_count: max,
        }),
        changed: Condvar::new(),
    });
    Box::into_raw(object) as usize
}

/// `HANDLE CreateEventW(SECURITY_ATTRIBUTES *, BOOL manual_reset, BOOL initial, LPCWSTR name)`
pub extern "win64" fn create_event_w(
    _attributes: usize,
    manual_reset: i32,
    initial_state: i32,
    _name: usize,
) -> usize {
    eprintln!("[win32] CreateEventW(mr={manual_reset}, init={initial_state})");
    eprintln!("[win32] CreateEventW(mr={manual_reset}, init={initial_state})");
    make_object(
        ObjectKind::Event,
        manual_reset != 0,
        initial_state != 0,
        0,
        0,
    )
}

/// `BOOL SetEvent(HANDLE event)`
pub extern "win64" fn set_event(handle: usize) -> i32 {
    eprintln!("[win32] SetEvent(0x{handle:x})");
    if handle == 0 || handle >= usize::MAX - 2 {
        return 0;
    }
    // SAFETY: the handle was produced by one of the object constructors here.
    let object = unsafe { &*(handle as *const SyncObject) };
    let mut state = guard_of(&object.state);
    state.signaled = true;
    if state.manual_reset {
        object.changed.notify_all();
    } else {
        object.changed.notify_one();
    }
    1
}

/// `BOOL ResetEvent(HANDLE event)`
pub extern "win64" fn reset_event(handle: usize) -> i32 {
    if handle == 0 || handle >= usize::MAX - 2 {
        return 0;
    }
    // SAFETY: as above.
    let object = unsafe { &*(handle as *const SyncObject) };
    let mut state = guard_of(&object.state);
    state.signaled = false;
    1
}

/// `HANDLE CreateSemaphoreA(SECURITY_ATTRIBUTES *, LONG initial, LONG max, LPCSTR name)`
pub extern "win64" fn create_semaphore_a(
    _attributes: usize,
    initial: i32,
    maximum: i32,
    _name: usize,
) -> usize {
    if initial < 0 || maximum <= 0 || initial > maximum {
        return 0;
    }
    make_object(ObjectKind::Semaphore, false, initial > 0, initial, maximum)
}

/// `BOOL ReleaseSemaphore(HANDLE sem, LONG release, LONG *previous)`
pub extern "win64" fn release_semaphore(handle: usize, release: i32, previous: *mut i32) -> i32 {
    if handle == 0 || handle >= usize::MAX - 2 || release <= 0 {
        return 0;
    }
    // SAFETY: the handle was produced by `CreateSemaphoreA`.
    let object = unsafe { &*(handle as *const SyncObject) };
    let mut state = guard_of(&object.state);
    if state.kind != ObjectKind::Semaphore {
        return 0;
    }
    let before = state.count;
    if before.saturating_add(release) > state.max_count {
        return 0;
    }
    state.count = before + release;
    state.signaled = true;
    object.changed.notify_all();
    if !previous.is_null() {
        // SAFETY: the caller passes a writable LONG by contract.
        unsafe { *previous = before };
    }
    1
}

/// `HANDLE OpenMutexA(DWORD access, BOOL inherit, LPCSTR name)`
///
/// Named objects are process-local here; opening yields a fresh signaled mutex
/// object so single-instance checks never see another process (documented).
pub extern "win64" fn open_mutex_a(_access: u32, _inherit: i32, _name: usize) -> usize {
    make_object(ObjectKind::Mutex, false, true, 0, 0)
}

/// `DWORD WaitForSingleObject(HANDLE handle, DWORD milliseconds)`
pub extern "win64" fn wait_for_single_object(handle: usize, milliseconds: u32) -> u32 {
    eprintln!("[win32] WaitForSingleObject(0x{handle:x}, {milliseconds})");
    if crate::crt_threads::is_thread_handle(handle) {
        return crate::crt_threads::wait(handle, milliseconds);
    }
    // Process (-1) and thread (-2) pseudo-handles are always signaled.
    if handle >= usize::MAX - 1 {
        return WAIT_OBJECT_0;
    }
    if handle == 0 {
        return WAIT_FAILED;
    }
    // SAFETY: the handle was produced by the object constructors here.
    let object = unsafe { &*(handle as *const SyncObject) };
    let deadline = (milliseconds != INFINITE)
        .then(|| Instant::now() + Duration::from_millis(u64::from(milliseconds)));
    let mut state = guard_of(&object.state);
    loop {
        let ready = match state.kind {
            ObjectKind::Event => state.signaled,
            ObjectKind::Semaphore => state.count > 0,
            ObjectKind::Mutex => true,
        };
        if ready {
            match state.kind {
                ObjectKind::Event if !state.manual_reset => state.signaled = false,
                ObjectKind::Semaphore => {
                    state.count -= 1;
                    if state.count == 0 {
                        state.signaled = false;
                    }
                }
                ObjectKind::Mutex => {}
                _ => {}
            }
            return WAIT_OBJECT_0;
        }
        match deadline {
            None => {
                state = object
                    .changed
                    .wait(state)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
            }
            Some(deadline) => {
                let now = Instant::now();
                if now >= deadline {
                    return WAIT_TIMEOUT;
                }
                let (guard, timeout) = object
                    .changed
                    .wait_timeout(state, deadline - now)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                state = guard;
                if timeout.timed_out() {
                    // Re-check once, then report the timeout.
                    let recheck = match state.kind {
                        ObjectKind::Event => state.signaled,
                        ObjectKind::Semaphore => state.count > 0,
                        ObjectKind::Mutex => true,
                    };
                    if !recheck {
                        return WAIT_TIMEOUT;
                    }
                }
            }
        }
    }
}

/// `DWORD WaitForSingleObjectEx(HANDLE handle, DWORD milliseconds, BOOL alertable)`
pub extern "win64" fn wait_for_single_object_ex(
    handle: usize,
    milliseconds: u32,
    _alertable: i32,
) -> u32 {
    wait_for_single_object(handle, milliseconds)
}

// ---------------------------------------------------------------------------
// InitOnce
// ---------------------------------------------------------------------------

struct OnceState {
    done: Mutex<bool>,
    initializing: Mutex<bool>,
    changed: Condvar,
}

static INIT_ONCES: Mutex<Option<HashMap<usize, Arc<OnceState>>>> = Mutex::new(None);

fn once_state(handle: usize) -> Arc<OnceState> {
    let mut guard = guard_of(&INIT_ONCES);
    let map = guard.get_or_insert_with(HashMap::new);
    map.entry(handle)
        .or_insert_with(|| {
            Arc::new(OnceState {
                done: Mutex::new(false),
                initializing: Mutex::new(false),
                changed: Condvar::new(),
            })
        })
        .clone()
}

/// `BOOL InitOnceBeginInitialize(INIT_ONCE *once, DWORD flags, BOOL *pending, void **context)`
pub extern "win64" fn init_once_begin_initialize(
    once: usize,
    _flags: u32,
    pending: *mut i32,
    context: *mut usize,
) -> i32 {
    let state = once_state(once);
    let mut initializing = guard_of(&state.initializing);
    loop {
        if *guard_of(&state.done) {
            if !pending.is_null() {
                // SAFETY: writable BOOL by contract.
                unsafe { *pending = 0 };
            }
            if !context.is_null() {
                // SAFETY: writable pointer by contract.
                unsafe { *context = 0 };
            }
            return 1;
        }
        if !*initializing {
            *initializing = true;
            if !pending.is_null() {
                // SAFETY: writable BOOL by contract.
                unsafe { *pending = 1 };
            }
            if !context.is_null() {
                // SAFETY: writable pointer by contract.
                unsafe { *context = 0 };
            }
            return 1;
        }
        // Another thread is initialising: wait until it completes.
        initializing = state
            .changed
            .wait(initializing)
            .unwrap_or_else(|poisoned| poisoned.into_inner());
    }
}

/// `BOOL InitOnceComplete(INIT_ONCE *once, DWORD flags, void *context)`
pub extern "win64" fn init_once_complete(once: usize, _flags: u32, _context: usize) -> i32 {
    let state = once_state(once);
    *guard_of(&state.done) = true;
    *guard_of(&state.initializing) = false;
    state.changed.notify_all();
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(C)]
    struct InSitu {
        storage: [u64; 16],
    }

    #[test]
    fn critical_section_is_recursive_and_tracks_owner() {
        let mut object = InSitu { storage: [0; 16] };
        let cs = std::ptr::addr_of_mut!(object) as usize;
        initialize_critical_section(cs);
        enter_critical_section(cs);
        // Recursive re-entry by the same thread succeeds.
        assert_eq!(try_enter_critical_section(cs), 1);
        leave_critical_section(cs);
        leave_critical_section(cs);
        // After full release another acquisition succeeds.
        assert_eq!(try_enter_critical_section(cs), 1);
        leave_critical_section(cs);
        delete_critical_section(cs);
    }

    #[test]
    fn srw_lock_roundtrip() {
        let mut object = InSitu { storage: [0; 16] };
        let lock = std::ptr::addr_of_mut!(object) as usize;
        acquire_srw_lock_exclusive(lock);
        assert_eq!(try_acquire_srw_lock_shared(lock), 0);
        release_srw_lock_exclusive(lock);
        acquire_srw_lock_shared(lock);
        acquire_srw_lock_shared(lock);
        release_srw_lock_shared(lock);
        release_srw_lock_shared(lock);
        assert_eq!(try_acquire_srw_lock_exclusive(lock), 1);
        release_srw_lock_exclusive(lock);
    }

    #[test]
    fn event_signal_wakes_wait_and_auto_resets() {
        let event = create_event_w(0, 0, 0, 0);
        assert_ne!(event, 0);
        // Not signaled and a zero timeout reports WAIT_TIMEOUT.
        assert_eq!(wait_for_single_object(event, 0), WAIT_TIMEOUT);
        assert_eq!(set_event(event), 1);
        assert_eq!(wait_for_single_object(event, 0), WAIT_OBJECT_0);
        // Auto-reset event clears itself after the wait.
        assert_eq!(wait_for_single_object(event, 0), WAIT_TIMEOUT);
        assert_eq!(reset_event(event), 1);
    }

    #[test]
    fn manual_reset_event_stays_signaled() {
        let event = create_event_w(0, 1, 0, 0);
        assert_eq!(wait_for_single_object(event, 0), WAIT_TIMEOUT);
        set_event(event);
        assert_eq!(wait_for_single_object(event, 0), WAIT_OBJECT_0);
        assert_eq!(wait_for_single_object(event, 0), WAIT_OBJECT_0);
        reset_event(event);
        assert_eq!(wait_for_single_object(event, 0), WAIT_TIMEOUT);
    }

    #[test]
    fn semaphore_counts_and_reports_previous() {
        let semaphore = create_semaphore_a(0, 1, 4, 0);
        assert_ne!(semaphore, 0);
        assert_eq!(wait_for_single_object(semaphore, 0), WAIT_OBJECT_0);
        assert_eq!(wait_for_single_object(semaphore, 0), WAIT_TIMEOUT);
        let mut previous = 0i32;
        assert_eq!(release_semaphore(semaphore, 2, &mut previous), 1);
        assert_eq!(previous, 0);
        assert_eq!(wait_for_single_object(semaphore, 0), WAIT_OBJECT_0);
        assert_eq!(wait_for_single_object(semaphore, 0), WAIT_OBJECT_0);
        assert_eq!(wait_for_single_object(semaphore, 0), WAIT_TIMEOUT);
    }

    #[test]
    fn process_pseudo_handles_are_signaled() {
        assert_eq!(wait_for_single_object(usize::MAX, 0), WAIT_OBJECT_0);
        assert_eq!(wait_for_single_object(usize::MAX - 1, 0), WAIT_OBJECT_0);
    }

    #[test]
    fn init_once_runs_single_initializer() {
        let mut object = InSitu { storage: [0; 16] };
        let once = std::ptr::addr_of_mut!(object) as usize;
        let mut pending = 0i32;
        let mut context = 0usize;
        assert_eq!(
            init_once_begin_initialize(once, 0, &mut pending, &mut context),
            1
        );
        assert_eq!(pending, 1);
        assert_eq!(init_once_complete(once, 0, 0), 1);
        assert_eq!(
            init_once_begin_initialize(once, 0, &mut pending, &mut context),
            1
        );
        assert_eq!(pending, 0);
    }
}
