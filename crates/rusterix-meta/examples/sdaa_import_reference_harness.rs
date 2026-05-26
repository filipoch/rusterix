use std::{collections::BTreeMap, env, fs, io, path::PathBuf};

use rusterix_generated::registry::REGISTRY;
use rusterix_meta::{
    ApplyError, ApplyOptions, BindingRef, CompiledExtractionPlan, CompiledTypedExtractionPlan,
    FieldValue, MetaRegistry, OutputSink, RuleSpec, SelectorCanonicalizer, SelectorCompiler,
    TypedOutputSink,
};
use rusterix_runtime::{Binding, BitSliceView, Edition, RuntimeRegistry};

const BINDING_TOKEN: &str = "CAT048@1.32";
const DATA_BLOCK_HEADER_LEN: usize = 3;

const RAW_TO_TYPED_PARITY_TARGETS: &[(&str, &str)] = &[
    ("SDAA_IMPORT/RAW/SAC", "SDAA_IMPORT/TYPED/SAC"),
    ("SDAA_IMPORT/RAW/SIC", "SDAA_IMPORT/TYPED/SIC"),
];

fn main() {
    if let Err(error) = run() {
        eprintln!("sdaa-import reference harness failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let runtime = RuntimeRegistry::new(&REGISTRY);
    let meta = MetaRegistry::from_generated(&REGISTRY)?;
    let compiler = SelectorCompiler::new(&meta);
    let canonicalizer = SelectorCanonicalizer::new(&meta);
    let binding = meta
        .resolve_binding_token(BINDING_TOKEN)
        .map_err(|error| io::Error::other(format!("failed to resolve {BINDING_TOKEN}: {error}")))?;

    let raw_rules = canonicalize_rules(
        &canonicalizer,
        binding,
        &[
            RuleSpec {
                selector: "i010/sac".to_owned(),
                target: "sdaa_import/raw/sac".to_owned(),
            },
            RuleSpec {
                selector: "cat048@1.32/i010/sic".to_owned(),
                target: "sdaa_import/raw/sic".to_owned(),
            },
        ],
    )?;
    let typed_rules = canonicalize_rules(
        &canonicalizer,
        binding,
        &[
            RuleSpec {
                selector: "cat048@1.32/i010/sac".to_owned(),
                target: "sdaa_import/typed/sac".to_owned(),
            },
            RuleSpec {
                selector: "i010/sic".to_owned(),
                target: "sdaa_import/typed/sic".to_owned(),
            },
        ],
    )?;

    let raw_plan = CompiledExtractionPlan::compile(&compiler, binding, &raw_rules)?;
    let typed_plan = CompiledTypedExtractionPlan::compile(&compiler, binding, &typed_rules)?;

    let decode_binding = Binding::new(48, Edition::new(1, 32));
    let bound = runtime.decoder(decode_binding)?;

    let sample_path = resolve_sample_path()?;
    let bytes = fs::read(&sample_path).map_err(|error| {
        io::Error::other(format!(
            "failed to read sample '{}': {error}",
            sample_path.display()
        ))
    })?;

    let mut offset = 0usize;
    let mut record_offset = 0usize;
    let mut raw_applied_rules = 0usize;
    let mut typed_applied_rules = 0usize;
    let mut raw_sink = RawProjectionSink::default();
    let mut typed_sink = TypedProjectionSink::default();

    while offset < bytes.len() {
        let block = exact_data_block_at(&bytes, offset)?;
        let view = bound.decode_view_block(block).map_err(|error| {
            io::Error::other(format!(
                "decode_view_block failed at offset {offset}: {error}"
            ))
        })?;
        let consumed = view.block().len();
        if consumed == 0 {
            return Err(io::Error::other("decode_view_block consumed zero bytes").into());
        }

        raw_sink.set_record_offset(record_offset);
        typed_sink.set_record_offset(record_offset);
        for record_idx in 0..view.record_count() {
            let raw_report = raw_plan.apply_to_view_record(
                &view,
                record_idx,
                ApplyOptions::default(),
                &mut raw_sink,
            )?;
            raw_applied_rules += raw_report.applied_rules;

            let typed_report = typed_plan.apply_typed(
                &view,
                record_idx,
                ApplyOptions::default(),
                &mut typed_sink,
            )?;
            typed_applied_rules += typed_report.applied_rules;
        }
        record_offset += view.record_count();
        offset += consumed;
    }

    if offset != bytes.len() {
        return Err(io::Error::other(format!(
            "decode loop ended at offset {offset} but sample len is {}",
            bytes.len()
        ))
        .into());
    }
    if record_offset == 0 {
        return Err(io::Error::other("sample produced zero decoded records").into());
    }

    let compared_values = assert_raw_typed_parity(&raw_sink, &typed_sink)?;
    if compared_values == 0 {
        return Err(io::Error::other("raw/typed parity did not compare any values").into());
    }

    let selector_inventory = meta
        .list_selectors(binding)
        .map_err(|error| io::Error::other(format!("selector inventory failed: {error}")))?;
    let binding_meta = meta
        .binding_meta(binding)
        .ok_or_else(|| io::Error::other("binding metadata missing"))?;

    println!("sdaa-import reference harness");
    println!("binding: {}", binding_meta.qualified_token);
    println!("sample: {}", sample_path.display());
    println!("records_decoded: {record_offset}");
    println!("raw_rules_applied: {raw_applied_rules}");
    println!("typed_rules_applied: {typed_applied_rules}");
    println!("raw_typed_values_compared: {compared_values}");
    println!("selector_inventory_entries: {}", selector_inventory.len());
    println!("canonical_rules:");
    for rule in raw_rules.iter().chain(typed_rules.iter()) {
        println!(
            "  {} -> {}",
            rule.selector,
            rule.target.to_ascii_uppercase()
        );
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

fn canonicalize_rules(
    canonicalizer: &SelectorCanonicalizer<'_>,
    binding: BindingRef,
    rules: &[RuleSpec],
) -> Result<Vec<RuleSpec>, io::Error> {
    let mut canonicalized = Vec::with_capacity(rules.len());
    for rule in rules {
        let selector = canonicalizer
            .canonicalize(binding, &rule.selector)
            .map_err(|error| {
                io::Error::other(format!("selector '{}' failed: {error}", rule.selector))
            })?;
        canonicalized.push(RuleSpec {
            selector,
            target: rule.target.clone(),
        });
    }
    Ok(canonicalized)
}

fn resolve_sample_path() -> Result<PathBuf, io::Error> {
    env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .or_else(|| env::var_os("RUSTERIX_SDAA_IMPORT_SAMPLE_PATH").map(PathBuf::from))
        .ok_or_else(|| {
            io::Error::other(
                "sample path required: pass PATH or set RUSTERIX_SDAA_IMPORT_SAMPLE_PATH",
            )
        })
}

#[derive(Default)]
struct RawProjectionSink {
    record_offset: usize,
    records: BTreeMap<usize, BTreeMap<String, u64>>,
}

impl RawProjectionSink {
    fn set_record_offset(&mut self, record_offset: usize) {
        self.record_offset = record_offset;
    }

    fn value(&self, record_idx: usize, target: &str) -> Option<u64> {
        self.records
            .get(&record_idx)
            .and_then(|record| record.get(target))
            .copied()
    }
}

impl OutputSink for RawProjectionSink {
    fn on_value(
        &mut self,
        record_idx: usize,
        _rule_idx: usize,
        _selector: &str,
        target: &str,
        bits: BitSliceView<'_>,
    ) -> Result<(), ApplyError> {
        let value = bits_to_u64(bits)?;
        self.records
            .entry(record_idx + self.record_offset)
            .or_default()
            .insert(target.to_owned(), value);
        Ok(())
    }
}

#[derive(Default)]
struct TypedProjectionSink {
    record_offset: usize,
    records: BTreeMap<usize, BTreeMap<String, FieldValue>>,
}

impl TypedProjectionSink {
    fn set_record_offset(&mut self, record_offset: usize) {
        self.record_offset = record_offset;
    }

    fn value(&self, record_idx: usize, target: &str) -> Option<&FieldValue> {
        self.records
            .get(&record_idx)
            .and_then(|record| record.get(target))
    }
}

impl TypedOutputSink for TypedProjectionSink {
    fn on_typed_value(
        &mut self,
        record_idx: usize,
        _rule_idx: usize,
        _selector: &str,
        target: &str,
        value: &FieldValue,
    ) -> Result<(), ApplyError> {
        self.records
            .entry(record_idx + self.record_offset)
            .or_default()
            .insert(target.to_owned(), value.clone());
        Ok(())
    }
}

fn bits_to_u64(bits: BitSliceView<'_>) -> Result<u64, ApplyError> {
    let bit_len = usize::from(bits.bit_len());
    if bit_len > 64 {
        return Err(ApplyError::sink(
            "raw projection conversion supports up to 64 bits",
        ));
    }

    let mut value = 0u64;
    for bit_idx in 0..bit_len {
        value <<= 1;
        if bit_is_set(bits, bit_idx) {
            value |= 1;
        }
    }
    Ok(value)
}

fn bit_is_set(bits: BitSliceView<'_>, bit_idx: usize) -> bool {
    let absolute_bit = usize::from(bits.bit_offset()) + bit_idx;
    let byte_idx = absolute_bit / 8;
    let bit_idx_in_byte = absolute_bit % 8;
    let Some(byte) = bits.bytes().get(byte_idx).copied() else {
        return false;
    };
    ((byte >> (7 - bit_idx_in_byte)) & 1) == 1
}

fn assert_raw_typed_parity(
    raw_sink: &RawProjectionSink,
    typed_sink: &TypedProjectionSink,
) -> Result<usize, io::Error> {
    let mut compared = 0usize;

    for record_idx in raw_sink.records.keys() {
        for (raw_target, typed_target) in RAW_TO_TYPED_PARITY_TARGETS {
            let Some(raw_value) = raw_sink.value(*record_idx, raw_target) else {
                continue;
            };
            let typed_value = typed_sink.value(*record_idx, typed_target).ok_or_else(|| {
                io::Error::other(format!(
                    "typed value missing for record {record_idx} target {typed_target}"
                ))
            })?;
            let typed_int = match typed_value {
                FieldValue::Int(value) => *value,
                other => {
                    return Err(io::Error::other(format!(
                        "typed value kind mismatch for record {record_idx} target {typed_target}: {other:?}"
                    )));
                }
            };
            let typed_as_u64 = u64::try_from(typed_int).map_err(|_| {
                io::Error::other(format!(
                    "typed int is negative for record {record_idx} target {typed_target}: {typed_int}"
                ))
            })?;
            if raw_value != typed_as_u64 {
                return Err(io::Error::other(format!(
                    "raw/typed mismatch for record {record_idx} {raw_target} vs {typed_target}: raw={raw_value} typed={typed_as_u64}"
                )));
            }
            compared += 1;
        }
    }

    Ok(compared)
}
