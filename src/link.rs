//! One link per connected peer; when it drops, the codes it holds are released.

use crate::hub::CgaHub;
use crate::msg::CgaMessage;
use crate::state::PeerId;
use crate::wire::Truncated;

pub struct CgaLink<'a> {
    hub: &'a CgaHub,
    id: PeerId,
}

impl<'a> CgaLink<'a> {
    pub fn new(hub: &'a CgaHub, id: PeerId) -> Self {
        Self { hub, id }
    }

    /// Handles an already decrypted body. Err = drop the connection.
    pub fn handle(&self, body: &[u8]) -> Result<Option<Vec<u8>>, Truncated> {
        let Some(message) = CgaMessage::parse(body)? else {
            return Ok(None);
        };
        let mut state = self.hub.lock_state();
        let now = (self.hub.clock)();
        Ok(message.apply(&mut state, self.id, now))
    }
}

impl Drop for CgaLink<'_> {
    fn drop(&mut self) {
        self.hub.lock_state().codes.release_all(self.id);
    }
}
