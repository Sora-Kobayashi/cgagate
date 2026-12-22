//! Kind 0: pass issue request.

use std::time::Instant;

use super::CgaIssueReply;
use crate::pass::CgaPass;
use crate::state::CgaState;
use crate::wire::{CgaReader, Truncated};

pub struct CgaIssueAsk {
    pub req: u32,
    pub owner: u32,
    pub addr: u32,
    pub tag: u32,
    pub slot: u16,
}

impl CgaIssueAsk {
    pub fn decode(r: &mut CgaReader) -> Result<Self, Truncated> {
        Ok(Self {
            req: r.u32()?,
            owner: r.u32()?,
            addr: r.u32()?,
            tag: r.u32()?,
            slot: r.u16()?,
        })
    }

    pub fn apply(self, state: &mut CgaState, now: Instant) -> CgaIssueReply {
        let pass = CgaPass::mint(self.owner, self.addr, self.tag, self.slot);
        crate::note!(
            "issued pass {} owner={} addr={:08X} tag={:X} slot={:X}",
            pass.hex(),
            self.owner as i32,
            self.addr,
            self.tag,
            self.slot
        );
        state.passes.deposit(pass, now);
        CgaIssueReply { req: self.req, pass }
    }
}
