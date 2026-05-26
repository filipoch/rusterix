/// Typed record projection failed because record binding does not match projection target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedProjectionError {
    /// Binding expected by the typed projection target.
    pub expected: crate::binding::Binding,
    /// Binding actually carried by the projected raw or borrowed record.
    pub actual: crate::binding::Binding,
}

impl core::fmt::Display for TypedProjectionError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "typed projection/binding mismatch: expected {}, got {}",
            self.expected, self.actual
        )
    }
}

impl std::error::Error for TypedProjectionError {}
