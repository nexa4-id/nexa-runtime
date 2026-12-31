use crossbeam_channel as queue;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::thread::{self, JoinHandle};

type Job = Box<dyn FnOnce() + Send + 'static>;
enum Message {
    Run(Job),
    Shutdown,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkerError {
    ZeroWorkers,
    WorkerStopped,
    TaskPanicked,
    TaskFailed(String),
}
impl std::fmt::Display for WorkerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TaskFailed(message) => write!(f, "task failed: {message}"),
            other => write!(f, "{other:?}"),
        }
    }
}
impl std::error::Error for WorkerError {}
pub struct TaskHandle<R>(Completion<R>);
enum Completion<R> {
    Queued(queue::Receiver<Result<R, WorkerError>>),
    Inline(Result<R, WorkerError>),
}
impl<R> TaskHandle<R> {
    pub(crate) fn ready(result: Result<R, WorkerError>) -> Self {
        Self(Completion::Inline(result))
    }
    pub fn wait(self) -> Result<R, WorkerError> {
        match self.0 {
            Completion::Inline(value) => value,
            Completion::Queued(rx) => rx.recv().map_err(|_| WorkerError::WorkerStopped)?,
        }
    }
}
pub struct WorkerPool {
    sender: queue::Sender<Message>,
    threads: Vec<JoinHandle<()>>,
}
impl WorkerPool {
    pub fn new(count: usize) -> Result<Self, WorkerError> {
        Self::create(count, None)
    }
    // VM jobs execute nested submissions inline. Only the interpreter
    // producer waits for room, so a full queue cannot block a worker.
    pub(crate) fn for_vm(count: usize) -> Result<Self, WorkerError> {
        Self::create(count, Some(count.saturating_mul(8).clamp(32, 2048)))
    }
    fn create(count: usize, capacity: Option<usize>) -> Result<Self, WorkerError> {
        if count == 0 {
            return Err(WorkerError::ZeroWorkers);
        }
        let (sender, receiver) = capacity.map_or_else(queue::unbounded, queue::bounded);
        let mut threads = Vec::with_capacity(count);
        for index in 0..count {
            let shared = receiver.clone();
            let thread = thread::Builder::new()
                .name(format!("nexa-worker-{index}"))
                .spawn(move || {
                    while let Ok(Message::Run(job)) = shared.recv() {
                        job()
                    }
                })
                .map_err(|_| WorkerError::WorkerStopped)?;
            threads.push(thread);
        }
        Ok(Self { sender, threads })
    }
    // VM submissions have a single producer. When the queue is saturated,
    // let that producer compute the new task without allocating a channel.
    // Nested VM jobs already run inline. Public submit stays asynchronous.
    pub(crate) fn submit_vm<F, R>(&self, task: F) -> Result<TaskHandle<R>, WorkerError>
    where
        F: FnOnce() -> Result<R, WorkerError> + Send + 'static,
        R: Send + 'static,
    {
        if self.sender.is_full() {
            let result =
                catch_unwind(AssertUnwindSafe(task)).unwrap_or(Err(WorkerError::TaskPanicked));
            Ok(TaskHandle::ready(result))
        } else {
            self.submit(task)
        }
    }
    pub fn submit<F, R>(&self, task: F) -> Result<TaskHandle<R>, WorkerError>
    where
        F: FnOnce() -> Result<R, WorkerError> + Send + 'static,
        R: Send + 'static,
    {
        // Each job produces exactly one result. A one-slot channel never waits
        // for the handle owner and avoids allocating an unbounded queue block.
        let (sender, receiver) = queue::bounded(1);
        let job = Box::new(move || {
            let result =
                catch_unwind(AssertUnwindSafe(task)).unwrap_or(Err(WorkerError::TaskPanicked));
            let _ = sender.send(result);
        });
        self.sender
            .send(Message::Run(job))
            .map_err(|_| WorkerError::WorkerStopped)?;
        Ok(TaskHandle(Completion::Queued(receiver)))
    }
    pub fn execute<F, R>(&self, task: F) -> Result<R, WorkerError>
    where
        F: FnOnce() -> R + Send + 'static,
        R: Send + 'static,
    {
        self.submit(move || Ok(task()))?.wait()
    }
    pub fn size(&self) -> usize {
        self.threads.len()
    }
}
impl Drop for WorkerPool {
    fn drop(&mut self) {
        for _ in 0..self.threads.len() {
            let _ = self.sender.send(Message::Shutdown);
        }
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn task_returns_value() {
        let pool = WorkerPool::new(2).unwrap();
        assert_eq!(pool.execute(|| 42).unwrap(), 42);
    }
    #[test]
    fn panic_is_contained() {
        let pool = WorkerPool::new(1).unwrap();
        assert_eq!(
            pool.execute(|| panic!("test")),
            Err(WorkerError::TaskPanicked)
        );
        assert_eq!(pool.execute(|| 7).unwrap(), 7);
    }
    #[test]
    fn saturated_vm_queue_runs_on_producer_and_preserves_errors() {
        let pool = WorkerPool::create(1, Some(1)).unwrap();
        let (send, recv) = queue::bounded(1);
        let held = pool.submit(move || Ok(recv.recv().unwrap())).unwrap();
        let waiting = pool.submit(|| Ok(7)).unwrap();
        let caller = thread::current().id();
        let task = pool.submit_vm(move || Ok(thread::current().id())).unwrap();
        let failed = pool
            .submit_vm(|| -> Result<(), WorkerError> { panic!("test") })
            .unwrap();
        send.send(42).unwrap();
        assert_eq!(task.wait().unwrap(), caller);
        assert_eq!(failed.wait(), Err(WorkerError::TaskPanicked));
        assert_eq!(held.wait(), Ok(42));
        assert_eq!(waiting.wait(), Ok(7));
    }
    #[test]
    fn zero_workers_rejected() {
        assert_eq!(WorkerPool::new(0).err(), Some(WorkerError::ZeroWorkers));
    }
}
