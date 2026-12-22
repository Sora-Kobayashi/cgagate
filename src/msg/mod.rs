//! Protocol messages. The kind (u16) is the first field of every body.

mod code_ask;
mod code_reply;
mod issue_ask;
mod issue_reply;
mod redeem_ask;
mod redeem_reply;

use std::time::Instant;

pub use code_ask::CgaCodeAsk;
pub use code_reply::CgaCodeReply;
pub use issue_ask::CgaIssueAsk;
pub use issue_reply::CgaIssueReply;
pub use redeem_ask::CgaRedeemAsk;
pub use redeem_reply::CgaRedeemReply;

use crate::state::{CgaState, PeerId};
use crate::wire::{CgaReader, Truncated};

pub const KIND_ISSUE_ASK: u16 = 0;
pub const KIND_REDEEM_ASK: u16 = 1;
pub const KIND_ISSUE_REPLY: u16 = 2;
pub const KIND_REDEEM_REPLY: u16 = 3;
pub const KIND_CODE_ASK: u16 = 4;
pub const KIND_CODE_REPLY: u16 = 5;

pub enum CgaMessage {
    Issue(CgaIssueAsk),
    Redeem(CgaRedeemAsk),
    Code(CgaCodeAsk),
    /// Replies sent back to us: read and discarded.
    Discard,
}

impl CgaMessage {
    /// Ok(None) = unknown kind (the connection stays open).
    pub fn parse(body: &[u8]) -> Result<Option<Self>, Truncated> {
        let r = &mut CgaReader::new(body);
        let kind = r.u16()?;
        Ok(Some(match kind {
            KIND_ISSUE_ASK => Self::Issue(CgaIssueAsk::decode(r)?),
            KIND_REDEEM_ASK => Self::Redeem(CgaRedeemAsk::decode(r)?),
            KIND_CODE_ASK => Self::Code(CgaCodeAsk::decode(r)?),
            KIND_ISSUE_REPLY => CgaIssueReply::decode(r).map(|_| Self::Discard)?,
            KIND_REDEEM_REPLY => CgaRedeemReply::decode(r).map(|_| Self::Discard)?,
            KIND_CODE_REPLY => CgaCodeReply::decode(r).map(|_| Self::Discard)?,
            _ => {
                crate::note!("unrecognized message kind {kind}");
                return Ok(None);
            }
        }))
    }

    /// Applies the request and returns the reply body, if any.
    pub fn apply(self, state: &mut CgaState, peer: PeerId, now: Instant) -> Option<Vec<u8>> {
        match self {
            Self::Issue(m) => Some(m.apply(state, now).encode()),
            Self::Redeem(m) => Some(m.apply(state, now).encode()),
            Self::Code(m) => m.apply(state, peer).map(|r| r.encode()),
            Self::Discard => None,
        }
    }
}
