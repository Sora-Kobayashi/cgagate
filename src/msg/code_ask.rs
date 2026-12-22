//! Kind 4: reserve ("check") or release ("drop") a code.

use super::CgaCodeReply;
use crate::state::{CgaState, PeerId};
use crate::wire::{CgaReader, Truncated};

pub struct CgaCodeAsk {
    pub verb: Vec<u8>,
    pub req: u32,
    pub code: Vec<u8>,
    pub extra: u32,
}

impl CgaCodeAsk {
    pub fn decode(r: &mut CgaReader) -> Result<Self, Truncated> {
        Ok(Self {
            verb: r.text()?,
            req: r.u32()?,
            code: r.text()?,
            extra: r.u32()?,
        })
    }

    /// "drop" sends no reply; an unknown verb is ignored.
    pub fn apply(self, state: &mut CgaState, peer: PeerId) -> Option<CgaCodeReply> {
        match self.verb.as_slice() {
            b"drop" => {
                state.codes.release(&self.code);
                None
            }
            b"check" => {
                let acquired = state.codes.claim(&self.code, peer);
                Some(CgaCodeReply {
                    req: self.req,
                    code: self.code,
                    extra: self.extra,
                    result: acquired.into(),
                })
            }
            _ => None,
        }
    }
}
