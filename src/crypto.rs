//! Protocol crypto: boot RSA key pair and RC4 cipher.

use rand::rngs::OsRng;
use rsa::traits::PublicKeyParts;
use rsa::{BigUint, Pkcs1v15Encrypt, RsaPrivateKey};

pub const MODULUS_BITS: usize = 2048;
pub const MODULUS_LEN: usize = MODULUS_BITS / 8;
pub const SECRET_LEN: usize = 5;

pub struct CgaKeys(RsaPrivateKey);

impl CgaKeys {
    pub fn create() -> Result<Self, rsa::Error> {
        // e = 65535 (not 65537): it is what the clients expect.
        RsaPrivateKey::new_with_exp(&mut OsRng, MODULUS_BITS, &BigUint::from(0xFFFFu32)).map(Self)
    }

    /// [u32 len(n)][u32 len(e)][n][e], n and e in big-endian.
    pub fn greeting(&self) -> Vec<u8> {
        let (n, e) = (self.0.n().to_bytes_be(), self.0.e().to_bytes_be());
        let mut blob = Vec::with_capacity(8 + n.len() + e.len());
        blob.extend_from_slice(&(n.len() as u32).to_le_bytes());
        blob.extend_from_slice(&(e.len() as u32).to_le_bytes());
        blob.extend(n);
        blob.extend(e);
        blob
    }

    /// RC4 secret sent by the client; None if the padding or the length is wrong.
    // ponytail: the rsa crate has RUSTSEC-2023-0071 (timing); decrypt_blinded mitigates it. Keep the
    // port closed to the outside; switch to openssl if it ever has to be public.
    pub fn unseal(&self, data: &[u8]) -> Option<[u8; SECRET_LEN]> {
        self.0
            .decrypt_blinded(&mut OsRng, Pkcs1v15Encrypt, data)
            .ok()?
            .try_into()
            .ok()
    }
}

/// RC4 (required by the protocol; weak, no MAC).
#[derive(Clone)]
pub struct CgaCipher {
    s: [u8; 256],
    i: u8,
    j: u8,
}

impl CgaCipher {
    pub fn new(key: &[u8; SECRET_LEN]) -> Self {
        let mut s: [u8; 256] = std::array::from_fn(|i| i as u8);
        let mut j = 0u8;
        for i in 0..256 {
            j = j.wrapping_add(s[i]).wrapping_add(key[i % SECRET_LEN]);
            s.swap(i, j.into());
        }
        Self { s, i: 0, j: 0 }
    }

    pub fn scramble(&mut self, data: &mut [u8]) {
        for b in data {
            self.i = self.i.wrapping_add(1);
            self.j = self.j.wrapping_add(self.s[usize::from(self.i)]);
            self.s.swap(self.i.into(), self.j.into());
            let k = self.s[usize::from(self.i)].wrapping_add(self.s[usize::from(self.j)]);
            *b ^= self.s[usize::from(k)];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rc4_rfc6229_40bit() {
        let mut out = [0; 16];
        CgaCipher::new(&[1, 2, 3, 4, 5]).scramble(&mut out);
        assert_eq!(
            out,
            [
                0xb2, 0x39, 0x63, 0x05, 0xf0, 0x3d, 0xc0, 0x27, 0xcc, 0xc3, 0x52, 0x4a, 0x0a, 0x11, 0x18,
                0xa8
            ]
        );
    }
}
