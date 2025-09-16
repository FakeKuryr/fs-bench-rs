use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread;

use anyhow::Result;

use crate::data::PatternBuffer;

/// Lightweight cancellation primitive shared across worker threads.
#[derive(Clone, Default)]
pub struct CancellationToken {
    cancelled: Arc<AtomicBool>,
}

impl CancellationToken {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}

/// Simple worker pool backed by blocking threads and an in-memory task queue.
pub struct WorkerPool {
    thread_count: usize,
}

impl WorkerPool {
    pub fn new(thread_count: usize) -> Self {
        Self {
            thread_count: thread_count.max(1),
        }
    }

    pub fn execute<T, F>(&self, tasks: Vec<T>, worker: F) -> Result<()>
    where
        T: Send + 'static,
        F: Fn(T, &CancellationToken) -> Result<()> + Send + Sync + 'static,
    {
        self.execute_with_state(tasks, || (), move |_, task, cancel| worker(task, cancel))
    }

    pub fn execute_with_state<T, S, Init, F>(
        &self,
        tasks: Vec<T>,
        init: Init,
        worker: F,
    ) -> Result<()>
    where
        T: Send + 'static,
        S: Send + 'static,
        Init: Fn() -> S + Send + Sync + 'static,
        F: Fn(&mut S, T, &CancellationToken) -> Result<()> + Send + Sync + 'static,
    {
        let queue = Arc::new(Mutex::new(tasks));
        let cancel = CancellationToken::default();
        let init = Arc::new(init);
        let worker = Arc::new(worker);
        let error_slot: Arc<Mutex<Option<anyhow::Error>>> = Arc::new(Mutex::new(None));

        let mut handles = Vec::with_capacity(self.thread_count);
        for _ in 0..self.thread_count {
            let queue = Arc::clone(&queue);
            let cancel = cancel.clone();
            let init = Arc::clone(&init);
            let worker = Arc::clone(&worker);
            let error_slot = Arc::clone(&error_slot);

            handles.push(thread::spawn(move || {
                let mut state = init();
                loop {
                    if cancel.is_cancelled() {
                        break;
                    }

                    let task = {
                        let mut guard = queue.lock().expect("queue poisoned");
                        guard.pop()
                    };

                    match task {
                        Some(task) => {
                            if let Err(err) = worker(&mut state, task, &cancel) {
                                cancel.cancel();
                                let mut slot = error_slot.lock().expect("error slot poisoned");
                                if slot.is_none() {
                                    *slot = Some(err);
                                }
                                break;
                            }
                        }
                        None => break,
                    }
                }
            }));
        }

        for handle in handles {
            if let Err(panic) = handle.join() {
                cancel.cancel();
                std::panic::resume_unwind(panic);
            }
        }

        let mut slot = error_slot.lock().expect("error slot poisoned");
        if let Some(err) = slot.take() {
            Err(err)
        } else {
            Ok(())
        }
    }
}

#[derive(Default)]
pub struct WorkerBuffer {
    inner: PatternBuffer,
}

impl WorkerBuffer {
    pub fn new(initial_size: usize) -> Self {
        Self {
            inner: PatternBuffer::new(initial_size),
        }
    }

    pub fn buffer(&mut self) -> &mut PatternBuffer {
        &mut self.inner
    }
}
