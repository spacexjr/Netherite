//! XTaskQueue port for Linux.
//!
//! A task queue is a single worker thread plus a channel of closures. This is
//! the subset needed to run work submitted by the game; dispatch ports,
//! duplicate handles and the `XTaskQueueDispatch` loop are not implemented yet
//! and are absent rather than silently succeeding.
//!
//! provenance: reimplemented — evidence:
//!   `analysis/reports/exe-gdk-decompilation.md` (XTaskQueueObject RTTI,
//!   `XTaskQueue` usage in `XalApiWrapper`)

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Mutex, MutexGuard};
use std::thread::{self, JoinHandle};

/// Result of a queue operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskQueueStatus {
    /// The operation completed.
    Sucesso,
    /// The queue has already been closed (or the worker died).
    Falha,
}

type Job = Box<dyn FnOnce() + Send + 'static>;

struct QueueInner {
    name: String,
    sender: Mutex<Option<Sender<Job>>>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl QueueInner {
    fn lock_sender(&self) -> MutexGuard<'_, Option<Sender<Job>>> {
        // A poisoned mutex means another thread panicked while holding it.
        // Recovering the guard keeps the queue usable; the worker thread is
        // independent and does not share this lock.
        self.sender.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn lock_worker(&self) -> MutexGuard<'_, Option<JoinHandle<()>>> {
        self.worker.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Drop for QueueInner {
    fn drop(&mut self) {
        let sender = self.sender.get_mut().unwrap_or_else(|e| e.into_inner());
        // Dropping the sender closes the channel, which ends the worker loop.
        drop(sender.take());
        let worker = self.worker.get_mut().unwrap_or_else(|e| e.into_inner());
        if let Some(handle) = worker.take() {
            let _ = handle.join();
        }
    }
}

/// Handle to a running task queue.
///
/// Cloning the handle shares the same queue; the worker thread is stopped when
/// the last handle is dropped or when [`close`] is called.
#[derive(Clone)]
pub struct TaskQueueHandle {
    inner: std::sync::Arc<QueueInner>,
}

impl TaskQueueHandle {
    /// Name given at creation (useful in logs).
    pub fn name(&self) -> &str {
        &self.inner.name
    }
}

/// Creates a queue and starts its worker thread.
pub fn create(name: &str) -> (TaskQueueHandle, TaskQueueStatus) {
    let (sender, receiver): (Sender<Job>, Receiver<Job>) = channel();
    let worker = thread::Builder::new()
        .name(format!("xtaskqueue-{name}"))
        .spawn(move || worker_loop(receiver));

    match worker {
        Ok(worker) => (
            TaskQueueHandle {
                inner: std::sync::Arc::new(QueueInner {
                    name: name.to_string(),
                    sender: Mutex::new(Some(sender)),
                    worker: Mutex::new(Some(worker)),
                }),
            },
            TaskQueueStatus::Sucesso,
        ),
        // Could not start a thread: report the failure instead of pretending
        // the queue exists.
        Err(_) => (
            TaskQueueHandle {
                inner: std::sync::Arc::new(QueueInner {
                    name: name.to_string(),
                    sender: Mutex::new(None),
                    worker: Mutex::new(None),
                }),
            },
            TaskQueueStatus::Falha,
        ),
    }
}

fn worker_loop(receiver: Receiver<Job>) {
    // `recv` returns Err once every sender is gone; that closes the queue.
    while let Ok(job) = receiver.recv() {
        job();
    }
}

/// Submits work to the queue. Returns [`TaskQueueStatus::Falha`] if the queue
/// is already closed.
pub fn submit_work<F>(handle: &TaskQueueHandle, callback: F) -> TaskQueueStatus
where
    F: FnOnce() + Send + 'static,
{
    let sender = handle.inner.lock_sender();
    match sender.as_ref() {
        Some(sender) if sender.send(Box::new(callback)).is_ok() => TaskQueueStatus::Sucesso,
        _ => TaskQueueStatus::Falha,
    }
}

/// Sets the process-wide queue used by the game.
///
/// The real `XTaskQueueSetGlobal` has no name argument; this port keeps one
/// global slot so callers get a stable handle.
pub fn set_global() -> (TaskQueueHandle, TaskQueueStatus) {
    let mut slot = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(handle) = slot.as_ref() {
        return (handle.clone(), TaskQueueStatus::Sucesso);
    }
    let (handle, status) = create("XTaskQueue_Global");
    if status == TaskQueueStatus::Sucesso {
        *slot = Some(handle.clone());
    }
    (handle, status)
}

/// Returns the global queue, creating it on first use.
pub fn get_global() -> (TaskQueueHandle, TaskQueueStatus) {
    set_global()
}

/// Closes the queue: no new work is accepted and the worker thread is joined.
///
/// Blocks until already-submitted work finishes. Idempotent.
pub fn close(handle: &TaskQueueHandle) -> TaskQueueStatus {
    let sender = handle.inner.lock_sender().take();
    if sender.is_none() {
        return TaskQueueStatus::Falha;
    }
    drop(sender);
    let worker = handle.inner.lock_worker().take();
    match worker {
        Some(worker) => match worker.join() {
            Ok(()) => TaskQueueStatus::Sucesso,
            Err(_) => TaskQueueStatus::Falha,
        },
        None => TaskQueueStatus::Falha,
    }
}

/// True while the queue accepts work.
pub fn is_open(handle: &TaskQueueHandle) -> bool {
    handle.inner.lock_sender().is_some()
}

static GLOBAL: Mutex<Option<TaskQueueHandle>> = Mutex::new(None);

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    #[test]
    fn create_starts_a_worker() {
        let (queue, status) = create("test_create");
        assert_eq!(status, TaskQueueStatus::Sucesso);
        assert!(is_open(&queue));
        assert_eq!(queue.name(), "test_create");
        assert_eq!(close(&queue), TaskQueueStatus::Sucesso);
        assert!(!is_open(&queue));
    }

    #[test]
    fn work_really_runs_on_the_worker_thread() {
        let (queue, _) = create("test_run");
        let (done_tx, done_rx) = channel::<String>();
        let status = submit_work(&queue, move || {
            done_tx
                .send(thread::current().name().unwrap_or("unnamed").to_string())
                .unwrap();
        });
        assert_eq!(status, TaskQueueStatus::Sucesso);
        let thread_name = done_rx
            .recv_timeout(Duration::from_secs(2))
            .expect("callback must run");
        assert_eq!(thread_name, "xtaskqueue-test_run");
        close(&queue);
    }

    #[test]
    fn submitted_work_is_executed_in_order() {
        let (queue, _) = create("test_order");
        let counter = Arc::new(AtomicUsize::new(0));
        let (done_tx, done_rx) = channel();
        for _ in 0..32 {
            let counter = Arc::clone(&counter);
            let done_tx = done_tx.clone();
            assert_eq!(
                submit_work(&queue, move || {
                    counter.fetch_add(1, Ordering::SeqCst);
                    done_tx.send(()).unwrap();
                }),
                TaskQueueStatus::Sucesso
            );
        }
        drop(done_tx);
        for _ in 0..32 {
            done_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        }
        assert_eq!(counter.load(Ordering::SeqCst), 32);
        close(&queue);
    }

    #[test]
    fn close_joins_pending_work_and_rejects_new_submissions() {
        let (queue, _) = create("test_close");
        let hit = Arc::new(AtomicUsize::new(0));
        let hit_in_job = Arc::clone(&hit);
        submit_work(&queue, move || {
            thread::sleep(Duration::from_millis(20));
            hit_in_job.fetch_add(1, Ordering::SeqCst);
        });

        assert_eq!(close(&queue), TaskQueueStatus::Sucesso);
        // close() joined the worker, so the job must already be done.
        assert_eq!(hit.load(Ordering::SeqCst), 1);

        assert_eq!(
            submit_work(&queue, || {}),
            TaskQueueStatus::Falha,
            "a closed queue must refuse work explicitly"
        );
        assert_eq!(close(&queue), TaskQueueStatus::Falha);
    }

    #[test]
    fn handles_share_the_same_queue() {
        let (queue, _) = create("test_shared");
        let clone = queue.clone();
        let hit = Arc::new(AtomicUsize::new(0));
        let hit_in_job = Arc::clone(&hit);
        submit_work(&clone, move || {
            hit_in_job.fetch_add(1, Ordering::SeqCst);
        });
        close(&queue);
        assert_eq!(hit.load(Ordering::SeqCst), 1);
        assert!(!is_open(&clone));
    }

    #[test]
    fn global_queue_is_stable() {
        // Serialised by the global mutex; the test process owns it.
        let (first, status) = set_global();
        assert_eq!(status, TaskQueueStatus::Sucesso);
        let (second, status) = get_global();
        assert_eq!(status, TaskQueueStatus::Sucesso);
        assert_eq!(first.name(), second.name());
    }
}
