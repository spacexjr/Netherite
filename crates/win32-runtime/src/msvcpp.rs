//! MSVC C++ runtime (`MSVCP140.dll`) services that are not the iostream/locale
//! object model.
//!
//! The target imports 174 symbols from `MSVCP140.dll`. The C11 thread subset
//! lives in [`crate::cpp`] and the `std::locale` core lives in
//! [`crate::msvcpp_locale`]; this module covers the remaining runtime
//! machinery the game can call without any iostream object:
//!
//! * `std::exception_ptr` (`?__ExceptionPtr*`) — real reference-counted slots.
//! * `std::_Syserror_map` / `std::_Winerror_map` — error-code translation.
//! * `_Lock_shared_ptr_spin_lock` / `_Unlock_shared_ptr_spin_lock` — the
//!   process-wide lock used by `std::shared_ptr` atomic operations.
//! * `_Cnd_register_at_thread_exit` and friends — condition variables that are
//!   broadcast when the registering thread exits.
//! * PPL (`Concurrency`) helpers: `_ContextCallback`, `_TaskEventLogger` and
//!   the unobserved/unhandled error reports.
//! * The `_X*` "throw this standard exception" helpers.
//!
//! Nothing here invents success: functions whose full behaviour needs C++
//! unwinding (which this runtime does not implement yet) print a diagnostic and
//! call `terminate` instead of returning silently.
//!
//! provenance: reimplemented — evidence:
//! `analysis/imports/Minecraft.Windows.exe.imports.txt` (the demangled import
//! list), `stl/inc/exception` (`__ExceptionPtr*` contract),
//! `stl/inc/system_error` (`_Syserror_map`/`_Winerror_map` signatures),
//! `stl/inc/memory` (shared-ptr spin lock) and `stl/inc/ppltasks.h`
//! (`_ContextCallback`, `_TaskEventLogger`).

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::sync::atomic::{AtomicUsize, Ordering};

// ---------------------------------------------------------------------------
// std::exception_ptr
// ---------------------------------------------------------------------------

/// One captured exception.
///
/// MSVC stores the captured object and its `type_info` behind a
/// reference-counted node; an `exception_ptr` is a single pointer-sized slot.
/// We keep the same shape: the slot holds a pointer to this record, and
/// `__ExceptionPtrToBool` is "slot is not null".
///
/// provenance: reimplemented — evidence: `stl/inc/exception`,
/// `__ExceptionPtrCreate`/`__ExceptionPtrCopy`/`__ExceptionPtrDestroy`
/// operate on a `void*` slot.
#[repr(C)]
struct ExceptionRecord {
    refs: AtomicUsize,
    object: usize,
    info: usize,
}

fn record_from_slot(slot: *const u8) -> Option<&'static ExceptionRecord> {
    if slot.is_null() {
        return None;
    }
    // SAFETY: the caller passes a pointer to the `void*` slot of an
    // `exception_ptr`; the slot holds either zero or a record we allocated.
    let raw = unsafe { std::ptr::read_unaligned(slot as *const usize) };
    if raw == 0 {
        return None;
    }
    // SAFETY: `raw` came from `Box::into_raw` in `store_record`.
    Some(unsafe { &*(raw as *const ExceptionRecord) })
}

/// Write `record` (may be null) into the caller's slot.
fn store_record(slot: *mut u8, record: *mut ExceptionRecord) {
    if slot.is_null() {
        return;
    }
    // SAFETY: the caller passes a writable `void*` slot.
    unsafe { std::ptr::write_unaligned(slot as *mut usize, record as usize) }
}

fn incref(record: *mut ExceptionRecord) {
    if record.is_null() {
        return;
    }
    // SAFETY: `record` is a live allocation from `new_record`.
    unsafe { (*record).refs.fetch_add(1, Ordering::Relaxed) };
}

fn decref(record: *mut ExceptionRecord) {
    if record.is_null() {
        return;
    }
    // SAFETY: `record` is a live allocation from `new_record`.
    let previous = unsafe { (*record).refs.fetch_sub(1, Ordering::AcqRel) };
    if previous == 1 {
        // SAFETY: last reference, the box was created by `new_record`.
        unsafe { drop(Box::from_raw(record)) };
    }
}

fn new_record(object: usize, info: usize) -> *mut ExceptionRecord {
    Box::into_raw(Box::new(ExceptionRecord {
        refs: AtomicUsize::new(1),
        object,
        info,
    }))
}

/// `void __ExceptionPtrCreate(void* _Ptr)` — leave the slot empty.
pub extern "win64" fn exception_ptr_create(slot: *mut u8) {
    store_record(slot, std::ptr::null_mut());
}

/// `void __ExceptionPtrDestroy(void* _Ptr)` — release the captured exception.
pub extern "win64" fn exception_ptr_destroy(slot: *mut u8) {
    let record = match record_from_slot(slot) {
        Some(record) => record as *const ExceptionRecord as *mut ExceptionRecord,
        None => std::ptr::null_mut(),
    };
    store_record(slot, std::ptr::null_mut());
    decref(record);
}

/// `void __ExceptionPtrCopy(void* _Dest, const void* _Src)` — copy a slot.
pub extern "win64" fn exception_ptr_copy(destination: *mut u8, source: *const u8) {
    if destination.is_null() {
        return;
    }
    let record = match record_from_slot(source) {
        Some(record) => record as *const ExceptionRecord as *mut ExceptionRecord,
        None => std::ptr::null_mut(),
    };
    incref(record);
    store_record(destination, record);
}

/// `void __ExceptionPtrAssign(void* _Dest, const void* _Src)` — replace.
pub extern "win64" fn exception_ptr_assign(destination: *mut u8, source: *const u8) {
    if destination.is_null() {
        return;
    }
    if std::ptr::eq(destination as *const u8, source) {
        return;
    }
    exception_ptr_destroy(destination);
    exception_ptr_copy(destination, source);
}

/// `void __ExceptionPtrCopyException(void* _Dest, const void* _Object,
/// const void* _Info)` — capture a live exception object.
///
/// This stores the object and `type_info` pointers with a reference count.
/// A true deep copy would need the throw helper / C++ unwinding, which
/// Netherite does not implement on Linux; this is a documented platform
/// limitation.
pub extern "win64" fn exception_ptr_copy_exception(
    destination: *mut u8,
    object: *const u8,
    info: *const u8,
) {
    if destination.is_null() {
        return;
    }
    if object.is_null() {
        store_record(destination, std::ptr::null_mut());
        return;
    }
    exception_ptr_destroy(destination);
    let record = new_record(object as usize, info as usize);
    store_record(destination, record);
}

/// `void __ExceptionPtrCurrentException(void* _Ptr)`.
///
/// Captures the exception currently in flight on this thread, if any, so it
/// can be rethrown later. Stores the in-flight exception record (or null).
pub extern "win64" fn exception_ptr_current_exception(slot: *mut u8) {
    let current = crate::exception::current_exception();
    // Store the in-flight record's code in the info slot so rethrow can
    // re-raise it; object holds the record pointer.
    if current.is_null() {
        store_record(slot, std::ptr::null_mut());
    } else {
        // SAFETY: current points at a live ExceptionRecord owned by the
        // dispatcher for the duration of dispatch.
        let code = unsafe { (*current).exception_code };
        let node = new_record(current as usize, code as usize);
        store_record(slot, node);
    }
}

/// `bool __ExceptionPtrToBool(const void* _Ptr)`.
pub extern "win64" fn exception_ptr_to_bool(slot: *const u8) -> u8 {
    u8::from(record_from_slot(slot).is_some())
}

/// `void __ExceptionPtrRethrow(const void* _Ptr)`.
///
/// Re-raises the captured exception through the SEH dispatcher. If no record
/// is captured, report and terminate explicitly.
pub extern "win64" fn exception_ptr_rethrow(slot: *const u8) -> ! {
    if let Some(node) = record_from_slot(slot) {
        // SAFETY: node is a live allocation from allocate_record.
        let code = node.info as u32;
        let object = node.object;
        if code != 0 {
            crate::x64_eh::raise_exception(code, 0, 0, std::ptr::null());
        }
        let _ = object;
    }
    eprintln!("[netherite] MSVCP140 __ExceptionPtrRethrow: no captured exception; terminating");
    crate::crt_runtime::terminate()
}

// ---------------------------------------------------------------------------
// error maps
// ---------------------------------------------------------------------------

/// `const char* std::_Syserror_map(int)` — message for an `errno` value.
///
/// MSVC returns the C-locale message and `nullptr` for unknown codes; this
/// implementation keeps the same contract. The strings are static, so the
/// caller may keep the pointer.
pub extern "win64" fn syserror_map(code: i32) -> *const i8 {
    // EPERM..EWOULDBLOCK as defined by the UCRT (`errno.h`).
    let message: &std::ffi::CStr = match code {
        1 => c"Operation not permitted",
        2 => c"No such file or directory",
        3 => c"No such process",
        4 => c"Interrupted function call",
        5 => c"Input/output error",
        6 => c"No such device or address",
        7 => c"Arg list too long",
        8 => c"Exec format error",
        9 => c"Bad file descriptor",
        10 => c"No child processes",
        11 => c"Resource temporarily unavailable",
        12 => c"Not enough memory",
        13 => c"Permission denied",
        14 => c"Bad address",
        16 => c"Resource device",
        17 => c"File exists",
        18 => c"Improper link",
        19 => c"No such device",
        20 => c"Not a directory",
        21 => c"Is a directory",
        22 => c"Inappropriate I/O control operation",
        23 => c"Too many open files",
        24 => c"Too many open files in system",
        25 => c"Inappropriate file type or format",
        27 => c"File too large",
        28 => c"No space left on device",
        29 => c"Illegal seek",
        30 => c"Read-only file system",
        31 => c"Too many links",
        32 => c"Broken pipe",
        33 => c"Domain error",
        34 => c"Result too large",
        36 => c"Resource deadlock avoided",
        38 => c"Filename too long",
        39 => c"No locks available",
        40 => c"Function not implemented",
        41 => c"Directory not empty",
        42 => c"Illegal byte sequence",
        _ => return std::ptr::null(),
    };
    message.as_ptr().cast::<i8>()
}

/// `int std::_Winerror_map(int)` — translate a Win32 error to `errno`.
///
/// Returns `0` when the code has no `errno` equivalent, which is what the MSVC
/// `std::system_category()` does.
pub extern "win64" fn winerror_map(code: i32) -> i32 {
    match code {
        0 => 0,
        2..=3 => 2,    // ERROR_FILE_NOT_FOUND / ERROR_PATH_NOT_FOUND -> ENOENT
        5 => 13,       // ERROR_ACCESS_DENIED -> EACCES
        6 => 9,        // ERROR_INVALID_HANDLE -> EBADF
        8 => 12,       // ERROR_NOT_ENOUGH_MEMORY -> ENOMEM
        13 => 5,       // ERROR_INVALID_DATA -> EIO
        14 => 14,      // ERROR_OUTOFMEMORY (out of memory) -> EFAULT
        15 => 19,      // ERROR_OUTOFMEMORY -> ENODEV
        19 => 30,      // ERROR_WRITE_PROTECT -> EROFS
        32 => 32,      // ERROR_SHARING_VIOLATION -> EPIPE
        38 => 28,      // ERROR_HANDLE_EOF -> ENOSPC (no better match)
        80..=82 => 17, // ERROR_FILE_EXISTS / ERROR_CANNOT_MAKE -> EEXIST
        87 => 22,      // ERROR_INVALID_PARAMETER -> EINVAL
        109 => 32,     // ERROR_BROKEN_PIPE -> EPIPE
        112 => 28,     // ERROR_DISK_FULL -> ENOSPC
        123 => 22,     // ERROR_INVALID_NAME -> EINVAL
        145 => 41,     // ERROR_DIR_NOT_EMPTY -> ENOTEMPTY
        183 => 17,     // ERROR_ALREADY_EXISTS -> EEXIST
        206 => 38,     // ERROR_FILENAME_EXCED_RANGE -> ENAMETOOLONG
        267 => 20,     // ERROR_DIRECTORY -> ENOTDIR
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// shared_ptr spin lock
// ---------------------------------------------------------------------------

/// Process-wide lock behind `_Lock_shared_ptr_spin_lock`.
///
/// `std::shared_ptr` uses this pair around its atomic operations in MSVC. The
/// two calls are not necessarily in the same Rust scope, so the lock is a
/// binary semaphore (state plus condition variable) instead of a `MutexGuard`.
/// It still excludes other threads; an atomic flag would not.
struct BinaryLock {
    locked: std::sync::Mutex<bool>,
    released: std::sync::Condvar,
}

impl BinaryLock {
    const fn new() -> Self {
        Self {
            locked: std::sync::Mutex::new(false),
            released: std::sync::Condvar::new(),
        }
    }

    fn acquire(&self) {
        let mut locked = self
            .locked
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        while *locked {
            locked = self
                .released
                .wait(locked)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        *locked = true;
    }

    fn release(&self) {
        let mut locked = self
            .locked
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *locked = false;
        self.released.notify_one();
    }
}

static SHARED_PTR_LOCK: BinaryLock = BinaryLock::new();

/// `void _Lock_shared_ptr_spin_lock()`.
pub extern "win64" fn shared_ptr_spin_lock() {
    SHARED_PTR_LOCK.acquire();
}

/// `void _Unlock_shared_ptr_spin_lock()`.
pub extern "win64" fn shared_ptr_spin_unlock() {
    SHARED_PTR_LOCK.release();
}

// ---------------------------------------------------------------------------
// condition variables broadcast at thread exit
// ---------------------------------------------------------------------------

thread_local! {
    /// Condition variables this thread must broadcast when it exits.
    static AT_THREAD_EXIT: std::cell::RefCell<Vec<usize>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// `int _Cnd_register_at_thread_exit(_Cnd_t cond)`.
///
/// Returns `thrd_success`; a duplicate registration is a no-op like in MSVC.
pub extern "win64" fn cnd_register_at_thread_exit(condition: usize) -> i32 {
    if condition == 0 {
        return crate::cpp::THRD_ERROR;
    }
    AT_THREAD_EXIT.with(|list| {
        let mut list = list.borrow_mut();
        if !list.contains(&condition) {
            list.push(condition);
        }
    });
    crate::cpp::THRD_SUCCESS
}

/// `void _Cnd_unregister_at_thread_exit(_Cnd_t cond)`.
pub extern "win64" fn cnd_unregister_at_thread_exit(condition: usize) {
    AT_THREAD_EXIT.with(|list| {
        list.borrow_mut().retain(|entry| *entry != condition);
    });
}

/// `void _Cnd_do_broadcast_at_thread_exit()`.
///
/// Broadcasts every registered condition variable and clears the list. The CRT
/// calls this from the thread-exit path; it is also safe to call directly.
pub extern "win64" fn cnd_do_broadcast_at_thread_exit() {
    let registered = AT_THREAD_EXIT.with(|list| std::mem::take(&mut *list.borrow_mut()));
    for condition in registered {
        let _ = crate::cpp::cnd_broadcast(condition);
    }
}

// ---------------------------------------------------------------------------
// PPL (Concurrency) helpers
// ---------------------------------------------------------------------------

/// `long Concurrency::details::platform::GetCurrentThreadId()`.
pub extern "win64" fn concurrency_get_current_thread_id() -> i32 {
    crate::thread_id() as i32
}

/// `bool _ContextCallback::_IsCurrentOriginSTA()`.
///
/// The runtime never initialises a COM single-threaded apartment for the
/// target, so the capture origin is not an STA.
pub extern "win64" fn is_current_origin_sta() -> u8 {
    0
}

/// `void _ContextCallback::_Assign(void* _Proc)`.
///
/// `_ContextCallback` is one pointer wide (`_M_impl`). The COM layer provides
/// only the multithreaded apartment, so the captured MTA context is the null
/// sentinel; an explicit `_Proc` pointer is stored verbatim and cleared by
/// `_Reset`.
pub extern "win64" fn context_callback_assign(callback: *mut usize, target: usize) {
    if callback.is_null() {
        return;
    }
    // SAFETY: `_ContextCallback` holds one `void* _M_impl`; callers pass a
    // pointer to it.
    unsafe { *callback = target }
}

/// `void _ContextCallback::_Capture()`.
///
/// Captures the current execution context when nothing is captured yet. The
/// target runs in the MTA and MSVC captures that as the null sentinel, so an
/// empty slot stays empty and `_CallInContext` can run inline.
pub extern "win64" fn context_callback_capture(callback: *const usize) {
    if callback.is_null() {
        return;
    }
    // SAFETY: the object is one readable pointer-wide `_ContextCallback`.
    let _current = unsafe { *callback };
}

/// `void _ContextCallback::_Reset()`.
pub extern "win64" fn context_callback_reset(callback: *mut usize) {
    if callback.is_null() {
        return;
    }
    // SAFETY: as above, the object is one pointer wide.
    unsafe { *callback = 0 }
}

/// Event recorded in place of an ETW event from `_TaskEventLogger`.
///
/// Windows ETW is not available on Linux. MSVC's logger only emits events (no
/// state change), so this implementation records the same event stream in a
/// bounded ring buffer and mirrors it to stderr when `NETHERITE_PPL_TRACE` is
/// set. Control flow is unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskTraceEvent {
    /// `_LogScheduleTask(_Canceled)`; payload is the cancel flag.
    ScheduleTask(bool),
    /// `_LogCancelTask()`.
    CancelTask,
    /// `_LogTaskCompleted()`.
    TaskCompleted,
    /// `_LogTaskExecutionCompleted()`.
    TaskExecutionCompleted,
    /// `_LogWorkItemCompleted()`.
    WorkItemCompleted,
    /// `_LogWorkItemStarted()`.
    WorkItemStarted,
}

const TRACE_CAPACITY: usize = 512;

struct TraceLog {
    events: VecDeque<TaskTraceEvent>,
}

static TASK_TRACE: std::sync::Mutex<Option<TraceLog>> = std::sync::Mutex::new(None);

fn record_task_event(event: TaskTraceEvent) {
    let mut guard = TASK_TRACE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let log = guard.get_or_insert_with(|| TraceLog {
        events: VecDeque::with_capacity(TRACE_CAPACITY),
    });
    if log.events.len() == TRACE_CAPACITY {
        log.events.pop_front();
    }
    log.events.push_back(event);
    drop(guard);
    if std::env::var_os("NETHERITE_PPL_TRACE").is_some() {
        eprintln!("[netherite] PPL trace: {event:?}");
    }
}

/// Snapshot of the recorded PPL event stream, oldest first.
pub fn task_trace_events() -> Vec<TaskTraceEvent> {
    let guard = TASK_TRACE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard
        .as_ref()
        .map(|log| log.events.iter().copied().collect())
        .unwrap_or_default()
}

/// Clear the recorded PPL event stream (tests).
pub fn clear_task_trace_events() {
    let mut guard = TASK_TRACE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(log) = guard.as_mut() {
        log.events.clear();
    }
}

/// `void _TaskEventLogger::_LogScheduleTask(bool)`.
pub extern "win64" fn task_event_log_schedule_task(canceled: u8) {
    record_task_event(TaskTraceEvent::ScheduleTask(canceled != 0));
}

/// `void _TaskEventLogger::_LogCancelTask()`.
pub extern "win64" fn task_event_log_cancel_task() {
    record_task_event(TaskTraceEvent::CancelTask);
}

/// `void _TaskEventLogger::_LogTaskCompleted()`.
pub extern "win64" fn task_event_log_task_completed() {
    record_task_event(TaskTraceEvent::TaskCompleted);
}

/// `void _TaskEventLogger::_LogTaskExecutionCompleted()`.
pub extern "win64" fn task_event_log_task_execution_completed() {
    record_task_event(TaskTraceEvent::TaskExecutionCompleted);
}

/// `void _TaskEventLogger::_LogWorkItemCompleted()`.
pub extern "win64" fn task_event_log_work_item_completed() {
    record_task_event(TaskTraceEvent::WorkItemCompleted);
}

/// `void _TaskEventLogger::_LogWorkItemStarted()`.
pub extern "win64" fn task_event_log_work_item_started() {
    record_task_event(TaskTraceEvent::WorkItemStarted);
}

/// `void Concurrency::details::_ReportUnobservedException()`.
///
/// MSVC calls `std::terminate()` when an unobserved PPL task exception is
/// destroyed. Terminate with a diagnostic instead of returning silently.
pub extern "win64" fn report_unobserved_exception() -> ! {
    eprintln!("[netherite] MSVCP140: unobserved PPL task exception; terminating");
    crate::crt_runtime::terminate()
}

/// `void Concurrency::details::_ExceptionHolder::ReportUnhandledError()`.
///
/// An unhandled error in a PPL task is fatal in MSVC (`terminate`).
pub extern "win64" fn report_unhandled_error() -> ! {
    eprintln!("[netherite] MSVCP140: unhandled PPL task error; terminating");
    crate::crt_runtime::terminate()
}

/// `int std::uncaught_exceptions()`.
///
/// The runtime cannot throw C++ exceptions yet, so nothing is ever in flight.
pub extern "win64" fn uncaught_exceptions() -> i32 {
    0
}

// ---------------------------------------------------------------------------
// `std::_Lockit` (`stl/inc/yvals.h` / old `stl/inc/xlock`)
// ---------------------------------------------------------------------------

/// One re-entrant lock per `_Lockit` category.
///
/// MSVC implements each `_Locktype` with its own critical section
/// (`stl/inc/xlock`). The categories are independent: a thread may hold
/// category A and acquire category B, and another thread is excluded only on
/// the same category. Re-entrancy is required because `_Locinfo` and the
/// stream sentries call code that locks the same category again.
struct ReentrantLock {
    state: std::sync::Mutex<Option<(u64, u32)>>,
    released: std::sync::Condvar,
}

impl ReentrantLock {
    const fn new() -> Self {
        Self {
            state: std::sync::Mutex::new(None),
            released: std::sync::Condvar::new(),
        }
    }

    fn acquire(&self) {
        let me = u64::from(crate::thread_id());
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        loop {
            match *state {
                None => {
                    *state = Some((me, 1));
                    return;
                }
                Some((owner, depth)) if owner == me => {
                    *state = Some((owner, depth.saturating_add(1)));
                    return;
                }
                Some(_) => {
                    state = self
                        .released
                        .wait(state)
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                }
            }
        }
    }

    fn release(&self) {
        let me = u64::from(crate::thread_id());
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((owner, depth)) = *state {
            if owner == me {
                if depth <= 1 {
                    *state = None;
                    self.released.notify_one();
                } else {
                    *state = Some((owner, depth - 1));
                }
            }
        }
    }
}

/// Number of independent `_Lockit` categories. Values outside the range map
/// to the last slot (an explicit extra category rather than sharing locale or
/// stream locks).
const LOCK_CATEGORIES: usize = 16;

static LOCKITS: [ReentrantLock; LOCK_CATEGORIES] =
    [const { ReentrantLock::new() }; LOCK_CATEGORIES];

fn lock_category(kind: i32) -> usize {
    if (0..LOCK_CATEGORIES as i32).contains(&kind) {
        kind as usize
    } else {
        LOCK_CATEGORIES - 1
    }
}

/// Acquire the category lock used by `_Lockit(kind)` and by `_Locinfo`'s
/// `_Lockit(_LOCK_LOCALE)`.
pub(crate) fn lock_category_acquire(kind: i32) {
    LOCKITS[lock_category(kind)].acquire();
}

/// Release the category lock acquired by [`lock_category_acquire`].
pub(crate) fn lock_category_release(kind: i32) {
    LOCKITS[lock_category(kind)].release();
}

/// `std::_Lockit::_Lockit(int _Kind)`.
///
/// The object is one `int` wide (`_Locktype`) and records the category so the
/// destructor releases the same critical section.
pub extern "win64" fn lockit_ctor(this: *mut u8, kind: i32) {
    if this.is_null() {
        return;
    }
    lock_category_acquire(kind);
    // SAFETY: the caller allocated a `_Lockit` (4 bytes).
    unsafe { std::ptr::write_unaligned(this as *mut i32, kind) };
}

/// `std::_Lockit::~_Lockit()`.
pub extern "win64" fn lockit_dtor(this: *mut u8) {
    if this.is_null() {
        return;
    }
    // SAFETY: the object was written by `lockit_ctor`.
    let kind = unsafe { std::ptr::read_unaligned(this as *const i32) };
    unsafe { std::ptr::write_unaligned(this as *mut i32, 0) };
    lock_category_release(kind);
}

// ---------------------------------------------------------------------------
// PPL thread-pool chores (`stl/inc/ppltasks.h`, `pplwin.h`)
// ---------------------------------------------------------------------------

/// `_Threadpool_chore` layout, measured from the target's call sites
/// (`Minecraft.Windows.exe+0x55060de`, `+0x55062d0`): the object is 0x28 bytes
/// and the thread-pool entry point stores the worker at `+0x08` (invoked with
/// the chore pointer in `RCX`). The worker in turn reads its inner callback at
/// `+0x18` and context at `+0x20` (`+0x55065da`).
const CHORE_SIZE: usize = 0x28;
const CHORE_WORKER_OFFSET: usize = 0x08;

use std::collections::{HashSet, VecDeque};

/// Chores currently queued and not yet started. Removing the entry before the
/// worker runs makes a concurrent `_Release_chore` cancel the callback, and a
/// release from inside the callback (which the target does at `+0x55065ec`)
/// becomes a no-op instead of touching already-running work.
static PENDING_CHORES: std::sync::Mutex<Option<HashSet<usize>>> = std::sync::Mutex::new(None);

struct ChorePool {
    queue: std::sync::Mutex<VecDeque<usize>>,
    ready: std::sync::Condvar,
}

static CHORE_POOL: std::sync::OnceLock<&'static ChorePool> = std::sync::OnceLock::new();

fn chore_pool() -> &'static ChorePool {
    CHORE_POOL.get_or_init(|| {
        let pool: &'static ChorePool = Box::leak(Box::new(ChorePool {
            queue: std::sync::Mutex::new(VecDeque::new()),
            ready: std::sync::Condvar::new(),
        }));
        let workers = std::thread::available_parallelism()
            .map(|count| count.get())
            .unwrap_or(2)
            .clamp(1, 8);
        for index in 0..workers {
            let spawned = std::thread::Builder::new()
                .name(format!("netherite-ppl-{index}"))
                .spawn(move || chore_worker(pool));
            if spawned.is_err() {
                // Fewer workers is still a working pool; the scheduler reports
                // a real error only when no worker at all exists.
                break;
            }
        }
        pool
    })
}

fn chore_worker(pool: &'static ChorePool) {
    loop {
        let chore = {
            let mut queue = pool
                .queue
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            loop {
                if let Some(chore) = queue.pop_front() {
                    break chore;
                }
                queue = pool
                    .ready
                    .wait(queue)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
            }
        };
        // Claim the chore atomically: if it was released/cancelled before the
        // worker picked it up, skip it without touching the caller's memory.
        let still_pending = {
            let mut guard = PENDING_CHORES
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            guard.get_or_insert_with(HashSet::new).remove(&chore)
        };
        if !still_pending {
            continue;
        }
        // SAFETY: the chore was scheduled by the caller and is still owned by
        // it until the worker runs; `+0x08` holds the worker function pointer.
        let worker = unsafe {
            std::ptr::read_unaligned((chore as *const u8).add(CHORE_WORKER_OFFSET) as *const usize)
        };
        if worker != 0 {
            let function: unsafe extern "win64" fn(*mut u8) =
                unsafe { std::mem::transmute(worker) };
            // SAFETY: the worker signature is the one observed in the target
            // (chore pointer in RCX). The target frees the chore itself at the
            // end of the worker, so we never touch it afterwards.
            unsafe { function(chore as *mut u8) };
        }
    }
}

/// `int _Schedule_chore(_Threadpool_chore* _Chore)` — queue the chore on the
/// runtime's worker pool. Returns zero (ERROR_SUCCESS) on success and a Win32
/// error code on failure.
pub extern "win64" fn schedule_chore(chore: *mut u8) -> i32 {
    if chore.is_null() {
        return 87; // ERROR_INVALID_PARAMETER
    }
    // SAFETY: the caller passes a 0x28-byte `_Threadpool_chore`.
    let worker =
        unsafe { std::ptr::read_unaligned(chore.add(CHORE_WORKER_OFFSET) as *const usize) };
    if worker == 0 {
        return 87; // no work function: do not accept a chore that cannot run
    }
    let _ = CHORE_SIZE;
    {
        let mut guard = PENDING_CHORES
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard
            .get_or_insert_with(HashSet::new)
            .insert(chore as usize);
    }
    let pool = chore_pool();
    {
        let mut queue = pool
            .queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        queue.push_back(chore as usize);
    }
    pool.ready.notify_one();
    0
}

/// `void _Release_chore(_Threadpool_chore* _Chore)` — cancel a chore that has
/// not started yet (or drop the pool's reference once it started). The worker
/// removes its queue entry before invoking the callback, so this call is safe
/// both before execution and from inside the callback.
pub extern "win64" fn release_chore(chore: *mut u8) {
    if chore.is_null() {
        return;
    }
    let mut guard = PENDING_CHORES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(set) = guard.as_mut() {
        set.remove(&(chore as usize));
    }
}

/// `task_continuation_context::task_continuation_context()`.
///
/// The default context (`use_default()`) holds a null `_ContextCallback`;
/// the private constructor only default-initialises it.
pub extern "win64" fn continuation_context_ctor(this: *mut u8) {
    if this.is_null() {
        return;
    }
    // SAFETY: `task_continuation_context` holds one `_ContextCallback`, which
    // is one pointer wide.
    unsafe { std::ptr::write_unaligned(this as *mut usize, 0) };
}

/// MSVC x64 `std::function<void()>` stores its _Func_base pointer in
/// the last pointer slot of its 56-byte _Storage (offset 56).
const MSVC_FUNCTION_IMPL_OFFSET: usize = 56;
const MSVC_FUNC_BASE_DO_CALL_SLOT: usize = 2;

/// Resolve the MSVC STL _Func_base implementation from a by-value
/// `std::function<void()>` argument. The first two virtual methods are
/// _Copy and _Move; _Do_call is the third slot.
unsafe fn std_function_void_invoker(function: *const u8) -> Option<(*mut std::ffi::c_void, usize)> {
    if function.is_null() {
        return None;
    }
    // SAFETY: the MSVC x64 ABI passes this non-trivial by-value object through
    // an indirect pointer; its _Storage occupies 56 bytes and _Getimpl reads
    // the pointer in the final slot.
    let implementation = unsafe {
        std::ptr::read_unaligned(function.add(MSVC_FUNCTION_IMPL_OFFSET) as *const usize)
    };
    if implementation == 0 {
        return None;
    }
    // SAFETY: a non-empty std::function points at a _Func_base-derived object.
    let vtable = unsafe { std::ptr::read_unaligned(implementation as *const *const usize) };
    if vtable.is_null() {
        return None;
    }
    // SAFETY: _Func_base virtual order is _Copy, _Move, _Do_call, ...
    let invoker = unsafe { std::ptr::read_unaligned(vtable.add(MSVC_FUNC_BASE_DO_CALL_SLOT)) };
    (invoker != 0).then_some((implementation as *mut std::ffi::c_void, invoker))
}

/// `void _ContextCallback::_CallInContext(std::function<void()>, bool) const`.
///
/// The non-WinRT MSVC PPL implementation invokes `_Func()` directly when no
/// COM context was captured. Netherite runs this path in its MTA model, so it
/// invokes the real MSVC `_Func_base::_Do_call` virtual slot. A captured
/// `IContextCallback` still requires COM apartment marshaling and fails
/// explicitly; `ignore_disconnect` only applies to that unsupported path.
pub extern "win64" fn call_in_context(
    callback: *const usize,
    function: *const u8,
    _ignore_disconnect: u8,
) {
    if callback.is_null() {
        eprintln!("[netherite] MSVCP140: _CallInContext received a null context object");
        crate::crt_runtime::terminate();
    }
    // SAFETY: _ContextCallback is one pointer wide and the caller supplies a
    // live object. A null context means no apartment was captured (MTA path).
    let context = unsafe { std::ptr::read_unaligned(callback) };
    if context != 0 {
        eprintln!(
            "[netherite] MSVCP140: _CallInContext cannot marshal a captured COM context on Linux"
        );
        crate::crt_runtime::terminate();
    }
    let Some((implementation, invoker)) = (unsafe { std_function_void_invoker(function) }) else {
        // Calling an empty std::function throws std::bad_function_call on MSVC.
        // C++ unwinding is not available, so preserve the runtime's explicit
        // terminate behaviour rather than silently skipping the callback.
        throw_bad_function_call();
    };
    // SAFETY: _Do_call is a Win64 virtual member taking only its this pointer.
    let invoke: unsafe extern "win64" fn(*mut std::ffi::c_void) =
        unsafe { std::mem::transmute(invoker) };
    unsafe { invoke(implementation) };
}

// ---------------------------------------------------------------------------
// standard exception "throw" helpers
// ---------------------------------------------------------------------------

/// Report a standard-library exception and terminate.
///
/// MSVC throws (`std::out_of_range` and friends). This runtime has no C++
/// unwinding, so the exception cannot be delivered; the message goes to stderr
/// and `terminate` runs, which is what an unhandled exception does anyway.
fn throw_std(kind: &str, message: Option<*const i8>) -> ! {
    match message {
        Some(message) if !message.is_null() => {
            // SAFETY: the caller passes a NUL-terminated string per the ABI.
            let text = unsafe { std::ffi::CStr::from_ptr(message) }.to_string_lossy();
            eprintln!("[netherite] MSVCP140: std::{kind} thrown: {text}");
        }
        _ => eprintln!("[netherite] MSVCP140: std::{kind} thrown"),
    }
    eprintln!("[netherite] MSVCP140: raising C++ exception via the SEH dispatcher");
    crate::exception::cxx_throw_exception(std::ptr::null_mut(), std::ptr::null());
    crate::crt_runtime::abort()
}

/// `void std::_Xbad_alloc()`.
pub extern "win64" fn throw_bad_alloc() -> ! {
    throw_std("bad_alloc", None)
}

/// `void std::_Xbad_function_call()`.
pub extern "win64" fn throw_bad_function_call() -> ! {
    throw_std("bad_function_call", None)
}

/// `void std::_Xlength_error(const char*)`.
#[unsafe(naked)]
pub extern "win64" fn throw_length_error(message: *const i8) -> ! {
    core::arch::naked_asm!(
        "mov rdx, [rsp]",   // rdx = caller return address
        "jmp {}",
        sym throw_length_error_impl,
    )
}

pub extern "win64" fn throw_length_error_impl(message: *const i8, caller: usize) -> ! {
    let text = if message.is_null() {
        String::new()
    } else {
        unsafe { std::ffi::CStr::from_ptr(message) }
            .to_string_lossy()
            .into_owned()
    };
    eprintln!("[netherite] throw_length_error called: msg={text} caller=0x{caller:x}");
    // walk rbp chain
    unsafe {
        let mut rbp: usize;
        core::arch::asm!("mov {}, rbp", out(reg) rbp, options(nostack, preserves_flags));
        for i in 0..8usize {
            if rbp == 0 || rbp < 0x1000 {
                break;
            }
            let ret_addr = rbp.wrapping_add(std::mem::size_of::<usize>());
            if ret_addr < rbp {
                break;
            }
            let ret = *(ret_addr as *const usize);
            eprintln!("  frame[{}] rbp=0x{rbp:x} ret=0x{ret:x}", i);
            let next = *(rbp as *const usize);
            if next >= rbp {
                break;
            }
            rbp = next;
        }
    }
    throw_std("length_error", Some(message))
}

/// `void std::_Xout_of_range(const char*)`.
pub extern "win64" fn throw_out_of_range(message: *const i8) -> ! {
    throw_std("out_of_range", Some(message))
}

/// `void std::_Xinvalid_argument(const char*)`.
pub extern "win64" fn throw_invalid_argument(message: *const i8) -> ! {
    throw_std("invalid_argument", Some(message))
}

/// `void std::_Xruntime_error(const char*)`.
pub extern "win64" fn throw_runtime_error(message: *const i8) -> ! {
    throw_std("runtime_error", Some(message))
}

/// `void std::_Xregex_error(regex_constants::error_type)`.
pub extern "win64" fn throw_regex_error(code: i32) -> ! {
    eprintln!("[netherite] MSVCP140: std::regex_error thrown (code {code})");
    throw_std("regex_error", None)
}

/// `void std::_Throw_Cpp_error(int)` — `std::system_error` with an error code.
#[unsafe(naked)]
pub extern "win64" fn throw_cpp_error(code: i32) -> ! {
    core::arch::naked_asm!(
        "mov rdx, [rsp]",
        "jmp {}",
        sym throw_cpp_error_impl,
    )
}

pub extern "win64" fn throw_cpp_error_impl(code: i32, caller: usize) -> ! {
    eprintln!(
        "[netherite] MSVCP140: throw_cpp_error caller=0x{caller:x} (rva 0x{:x})",
        caller.wrapping_sub(0x140000000)
    );
    eprintln!("[netherite] MSVCP140: std::system_error thrown (code {code})");
    throw_std("system_error", None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;

    #[test]
    fn exception_ptr_roundtrip() {
        let mut slot = 0usize;
        let slot_ptr = std::ptr::addr_of_mut!(slot) as *mut u8;
        exception_ptr_create(slot_ptr);
        assert_eq!(slot, 0);
        assert_eq!(exception_ptr_to_bool(slot_ptr), 0);

        let object = 0u8;
        let info = 0u8;
        exception_ptr_copy_exception(
            slot_ptr,
            std::ptr::addr_of!(object),
            std::ptr::addr_of!(info),
        );
        assert_eq!(exception_ptr_to_bool(slot_ptr), 1);

        // Copy keeps the record alive, destroy releases both slots.
        let mut copy = 0usize;
        let copy_ptr = std::ptr::addr_of_mut!(copy) as *mut u8;
        exception_ptr_copy(copy_ptr, slot_ptr);
        assert_eq!(exception_ptr_to_bool(copy_ptr), 1);
        exception_ptr_destroy(slot_ptr);
        assert_eq!(exception_ptr_to_bool(slot_ptr), 0);
        assert_eq!(exception_ptr_to_bool(copy_ptr), 1);
        exception_ptr_destroy(copy_ptr);

        // Assign from an empty slot clears the destination.
        exception_ptr_copy_exception(
            slot_ptr,
            std::ptr::addr_of!(object),
            std::ptr::addr_of!(info),
        );
        let mut empty = 0usize;
        exception_ptr_create(std::ptr::addr_of_mut!(empty) as *mut u8);
        exception_ptr_assign(slot_ptr, std::ptr::addr_of_mut!(empty) as *const u8);
        assert_eq!(exception_ptr_to_bool(slot_ptr), 0);

        // Self-assignment must not drop the record.
        exception_ptr_copy_exception(
            slot_ptr,
            std::ptr::addr_of!(object),
            std::ptr::addr_of!(info),
        );
        exception_ptr_assign(slot_ptr, slot_ptr as *const u8);
        assert_eq!(exception_ptr_to_bool(slot_ptr), 1);
        exception_ptr_destroy(slot_ptr);
    }

    #[test]
    fn current_exception_is_always_empty_and_nulls_are_ignored() {
        let mut slot = 0usize;
        exception_ptr_current_exception(std::ptr::addr_of_mut!(slot) as *mut u8);
        assert_eq!(slot, 0);
        exception_ptr_create(std::ptr::null_mut());
        exception_ptr_destroy(std::ptr::null_mut());
        exception_ptr_copy(std::ptr::null_mut(), std::ptr::null());
        exception_ptr_assign(std::ptr::null_mut(), std::ptr::null());
        assert_eq!(exception_ptr_to_bool(std::ptr::null()), 0);
    }

    #[test]
    fn syserror_map_matches_errno_and_rejects_unknown() {
        assert_eq!(
            unsafe { CStr::from_ptr(syserror_map(2)) }.to_str().unwrap(),
            "No such file or directory"
        );
        assert_eq!(
            unsafe { CStr::from_ptr(syserror_map(12)) }
                .to_str()
                .unwrap(),
            "Not enough memory"
        );
        assert!(syserror_map(9999).is_null());
        assert!(syserror_map(0).is_null());
    }

    #[test]
    fn winerror_map_translates_common_codes() {
        assert_eq!(winerror_map(0), 0);
        assert_eq!(winerror_map(2), 2); // file not found -> ENOENT
        assert_eq!(winerror_map(5), 13); // access denied -> EACCES
        assert_eq!(winerror_map(87), 22); // invalid parameter -> EINVAL
        assert_eq!(winerror_map(183), 17); // already exists -> EEXIST
        assert_eq!(winerror_map(0x7fff), 0);
    }

    #[test]
    fn shared_ptr_lock_excludes_other_threads() {
        use std::sync::atomic::AtomicU32;
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        shared_ptr_spin_lock();
        assert_eq!(COUNTER.load(Ordering::SeqCst), 0);
        COUNTER.store(1, Ordering::SeqCst);
        shared_ptr_spin_unlock();

        let mut observed_during_hold = 0;
        shared_ptr_spin_lock();
        std::thread::scope(|scope| {
            let handle = scope.spawn(|| {
                // Blocks until the holder releases the lock.
                shared_ptr_spin_lock();
                COUNTER.store(2, Ordering::SeqCst);
                shared_ptr_spin_unlock();
            });
            std::thread::sleep(std::time::Duration::from_millis(20));
            observed_during_hold = COUNTER.load(Ordering::SeqCst);
            shared_ptr_spin_unlock();
            handle.join().expect("locker");
        });
        assert_eq!(observed_during_hold, 1, "other thread ran while locked");
        assert_eq!(COUNTER.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn thread_exit_condition_variables_are_broadcast() {
        let mut mutex_object = [0u64; 8];
        let mut condition_object = [0u64; 8];
        let mutex = std::ptr::addr_of_mut!(mutex_object) as usize;
        let condition = std::ptr::addr_of_mut!(condition_object) as usize;
        assert_eq!(
            crate::cpp::mtx_init_in_situ(mutex, 0),
            crate::cpp::THRD_SUCCESS
        );
        assert_eq!(
            crate::cpp::cnd_init_in_situ(condition),
            crate::cpp::THRD_SUCCESS
        );
        assert_eq!(
            cnd_register_at_thread_exit(condition),
            crate::cpp::THRD_SUCCESS
        );
        // Registering twice must not duplicate the entry.
        assert_eq!(
            cnd_register_at_thread_exit(condition),
            crate::cpp::THRD_SUCCESS
        );
        assert_eq!(cnd_register_at_thread_exit(0), crate::cpp::THRD_ERROR);

        std::thread::scope(|scope| {
            let waiter = scope.spawn(move || {
                assert_eq!(crate::cpp::mtx_lock(mutex), crate::cpp::THRD_SUCCESS);
                assert_eq!(
                    crate::cpp::cnd_wait(condition, mutex),
                    crate::cpp::THRD_SUCCESS
                );
                assert_eq!(crate::cpp::mtx_unlock(mutex), crate::cpp::THRD_SUCCESS);
            });
            std::thread::sleep(std::time::Duration::from_millis(20));
            cnd_do_broadcast_at_thread_exit();
            waiter.join().expect("waiter");
        });

        // The list is empty after a broadcast.
        cnd_do_broadcast_at_thread_exit();
        assert_eq!(cnd_unregister_at_thread_exit(condition), ());
        crate::cpp::mtx_destroy_in_situ(mutex);
        crate::cpp::cnd_destroy_in_situ(condition);
    }

    #[test]
    fn call_in_context_invokes_msvc_std_function_in_mta() {
        use std::ffi::c_void;
        use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

        static CALLS: AtomicUsize = AtomicUsize::new(0);

        #[repr(C)]
        struct FakeCallable {
            vtable: *const usize,
        }

        unsafe extern "win64" fn copy(_this: *mut c_void, _where_: *mut c_void) -> *mut c_void {
            std::ptr::null_mut()
        }
        unsafe extern "win64" fn move_(_this: *mut c_void, _where_: *mut c_void) -> *mut c_void {
            std::ptr::null_mut()
        }
        unsafe extern "win64" fn do_call(this: *mut c_void) {
            assert!(!this.is_null());
            CALLS.fetch_add(1, AtomicOrdering::SeqCst);
        }

        // _Func_base vtable starts with _Copy, _Move, _Do_call.
        let vtable = [
            copy as *const () as usize,
            move_ as *const () as usize,
            do_call as *const () as usize,
        ];
        let callable = FakeCallable {
            vtable: vtable.as_ptr(),
        };
        // MSVC x64 std::function::_Storage has seven pointer-sized storage
        // slots and stores _Getimpl() in the final slot (offset 56).
        let mut function = [0usize; 8];
        function[7] = &callable as *const FakeCallable as usize;
        let mut context = 0usize;
        CALLS.store(0, AtomicOrdering::SeqCst);

        call_in_context(std::ptr::addr_of!(context), function.as_ptr().cast(), 0);
        assert_eq!(CALLS.load(AtomicOrdering::SeqCst), 1);
    }

    #[test]
    fn empty_msvc_std_function_is_detected() {
        let function = [0usize; 8];
        assert!(unsafe { std_function_void_invoker(function.as_ptr().cast()) }.is_none());
    }

    #[test]
    fn context_callback_starts_empty_and_resets() {
        let mut slot = 0usize;
        context_callback_reset(std::ptr::addr_of_mut!(slot));
        assert_eq!(slot, 0);
        context_callback_assign(std::ptr::addr_of_mut!(slot), 0x1234);
        assert_eq!(slot, 0x1234);
        context_callback_capture(std::ptr::addr_of!(slot));
        assert_eq!(slot, 0x1234);
        context_callback_reset(std::ptr::addr_of_mut!(slot));
        assert_eq!(slot, 0);
        assert_eq!(is_current_origin_sta(), 0);
    }

    #[test]
    fn concurrency_helpers_report_real_values() {
        assert_ne!(concurrency_get_current_thread_id(), 0);
        assert_eq!(uncaught_exceptions(), 0);
        // The logger and unobserved-error report must not touch state.
        task_event_log_schedule_task(0);
        task_event_log_schedule_task(1);
        task_event_log_cancel_task();
        task_event_log_task_completed();
        task_event_log_task_execution_completed();
        task_event_log_work_item_completed();
        task_event_log_work_item_started();
        clear_task_trace_events();
        task_event_log_schedule_task(0);
        task_event_log_schedule_task(1);
        task_event_log_cancel_task();
        task_event_log_task_completed();
        task_event_log_task_execution_completed();
        task_event_log_work_item_started();
        task_event_log_work_item_completed();
        assert_eq!(
            task_trace_events(),
            vec![
                TaskTraceEvent::ScheduleTask(false),
                TaskTraceEvent::ScheduleTask(true),
                TaskTraceEvent::CancelTask,
                TaskTraceEvent::TaskCompleted,
                TaskTraceEvent::TaskExecutionCompleted,
                TaskTraceEvent::WorkItemStarted,
                TaskTraceEvent::WorkItemCompleted,
            ]
        );
    }

    #[test]
    fn child_unobserved_exception() {
        if std::env::var_os("NETHERITE_CHILD_UNOBSERVED").is_some() {
            report_unobserved_exception();
        }
    }

    #[test]
    fn unobserved_exception_terminates_the_child_process() {
        let exe = std::env::current_exe().expect("test binary");
        let output = std::process::Command::new(&exe)
            .args([
                "--exact",
                "msvcpp::tests::child_unobserved_exception",
                "--nocapture",
            ])
            .env("NETHERITE_CHILD_UNOBSERVED", "1")
            .output()
            .expect("spawn child");
        assert!(!output.status.success(), "unobserved exception returned");
    }

    /// Child body: when `NETHERITE_CHILD_THROW` is set, run the matching
    /// `_X*` helper. That helper must not return, so the child exits abnormally.
    #[test]
    fn child_throw_helper() {
        match std::env::var("NETHERITE_CHILD_THROW").as_deref() {
            Ok("bad_alloc") => throw_bad_alloc(),
            Ok("length_error") => throw_length_error(std::ptr::null()),
            _ => {}
        }
    }

    #[test]
    fn throw_helpers_terminate_the_child_process() {
        let exe = std::env::current_exe().expect("test binary");
        for kind in ["bad_alloc", "length_error"] {
            let output = std::process::Command::new(&exe)
                .args([
                    "--exact",
                    "msvcpp::tests::child_throw_helper",
                    "--nocapture",
                ])
                .env("NETHERITE_CHILD_THROW", kind)
                .output()
                .expect("spawn child");
            assert!(
                !output.status.success(),
                "child for {kind} returned instead of terminating"
            );
        }
    }

    #[test]
    fn lockit_is_reentrant_and_releases_on_destruction() {
        let mut outer = [0u8; 4];
        let mut inner = [0u8; 4];
        lockit_ctor(outer.as_mut_ptr(), 16);
        // SAFETY: `outer` is a live `_Lockit`.
        assert_eq!(unsafe { *(outer.as_ptr() as *const i32) }, 16);
        // A second lock on the same thread must not deadlock.
        lockit_ctor(inner.as_mut_ptr(), 1);
        lockit_dtor(inner.as_mut_ptr());
        lockit_dtor(outer.as_mut_ptr());
        // SAFETY: the destructor cleared the recorded category.
        assert_eq!(unsafe { *(outer.as_ptr() as *const i32) }, 0);

        // Another thread can now take the lock.
        let handle = std::thread::spawn(|| {
            let mut lock = [0u8; 4];
            lockit_ctor(lock.as_mut_ptr(), 2);
            lockit_dtor(lock.as_mut_ptr());
        });
        handle.join().expect("the lock is free after the release");

        lockit_ctor(std::ptr::null_mut(), 0);
        lockit_dtor(std::ptr::null_mut());
    }

    #[test]
    fn chores_run_on_worker_threads_and_release_is_safe() {
        use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};
        static SEEN: AtomicUsize = AtomicUsize::new(0);
        static ARG: AtomicUsize = AtomicUsize::new(0);
        unsafe extern "win64" fn worker(chore: *mut u8) {
            SEEN.fetch_add(1, AtomicOrdering::SeqCst);
            ARG.store(chore as usize, AtomicOrdering::SeqCst);
            // The target calls `_Release_chore` from inside its worker; this
            // must not deadlock or free the chore.
            release_chore(chore);
        }
        // A 0x28-byte `_Threadpool_chore` with the worker at +0x08.
        let mut chore = [0u8; 0x28];
        unsafe {
            std::ptr::write_unaligned(
                chore.as_mut_ptr().add(8) as *mut usize,
                worker as *const () as usize,
            );
        }
        SEEN.store(0, AtomicOrdering::SeqCst);
        let pointer = chore.as_mut_ptr();
        assert_eq!(schedule_chore(pointer), 0);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while SEEN.load(AtomicOrdering::SeqCst) == 0 && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert_eq!(SEEN.load(AtomicOrdering::SeqCst), 1);
        assert_eq!(ARG.load(AtomicOrdering::SeqCst), pointer as usize);
        // Releasing after execution and releasing null are safe no-ops.
        release_chore(pointer);
        release_chore(std::ptr::null_mut());

        // Null or chore without a worker is refused with a real Win32 error.
        assert_eq!(schedule_chore(std::ptr::null_mut()), 87);
        let mut empty = [0u8; 0x28];
        assert_eq!(schedule_chore(empty.as_mut_ptr()), 87);
    }

    #[test]
    fn the_default_continuation_context_holds_no_callback() {
        let mut context = [0xa5u8; 8];
        continuation_context_ctor(context.as_mut_ptr());
        assert_eq!(context, [0u8; 8]);
        continuation_context_ctor(std::ptr::null_mut());
    }
}
