//! Kind 2: delivery of the issued pass.

use super::KIND_ISSUE_REPLY;
use crate::pass::CgaPass;
use crate::wire::{CgaReader, CgaWriter, Truncated};

pub struct CgaIssueReply {
    pub req: u32,
    pub pass: CgaPass,
}

impl CgaIssueReply {
    pub fn decode(r: &mut CgaReader) -> Result<Self, Truncated> {
        Ok(Self {
            req: r.u32()?,
            pass: CgaPass(r.array()?),
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        CgaWriter::headed(KIND_ISSUE_REPLY)
            .u32(self.req)
            .raw(&self.pass.0)
            .done()
    }
}
