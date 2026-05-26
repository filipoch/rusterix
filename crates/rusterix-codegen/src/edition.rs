fn split_edition(
    raw: &str,
    invalid_token_err: impl FnOnce() -> String,
) -> Result<(&str, &str), String> {
    raw.split_once('.').ok_or_else(invalid_token_err)
}

fn parse_u8(raw: &str, invalid_err: impl FnOnce(&str) -> String) -> Result<u8, String> {
    raw.parse::<u8>().map_err(|_| invalid_err(raw))
}

pub(crate) fn parse_cli_edition(raw: &str) -> Result<(u8, u8), String> {
    let (major_raw, minor_raw) = split_edition(raw, || {
        format!("invalid edition `{raw}`: expected `<major>.<minor>`")
    })?;
    let major = parse_u8(major_raw, |value| {
        format!("invalid edition major `{value}`: expected integer 0..255")
    })?;
    let minor = parse_u8(minor_raw, |value| {
        format!("invalid edition minor `{value}`: expected integer 0..255")
    })?;
    Ok((major, minor))
}

pub(crate) fn parse_discovered_edition(raw: &str) -> Result<(u8, u8), String> {
    let (major_raw, minor_raw) = split_edition(raw, || {
        format!("invalid edition token `{raw}` in discovered spec file name")
    })?;
    let major = parse_u8(major_raw, |value| {
        format!("invalid edition major `{value}` in discovered spec file name")
    })?;
    let minor = parse_u8(minor_raw, |value| {
        format!("invalid edition minor `{value}` in discovered spec file name")
    })?;
    Ok((major, minor))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_cli_edition_accepts_major_minor() {
        assert_eq!(parse_cli_edition("1.32").unwrap(), (1, 32));
    }

    #[test]
    fn parse_cli_edition_rejects_invalid_shape() {
        let err = parse_cli_edition("1_32").unwrap_err();
        assert!(err.contains("expected `<major>.<minor>`"));
    }

    #[test]
    fn parse_discovered_edition_accepts_major_minor() {
        assert_eq!(parse_discovered_edition("2.7").unwrap(), (2, 7));
    }

    #[test]
    fn parse_discovered_edition_rejects_invalid_minor() {
        let err = parse_discovered_edition("2.x").unwrap_err();
        assert!(err.contains("invalid edition minor `x`"));
        assert!(err.contains("discovered spec file name"));
    }
}
