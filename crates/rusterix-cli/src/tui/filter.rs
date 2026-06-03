//! Record filter parsing and matching.
//!
//! Syntax is intentionally small: whitespace-separated `key=value` clauses,
//! all ANDed together. Supported keys:
//!
//! - `cat=<u8>`   — category (cheap; from the block)
//! - `frn=<u16>`  — record contains this FRN (cheap; from `RecordMeta`)
//! - `sac=<u8>`   — data source SAC (cheap; from `SummaryFields`)
//! - `sic=<u8>`   — data source SIC (cheap; from `SummaryFields`)
//! - `text=<s>`   — substring of the record's semantic render (needs decode)
//!
//! Cheap clauses are evaluated against `RecordMeta` with no field decode; the
//! `text` clause forces a semantic decode for candidate rows only.

use crate::tui::state::RecordMeta;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Clause {
    Cat(u8),
    Frn(u16),
    Sac(u8),
    Sic(u8),
    /// Lowercased substring to match against the record's semantic text.
    Text(String),
}

/// A parsed filter: a conjunction of clauses. An empty filter matches all.
#[derive(Debug, Clone, Default)]
pub struct Filter {
    clauses: Vec<Clause>,
    /// The original text, for redisplay in the prompt/status.
    pub raw: String,
}

impl Filter {
    /// Parses a filter expression. Returns a human-readable error on failure.
    pub fn parse(input: &str) -> Result<Self, String> {
        let mut clauses = Vec::new();
        for token in input.split_whitespace() {
            let (key, value) = token
                .split_once('=')
                .ok_or_else(|| format!("expected key=value, got `{token}`"))?;
            if value.is_empty() {
                return Err(format!("empty value for `{key}`"));
            }
            let clause = match key {
                "cat" => Clause::Cat(parse_u8(value, "cat")?),
                "frn" => Clause::Frn(
                    value
                        .parse()
                        .map_err(|_| format!("invalid frn `{value}` (expected 0-65535)"))?,
                ),
                "sac" => Clause::Sac(parse_u8(value, "sac")?),
                "sic" => Clause::Sic(parse_u8(value, "sic")?),
                "text" => Clause::Text(value.to_lowercase()),
                other => {
                    return Err(format!(
                        "unknown filter key `{other}` (use cat, frn, sac, sic, text)"
                    ));
                }
            };
            clauses.push(clause);
        }
        Ok(Self {
            clauses,
            raw: input.trim().to_string(),
        })
    }

    pub fn is_empty(&self) -> bool {
        self.clauses.is_empty()
    }

    /// Whether any clause needs a semantic decode.
    pub fn has_text(&self) -> bool {
        self.clauses.iter().any(|c| matches!(c, Clause::Text(_)))
    }

    /// Evaluates the cheap (non-`text`) clauses against `RecordMeta`. `text`
    /// clauses are treated as passing here and checked separately.
    pub fn cheap_match(&self, category: u8, meta: &RecordMeta) -> bool {
        self.clauses.iter().all(|clause| match clause {
            Clause::Cat(c) => category == *c,
            Clause::Frn(f) => meta.items.iter().any(|i| i.frn == *f),
            Clause::Sac(s) => meta.summary.sac == Some(*s),
            Clause::Sic(s) => meta.summary.sic == Some(*s),
            Clause::Text(_) => true,
        })
    }

    /// The lowercased `text` terms that must all be substrings of the record's
    /// semantic render.
    pub fn text_terms(&self) -> impl Iterator<Item = &str> {
        self.clauses.iter().filter_map(|c| match c {
            Clause::Text(t) => Some(t.as_str()),
            _ => None,
        })
    }
}

fn parse_u8(value: &str, key: &str) -> Result<u8, String> {
    value
        .parse()
        .map_err(|_| format!("invalid {key} `{value}` (expected 0-255)"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_clauses() {
        let f = Filter::parse("cat=48 frn=10 sac=49 sic=144 text=TOM").unwrap();
        assert!(!f.is_empty());
        assert!(f.has_text());
        assert_eq!(f.text_terms().collect::<Vec<_>>(), vec!["tom"]);
    }

    #[test]
    fn empty_input_matches_all() {
        let f = Filter::parse("   ").unwrap();
        assert!(f.is_empty());
        assert!(!f.has_text());
    }

    #[test]
    fn rejects_unknown_key() {
        assert!(Filter::parse("foo=1").is_err());
    }

    #[test]
    fn rejects_missing_equals() {
        assert!(Filter::parse("cat48").is_err());
    }

    #[test]
    fn rejects_bad_number() {
        assert!(Filter::parse("cat=999").is_err());
        assert!(Filter::parse("sac=xx").is_err());
    }

    #[test]
    fn rejects_empty_value() {
        assert!(Filter::parse("cat=").is_err());
    }
}
