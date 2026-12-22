//! Kind 3: redeem result.

use super::KIND_REDEEM_REPLY;
use crate::wire::{CgaReader, CgaWriter, Truncated};

pub struct CgaRedeemReply {
    pub req: u32,
    pub ok: bool,
}

impl CgaRedeemReply {
    pub fn decode(r: &mut CgaReader) -> Result<Self, Truncated> {
        Ok(Self {
            req: r.u32()?,
            ok: r.u8()? != 0,
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        CgaWriter::headed(KIND_REDEEM_REPLY)
            .u32(self.req)
            .u8(self.ok.into())
            .done()
    }
}
