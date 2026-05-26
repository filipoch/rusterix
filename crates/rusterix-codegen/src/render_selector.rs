use crate::{InternalProfile, LoweredSpec};

pub(crate) fn spec_module_path(lowered: &LoweredSpec) -> String {
    format!(
        "cat{:03}::{}::v{}_{}",
        lowered.category,
        lowered.profile.module_ident(),
        lowered.edition_major,
        lowered.edition_minor
    )
}

pub(crate) fn spec_module_alias(lowered: &LoweredSpec) -> String {
    format!(
        "spec_{}_{}_{}_{}",
        lowered.category, lowered.profile, lowered.edition_major, lowered.edition_minor
    )
}

pub(crate) fn spec_nested_couplings_const(lowered: &LoweredSpec) -> String {
    format!(
        "NESTED_COUPLINGS_{}_{}_{}_{}",
        lowered.category,
        lowered.profile.upper_token(),
        lowered.edition_major,
        lowered.edition_minor
    )
}

pub(crate) fn spec_selector_binding_aliases_const(lowered: &LoweredSpec) -> String {
    format!(
        "SELECTOR_BINDING_ALIASES_{}_{}_{}_{}",
        lowered.category,
        lowered.profile.upper_token(),
        lowered.edition_major,
        lowered.edition_minor
    )
}

pub(crate) fn selector_binding_aliases(lowered: &LoweredSpec) -> [String; 2] {
    let canonical = match lowered.profile {
        InternalProfile::Cat => format!("CAT{:03}", lowered.category),
        InternalProfile::Ref => format!("CAT{:03}-REF", lowered.category),
    };
    let qualified = format!(
        "{}@{}.{}",
        canonical, lowered.edition_major, lowered.edition_minor
    );
    [canonical, qualified]
}

pub(crate) fn selector_item_token(item_name: &str) -> String {
    format!("I{}", item_name.trim().to_ascii_uppercase())
}

fn normalize_selector_token(raw: &str) -> String {
    raw.split(['.', '/'])
        .map(str::trim)
        .filter(|segment| !segment.is_empty())
        .map(|segment| segment.to_ascii_uppercase())
        .collect::<Vec<_>>()
        .join("/")
}

pub(crate) fn selector_field_token(field_name: &str, item_token: &str) -> String {
    let canonical = field_name.trim().to_ascii_uppercase();
    if let Some(suffix) = canonical
        .strip_prefix(item_token)
        .and_then(|rest| rest.strip_prefix('.').or_else(|| rest.strip_prefix('/')))
    {
        if suffix.is_empty() {
            return item_token.to_owned();
        }
        return normalize_selector_token(suffix);
    }
    if canonical == item_token {
        return item_token.to_owned();
    }
    normalize_selector_token(&canonical)
}

pub(crate) fn selector_field_path(field_name: &str, item_token: &str) -> String {
    let field_token = selector_field_token(field_name, item_token);
    format!("{item_token}/{field_token}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selector_field_token_drops_item_prefix_and_normalizes_delimiters() {
        assert_eq!(selector_field_token("I010.A", "I010"), "A");
        assert_eq!(selector_field_token("i010/a.b", "I010"), "A/B");
    }

    #[test]
    fn selector_field_token_keeps_item_token_when_exact_match() {
        assert_eq!(selector_field_token("I010", "I010"), "I010");
    }
}
