use crate::DecodeError;
use core::fmt;
use core::str::FromStr;
use std::convert::Infallible;

/// ASTERIX edition identifier as `<major>.<minor>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edition {
    major: u8,
    minor: u8,
}

impl Edition {
    pub const fn new(major: u8, minor: u8) -> Self {
        Self { major, minor }
    }

    pub const fn major(self) -> u8 {
        self.major
    }

    pub const fn minor(self) -> u8 {
        self.minor
    }
}

impl fmt::Display for Edition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

/// Errors returned while parsing [`Edition`] values from text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EditionParseError {
    InvalidFormat,
    InvalidMajor,
    InvalidMinor,
}

impl fmt::Display for EditionParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EditionParseError::InvalidFormat => {
                write!(f, "invalid edition format; expected <major>.<minor>")
            }
            EditionParseError::InvalidMajor => write!(f, "invalid edition major version"),
            EditionParseError::InvalidMinor => write!(f, "invalid edition minor version"),
        }
    }
}

impl std::error::Error for EditionParseError {}

impl FromStr for Edition {
    type Err = EditionParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut parts = text.split('.');
        let major_raw = parts.next().ok_or(EditionParseError::InvalidFormat)?;
        let minor_raw = parts.next().ok_or(EditionParseError::InvalidFormat)?;
        if parts.next().is_some() {
            return Err(EditionParseError::InvalidFormat);
        }
        let major = major_raw
            .parse::<u8>()
            .map_err(|_| EditionParseError::InvalidMajor)?;
        let minor = minor_raw
            .parse::<u8>()
            .map_err(|_| EditionParseError::InvalidMinor)?;
        Ok(Self::new(major, minor))
    }
}

/// Resolved CAT binding with an optional REF edition for nested REF decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Binding {
    pub category: u8,
    pub edition: Edition,
    pub ref_edition: Option<Edition>,
}

impl Binding {
    pub const fn new(category: u8, edition: Edition) -> Self {
        Self {
            category,
            edition,
            ref_edition: None,
        }
    }

    pub const fn cat(category: u8, edition_major: u8, edition_minor: u8) -> Self {
        Self::new(category, Edition::new(edition_major, edition_minor))
    }

    pub const fn with_ref_edition(mut self, ref_edition: Edition) -> Self {
        self.ref_edition = Some(ref_edition);
        self
    }

    pub const fn with_ref(self, major: u8, minor: u8) -> Self {
        self.with_ref_edition(Edition::new(major, minor))
    }
}

impl fmt::Display for Binding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CAT{:03} v{}", self.category, self.edition)?;
        if let Some(ref_edition) = self.ref_edition {
            write!(f, " REF v{ref_edition}")?;
        }
        Ok(())
    }
}

impl From<(u8, u8, u8)> for Binding {
    fn from(value: (u8, u8, u8)) -> Self {
        Self::cat(value.0, value.1, value.2)
    }
}

impl From<(u8, Edition)> for Binding {
    fn from(value: (u8, Edition)) -> Self {
        Self::new(value.0, value.1)
    }
}

impl TryFrom<&str> for Binding {
    type Error = BindingParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::from_str(value)
    }
}

impl TryFrom<String> for Binding {
    type Error = BindingParseError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::from_str(&value)
    }
}

impl TryFrom<&String> for Binding {
    type Error = BindingParseError;

    fn try_from(value: &String) -> Result<Self, Self::Error> {
        Self::from_str(value)
    }
}

/// Errors returned while parsing a textual binding token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BindingParseError {
    InvalidFormat,
    InvalidCategory,
    InvalidEdition(EditionParseError),
    InvalidRefPrefix,
    InvalidRefEdition(EditionParseError),
}

impl fmt::Display for BindingParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BindingParseError::InvalidFormat => {
                write!(
                    f,
                    "invalid binding format; expected CAT###/<major>.<minor> or CAT### v<major>.<minor>"
                )
            }
            BindingParseError::InvalidCategory => write!(f, "invalid category"),
            BindingParseError::InvalidEdition(err) => write!(f, "invalid edition: {err}"),
            BindingParseError::InvalidRefPrefix => {
                write!(
                    f,
                    "invalid REF suffix; expected REF/<major>.<minor> or REF v<major>.<minor>"
                )
            }
            BindingParseError::InvalidRefEdition(err) => write!(f, "invalid REF edition: {err}"),
        }
    }
}

impl std::error::Error for BindingParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            BindingParseError::InvalidEdition(err) => Some(err),
            BindingParseError::InvalidRefEdition(err) => Some(err),
            _ => None,
        }
    }
}

fn parse_binding_edition_token(token: &str) -> Result<Edition, EditionParseError> {
    let token = token.trim();
    let token = token
        .strip_prefix('v')
        .or_else(|| token.strip_prefix('V'))
        .unwrap_or(token);
    Edition::from_str(token)
}

impl FromStr for Binding {
    type Err = BindingParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.trim();
        if text.is_empty() {
            return Err(BindingParseError::InvalidFormat);
        }

        let tokens = text.split_whitespace().collect::<Vec<_>>();
        let (category_raw, edition_raw, mut cursor) =
            if let Some((category_raw, edition_raw)) = tokens[0].split_once('/') {
                (category_raw, edition_raw, 1)
            } else {
                if tokens.len() < 2 {
                    return Err(BindingParseError::InvalidFormat);
                }
                (tokens[0], tokens[1], 2)
            };
        let category_raw = category_raw.trim();
        let category_raw = category_raw
            .strip_prefix("CAT")
            .or_else(|| category_raw.strip_prefix("cat"))
            .unwrap_or(category_raw);
        if category_raw.is_empty() {
            return Err(BindingParseError::InvalidCategory);
        }
        let category = category_raw
            .parse::<u8>()
            .map_err(|_| BindingParseError::InvalidCategory)?;
        let edition =
            parse_binding_edition_token(edition_raw).map_err(BindingParseError::InvalidEdition)?;
        let mut binding = Binding::new(category, edition);
        if cursor < tokens.len() {
            let ref_edition_raw = if let Some(ref_edition_raw) = tokens[cursor]
                .strip_prefix("REF/")
                .or_else(|| tokens[cursor].strip_prefix("ref/"))
            {
                cursor += 1;
                ref_edition_raw
            } else if tokens[cursor].eq_ignore_ascii_case("REF") {
                cursor += 1;
                let ref_edition_raw = tokens
                    .get(cursor)
                    .ok_or(BindingParseError::InvalidRefPrefix)?;
                cursor += 1;
                ref_edition_raw
            } else {
                return Err(BindingParseError::InvalidRefPrefix);
            };
            if cursor != tokens.len() {
                return Err(BindingParseError::InvalidFormat);
            }
            let ref_edition = parse_binding_edition_token(ref_edition_raw)
                .map_err(BindingParseError::InvalidRefEdition)?;
            binding = binding.with_ref_edition(ref_edition);
        }
        Ok(binding)
    }
}

/// Errors returned while resolving bindings against a registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BindError {
    ParseBinding(BindingParseError),
    UnknownBinding(Binding),
    UnknownCategory(u8),
    InvalidDescriptor {
        binding: Binding,
        error: DecodeError,
    },
}

impl fmt::Display for BindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BindError::ParseBinding(err) => write!(f, "binding parse error: {err}"),
            BindError::UnknownBinding(binding) => write!(f, "unknown binding {binding}"),
            BindError::UnknownCategory(category) => {
                write!(f, "unknown category CAT{category:03}")
            }
            BindError::InvalidDescriptor { binding, error } => {
                write!(f, "invalid generated descriptor for {binding}: {error}")
            }
        }
    }
}

impl std::error::Error for BindError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            BindError::ParseBinding(err) => Some(err),
            BindError::InvalidDescriptor { error, .. } => Some(error),
            BindError::UnknownBinding(_) | BindError::UnknownCategory(_) => None,
        }
    }
}

impl From<BindingParseError> for BindError {
    fn from(value: BindingParseError) -> Self {
        Self::ParseBinding(value)
    }
}

impl From<Infallible> for BindError {
    fn from(value: Infallible) -> Self {
        match value {}
    }
}
