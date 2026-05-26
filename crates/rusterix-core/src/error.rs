use core::fmt;

/// Result alias used by low-level core helpers.
pub type CoreResult<T> = Result<T, CoreError>;

/// Categories of low-level decode and encode failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreErrorKind {
    UnexpectedEof,
    InvalidValue,
}

/// Low-level error with byte offset and static context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoreError {
    pub kind: CoreErrorKind,
    pub offset: usize,
    pub context: &'static str,
}

impl CoreError {
    pub const fn unexpected_eof(offset: usize, context: &'static str) -> Self {
        Self {
            kind: CoreErrorKind::UnexpectedEof,
            offset,
            context,
        }
    }

    pub const fn invalid_value(offset: usize, context: &'static str) -> Self {
        Self {
            kind: CoreErrorKind::InvalidValue,
            offset,
            context,
        }
    }
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} at byte offset {} ({})",
            self.kind, self.offset, self.context
        )
    }
}

impl std::error::Error for CoreError {}
