//! Non-TUI `meta` command: print a category's item layout from the metadata
//! registry.

use rusterix::meta::MetaRegistry;

use crate::cli::MetaCommand;
use crate::error::{CliError, CliResult};

pub fn run(cmd: MetaCommand) -> CliResult<()> {
    let category = parse_category(&cmd.category)?;
    let codec = rusterix::untyped::latest(category)?;
    let binding = codec.binding();

    let meta = MetaRegistry::default_generated()
        .map_err(|e| CliError::Other(format!("failed to load metadata: {e}")))?;
    let binding_ref = meta
        .resolve_binding(binding)
        .map_err(|e| CliError::Other(format!("failed to resolve {binding}: {e}")))?;
    let items = meta
        .items(binding_ref)
        .ok_or_else(|| CliError::Other(format!("no item metadata for {binding}")))?;

    println!("{binding}  ({} items)", items.len());
    println!("  FRN  Item    Description");
    for item in items {
        if let Some(frn) = item.frn {
            println!(
                "  {frn:>3}  {:<6}  {}",
                item.token,
                item.description.as_deref().unwrap_or("")
            );
        }
    }
    Ok(())
}

/// Parses a category from forms like `48`, `cat048`, or `CAT48`.
fn parse_category(text: &str) -> CliResult<u8> {
    let digits: String = text.chars().filter(|c| c.is_ascii_digit()).collect();
    digits.parse::<u8>().map_err(|_| {
        CliError::Other(format!(
            "invalid category `{text}` (expected e.g. 48 or cat048)"
        ))
    })
}
