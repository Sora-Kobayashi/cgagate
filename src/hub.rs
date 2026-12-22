//! Shared core: state, boot key pair, clock and link creation.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use crate::crypto::CgaKeys;
use crate::link::CgaLink;
use crate::state::CgaState;

pub type Clock = Box<dyn Fn() -> Instant + Send + Sync>;

pub struct CgaHub {
    state: Mutex<CgaState>,
    next_peer: AtomicU64,
    pub clock: Clock,
    pub keys: CgaKeys,
}

impl CgaHub {
    pub fn new(clock: Clock) -> Result<Self, rsa::Error> {
        Ok(Self {
            state: Mutex::default(),
            next_peer: AtomicU64::new(1),
            clock,
            keys: CgaKeys::create()?,
        })
    }

    /// A single lock: requests are handled one at a time.
    pub fn lock_state(&self) -> MutexGuard<'_, CgaState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn attach(&self) -> CgaLink<'_> {
        CgaLink::new(self, self.next_peer.fetch_add(1, Ordering::Relaxed))
    }
}
