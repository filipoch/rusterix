use core::fmt;

/// Encode failure with category, offset, and optional record or item context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodeError {
    pub(crate) context: &'static str,
    pub(crate) offset: usize,
    pub(crate) category: u8,
    pub(crate) record_idx: Option<usize>,
    pub(crate) frn: Option<u16>,
    pub(crate) item: Option<u16>,
}

impl EncodeError {
    pub const fn simple(context: &'static str, category: u8) -> Self {
        Self::new(context, category, 0)
    }

    pub const fn context(&self) -> &'static str {
        self.context
    }

    pub const fn offset(&self) -> usize {
        self.offset
    }

    pub const fn category(&self) -> u8 {
        self.category
    }

    pub const fn record_idx(&self) -> Option<usize> {
        self.record_idx
    }

    pub const fn frn(&self) -> Option<u16> {
        self.frn
    }

    pub const fn item(&self) -> Option<u16> {
        self.item
    }

    pub(crate) const fn new(context: &'static str, category: u8, offset: usize) -> Self {
        Self {
            context,
            offset,
            category,
            record_idx: None,
            frn: None,
            item: None,
        }
    }

    pub(crate) const fn with_record(mut self, record_idx: usize) -> Self {
        self.record_idx = Some(record_idx);
        self
    }

    pub(crate) const fn with_frn(mut self, frn: u16) -> Self {
        self.frn = Some(frn);
        self
    }

    pub(crate) const fn with_item(mut self, item: u16) -> Self {
        self.item = Some(item);
        self
    }
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "encode error: {} (offset={}, cat={}",
            self.context, self.offset, self.category
        )?;
        if let Some(record_idx) = self.record_idx {
            write!(f, ", record={record_idx}")?;
        }
        if let Some(frn) = self.frn {
            write!(f, ", frn={frn}")?;
        }
        if let Some(item) = self.item {
            write!(f, ", item={item}")?;
        }
        write!(f, ")")
    }
}

impl std::error::Error for EncodeError {}

/// Decode failure with category, offset, and optional FRN or item context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodeError {
    pub(crate) context: &'static str,
    pub(crate) offset: usize,
    pub(crate) category: u8,
    pub(crate) frn: Option<u16>,
    pub(crate) item: Option<u16>,
}

impl DecodeError {
    pub const fn simple(context: &'static str, category: u8) -> Self {
        Self::new(context, category, 0)
    }

    pub const fn context(&self) -> &'static str {
        self.context
    }

    pub const fn offset(&self) -> usize {
        self.offset
    }

    pub const fn category(&self) -> u8 {
        self.category
    }

    pub const fn frn(&self) -> Option<u16> {
        self.frn
    }

    pub const fn item(&self) -> Option<u16> {
        self.item
    }

    pub(crate) const fn new(context: &'static str, category: u8, offset: usize) -> Self {
        Self {
            context,
            offset,
            category,
            frn: None,
            item: None,
        }
    }

    pub(crate) const fn with_frn(mut self, frn: u16) -> Self {
        self.frn = Some(frn);
        self
    }

    pub(crate) const fn with_item(mut self, item: u16) -> Self {
        self.item = Some(item);
        self
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "decode error: {} (offset={}, cat={}",
            self.context, self.offset, self.category
        )?;
        if let Some(frn) = self.frn {
            write!(f, ", frn={frn}")?;
        }
        if let Some(item) = self.item {
            write!(f, ", item={item}")?;
        }
        write!(f, ")")
    }
}

impl std::error::Error for DecodeError {}

pub(crate) fn encode_error_from_decode(record_idx: usize, err: DecodeError) -> EncodeError {
    EncodeError {
        context: err.context,
        offset: err.offset,
        category: err.category,
        record_idx: Some(record_idx),
        frn: err.frn,
        item: err.item,
    }
}
