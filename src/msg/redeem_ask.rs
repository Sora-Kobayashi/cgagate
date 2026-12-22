//! Kind 1: redeem request. Only a pass issued by this process, unused and not expired, is
//! valid; the address written inside it has no weight in the decision.

use std::time::Instant;

use super::CgaRedeemReply;
use crate::pass::CgaPass;
use crate::state::CgaState;
use crate::wire::{CgaReader, Truncated};

pub struct CgaRedeemAsk {
    pub req: u32,
    pub pass: CgaPass,
}

impl CgaRedeemAsk {
    pub fn decode(r: &mut CgaReader) -> Result<Self, Truncated> {
        Ok(Self {
            req: r.u32()?,
            pass: CgaPass(r.array()?),
        })
    }

    pub fn apply(self, state: &mut CgaState, now: Instant) -> CgaRedeemReply {
        let p = &self.pass;
        crate::note!(
            "redeeming pass {} owner={} addr={:08X} tag={:X} slot={:X}",
            p.hex(),
            p.owner() as i32,
            p.addr(),
            p.tag(),
            p.slot()
        );
        CgaRedeemReply {
            req: self.req,
            ok: state.passes.consume(p, now),
        }
    }
}
