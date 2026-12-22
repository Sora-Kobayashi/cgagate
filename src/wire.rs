//! Body reading and writing: little-endian, unaligned; text = u16 len + bytes.

/// The body is missing bytes.
#[derive(Debug, PartialEq, Eq)]
pub struct Truncated;

pub struct CgaReader<'a>(&'a [u8]);

impl<'a> CgaReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self(data)
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], Truncated> {
        if n > self.0.len() {
            return Err(Truncated);
        }
        let (head, tail) = self.0.split_at(n);
        self.0 = tail;
        Ok(head)
    }

    pub fn array<const N: usize>(&mut self) -> Result<[u8; N], Truncated> {
        self.take(N)?.try_into().map_err(|_| Truncated)
    }

    pub fn u8(&mut self) -> Result<u8, Truncated> {
        Ok(self.array::<1>()?[0])
    }

    pub fn u16(&mut self) -> Result<u16, Truncated> {
        self.array().map(u16::from_le_bytes)
    }

    pub fn u32(&mut self) -> Result<u32, Truncated> {
        self.array().map(u32::from_le_bytes)
    }

    /// No encoding validation, so these are bytes.
    pub fn text(&mut self) -> Result<Vec<u8>, Truncated> {
        let n = self.u16()?;
        Ok(self.take(n.into())?.to_vec())
    }
}

#[derive(Default)]
pub struct CgaWriter(Vec<u8>);

impl CgaWriter {
    /// Every body starts with the message kind.
    pub fn headed(kind: u16) -> Self {
        let mut w = Self::default();
        w.u16(kind);
        w
    }

    pub fn raw(&mut self, v: &[u8]) -> &mut Self {
        self.0.extend_from_slice(v);
        self
    }

    pub fn u8(&mut self, v: u8) -> &mut Self {
        self.raw(&[v])
    }

    pub fn u16(&mut self, v: u16) -> &mut Self {
        self.raw(&v.to_le_bytes())
    }

    pub fn u32(&mut self, v: u32) -> &mut Self {
        self.raw(&v.to_le_bytes())
    }

    /// Only receives texts that came from `CgaReader::text`, so they fit in u16.
    pub fn text(&mut self, v: &[u8]) -> &mut Self {
        self.u16(v.len() as u16).raw(v)
    }

    pub fn done(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_truncation() {
        let b = CgaWriter::headed(5).u32(7).text(b"ab").u8(1).done();
        assert_eq!(b, [5, 0, 7, 0, 0, 0, 2, 0, b'a', b'b', 1]);
        let mut r = CgaReader::new(&b);
        assert_eq!((r.u16(), r.u32()), (Ok(5), Ok(7)));
        assert_eq!(r.text(), Ok(b"ab".to_vec()));
        assert_eq!(r.u16(), Err(Truncated));
        assert_eq!(CgaReader::new(&[9, 0, 1]).text(), Err(Truncated));
    }
}
