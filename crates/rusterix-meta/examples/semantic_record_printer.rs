use std::{env, fs, io, path::PathBuf};

use rusterix_core::ProfileId;
use rusterix_generated::registry::REGISTRY;
use rusterix_meta::{MetaRegistry, SemanticRecordPrinter};
use rusterix_runtime::{Binding, Edition, RuntimeRegistry};

const DEFAULT_BINDING_TOKEN: &str = "CAT048@1.32";
const DATA_BLOCK_HEADER_LEN: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputFormat {
    Text,
    Json,
}

#[derive(Debug, Clone)]
struct CliConfig {
    sample_path: PathBuf,
    binding_token: String,
    record_limit: Option<usize>,
    output_format: OutputFormat,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("semantic record printer example failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let config = resolve_cli_config()?;
    let bytes = fs::read(&config.sample_path).map_err(|error| {
        io::Error::other(format!(
            "failed to read sample '{}': {error}",
            config.sample_path.display()
        ))
    })?;

    let runtime = RuntimeRegistry::new(&REGISTRY);
    let meta = MetaRegistry::from_generated(&REGISTRY)?;
    let binding = meta
        .resolve_binding_token(&config.binding_token)
        .map_err(|error| {
            io::Error::other(format!(
                "failed to resolve binding token '{}': {error}",
                config.binding_token
            ))
        })?;
    let binding_meta = meta
        .binding_meta(binding)
        .ok_or_else(|| io::Error::other("binding metadata missing"))?;

    let decode_binding = resolve_decode_binding(&meta, binding_meta, &config.binding_token)?;
    let decoder = runtime.decoder(decode_binding)?;
    let printer = SemanticRecordPrinter::for_binding(&meta, binding)?;

    let mut offset = 0usize;
    let mut block_idx = 0usize;
    let mut rendered_records = 0usize;

    while offset < bytes.len() {
        let remaining_records = config
            .record_limit
            .map(|limit| limit.saturating_sub(rendered_records));
        if remaining_records == Some(0) {
            break;
        }

        let block_bytes = exact_data_block_at(&bytes, offset)?;
        let block = printer
            .decode_block(&decoder, block_bytes, remaining_records)
            .map_err(|error| {
                io::Error::other(format!(
                    "failed to decode semantic block at offset {offset}: {error}"
                ))
            })?;

        if block.consumed() == 0 {
            return Err(io::Error::other(format!(
                "semantic printer consumed zero bytes at offset {offset}"
            ))
            .into());
        }

        match config.output_format {
            OutputFormat::Text => {
                println!(
                    "=== block[{block_idx}] offset={offset} len={} records_decoded={} records_processed={} records_printed={} applied_rules_processed={} applied_rules_printed={} skipped_rules={} suppressed_nested_invalid_fspec={} truncated_by_max_records={} ===",
                    block.consumed(),
                    block.decoded_records(),
                    block.processed_records(),
                    block.printed_records(),
                    block.applied_rules_processed(),
                    block.applied_rules_printed(),
                    block.skipped_rules(),
                    block.suppressed_nested_invalid_fspec(),
                    block.truncated_by_max_records()
                );
                let rendered = block
                    .render_text()
                    .map_err(|_| io::Error::other("failed to render text block"))?;
                print!("{rendered}");
            }
            OutputFormat::Json => {
                println!(
                    "{}",
                    block
                        .render_json()
                        .map_err(|error| io::Error::other(format!(
                            "failed to render JSON block: {error}"
                        )))?
                );
            }
        }

        offset += block.consumed();
        block_idx += 1;
        rendered_records += block.printed_records();
    }

    Ok(())
}

fn exact_data_block_at(bytes: &[u8], offset: usize) -> Result<&[u8], io::Error> {
    let header_end = offset.checked_add(DATA_BLOCK_HEADER_LEN).ok_or_else(|| {
        io::Error::other(format!("data block header offset overflow at {offset}"))
    })?;
    let header = bytes.get(offset..header_end).ok_or_else(|| {
        io::Error::other(format!("truncated data block header at offset {offset}"))
    })?;
    let block_len = usize::from(u16::from_be_bytes([header[1], header[2]]));
    if block_len < DATA_BLOCK_HEADER_LEN {
        return Err(io::Error::other(format!(
            "invalid data block length {block_len} at offset {offset}"
        )));
    }

    let block_end = offset.checked_add(block_len).ok_or_else(|| {
        io::Error::other(format!("data block length overflow at offset {offset}"))
    })?;
    bytes.get(offset..block_end).ok_or_else(|| {
        io::Error::other(format!(
            "truncated data block payload at offset {offset}: len {block_len}"
        ))
    })
}

fn resolve_decode_binding(
    meta: &MetaRegistry,
    binding_meta: &rusterix_meta::BindingMeta,
    binding_token: &str,
) -> Result<Binding, io::Error> {
    let selected_edition = Edition::new(
        binding_meta.key.edition_major,
        binding_meta.key.edition_minor,
    );
    if binding_meta.key.profile == ProfileId::Cat {
        return Ok(Binding::new(binding_meta.key.category, selected_edition));
    }

    // REF selections do not carry CAT edition context, so pick the highest CAT
    // edition in the same category that explicitly couples to this REF profile.
    let mut chosen_cat: Option<(u8, u8)> = None;
    for candidate in meta.bindings().iter().copied() {
        let Some(candidate_meta) = meta.binding_meta(candidate) else {
            continue;
        };
        if candidate_meta.key.category != binding_meta.key.category
            || candidate_meta.key.profile != ProfileId::Cat
        {
            continue;
        }
        let Some(candidate_descriptor) = meta.descriptor(candidate) else {
            continue;
        };
        let supports_selected_ref = candidate_descriptor
            .nested_couplings
            .iter()
            .any(|coupling| coupling.nested_key == binding_meta.key);
        if !supports_selected_ref {
            continue;
        }
        let candidate_edition = (
            candidate_meta.key.edition_major,
            candidate_meta.key.edition_minor,
        );
        match chosen_cat {
            Some(current) if candidate_edition <= current => {}
            _ => {
                chosen_cat = Some(candidate_edition);
            }
        }
    }

    let Some((cat_major, cat_minor)) = chosen_cat else {
        return Err(io::Error::other(format!(
            "binding token '{binding_token}' resolves to REF profile but no compatible CAT binding exists for category {} REF {}.{}",
            binding_meta.key.category,
            binding_meta.key.edition_major,
            binding_meta.key.edition_minor
        )));
    };

    Ok(Binding::new(
        binding_meta.key.category,
        Edition::new(cat_major, cat_minor),
    )
    .with_ref_edition(selected_edition))
}

fn resolve_cli_config() -> Result<CliConfig, io::Error> {
    let args = env::args_os().collect::<Vec<_>>();
    let sample_path = args
        .get(1)
        .map(PathBuf::from)
        .or_else(|| env::var_os("RUSTERIX_META_SAMPLE_PATH").map(PathBuf::from))
        .ok_or_else(|| {
            io::Error::other("sample path required: pass PATH or set RUSTERIX_META_SAMPLE_PATH")
        })?;
    let binding_token = args
        .get(2)
        .map(|token| token.to_string_lossy().into_owned())
        .or_else(|| env::var("RUSTERIX_META_BINDING").ok())
        .unwrap_or_else(|| DEFAULT_BINDING_TOKEN.to_owned());
    let record_limit = args
        .get(3)
        .map(|raw| raw.to_string_lossy().into_owned())
        .or_else(|| env::var("RUSTERIX_META_RECORD_LIMIT").ok())
        .map(|raw| parse_record_limit(&raw))
        .transpose()?;
    let output_format = args
        .get(4)
        .map(|raw| raw.to_string_lossy().into_owned())
        .or_else(|| env::var("RUSTERIX_META_OUTPUT").ok())
        .map(|raw| parse_output_format(&raw))
        .transpose()?
        .unwrap_or(OutputFormat::Text);

    Ok(CliConfig {
        sample_path,
        binding_token,
        record_limit,
        output_format,
    })
}

fn parse_output_format(raw: &str) -> Result<OutputFormat, io::Error> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "text" | "txt" => Ok(OutputFormat::Text),
        "json" => Ok(OutputFormat::Json),
        _ => Err(io::Error::other(format!(
            "invalid output format '{raw}': expected text|json"
        ))),
    }
}

fn parse_record_limit(raw: &str) -> Result<usize, io::Error> {
    raw.parse::<usize>().map_err(|error| {
        io::Error::other(format!(
            "invalid record limit '{raw}': {error} (expected non-negative integer)"
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_decode_binding_uses_cat_edition_directly() {
        let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry");
        let token = "CAT048@1.32";
        let binding = meta
            .resolve_binding_token(token)
            .expect("CAT binding token should resolve");
        let binding_meta = meta.binding_meta(binding).expect("binding metadata");

        let decode_binding =
            resolve_decode_binding(&meta, binding_meta, token).expect("CAT decode binding");
        assert_eq!(decode_binding, Binding::new(48, Edition::new(1, 32)));
    }

    #[test]
    fn resolve_decode_binding_maps_ref_to_compatible_cat_binding() {
        let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry");
        let token = "CAT048-REF@1.13";
        let binding = meta
            .resolve_binding_token(token)
            .expect("REF binding token should resolve");
        let binding_meta = meta.binding_meta(binding).expect("binding metadata");

        let decode_binding =
            resolve_decode_binding(&meta, binding_meta, token).expect("REF decode binding");
        assert_eq!(
            decode_binding,
            Binding::new(48, Edition::new(1, 32)).with_ref_edition(Edition::new(1, 13))
        );
    }
}
