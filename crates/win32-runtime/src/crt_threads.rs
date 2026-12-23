//! MSVC UCRT thread creation.
//! Each created thread receives its own TEB/GS base before entering PE code.
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

const HANDLE_TAG: usize = 0x4E45_5448_0000_0000usize;
const HANDLE_MASK: usize = 0xFFFF_FFFF_0000_0000usize;
static NEXT_HANDLE: AtomicU64 = AtomicU64::new(1);
struct ThreadState {
    done: Mutex<bool>,
    finished: Condvar,
}
static THREADS: Mutex<Option<HashMap<usize, Arc<ThreadState>>>> = Mutex::new(None);

fn registry() -> std::sync::MutexGuard<'static, Option<HashMap<usize, Arc<ThreadState>>>> {
    THREADS.lock().unwrap_or_else(|p| p.into_inner())
}
fn state(handle: usize) -> Option<Arc<ThreadState>> {
    registry().as_ref()?.get(&handle).cloned()
}
pub fn is_thread_handle(handle: usize) -> bool {
    handle & HANDLE_MASK == HANDLE_TAG && state(handle).is_some()
}

/// uintptr_t _beginthreadex(void *security, unsigned stack_size,
/// unsigned (__stdcall *start)(void *), void *arg, unsigned initflag, unsigned *thread_id).
/// CREATE_SUSPENDED is rejected until ResumeThread exists.
pub extern "win64" fn beginthreadex(
    _security: usize,
    stack_size: u32,
    start: usize,
    argument: usize,
    init_flags: u32,
    thread_id_out: *mut u32,
) -> usize {
    const CREATE_SUSPENDED: u32 = 4;
    if start == 0 || init_flags != 0 {
        return 0;
    }
    let id = NEXT_HANDLE.fetch_add(1, Ordering::Relaxed) as usize;
    if id == 0 || id > u32::MAX as usize {
        return 0;
    }
    let handle = HANDLE_TAG | id;
    let thread_state = Arc::new(ThreadState {
        done: Mutex::new(false),
        finished: Condvar::new(),
    });
    let state_for_thread = Arc::clone(&thread_state);
    let (started_tx, started_rx) = std::sync::mpsc::sync_channel::<u32>(1);
    let callback: extern "win64" fn(*mut c_void) -> u32 = unsafe { std::mem::transmute(start) };
    let mut builder = std::thread::Builder::new().name(format!("ucrt-{id}"));
    if stack_size != 0 {
        builder = builder.stack_size(stack_size as usize);
    }
    let spawn = builder.spawn(move || {
        let tid = crate::thread_id();
        let _ = started_tx.send(tid);
        if let Err(error) = crate::teb::install_thread() {
            eprintln!("[netherite] _beginthreadex: failed to install thread TEB: {error}");
        } else {
            let _exit_code = callback(argument as *mut c_void);
        }
        // Broadcast condition variables registered via
        // `_Cnd_register_at_thread_exit` before the thread exits, matching
        // MSVC's thread-exit path. Without this, the main thread waiting on
        // such a condition variable never wakes up.
        crate::msvcpp::cnd_do_broadcast_at_thread_exit();
        let mut done = state_for_thread
            .done
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        *done = true;
        state_for_thread.finished.notify_all();
    });
    if spawn.is_err() {
        return 0;
    }
    let tid = started_rx.recv().unwrap_or(0);
    if tid == 0 {
        return 0;
    }
    if !thread_id_out.is_null() {
        unsafe {
            *thread_id_out = tid;
        }
    }
    registry()
        .get_or_insert_with(HashMap::new)
        .insert(handle, thread_state);
    handle
}

/// Wait using Win32 WAIT_OBJECT_0 / WAIT_TIMEOUT / WAIT_FAILED values.
pub fn wait(handle: usize, milliseconds: u32) -> u32 {
    const WAIT_OBJECT_0: u32 = 0;
    const WAIT_TIMEOUT: u32 = 258;
    const WAIT_FAILED: u32 = 0xFFFF_FFFF;
    const INFINITE: u32 = 0xFFFF_FFFF;
    let Some(state) = state(handle) else {
        return WAIT_FAILED;
    };
    let mut done = state.done.lock().unwrap_or_else(|p| p.into_inner());
    if *done {
        return WAIT_OBJECT_0;
    }
    if milliseconds == INFINITE {
        while !*done {
            done = state.finished.wait(done).unwrap_or_else(|p| p.into_inner());
        }
        return WAIT_OBJECT_0;
    }
    let deadline = Instant::now() + Duration::from_millis(u64::from(milliseconds));
    while !*done {
        let now = Instant::now();
        if now >= deadline {
            return WAIT_TIMEOUT;
        }
        let (guard, timeout) = state
            .finished
            .wait_timeout(done, deadline - now)
            .unwrap_or_else(|p| p.into_inner());
        done = guard;
        if timeout.timed_out() && !*done {
            return WAIT_TIMEOUT;
        }
    }
    WAIT_OBJECT_0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    static VALUE: AtomicU32 = AtomicU32::new(0);
    extern "win64" fn entry(argument: *mut c_void) -> u32 {
        VALUE.store(argument as usize as u32, Ordering::SeqCst);
        37
    }
    #[test]
    fn rejects_null_entry_and_suspended_threads() {
        assert_eq!(beginthreadex(0, 0, 0, 0, 0, std::ptr::null_mut()), 0);
        assert_eq!(
            beginthreadex(
                0,
                0,
                entry as *const () as usize,
                0,
                4,
                std::ptr::null_mut()
            ),
            0
        );
    }
    #[test]
    fn thread_handle_waits_for_completion() {
        crate::teb::install(0x1400_0000_0).expect("install test process TEB");
        VALUE.store(0, Ordering::SeqCst);
        let mut tid = 0;
        let handle = beginthreadex(0, 0, entry as *const () as usize, 0x1234, 0, &mut tid);
        assert_ne!(handle, 0);
        assert_ne!(tid, 0);
        assert!(is_thread_handle(handle));
        assert_eq!(wait(handle, 5_000), 0);
        assert_eq!(VALUE.load(Ordering::SeqCst), 0x1234);
    }
}
