use crate::error::{CoreError, CoreResult};

/// Forward-only reader over a byte slice with offset-aware bounds errors.
#[derive(Debug, Clone, Copy)]
pub struct ReadCursor<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> ReadCursor<'a> {
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    pub const fn position(&self) -> usize {
        self.position
    }

    pub fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.position)
    }

    pub fn read_u8(&mut self, context: &'static str) -> CoreResult<u8> {
        self.require(1, context)?;
        let value = self.bytes[self.position];
        self.position += 1;
        Ok(value)
    }

    pub fn read_u16_be(&mut self, context: &'static str) -> CoreResult<u16> {
        self.require(2, context)?;
        let value = u16::from_be_bytes([self.bytes[self.position], self.bytes[self.position + 1]]);
        self.position += 2;
        Ok(value)
    }

    pub fn read_exact(&mut self, len: usize, context: &'static str) -> CoreResult<&'a [u8]> {
        self.require(len, context)?;
        let start = self.position;
        self.position += len;
        Ok(&self.bytes[start..self.position])
    }

    pub fn skip(&mut self, len: usize, context: &'static str) -> CoreResult<()> {
        self.require(len, context)?;
        self.position += len;
        Ok(())
    }

    fn require(&self, len: usize, context: &'static str) -> CoreResult<()> {
        if self.remaining() < len {
            return Err(CoreError::unexpected_eof(self.position, context));
        }
        Ok(())
    }
}

/// Forward-only writer over caller-provided storage with bounds checks.
#[derive(Debug)]
pub struct WriteCursor<'a> {
    bytes: &'a mut [u8],
    position: usize,
}

impl<'a> WriteCursor<'a> {
    pub fn new(bytes: &'a mut [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    pub const fn position(&self) -> usize {
        self.position
    }

    pub fn remaining_capacity(&self) -> usize {
        self.bytes.len().saturating_sub(self.position)
    }

    pub fn written(&self) -> &[u8] {
        &self.bytes[..self.position]
    }

    pub fn write_u8(&mut self, value: u8, context: &'static str) -> CoreResult<()> {
        self.require(1, context)?;
        self.bytes[self.position] = value;
        self.position += 1;
        Ok(())
    }

    pub fn write_u16_be(&mut self, value: u16, context: &'static str) -> CoreResult<()> {
        self.require(2, context)?;
        let [b0, b1] = value.to_be_bytes();
        self.bytes[self.position] = b0;
        self.bytes[self.position + 1] = b1;
        self.position += 2;
        Ok(())
    }

    pub fn write_bytes(&mut self, value: &[u8], context: &'static str) -> CoreResult<()> {
        self.require(value.len(), context)?;
        let start = self.position;
        let end = self.position + value.len();
        self.bytes[start..end].copy_from_slice(value);
        self.position = end;
        Ok(())
    }

    fn require(&self, len: usize, context: &'static str) -> CoreResult<()> {
        if self.remaining_capacity() < len {
            return Err(CoreError::unexpected_eof(self.position, context));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{ReadCursor, WriteCursor};
    use crate::error::{CoreError, CoreErrorKind};

    #[test]
    fn read_cursor_reads_and_checks_bounds() {
        let mut cursor = ReadCursor::new(&[0xAB, 0xCD, 0xEF]);
        assert_eq!(cursor.read_u8("byte").unwrap(), 0xAB);
        assert_eq!(cursor.read_u16_be("u16").unwrap(), 0xCDEF);
        let err = cursor.read_u8("past-end").unwrap_err();
        assert_eq!(
            err,
            CoreError {
                kind: CoreErrorKind::UnexpectedEof,
                offset: 3,
                context: "past-end",
            }
        );
    }

    #[test]
    fn write_cursor_writes_and_checks_bounds() {
        let mut buf = [0_u8; 4];
        let mut cursor = WriteCursor::new(&mut buf);
        cursor.write_u8(0x11, "header").unwrap();
        cursor.write_u16_be(0x2233, "len").unwrap();
        cursor.write_bytes(&[0x44], "tail").unwrap();
        let err = cursor.write_u8(0x55, "past-end").unwrap_err();
        assert_eq!(err.kind, CoreErrorKind::UnexpectedEof);
        assert_eq!(err.offset, 4);
        assert_eq!(cursor.written(), &[0x11, 0x22, 0x33, 0x44]);
    }
}
