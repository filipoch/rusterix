#![forbid(unsafe_code)]

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

mod cli;
mod decode_overrides;
mod dedupe;
mod discovery;
mod edition;
mod lowering;
mod model;
mod render;
mod render_selector;
mod rust_keywords;
mod typed;
mod typed_aliases;
mod typed_safe_surface;

use crate::model::*;

use crate::cli::{Command, Invocation, parse_args, parse_args_in_dir};
use crate::decode_overrides::{DecodeOverridePolicyScope, DecodeOverrides};
use crate::discovery::{
    GenerationTarget, discover_generation_targets, discover_generation_targets_for_targeted_run,
    discover_generation_targets_in_dir, resolve_workspace_root_path_from_dir,
    resolve_workspace_root_path_from_spec_source_path,
};
use crate::lowering::lower_spec;
use crate::render::{NestedCouplingContract, build_nested_coupling_contract, render_artifacts};
use crate::typed_aliases::{TypedAliasOverrides, TypedAliasPolicyScope};

const EXPECTED_CAT_SCHEMA_ROOT_TAG: &str = "AsterixBasic";
const EXPECTED_REF_SCHEMA_ROOT_TAG: &str = "AsterixExpansion";
const CAT_SCHEMA_EPOCH: &str = "asterix-basic-v1";
const REF_SCHEMA_EPOCH: &str = "asterix-expansion-v1";
const OUTPUT_GENERATED_LIB_PATH: &str = "crates/rusterix-generated/src/lib.rs";
const OUTPUT_SHARED_HELPERS_PATH: &str = "crates/rusterix-generated/src/shared.rs";
const OUTPUT_SHARED_DECODE_PLANS_PATH: &str =
    "crates/rusterix-generated/src/shared_decode_plans.rs";
const OUTPUT_SHARED_TYPED_PLANS_PATH: &str = "crates/rusterix-generated/src/shared_typed_plans.rs";
const OUTPUT_SHARED_TYPED_PROJECTION_HELPERS_PATH: &str =
    "crates/rusterix-generated/src/shared_typed_projection_helpers.rs";
const OUTPUT_REGISTRY_PATH: &str = "crates/rusterix-generated/src/registry.rs";
const OUTPUT_TYPED_ROOT_PATH: &str = "crates/rusterix-generated/src/typed";
const TYPED_ALIAS_OVERRIDES_PATH: &str = "specs/typed_alias_overrides.toml";
const DECODE_OVERRIDES_PATH: &str = "specs/decode_overrides.toml";
const SPECS_DIR: &str = "specs";
const TABLE_FORMAT_VERSION: u16 = 1;
const FINGERPRINT_PREFIX: &[u8] = b"rusterix-codegen-format-v1\n";

const FSPEC_DISPATCH_RUN_MAX_ENTRIES: usize = 7;
const FRN_MISSING_SENTINEL: u16 = u16::MAX;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodegenError {
    Arguments(String),
    Generation(String),
    Contract(String),
}

impl CodegenError {
    fn arguments(message: String) -> Self {
        Self::Arguments(message)
    }

    fn generation(message: String) -> Self {
        Self::Generation(message)
    }

    fn contract(message: String) -> Self {
        Self::Contract(message)
    }
}

impl fmt::Display for CodegenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CodegenError::Arguments(message)
            | CodegenError::Generation(message)
            | CodegenError::Contract(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for CodegenError {}

const USAGE: &str = "\
rusterix-codegen

Build-time ASTERIX table generator.

USAGE:
    rusterix-codegen --help
    rusterix-codegen --spec specs/cat048-1.32.definition.json --category 48 --edition 1.32 --profile cat [--upstream-rev <rev>]
    rusterix-codegen --spec specs/cat048-ref-1.13.definition.json --category 48 --edition 1.13 --profile ref [--upstream-rev <rev>]
    rusterix-codegen --all-categories [--upstream-rev <rev>]
";

pub fn usage() -> &'static str {
    USAGE
}

struct PreparedTarget {
    target: GenerationTarget,
    lowered: LoweredSpec,
}

struct PreparedCodegen {
    lowered_targets: Vec<PreparedTarget>,
    lowered_specs_sorted: Vec<LoweredSpec>,
    nested_coupling_contract: NestedCouplingContract,
    typed_alias_overrides: TypedAliasOverrides,
    fingerprint: [u8; 32],
    source_ref: String,
}

struct GeneratedArtifact {
    path: String,
    contents: String,
    dir_label: &'static str,
}

impl GeneratedArtifact {
    fn new(path: impl Into<String>, contents: String, dir_label: &'static str) -> Self {
        Self {
            path: path.into(),
            contents,
            dir_label,
        }
    }
}

pub fn run<I>(args: I) -> Result<(), CodegenError>
where
    I: Iterator<Item = String>,
{
    match parse_args(args).map_err(CodegenError::arguments)? {
        Command::Help => {
            print!("{USAGE}");
            Ok(())
        }
        Command::Generate { invocation, target } => {
            run_codegen_targeted(&invocation, target).map_err(CodegenError::generation)
        }
        Command::GenerateAll { upstream_rev } => {
            let cwd = current_dir_or_dot();
            run_codegen_all(&cwd, upstream_rev).map_err(CodegenError::generation)
        }
    }
}

pub fn run_in_dir<I>(args: I, cwd: &Path) -> Result<(), CodegenError>
where
    I: Iterator<Item = String>,
{
    match parse_args_in_dir(args, cwd).map_err(CodegenError::arguments)? {
        Command::Help => {
            print!("{USAGE}");
            Ok(())
        }
        Command::Generate { invocation, target } => {
            run_codegen_targeted(&invocation, target).map_err(CodegenError::generation)
        }
        Command::GenerateAll { upstream_rev } => {
            run_codegen_all(cwd, upstream_rev).map_err(CodegenError::generation)
        }
    }
}

fn run_codegen_targeted(invocation: &Invocation, target: GenerationTarget) -> Result<(), String> {
    ensure_requested_target_exists(invocation, &target)?;
    let workspace_root =
        resolve_workspace_root_path_from_spec_source_path(target.spec_source_path.as_path())?;
    let generation_targets =
        discover_generation_targets_for_targeted_run(&workspace_root, &target)?;
    run_codegen_for_targets(
        &workspace_root,
        generation_targets,
        invocation.upstream_rev.clone(),
        TypedAliasPolicyScope::RelevantOnly,
        DecodeOverridePolicyScope::RelevantOnly,
    )
}

fn ensure_requested_target_exists(
    invocation: &Invocation,
    target: &GenerationTarget,
) -> Result<(), String> {
    let metadata = fs::metadata(&target.spec_source_path).map_err(|err| {
        format!(
            "requested --spec `{}` does not exist: {err}",
            invocation.spec_path
        )
    })?;
    if !metadata.is_file() {
        return Err(format!(
            "requested --spec `{}` does not resolve to a file",
            invocation.spec_path
        ));
    }
    Ok(())
}

fn run_codegen_all(cwd: &Path, upstream_rev: Option<String>) -> Result<(), String> {
    let generation_targets = discover_generation_targets_in_dir(cwd)?;
    let workspace_root = resolve_workspace_root_path_from_dir(cwd)?;
    run_codegen_for_targets(
        &workspace_root,
        generation_targets,
        upstream_rev,
        TypedAliasPolicyScope::RequireFullCoverage,
        DecodeOverridePolicyScope::RequireFullCoverage,
    )
}

fn run_codegen_for_targets(
    workspace_root: &Path,
    generation_targets: Vec<GenerationTarget>,
    upstream_rev: Option<String>,
    typed_alias_policy_scope: TypedAliasPolicyScope,
    decode_override_policy_scope: DecodeOverridePolicyScope,
) -> Result<(), String> {
    let prepared = prepare_codegen(
        workspace_root,
        generation_targets,
        upstream_rev,
        typed_alias_policy_scope,
        decode_override_policy_scope,
    )?;
    let artifacts = render_artifacts(&prepared)?;
    write_codegen_artifacts(workspace_root, artifacts)
}

fn prepare_codegen(
    workspace_root: &Path,
    generation_targets: Vec<GenerationTarget>,
    upstream_rev: Option<String>,
    typed_alias_policy_scope: TypedAliasPolicyScope,
    decode_override_policy_scope: DecodeOverridePolicyScope,
) -> Result<PreparedCodegen, String> {
    let upstream_rev = resolve_upstream_rev(upstream_rev);
    let mut lowered_targets = Vec::<PreparedTarget>::with_capacity(generation_targets.len());
    let mut lowered_specs = Vec::<LoweredSpec>::with_capacity(generation_targets.len());
    let mut source_refs = Vec::<String>::with_capacity(generation_targets.len() + 2);
    let mut fingerprint_builder = FingerprintBuilder::new();

    let decode_overrides = DecodeOverrides::load(
        workspace_relative_path(workspace_root, DECODE_OVERRIDES_PATH).as_path(),
    )?;
    let mut applied_decode_overrides = BTreeSet::<usize>::new();

    for target in generation_targets {
        let mut prepared_target = load_and_lower_target(
            target,
            upstream_rev.as_str(),
            &mut fingerprint_builder,
            &mut source_refs,
        )?;
        decode_overrides.apply(&mut prepared_target.lowered, &mut applied_decode_overrides)?;
        lowered_specs.push(prepared_target.lowered.clone());
        lowered_targets.push(prepared_target);
    }

    let decode_override_policy = decode_overrides
        .canonical_fingerprint_bytes(&applied_decode_overrides, decode_override_policy_scope)?;
    fingerprint_builder.update_decode_override_policy(&decode_override_policy);
    source_refs.push(decode_override_policy_source_ref(
        DECODE_OVERRIDES_PATH,
        &decode_override_policy,
    ));

    let nested_coupling_contract = build_nested_coupling_contract(&lowered_specs);
    let typed_alias_overrides = TypedAliasOverrides::load(
        workspace_relative_path(workspace_root, TYPED_ALIAS_OVERRIDES_PATH).as_path(),
    )?;
    let typed_alias_policy = typed_alias_overrides
        .canonical_fingerprint_bytes_for_targets(&lowered_specs, typed_alias_policy_scope)?;
    fingerprint_builder.update_typed_alias_policy(&typed_alias_policy);
    source_refs.push(typed_alias_policy_source_ref(
        TYPED_ALIAS_OVERRIDES_PATH,
        &typed_alias_policy,
    ));

    let mut lowered_specs_sorted = lowered_specs;
    lowered_specs_sorted.sort_by(|a, b| {
        (a.category, a.edition_major, a.edition_minor, a.profile).cmp(&(
            b.category,
            b.edition_major,
            b.edition_minor,
            b.profile,
        ))
    });

    Ok(PreparedCodegen {
        lowered_targets,
        lowered_specs_sorted,
        nested_coupling_contract,
        typed_alias_overrides,
        fingerprint: fingerprint_builder.finish(),
        source_ref: source_refs.join("|"),
    })
}

fn load_and_lower_target(
    target: GenerationTarget,
    upstream_rev: &str,
    fingerprint_builder: &mut FingerprintBuilder,
    source_refs: &mut Vec<String>,
) -> Result<PreparedTarget, String> {
    let lowering_invocation = invocation_from_target(&target, upstream_rev);
    let spec_bytes = fs::read(&target.spec_source_path)
        .map_err(|err| format!("failed to read `{}`: {err}", target.spec_path))?;
    let json: Value = serde_json::from_slice(&spec_bytes)
        .map_err(|err| format!("failed to parse `{}` as JSON: {err}", target.spec_path))?;
    let lowered = lower_spec(&json, &lowering_invocation)
        .map_err(|err| format!("spec `{}`: {err}", target.spec_path))?;

    fingerprint_builder.update_spec(&spec_bytes);
    source_refs.push(format!(
        "{};schema={};upstream={upstream_rev}",
        target.spec_path, lowered.schema_epoch
    ));

    Ok(PreparedTarget { target, lowered })
}

fn resolve_upstream_rev(upstream_rev: Option<String>) -> String {
    upstream_rev
        .or_else(|| std::env::var("RUSTERIX_ASPEC_UPSTREAM_REV").ok())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn write_codegen_artifacts(
    workspace_root: &Path,
    artifacts: Vec<GeneratedArtifact>,
) -> Result<(), String> {
    for artifact in artifacts {
        write_rendered_file(
            workspace_root,
            artifact.path.as_str(),
            artifact.contents,
            artifact.dir_label,
        )?;
    }
    Ok(())
}

fn current_dir_or_dot() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn invocation_from_target(target: &GenerationTarget, upstream_rev: &str) -> Invocation {
    Invocation {
        spec_path: target.spec_path.clone(),
        category: target.category,
        edition_major: target.edition_major,
        edition_minor: target.edition_minor,
        profile: target.profile,
        upstream_rev: Some(upstream_rev.to_string()),
    }
}

fn ensure_parent_dir(workspace_root: &Path, path: &str, dir_label: &str) -> Result<(), String> {
    if let Some(parent) = workspace_relative_path(workspace_root, path).parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("failed to create {dir_label} `{}`: {err}", parent.display()))?;
    }
    Ok(())
}

fn write_rendered_file(
    workspace_root: &Path,
    path: &str,
    contents: String,
    dir_label: &str,
) -> Result<(), String> {
    ensure_parent_dir(workspace_root, path, dir_label)?;
    let absolute_path = workspace_relative_path(workspace_root, path);
    fs::write(&absolute_path, contents).map_err(|err| format!("failed to write `{path}`: {err}"))
}

fn workspace_relative_path(workspace_root: &Path, relative_path: &str) -> PathBuf {
    workspace_root.join(relative_path)
}

struct FingerprintBuilder {
    hasher: Sha256,
}

impl FingerprintBuilder {
    fn new() -> Self {
        let mut hasher = Sha256::new();
        hasher.update(FINGERPRINT_PREFIX);
        Self { hasher }
    }

    fn update_spec(&mut self, spec_bytes: &[u8]) {
        self.update_chunk("spec", spec_bytes);
    }

    fn update_typed_alias_policy(&mut self, policy_bytes: &[u8]) {
        self.update_chunk("typed_alias_overrides", policy_bytes);
    }

    fn update_decode_override_policy(&mut self, policy_bytes: &[u8]) {
        self.update_chunk("decode_overrides", policy_bytes);
    }

    fn update_chunk(&mut self, kind: &str, bytes: &[u8]) {
        self.hasher.update(
            u64::try_from(kind.len())
                .expect("fingerprint chunk kind length fits in u64")
                .to_le_bytes(),
        );
        self.hasher.update(kind.as_bytes());
        self.hasher.update(
            u64::try_from(bytes.len())
                .expect("fingerprint chunk length fits in u64")
                .to_le_bytes(),
        );
        self.hasher.update(bytes);
    }

    fn finish(self) -> [u8; 32] {
        digest_to_array32(self.hasher.finalize())
    }
}

#[cfg(test)]
fn fingerprint_sha256(chunks: &[(&str, &[u8])]) -> [u8; 32] {
    let mut builder = FingerprintBuilder::new();
    for (kind, bytes) in chunks {
        builder.update_chunk(kind, bytes);
    }
    builder.finish()
}

fn digest_to_array32(digest: sha2::digest::Output<Sha256>) -> [u8; 32] {
    let mut out = [0_u8; 32];
    out.copy_from_slice(&digest);
    out
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        write!(out, "{byte:02x}").expect("hex formatting into String should succeed");
    }
    out
}

fn typed_alias_policy_source_ref(path: &str, policy_bytes: &[u8]) -> String {
    format!("{path};sha256={}", sha256_hex(policy_bytes))
}

fn decode_override_policy_source_ref(path: &str, policy_bytes: &[u8]) -> String {
    format!("{path};sha256={}", sha256_hex(policy_bytes))
}

pub fn expected_codegen_command() -> String {
    "cargo run -p rusterix-codegen -- --all-categories".to_string()
}

pub fn generated_paths() -> [&'static str; 6] {
    [
        OUTPUT_GENERATED_LIB_PATH,
        OUTPUT_SHARED_HELPERS_PATH,
        OUTPUT_SHARED_DECODE_PLANS_PATH,
        OUTPUT_SHARED_TYPED_PLANS_PATH,
        OUTPUT_SHARED_TYPED_PROJECTION_HELPERS_PATH,
        OUTPUT_REGISTRY_PATH,
    ]
}

pub fn invocation_contract_paths_exist() -> Result<(), CodegenError> {
    if discover_generation_targets()
        .map_err(CodegenError::contract)?
        .is_empty()
    {
        return Err(CodegenError::contract(format!(
            "no category targets discovered under `{SPECS_DIR}`"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
