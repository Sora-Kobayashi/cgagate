//! Login pass: 22 bytes, opaque to whoever receives it.
//! u32 owner, u32 addr (wire order), u32 tag, u16 slot, u32 stamp, u32 nonce (all LE).

use std::fmt::Write;
use std::time::{SystemTime, UNIX_EPOCH};

use rand::{rngs::OsRng, RngCore};

pub const PASS_LEN: usize = 22;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CgaPass(pub [u8; PASS_LEN]);

impl CgaPass {
    pub fn mint(owner: u32, addr: u32, tag: u32, slot: u16) -> Self {
        let micros = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |t| t.as_micros());
        let mut b = [0; PASS_LEN];
        b[0..4].copy_from_slice(&owner.to_le_bytes());
        b[4..8].copy_from_slice(&addr.to_le_bytes());
        b[8..12].copy_from_slice(&tag.to_le_bytes());
        b[12..14].copy_from_slice(&slot.to_le_bytes());
        b[14..18].copy_from_slice(&(micros as u32).to_le_bytes()); // truncated on purpose
        OsRng.fill_bytes(&mut b[18..22]);
        Self(b)
    }

    fn u32_at(&self, i: usize) -> u32 {
        u32::from_le_bytes([self.0[i], self.0[i + 1], self.0[i + 2], self.0[i + 3]])
    }

    pub fn owner(&self) -> u32 {
        self.u32_at(0)
    }

    pub fn addr(&self) -> u32 {
        self.u32_at(4)
    }

    pub fn tag(&self) -> u32 {
        self.u32_at(8)
    }

    pub fn slot(&self) -> u16 {
        u16::from_le_bytes([self.0[12], self.0[13]])
    }

    /// 44 uppercase hex digits.
    pub fn hex(&self) -> String {
        self.0.iter().fold(String::with_capacity(44), |mut s, b| {
            let _ = write!(s, "{b:02X}");
            s
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout() {
        let p = CgaPass::mint(0x04030201, 0x08070605, 0x0c0b0a09, 0x0e0d);
        assert_eq!(p.0[..14], [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]);
        assert_eq!(
            (p.owner(), p.addr(), p.tag(), p.slot()),
            (0x04030201, 0x08070605, 0x0c0b0a09, 0x0e0d)
        );
        assert!(p.hex().starts_with("0102030405060708") && p.hex().len() == 44);
    }
}
