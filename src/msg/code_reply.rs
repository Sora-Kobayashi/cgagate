//! Kind 5: reply to the "check" code request.

use super::KIND_CODE_REPLY;
use crate::wire::{CgaReader, CgaWriter, Truncated};

pub struct CgaCodeReply {
    pub req: u32,
    pub code: Vec<u8>,
    pub extra: u32,
    pub result: u16,
}

impl CgaCodeReply {
    pub fn decode(r: &mut CgaReader) -> Result<Self, Truncated> {
        Ok(Self {
            req: r.u32()?,
            code: r.text()?,
            extra: r.u32()?,
            result: r.u16()?,
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        CgaWriter::headed(KIND_CODE_REPLY)
            .u32(self.req)
            .text(&self.code)
            .u32(self.extra)
            .u16(self.result)
            .done()
    }
}
