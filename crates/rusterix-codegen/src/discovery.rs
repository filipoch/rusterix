use crate::cli::Invocation;
use crate::edition::parse_discovered_edition;
use crate::lowering::lower_spec;
use crate::model::InternalProfile;
use crate::{
    CAT_SCHEMA_EPOCH, EXPECTED_CAT_SCHEMA_ROOT_TAG, EXPECTED_REF_SCHEMA_ROOT_TAG,
    OUTPUT_TYPED_ROOT_PATH, REF_SCHEMA_EPOCH, SPECS_DIR,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

type GenerationTargetKey = (u8, u8, u8, InternalProfile);
type GenerationTargetCandidates = BTreeMap<GenerationTargetKey, Vec<GenerationTarget>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GenerationTarget {
    pub(crate) spec_path: String,
    pub(crate) spec_source_path: PathBuf,
    pub(crate) category: u8,
    pub(crate) edition_major: u8,
    pub(crate) edition_minor: u8,
    pub(crate) profile: InternalProfile,
    pub(crate) output_module_path: String,
}

pub(crate) fn discover_generation_targets() -> Result<Vec<GenerationTarget>, String> {
    let cwd = current_dir_or_dot();
    discover_generation_targets_in_dir(&cwd)
}

pub(crate) fn discover_generation_targets_in_dir(
    cwd: &Path,
) -> Result<Vec<GenerationTarget>, String> {
    discover_generation_targets_in_dir_with_mode(cwd, DiscoveryMode::Strict, None)
}

pub(crate) fn discover_generation_targets_for_targeted_run(
    cwd: &Path,
    requested_target: &GenerationTarget,
) -> Result<Vec<GenerationTarget>, String> {
    discover_generation_targets_in_dir_with_mode(
        cwd,
        DiscoveryMode::Lenient,
        Some(requested_target),
    )
}

#[derive(Clone, Copy)]
enum DiscoveryMode {
    Strict,
    Lenient,
}

fn discover_generation_targets_in_dir_with_mode(
    cwd: &Path,
    mode: DiscoveryMode,
    requested_target: Option<&GenerationTarget>,
) -> Result<Vec<GenerationTarget>, String> {
    let target_candidates =
        discover_generation_target_candidates_in_dir_with_mode(cwd, mode, requested_target)?;
    let mut targets = Vec::with_capacity(target_candidates.len());
    for (key, candidates) in target_candidates {
        targets.push(resolve_generation_target_candidates(
            key,
            candidates,
            requested_target,
        )?);
    }
    if targets.is_empty() {
        return Err(format!(
            "no category targets discovered under `{SPECS_DIR}`"
        ));
    }
    targets.sort_by_key(generation_target_key);
    Ok(targets)
}

fn discover_generation_target_candidates_in_dir_with_mode(
    cwd: &Path,
    mode: DiscoveryMode,
    requested_target: Option<&GenerationTarget>,
) -> Result<GenerationTargetCandidates, String> {
    let specs_dir = resolve_specs_dir_path_from_dir(cwd)?;
    let entries = fs::read_dir(&specs_dir)
        .map_err(|err| format!("failed to read `{}` directory: {err}", specs_dir.display()))?;
    let mut entries = entries
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| format!("failed to read `{SPECS_DIR}` entry: {err}"))?;
    entries.sort_by_key(|entry| entry.file_name());
    let mut by_key = GenerationTargetCandidates::new();

    for entry in entries {
        let file_type = entry.file_type().map_err(|err| {
            format!(
                "failed to read file type for `{}`: {err}",
                entry.path().display()
            )
        })?;
        if !file_type.is_file() {
            continue;
        }

        let file_name = entry.file_name();
        let Some(file_name) = file_name.to_str() else {
            continue;
        };
        let parsed = match parse_spec_file_name(file_name) {
            Ok(parsed) => parsed,
            Err(_) if matches!(mode, DiscoveryMode::Lenient) => continue,
            Err(err) => return Err(err),
        };
        let Some((category, profile, edition_major, edition_minor)) = parsed else {
            continue;
        };
        let _ = schema_contract_for_profile(profile)?;
        let target = GenerationTarget {
            spec_path: format!("{SPECS_DIR}/{file_name}"),
            spec_source_path: entry.path(),
            category,
            edition_major,
            edition_minor,
            profile,
            output_module_path: output_module_path_for_target(
                category,
                profile,
                edition_major,
                edition_minor,
            ),
        };
        let key = (category, edition_major, edition_minor, profile);
        by_key.entry(key).or_default().push(target);
    }
    if let Some(requested_target) = requested_target {
        let candidates = by_key
            .entry(generation_target_key(requested_target))
            .or_default();
        if !candidates
            .iter()
            .any(|candidate| candidate.spec_source_path == requested_target.spec_source_path)
        {
            candidates.push(requested_target.clone());
        }
    }
    Ok(by_key)
}

fn resolve_generation_target_candidates(
    key: GenerationTargetKey,
    candidates: Vec<GenerationTarget>,
    requested_target: Option<&GenerationTarget>,
) -> Result<GenerationTarget, String> {
    if let Some(requested_target) = requested_target
        && generation_target_key(requested_target) == key
    {
        return Ok(requested_target.clone());
    }
    if candidates.len() <= 1 {
        return candidates
            .into_iter()
            .next()
            .ok_or_else(|| format!("no category targets discovered under `{SPECS_DIR}`"));
    }
    if duplicate_generation_targets_are_equivalent(candidates.as_slice())? {
        return Ok(preferred_duplicate_generation_target(candidates.as_slice()).clone());
    }
    Err(duplicate_generation_target_error(
        key,
        candidates[0].spec_path.as_str(),
        candidates[1].spec_path.as_str(),
    ))
}

fn duplicate_generation_targets_are_equivalent(
    candidates: &[GenerationTarget],
) -> Result<bool, String> {
    let mut lowered_specs = candidates.iter().map(normalized_lowered_spec_for_target);
    let Some(first) = lowered_specs.next() else {
        return Ok(true);
    };
    let first = first?;
    for lowered in lowered_specs {
        if lowered? != first {
            return Ok(false);
        }
    }
    Ok(true)
}

fn normalized_lowered_spec_for_target(
    target: &GenerationTarget,
) -> Result<crate::model::LoweredSpec, String> {
    let spec_bytes = fs::read(&target.spec_source_path)
        .map_err(|err| format!("failed to read `{}`: {err}", target.spec_path))?;
    let json: serde_json::Value = serde_json::from_slice(&spec_bytes)
        .map_err(|err| format!("failed to parse `{}` as JSON: {err}", target.spec_path))?;
    let mut lowered = lower_spec(
        &json,
        &Invocation {
            spec_path: target.spec_path.clone(),
            category: target.category,
            edition_major: target.edition_major,
            edition_minor: target.edition_minor,
            profile: target.profile,
            upstream_rev: None,
        },
    )
    .map_err(|err| format!("spec `{}`: {err}", target.spec_path))?;
    lowered.spec_path.clear();
    Ok(lowered)
}

fn duplicate_generation_target_error(
    key: GenerationTargetKey,
    left_spec_path: &str,
    right_spec_path: &str,
) -> String {
    format!(
        "duplicate generation target key cat={}.{}.{} profile={} from `{}` and `{}`",
        key.0, key.1, key.2, key.3, left_spec_path, right_spec_path
    )
}

fn preferred_duplicate_generation_target(candidates: &[GenerationTarget]) -> &GenerationTarget {
    candidates
        .iter()
        .min_by_key(|candidate| {
            (
                preferred_duplicate_variant_rank(candidate.spec_path.as_str()),
                candidate.spec_path.as_str(),
            )
        })
        .expect("duplicate candidate selection requires at least one target")
}

fn preferred_duplicate_variant_rank(spec_path: &str) -> u8 {
    if spec_path.ends_with(".definition.json") {
        0
    } else if spec_path.ends_with(".ast.json") {
        1
    } else {
        2
    }
}

fn generation_target_key(target: &GenerationTarget) -> GenerationTargetKey {
    (
        target.category,
        target.edition_major,
        target.edition_minor,
        target.profile,
    )
}

pub(crate) fn target_for_spec_path_in_dir(
    spec_path: &str,
    cwd: &Path,
) -> Result<Option<GenerationTarget>, String> {
    let file_name = Path::new(spec_path)
        .file_name()
        .and_then(|name| name.to_str());
    let Some(file_name) = file_name else {
        return Ok(None);
    };
    let Some((category, profile, edition_major, edition_minor)) = parse_spec_file_name(file_name)?
    else {
        return Ok(None);
    };
    let _ = schema_contract_for_profile(profile)?;
    let spec_source_path = resolve_target_spec_source_path(spec_path, cwd)?;
    let spec_path = canonical_target_spec_path(spec_path, &spec_source_path);
    Ok(Some(GenerationTarget {
        spec_path,
        spec_source_path,
        category,
        edition_major,
        edition_minor,
        profile,
        output_module_path: output_module_path_for_target(
            category,
            profile,
            edition_major,
            edition_minor,
        ),
    }))
}

fn resolve_target_spec_source_path(spec_path: &str, cwd: &Path) -> Result<PathBuf, String> {
    let direct_path = PathBuf::from(spec_path);
    if direct_path.is_absolute() {
        return Ok(fs::canonicalize(&direct_path).unwrap_or(direct_path));
    }
    let candidate_path = trim_leading_curdir_components(Path::new(spec_path));
    if let Ok(path_relative_to_specs) = candidate_path.strip_prefix(SPECS_DIR) {
        let resolved_path = resolve_specs_dir_path_from_dir(cwd)?.join(path_relative_to_specs);
        return Ok(fs::canonicalize(&resolved_path).unwrap_or(resolved_path));
    }
    let resolved_path = absolutize_relative_path_from_dir(direct_path, cwd);
    Ok(fs::canonicalize(&resolved_path).unwrap_or(resolved_path))
}

fn absolutize_relative_path_from_dir(path: PathBuf, cwd: &Path) -> PathBuf {
    if path.is_absolute() {
        return path;
    }
    cwd.join(path)
}

fn trim_leading_curdir_components(path: &Path) -> PathBuf {
    let components = path.components().collect::<Vec<_>>();
    let first_non_curdir = components
        .iter()
        .position(|component| !matches!(component, Component::CurDir))
        .unwrap_or(components.len());
    components[first_non_curdir..]
        .iter()
        .map(|component| component.as_os_str())
        .collect()
}

fn canonical_target_spec_path(spec_path: &str, spec_source_path: &Path) -> String {
    let Some(specs_dir) = specs_dir_in_spec_source_path_ancestors(spec_source_path) else {
        return spec_path.to_string();
    };
    if let Some(relative_to_specs) =
        strip_prefix_with_canonical_fallback(spec_source_path, specs_dir.as_path())
    {
        return format!(
            "{SPECS_DIR}/{}",
            relative_path_to_forward_slashes(relative_to_specs.as_path())
        );
    }
    spec_path.to_string()
}

fn strip_prefix_with_canonical_fallback(path: &Path, prefix: &Path) -> Option<PathBuf> {
    if let Ok(relative) = path.strip_prefix(prefix) {
        return Some(relative.to_path_buf());
    }
    let canonical_path = fs::canonicalize(path).ok()?;
    let canonical_prefix = fs::canonicalize(prefix).ok()?;
    canonical_path
        .strip_prefix(canonical_prefix)
        .ok()
        .map(Path::to_path_buf)
}

fn relative_path_to_forward_slashes(path: &Path) -> String {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

pub(crate) fn schema_contract_for_profile(
    profile: InternalProfile,
) -> Result<(&'static str, &'static str), String> {
    match profile {
        InternalProfile::Cat => Ok((EXPECTED_CAT_SCHEMA_ROOT_TAG, CAT_SCHEMA_EPOCH)),
        InternalProfile::Ref => Ok((EXPECTED_REF_SCHEMA_ROOT_TAG, REF_SCHEMA_EPOCH)),
    }
}

pub(crate) fn output_typed_module_path_for_target(
    category: u8,
    profile: InternalProfile,
    edition_major: u8,
    edition_minor: u8,
) -> String {
    format!(
        "{OUTPUT_TYPED_ROOT_PATH}/cat{category:03}/{}/v{edition_major}_{edition_minor}/mod.rs",
        profile.as_str()
    )
}

pub(crate) fn resolve_workspace_root_path_from_spec_source_path(
    spec_source_path: &Path,
) -> Result<PathBuf, String> {
    let specs_dir = fs::canonicalize(spec_source_path)
        .ok()
        .and_then(|path| specs_dir_in_spec_source_path_ancestors(path.as_path()))
        .or_else(|| specs_dir_in_spec_source_path_ancestors(spec_source_path));
    let Some(specs_dir) = specs_dir else {
        return Err(format!(
            "failed to locate workspace root from spec source path `{}`: expected `{SPECS_DIR}` in this path or one of its ancestors",
            spec_source_path.display()
        ));
    };
    Ok(specs_dir
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from(".")))
}

fn specs_dir_in_spec_source_path_ancestors(spec_source_path: &Path) -> Option<PathBuf> {
    let parent = spec_source_path.parent()?;
    for ancestor in parent.ancestors() {
        if ancestor.file_name().is_some_and(|name| name == SPECS_DIR) && ancestor.is_dir() {
            return Some(ancestor.to_path_buf());
        }
    }
    None
}

pub(crate) fn resolve_workspace_root_path_from_dir(cwd: &Path) -> Result<PathBuf, String> {
    Ok(resolve_specs_dir_path_from_dir(cwd)?
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from(".")))
}

fn resolve_specs_dir_path_from_dir(cwd: &Path) -> Result<PathBuf, String> {
    if let Some(specs_dir) = specs_dir_in_ancestors(cwd) {
        return Ok(specs_dir);
    }
    let fallback_specs_dir = fallback_workspace_root().join(SPECS_DIR);
    if fallback_specs_dir.is_dir() {
        return Ok(fallback_specs_dir);
    }
    let detail = if cwd.is_dir() {
        format!("expected `{SPECS_DIR}` in this directory or one of its ancestors")
    } else {
        "cwd is not an existing directory".to_string()
    };
    Err(workspace_root_resolution_error(cwd, detail.as_str()))
}

fn specs_dir_in_ancestors(cwd: &Path) -> Option<PathBuf> {
    if !cwd.is_dir() {
        return None;
    }
    for ancestor in cwd.ancestors() {
        let candidate = ancestor.join(SPECS_DIR);
        if candidate.is_dir() {
            return Some(candidate);
        }
    }
    None
}

fn fallback_workspace_root() -> PathBuf {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    fs::canonicalize(&path).unwrap_or(path)
}

fn current_dir_or_dot() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn workspace_root_resolution_error(cwd: &Path, detail: &str) -> String {
    format!(
        "failed to locate workspace root from `{}`: {detail}",
        cwd.display()
    )
}

fn parse_spec_file_name(file_name: &str) -> Result<Option<(u8, InternalProfile, u8, u8)>, String> {
    let stem = if let Some(stem) = file_name.strip_suffix(".ast.json") {
        stem
    } else if let Some(stem) = file_name.strip_suffix(".definition.json") {
        stem
    } else {
        return Ok(None);
    };

    let parts = stem.split('-').collect::<Vec<_>>();
    if parts.len() != 2 && parts.len() != 3 {
        return Ok(None);
    }
    let category = parse_category_part(parts[0])?;
    let (profile, edition_part) = if parts.len() == 2 {
        (InternalProfile::Cat, parts[1])
    } else {
        let Ok(profile) = InternalProfile::parse(parts[1]) else {
            return Ok(None);
        };
        (profile, parts[2])
    };
    let (edition_major, edition_minor) = parse_edition_part(edition_part)?;
    Ok(Some((category, profile, edition_major, edition_minor)))
}

fn parse_category_part(raw: &str) -> Result<u8, String> {
    let digits = raw
        .strip_prefix("cat")
        .ok_or_else(|| format!("invalid category token `{raw}` in discovered spec file name"))?;
    let parsed = digits
        .parse::<u16>()
        .map_err(|_| format!("invalid category digits `{digits}` in discovered spec file name"))?;
    u8::try_from(parsed)
        .map_err(|_| format!("category `{parsed}` out of supported u8 range in discovered spec"))
}

fn parse_edition_part(raw: &str) -> Result<(u8, u8), String> {
    parse_discovered_edition(raw)
}

fn output_module_path_for_target(
    category: u8,
    profile: InternalProfile,
    edition_major: u8,
    edition_minor: u8,
) -> String {
    format!(
        "crates/rusterix-generated/src/cat{category:03}/{}/v{edition_major}_{edition_minor}/mod.rs",
        profile.as_str()
    )
}
