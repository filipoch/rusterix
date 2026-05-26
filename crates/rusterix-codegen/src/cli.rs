use crate::SPECS_DIR;
use crate::discovery::{GenerationTarget, target_for_spec_path_in_dir};
use crate::edition::parse_cli_edition;
use crate::model::InternalProfile;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Invocation {
    pub(crate) spec_path: String,
    pub(crate) category: u8,
    pub(crate) edition_major: u8,
    pub(crate) edition_minor: u8,
    pub(crate) profile: InternalProfile,
    pub(crate) upstream_rev: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Command {
    Help,
    Generate {
        invocation: Invocation,
        target: GenerationTarget,
    },
    GenerateAll {
        upstream_rev: Option<String>,
    },
}

pub(crate) fn parse_args<I>(args: I) -> Result<Command, String>
where
    I: Iterator<Item = String>,
{
    let cwd = current_dir_or_dot();
    parse_args_in_dir(args, &cwd)
}

pub(crate) fn parse_args_in_dir<I>(args: I, cwd: &Path) -> Result<Command, String>
where
    I: Iterator<Item = String>,
{
    let argv: Vec<String> = args.collect();
    if argv.is_empty() {
        return Ok(Command::Help);
    }

    if argv.len() == 1 && (argv[0] == "--help" || argv[0] == "-h") {
        return Ok(Command::Help);
    }

    let mut spec_path: Option<String> = None;
    let mut category: Option<u8> = None;
    let mut edition_major: Option<u8> = None;
    let mut edition_minor: Option<u8> = None;
    let mut profile: Option<String> = None;
    let mut upstream_rev: Option<String> = None;
    let mut all_categories = false;

    let mut idx = 0;
    while idx < argv.len() {
        let flag = &argv[idx];
        if flag == "--all-categories" {
            all_categories = true;
            idx += 1;
            continue;
        }

        let value_idx = idx + 1;
        let value = argv.get(value_idx).ok_or_else(|| {
            format!("missing value for `{flag}`. See `rusterix-codegen --help` for usage.")
        })?;

        match flag.as_str() {
            "--spec" => spec_path = Some(value.clone()),
            "--category" => {
                let parsed = value
                    .parse::<u8>()
                    .map_err(|_| format!("invalid category `{value}`: expected integer 0..255"))?;
                category = Some(parsed);
            }
            "--edition" => {
                let (major, minor) = parse_cli_edition(value)?;
                edition_major = Some(major);
                edition_minor = Some(minor);
            }
            "--profile" => profile = Some(value.clone()),
            "--upstream-rev" => upstream_rev = Some(value.clone()),
            _ => {
                return Err(format!(
                    "unsupported argument `{flag}`. See `rusterix-codegen --help` for usage."
                ));
            }
        }

        idx += 2;
    }

    if all_categories {
        if spec_path.is_some() || category.is_some() || edition_major.is_some() || profile.is_some()
        {
            return Err(
                "`--all-categories` cannot be combined with --spec/--category/--edition/--profile"
                    .to_string(),
            );
        }
        return Ok(Command::GenerateAll { upstream_rev });
    }

    let invocation = Invocation {
        spec_path: spec_path.ok_or_else(|| "missing required `--spec` argument".to_string())?,
        category: category.ok_or_else(|| "missing required `--category` argument".to_string())?,
        edition_major: edition_major
            .ok_or_else(|| "missing required `--edition` argument".to_string())?,
        edition_minor: edition_minor
            .ok_or_else(|| "missing required `--edition` argument".to_string())?,
        profile: InternalProfile::parse(
            profile
                .ok_or_else(|| "missing required `--profile` argument".to_string())?
                .as_str(),
        )?,
        upstream_rev,
    };

    let target = resolve_codegen_target_in_dir(&invocation, cwd)?;
    Ok(Command::Generate { invocation, target })
}

pub(crate) fn resolve_codegen_target_in_dir(
    invocation: &Invocation,
    cwd: &Path,
) -> Result<GenerationTarget, String> {
    let Some(target) = target_for_spec_path_in_dir(invocation.spec_path.as_str(), cwd)? else {
        return Err(format!(
            "unsupported --spec `{}`; expected a `{SPECS_DIR}/catNNN[-<profile>]-<major>.<minor>.(ast|definition).json` target",
            invocation.spec_path
        ));
    };

    if invocation.category != target.category {
        return Err(format!(
            "unsupported --category `{}` for --spec `{}`; expected `{}`",
            invocation.category, target.spec_path, target.category
        ));
    }

    if invocation.edition_major != target.edition_major
        || invocation.edition_minor != target.edition_minor
    {
        return Err(format!(
            "unsupported --edition `{}.{}` for --spec `{}`; expected `{}.{}`",
            invocation.edition_major,
            invocation.edition_minor,
            target.spec_path,
            target.edition_major,
            target.edition_minor
        ));
    }

    if invocation.profile != target.profile {
        return Err(format!(
            "unsupported --profile `{}` for --spec `{}`; expected `{}`",
            invocation.profile, target.spec_path, target.profile
        ));
    }

    Ok(target)
}

fn current_dir_or_dot() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}
