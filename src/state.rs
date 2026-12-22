//! In-memory state: pending passes and reserved codes.

use std::collections::HashMap;

use crate::vault::CgaVault;

pub type PeerId = u64;

#[derive(Default)]
pub struct CgaState {
    pub passes: CgaVault,
    pub codes: CgaHolds,
}

/// code -> owning peer.
#[derive(Default)]
pub struct CgaHolds(HashMap<Vec<u8>, PeerId>);

impl CgaHolds {
    /// true = reserved now; false = already taken.
    pub fn claim(&mut self, code: &[u8], owner: PeerId) -> bool {
        if self.0.contains_key(code) {
            return false;
        }
        self.0.insert(code.to_vec(), owner);
        true
    }

    /// Any peer may release any code.
    pub fn release(&mut self, code: &[u8]) {
        self.0.remove(code);
    }

    /// Releases whatever the peer still holds.
    pub fn release_all(&mut self, owner: PeerId) {
        self.0.retain(|_, o| *o != owner);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claim_and_release() {
        let mut h = CgaHolds::default();
        assert!(h.claim(b"x", 1));
        assert!(!h.claim(b"x", 2));
        h.release(b"x");
        assert!(h.claim(b"x", 2));
        h.release_all(1); // must not take peer 2's reservation with it
        assert!(!h.claim(b"x", 3));
        h.release_all(2);
        assert!(h.claim(b"x", 3));
    }
}
