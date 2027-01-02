use super::*;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::{
    sync::{OwnedSemaphorePermit, Semaphore},
    time::{timeout, Duration},
};

#[derive(Clone, Copy)]
pub struct Limits {
    pub queue: usize,
    pub wait_ms: u64,
    pub connections: usize,
    pub mib: u32,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            queue: 4096,
            wait_ms: 5000,
            connections: 4096,
            mib: 16,
        }
    }
}

pub(super) struct Scheduler {
    pub(super) idle: Mutex<Vec<Vm>>,
    slots: Arc<Semaphore>,
    requests: Arc<Semaphore>,
    bytes: Arc<Semaphore>,
    pub(super) connections: Arc<Semaphore>,
    rejected: AtomicU64,
    expired: AtomicU64,
    peak_admitted: std::sync::atomic::AtomicUsize,
    instances: usize,
    limits: Limits,
}

// Keep the permits with the work even if the client disconnects while
// spawn_blocking is running. Return the VM before waking the next waiter.
pub(super) struct Lease {
    pool: Arc<Scheduler>,
    vm: Option<Vm>,
    _slot: OwnedSemaphorePermit,
    _request: OwnedSemaphorePermit,
    _bytes: OwnedSemaphorePermit,
}
impl Lease {
    pub(super) fn vm(&mut self) -> &mut Vm {
        self.vm.as_mut().expect("live lease")
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        if let Some(vm) = self.vm.take() {
            self.pool
                .idle
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(vm);
        }
    }
}

impl Scheduler {
    pub(super) fn new(available: Vec<Vm>, limits: Limits) -> Arc<Self> {
        let instances = available.len();
        Arc::new(Self {
            idle: Mutex::new(available),
            slots: Arc::new(Semaphore::new(instances)),
            requests: Arc::new(Semaphore::new(instances + limits.queue)),
            bytes: Arc::new(Semaphore::new((limits.mib as usize) << 20)),
            connections: Arc::new(Semaphore::new(limits.connections)),
            rejected: AtomicU64::new(0),
            expired: AtomicU64::new(0),
            peak_admitted: std::sync::atomic::AtomicUsize::new(0),
            instances,
            limits,
        })
    }
    fn reject(&self) -> StatusCode {
        self.rejected.fetch_add(1, Ordering::Relaxed);
        StatusCode::SERVICE_UNAVAILABLE
    }
    pub(super) fn budget(&self, len: u64) -> Result<OwnedSemaphorePermit, StatusCode> {
        if len > 65536 {
            return Err(StatusCode::PAYLOAD_TOO_LARGE);
        }
        self.bytes
            .clone()
            .try_acquire_many_owned(len as u32)
            .map_err(|_| self.reject())
    }
    pub(super) async fn reserve(
        self: &Arc<Self>,
        bytes: OwnedSemaphorePermit,
    ) -> Result<Lease, StatusCode> {
        let request = self
            .requests
            .clone()
            .try_acquire_owned()
            .map_err(|_| self.reject())?;
        self.peak_admitted.fetch_max(
            self.instances + self.limits.queue - self.requests.available_permits(),
            Ordering::Relaxed,
        );
        let slot = timeout(
            Duration::from_millis(self.limits.wait_ms),
            self.slots.clone().acquire_owned(),
        )
        .await
        .map_err(|_| {
            self.expired.fetch_add(1, Ordering::Relaxed);
            StatusCode::SERVICE_UNAVAILABLE
        })?
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        let vm = self
            .idle
            .lock()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .pop()
            .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok(Lease {
            pool: self.clone(),
            vm: Some(vm),
            _slot: slot,
            _request: request,
            _bytes: bytes,
        })
    }
    pub(super) fn stats(&self) -> Value {
        let busy = self.instances - self.slots.available_permits();
        let admitted = self.instances + self.limits.queue - self.requests.available_permits();
        serde_json::json!({
            "connections":self.limits.connections-self.connections.available_permits(),
            "connection_limit":self.limits.connections,"active":busy,"instances":self.instances,
            "queued":admitted.saturating_sub(busy),"queue_limit":self.limits.queue,
            "peak_admitted":self.peak_admitted.load(Ordering::Relaxed),
            "reserved_bytes":((self.limits.mib as usize)<<20)-self.bytes.available_permits(),
            "rejected":self.rejected.load(Ordering::Relaxed),"expired":self.expired.load(Ordering::Relaxed)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(f: impl std::future::Future<Output = ()>) {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(f)
    }
    fn pool(queue: usize, wait_ms: u64) -> Pool {
        Scheduler::new(
            vec![Vm::new(1).unwrap()],
            Limits {
                queue,
                wait_ms,
                mib: 1,
                ..Limits::default()
            },
        )
    }
    #[test]
    fn queue_timeout_and_payload_limit_recover() {
        run(async {
            let pool = pool(1, 10);
            let lease = pool.reserve(pool.budget(1024).unwrap()).await.unwrap();
            assert!(matches!(
                pool.reserve(pool.budget(1).unwrap()).await,
                Err(StatusCode::SERVICE_UNAVAILABLE)
            ));
            assert_eq!(pool.stats()["expired"], 1);
            assert_eq!(pool.stats()["reserved_bytes"], 1024);
            drop(lease);
            assert!(matches!(
                pool.budget(65537),
                Err(StatusCode::PAYLOAD_TOO_LARGE)
            ));
            let reservations: Vec<_> = (0..16).map(|_| pool.budget(65536).unwrap()).collect();
            assert!(matches!(
                pool.budget(1),
                Err(StatusCode::SERVICE_UNAVAILABLE)
            ));
            drop(reservations);
            assert_eq!(pool.stats()["reserved_bytes"], 0);
            assert!(pool.reserve(pool.budget(20).unwrap()).await.is_ok());
        });
    }
    #[test]
    fn full_queue_rejects_and_cancelled_waiter_frees_capacity() {
        run(async {
            let pool = pool(1, 5000);
            let lease = pool.reserve(pool.budget(7).unwrap()).await.unwrap();
            let second = pool.clone();
            let task = tokio::spawn(async move { second.reserve(second.budget(5).unwrap()).await });
            tokio::task::yield_now().await;
            assert_eq!(pool.stats()["queued"], 1);
            assert!(matches!(
                pool.reserve(pool.budget(10).unwrap()).await,
                Err(StatusCode::SERVICE_UNAVAILABLE)
            ));
            task.abort();
            assert!(task.await.is_err());
            assert_eq!(pool.stats()["reserved_bytes"], 7);
            assert_eq!(pool.stats()["queued"], 0);
            drop(lease);
            assert_eq!(pool.stats()["active"], 0);
            assert_eq!(pool.stats()["rejected"], 1);
        });
    }
}
