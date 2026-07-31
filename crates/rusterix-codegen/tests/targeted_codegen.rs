#[allow(dead_code)]
mod support;

use rusterix_codegen::run_in_dir;
use serde_json::json;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use support::fixtures::{
    cat_single_item_fixture_spec, cat_two_item_fixture_spec, ref_single_item_fixture_spec,
};

const CAT_SPEC_PATH: &str = "specs/cat048-1.32.definition.json";
const CAT_AST_SPEC_PATH: &str = "specs/cat048-1.32.ast.json";
const REF_SPEC_PATH: &str = "specs/cat048-ref-1.13.definition.json";
const REF_AST_SPEC_PATH: &str = "specs/cat048-ref-1.13.ast.json";
const REAL_CAT048_V1_27_SPEC_PATH: &str = "specs/cat048-cat-1.27.ast.json";
const REAL_CAT048_V1_28_SPEC_PATH: &str = "specs/cat048-cat-1.28.ast.json";
const UNRELATED_CAT_AST_SPEC_PATH: &str = "specs/cat062-cat-1.21.ast.json";
const UNRELATED_CAT_SPEC_PATH: &str = "specs/cat062-1.21.definition.json";
const CAT_PROFILE_MOD_PATH: &str = "crates/rusterix-generated/src/cat048/cat/mod.rs";
const CAT_MODULE_PATH: &str = "crates/rusterix-generated/src/cat048/cat/v1_32/mod.rs";
const REAL_CAT048_V1_27_MODULE_PATH: &str = "crates/rusterix-generated/src/cat048/cat/v1_27/mod.rs";
const REAL_CAT048_V1_28_MODULE_PATH: &str = "crates/rusterix-generated/src/cat048/cat/v1_28/mod.rs";
const REF_MODULE_PATH: &str = "crates/rusterix-generated/src/cat048/ref/v1_13/mod.rs";
const REGISTRY_PATH: &str = "crates/rusterix-generated/src/registry.rs";
const TYPED_CATEGORY_MOD_PATH: &str = "crates/rusterix-generated/src/typed/cat048/mod.rs";
const TYPED_CAT_PROFILE_MOD_PATH: &str = "crates/rusterix-generated/src/typed/cat048/cat/mod.rs";
const TYPED_CAT_MODULE_PATH: &str = "crates/rusterix-generated/src/typed/cat048/cat/v1_32/mod.rs";
const TYPED_REF_MODULE_PATH: &str = "crates/rusterix-generated/src/typed/cat048/ref/v1_13/mod.rs";
const GENERATED_LIB_PATH: &str = "crates/rusterix-generated/src/lib.rs";
const UNRELATED_CAT_MODULE_PATH: &str = "crates/rusterix-generated/src/cat062/cat/v1_21/mod.rs";
const TYPED_ROOT_MOD_PATH: &str = "crates/rusterix-generated/src/typed/mod.rs";
const TYPED_UNRELATED_CAT_PROFILE_MOD_PATH: &str =
    "crates/rusterix-generated/src/typed/cat062/cat/mod.rs";
const TYPED_UNRELATED_CAT_MODULE_PATH: &str =
    "crates/rusterix-generated/src/typed/cat062/cat/v1_21/mod.rs";
const TYPED_CAT_V1_0_MODULE_PATH: &str =
    "crates/rusterix-generated/src/typed/cat048/cat/v1_0/mod.rs";
const TYPED_CAT_V1_1_MODULE_PATH: &str =
    "crates/rusterix-generated/src/typed/cat048/cat/v1_1/mod.rs";

struct TempWorkspace {
    root: PathBuf,
}

impl TempWorkspace {
    fn new(prefix: &str) -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};

        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("current time should be after epoch")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("{prefix}-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&root).expect("temporary workspace root should be creatable");
        Self { root }
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn write_json(path: &Path, value: &serde_json::Value) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("json parent directory should be creatable");
    }
    let bytes = serde_json::to_vec(value).expect("json fixture should serialize");
    fs::write(path, bytes).expect("json fixture should be writable");
}

fn copy_repo_file_into_workspace(root: &Path, rel_path: &str) {
    let src = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel_path);
    let dst = root.join(rel_path);
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent).expect("copied fixture parent should be creatable");
    }
    fs::copy(&src, &dst).unwrap_or_else(|err| {
        panic!(
            "repo fixture copy should succeed from {} to {}: {err}",
            src.display(),
            dst.display()
        )
    });
}

fn write_default_cat_ref_specs(root: &Path) {
    write_json(
        &root.join(CAT_SPEC_PATH),
        &cat_single_item_fixture_spec("cat"),
    );
    write_json(
        &root.join(REF_SPEC_PATH),
        &ref_single_item_fixture_spec("ref"),
    );
}

fn write_nested_cat_ref_specs(root: &Path) {
    let mut cat_spec = cat_two_item_fixture_spec();
    cat_spec["contents"]["uap"]["contents"][1]["contents"] = json!("RE");
    cat_spec["contents"]["catalogue"][1]["name"] = json!("RE");
    write_json(&root.join(CAT_SPEC_PATH), &cat_spec);
    write_json(
        &root.join(REF_SPEC_PATH),
        &ref_single_item_fixture_spec("ref"),
    );
}

fn write_typed_alias_overrides(root: &Path, text: &str) {
    let path = root.join("specs/typed_alias_overrides.toml");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("override parent directory should be creatable");
    }
    fs::write(path, text).expect("typed alias overrides should be writable");
}

fn cat_single_item_fixture_spec_with_edition(major: u8, minor: u8) -> serde_json::Value {
    cat_single_item_fixture_spec_with_identity(48, major, minor)
}

fn cat_single_item_fixture_spec_with_identity(
    category: u8,
    major: u8,
    minor: u8,
) -> serde_json::Value {
    let mut spec = cat_single_item_fixture_spec("cat");
    spec["contents"]["category"] = json!(category);
    spec["contents"]["edition"]["major"] = json!(major);
    spec["contents"]["edition"]["minor"] = json!(minor);
    spec
}

fn divergent_cat_single_item_fixture_spec_with_identity(
    category: u8,
    major: u8,
    minor: u8,
) -> serde_json::Value {
    let mut spec = cat_single_item_fixture_spec_with_identity(category, major, minor);
    spec["contents"]["uap"]["contents"][0]["contents"] = json!("020");
    spec["contents"]["catalogue"][0]["name"] = json!("020");
    spec["contents"]["catalogue"][0]["rule"]["contents"]["contents"]["bitSize"] = json!(16);
    spec
}

#[test]
fn targeted_cat_codegen_renders_requested_target_and_sibling_ref_targets() {
    let workspace = TempWorkspace::new("rusterix-codegen-targeted");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    write_nested_cat_ref_specs(&workspace.root);

    let args = vec![
        "--spec".to_string(),
        CAT_SPEC_PATH.to_string(),
        "--category".to_string(),
        "48".to_string(),
        "--edition".to_string(),
        "1.32".to_string(),
        "--profile".to_string(),
        "cat".to_string(),
    ];
    run_in_dir(args.into_iter(), &workspace.root)
        .expect("CAT invocation should regenerate requested target");

    assert!(
        workspace.root.join(CAT_MODULE_PATH).is_file(),
        "CAT module should be generated"
    );
    assert!(
        workspace.root.join(REF_MODULE_PATH).is_file(),
        "sibling REF module should be generated for targeted CAT runs"
    );
    assert!(
        workspace.root.join(TYPED_REF_MODULE_PATH).is_file(),
        "typed sibling REF module should be generated for targeted CAT runs"
    );
    assert!(
        workspace.root.join(REGISTRY_PATH).is_file(),
        "registry should be generated"
    );

    let typed_category_mod = fs::read_to_string(workspace.root.join(TYPED_CATEGORY_MOD_PATH))
        .expect("typed category module should be readable");
    assert!(
        typed_category_mod.contains("pub mod r#ref;"),
        "typed category module should export sibling REF modules"
    );

    let typed_cat = fs::read_to_string(workspace.root.join(TYPED_CAT_MODULE_PATH))
        .expect("typed CAT module should be readable");
    assert!(typed_cat.contains("crate::typed::cat048::r#ref::v1_13::spec::TypedRecordBuilder"));

    let registry = fs::read_to_string(workspace.root.join(REGISTRY_PATH))
        .expect("registry should be readable");
    assert!(registry.contains("profile: ProfileId::Cat"));
    assert!(registry.contains("profile: ProfileId::Ref"));
    assert!(registry.contains("trigger_frn: 2"));
}

#[test]
fn targeted_codegen_from_non_root_cwd_writes_outputs_under_workspace_root() {
    let workspace = TempWorkspace::new("rusterix-codegen-targeted-non-root-absolute");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    write_default_cat_ref_specs(&workspace.root);

    let non_root_cwd = workspace.root.join("tools/codegen");
    fs::create_dir_all(&non_root_cwd).expect("non-root working directory should be creatable");

    let absolute_spec_path = workspace.root.join(CAT_SPEC_PATH);
    let absolute_spec_path = absolute_spec_path.to_string_lossy().into_owned();

    let args = vec![
        "--spec".to_string(),
        absolute_spec_path,
        "--category".to_string(),
        "48".to_string(),
        "--edition".to_string(),
        "1.32".to_string(),
        "--profile".to_string(),
        "cat".to_string(),
    ];
    run_in_dir(args.into_iter(), &non_root_cwd)
        .expect("absolute-spec invocation should write under workspace root");

    assert!(
        workspace.root.join(CAT_MODULE_PATH).is_file(),
        "CAT module should be generated under workspace root"
    );
    assert!(
        workspace.root.join(TYPED_CAT_MODULE_PATH).is_file(),
        "typed CAT module should be generated under workspace root"
    );
    assert!(
        workspace.root.join(REGISTRY_PATH).is_file(),
        "registry should be generated under workspace root"
    );
    assert!(
        !non_root_cwd.join(CAT_MODULE_PATH).exists(),
        "CAT module should not be generated under non-root cwd"
    );
    assert!(
        !non_root_cwd.join(TYPED_CAT_MODULE_PATH).exists(),
        "typed CAT module should not be generated under non-root cwd"
    );
    assert!(
        !non_root_cwd.join(REGISTRY_PATH).exists(),
        "registry should not be generated under non-root cwd"
    );
}

#[test]
fn targeted_codegen_from_non_root_cwd_accepts_parent_relative_spec_path() {
    let workspace = TempWorkspace::new("rusterix-codegen-targeted-non-root-relative-parent");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    write_default_cat_ref_specs(&workspace.root);

    let non_root_cwd = workspace.root.join("tools/codegen");
    fs::create_dir_all(&non_root_cwd).expect("non-root working directory should be creatable");

    let args = vec![
        "--spec".to_string(),
        "../../specs/cat048-1.32.definition.json".to_string(),
        "--category".to_string(),
        "48".to_string(),
        "--edition".to_string(),
        "1.32".to_string(),
        "--profile".to_string(),
        "cat".to_string(),
    ];
    run_in_dir(args.into_iter(), &non_root_cwd)
        .expect("parent-relative spec invocation should succeed from non-root cwd");

    assert!(
        workspace.root.join(CAT_MODULE_PATH).is_file(),
        "CAT module should be generated under workspace root"
    );
    assert!(
        workspace.root.join(TYPED_CAT_MODULE_PATH).is_file(),
        "typed CAT module should be generated under workspace root"
    );
    assert!(
        workspace.root.join(REGISTRY_PATH).is_file(),
        "registry should be generated under workspace root"
    );
    assert!(
        !non_root_cwd.join(CAT_MODULE_PATH).exists(),
        "CAT module should not be generated under non-root cwd"
    );
    assert!(
        !non_root_cwd.join(TYPED_CAT_MODULE_PATH).exists(),
        "typed CAT module should not be generated under non-root cwd"
    );
    assert!(
        !non_root_cwd.join(REGISTRY_PATH).exists(),
        "registry should not be generated under non-root cwd"
    );
}

#[test]
fn targeted_codegen_absolute_spec_uses_spec_workspace_not_caller_workspace() {
    let source_workspace =
        TempWorkspace::new("rusterix-codegen-targeted-absolute-source-workspace");
    fs::create_dir_all(source_workspace.root.join("crates/rusterix-generated/src"))
        .expect("source generated output root should be creatable");
    write_default_cat_ref_specs(&source_workspace.root);

    let caller_workspace =
        TempWorkspace::new("rusterix-codegen-targeted-absolute-caller-workspace");
    fs::create_dir_all(caller_workspace.root.join("crates/rusterix-generated/src"))
        .expect("caller generated output root should be creatable");
    write_default_cat_ref_specs(&caller_workspace.root);
    write_typed_alias_overrides(
        &caller_workspace.root,
        r#"[[rule]]
match = { profile = "cat", category = 7, frn = 1, item = "010" }
suppress_item_alias = true
suppress_frn_alias = true
"#,
    );

    let caller_cwd = caller_workspace.root.join("tools/codegen");
    fs::create_dir_all(&caller_cwd).expect("caller working directory should be creatable");

    let absolute_spec_path = source_workspace.root.join(CAT_SPEC_PATH);
    let absolute_spec_path = absolute_spec_path.to_string_lossy().into_owned();

    let args = vec![
        "--spec".to_string(),
        absolute_spec_path.clone(),
        "--category".to_string(),
        "48".to_string(),
        "--edition".to_string(),
        "1.32".to_string(),
        "--profile".to_string(),
        "cat".to_string(),
    ];
    run_in_dir(args.into_iter(), &caller_cwd)
        .expect("absolute-spec invocation should use the spec workspace");

    assert!(
        source_workspace.root.join(CAT_MODULE_PATH).is_file(),
        "CAT module should be generated under the spec workspace"
    );
    assert!(
        source_workspace.root.join(TYPED_CAT_MODULE_PATH).is_file(),
        "typed CAT module should be generated under the spec workspace"
    );
    assert!(
        source_workspace.root.join(REGISTRY_PATH).is_file(),
        "registry should be generated under the spec workspace"
    );
    assert!(
        !caller_workspace.root.join(CAT_MODULE_PATH).exists(),
        "CAT module should not be generated under the caller workspace"
    );
    assert!(
        !caller_workspace.root.join(TYPED_CAT_MODULE_PATH).exists(),
        "typed CAT module should not be generated under the caller workspace"
    );
    assert!(
        !caller_workspace.root.join(REGISTRY_PATH).exists(),
        "registry should not be generated under the caller workspace"
    );

    let generated_module = fs::read_to_string(source_workspace.root.join(CAT_MODULE_PATH))
        .expect("generated CAT module should be readable");
    assert!(
        generated_module
            .contains(r#"pub const SPEC_PATH: &str = "specs/cat048-1.32.definition.json";"#),
        "generated CAT module should keep a workspace-relative spec path"
    );
    assert!(
        !generated_module.contains(absolute_spec_path.as_str()),
        "generated CAT module should not embed the absolute requested spec path"
    );

    let typed_module = fs::read_to_string(source_workspace.root.join(TYPED_CAT_MODULE_PATH))
        .expect("generated typed CAT module should be readable");
    assert!(
        typed_module.contains("// source: specs/cat048-1.32.definition.json"),
        "generated typed CAT module should keep a workspace-relative source comment"
    );
    assert!(
        !typed_module.contains(absolute_spec_path.as_str()),
        "generated typed CAT module should not embed the absolute requested spec path"
    );

    let registry = fs::read_to_string(source_workspace.root.join(REGISTRY_PATH))
        .expect("generated registry should be readable");
    assert!(
        registry.contains("specs/cat048-1.32.definition.json;schema="),
        "generated registry should keep a workspace-relative source reference"
    );
    assert!(
        !registry.contains(absolute_spec_path.as_str()),
        "generated registry should not embed the absolute requested spec path"
    );
}

#[cfg(unix)]
#[test]
fn targeted_codegen_symlinked_absolute_spec_uses_canonical_spec_workspace() {
    let source_workspace =
        TempWorkspace::new("rusterix-codegen-targeted-symlinked-source-workspace");
    fs::create_dir_all(source_workspace.root.join("crates/rusterix-generated/src"))
        .expect("source generated output root should be creatable");
    write_default_cat_ref_specs(&source_workspace.root);

    let caller_workspace =
        TempWorkspace::new("rusterix-codegen-targeted-symlinked-caller-workspace");
    fs::create_dir_all(caller_workspace.root.join("crates/rusterix-generated/src"))
        .expect("caller generated output root should be creatable");

    let symlink_workspace =
        TempWorkspace::new("rusterix-codegen-targeted-symlinked-link-workspace");
    let symlinked_spec_path = symlink_workspace.root.join("cat048-1.32.definition.json");
    symlink(
        source_workspace.root.join(CAT_SPEC_PATH),
        &symlinked_spec_path,
    )
    .expect("symlinked spec path should be creatable");

    let caller_cwd = caller_workspace.root.join("tools/codegen");
    fs::create_dir_all(&caller_cwd).expect("caller working directory should be creatable");

    let args = vec![
        "--spec".to_string(),
        symlinked_spec_path.to_string_lossy().into_owned(),
        "--category".to_string(),
        "48".to_string(),
        "--edition".to_string(),
        "1.32".to_string(),
        "--profile".to_string(),
        "cat".to_string(),
    ];
    run_in_dir(args.into_iter(), &caller_cwd)
        .expect("symlinked absolute-spec invocation should use the canonical spec workspace");

    assert!(
        source_workspace.root.join(CAT_MODULE_PATH).is_file(),
        "CAT module should be generated under the canonical spec workspace"
    );
    assert!(
        source_workspace.root.join(TYPED_CAT_MODULE_PATH).is_file(),
        "typed CAT module should be generated under the canonical spec workspace"
    );
    assert!(
        source_workspace.root.join(REGISTRY_PATH).is_file(),
        "registry should be generated under the canonical spec workspace"
    );
    assert!(
        !caller_workspace.root.join(CAT_MODULE_PATH).exists(),
        "CAT module should not be generated under the caller workspace"
    );
    assert!(
        !caller_workspace.root.join(TYPED_CAT_MODULE_PATH).exists(),
        "typed CAT module should not be generated under the caller workspace"
    );
    assert!(
        !caller_workspace.root.join(REGISTRY_PATH).exists(),
        "registry should not be generated under the caller workspace"
    );
}

#[cfg(unix)]
#[test]
fn targeted_codegen_symlinked_spec_inside_foreign_specs_dir_uses_canonical_workspace() {
    let source_workspace =
        TempWorkspace::new("rusterix-codegen-targeted-symlinked-foreign-specs-source-workspace");
    fs::create_dir_all(source_workspace.root.join("crates/rusterix-generated/src"))
        .expect("source generated output root should be creatable");
    write_default_cat_ref_specs(&source_workspace.root);

    let caller_workspace =
        TempWorkspace::new("rusterix-codegen-targeted-symlinked-foreign-specs-caller-workspace");
    let caller_cwd = caller_workspace.root.join("tools/codegen");
    fs::create_dir_all(&caller_cwd).expect("caller working directory should be creatable");

    let link_workspace =
        TempWorkspace::new("rusterix-codegen-targeted-symlinked-foreign-specs-link-workspace");
    fs::create_dir_all(link_workspace.root.join("crates/rusterix-generated/src"))
        .expect("link generated output root should be creatable");
    fs::create_dir_all(link_workspace.root.join("specs"))
        .expect("link specs directory should be creatable");
    let symlinked_spec_path = link_workspace.root.join(CAT_SPEC_PATH);
    symlink(
        source_workspace.root.join(CAT_SPEC_PATH),
        &symlinked_spec_path,
    )
    .expect("symlinked spec path should be creatable");

    let args = vec![
        "--spec".to_string(),
        symlinked_spec_path.to_string_lossy().into_owned(),
        "--category".to_string(),
        "48".to_string(),
        "--edition".to_string(),
        "1.32".to_string(),
        "--profile".to_string(),
        "cat".to_string(),
    ];
    run_in_dir(args.into_iter(), &caller_cwd).expect(
        "symlinked spec under a foreign specs directory should use the canonical workspace",
    );

    assert!(
        source_workspace.root.join(CAT_MODULE_PATH).is_file(),
        "CAT module should be generated under the canonical spec workspace"
    );
    assert!(
        source_workspace.root.join(REF_MODULE_PATH).is_file(),
        "REF sibling module should be discovered from the canonical spec workspace"
    );
    assert!(
        source_workspace.root.join(TYPED_REF_MODULE_PATH).is_file(),
        "typed REF sibling module should be discovered from the canonical spec workspace"
    );
    assert!(
        source_workspace.root.join(REGISTRY_PATH).is_file(),
        "registry should be generated under the canonical spec workspace"
    );
    assert!(
        !link_workspace.root.join(CAT_MODULE_PATH).exists(),
        "CAT module should not be generated under the link workspace"
    );
    assert!(
        !link_workspace.root.join(REF_MODULE_PATH).exists(),
        "REF sibling module should not be generated under the link workspace"
    );
    assert!(
        !link_workspace.root.join(TYPED_REF_MODULE_PATH).exists(),
        "typed REF sibling module should not be generated under the link workspace"
    );
    assert!(
        !link_workspace.root.join(REGISTRY_PATH).exists(),
        "registry should not be generated under the link workspace"
    );
}

#[test]
fn targeted_codegen_ignores_malformed_sibling_specs() {
    let workspace = TempWorkspace::new("rusterix-codegen-targeted-malformed-sibling");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    write_default_cat_ref_specs(&workspace.root);
    fs::write(workspace.root.join("specs/catx-1.0.definition.json"), b"{}")
        .expect("malformed sibling fixture should be writable");

    let args = vec![
        "--spec".to_string(),
        CAT_SPEC_PATH.to_string(),
        "--category".to_string(),
        "48".to_string(),
        "--edition".to_string(),
        "1.32".to_string(),
        "--profile".to_string(),
        "cat".to_string(),
    ];
    run_in_dir(args.into_iter(), &workspace.root)
        .expect("targeted invocation should ignore malformed siblings");

    assert!(
        workspace.root.join(CAT_MODULE_PATH).is_file(),
        "CAT module should be generated"
    );
    assert!(
        workspace.root.join(REF_MODULE_PATH).is_file(),
        "valid sibling REF module should still be generated"
    );
}

#[test]
fn targeted_codegen_rejects_malformed_unrelated_parseable_specs() {
    let workspace = TempWorkspace::new("rusterix-codegen-targeted-malformed-unrelated-parseable");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    write_default_cat_ref_specs(&workspace.root);
    fs::write(
        workspace.root.join(UNRELATED_CAT_SPEC_PATH),
        b"{\"broken\":",
    )
    .expect("malformed unrelated fixture should be writable");

    let err = run_in_dir(
        vec![
            "--spec".to_string(),
            CAT_SPEC_PATH.to_string(),
            "--category".to_string(),
            "48".to_string(),
            "--edition".to_string(),
            "1.32".to_string(),
            "--profile".to_string(),
            "cat".to_string(),
        ]
        .into_iter(),
        &workspace.root,
    )
    .expect_err("targeted invocation should reject malformed unrelated targets");

    let err = err.to_string();
    assert!(err.contains(UNRELATED_CAT_SPEC_PATH));
    assert!(err.contains("failed to parse"));
}

#[test]
fn targeted_codegen_regenerates_module_trees_when_adding_a_new_edition() {
    let workspace = TempWorkspace::new("rusterix-codegen-targeted-new-edition");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    write_json(
        &workspace.root.join("specs/cat048-1.0.definition.json"),
        &cat_single_item_fixture_spec_with_edition(1, 0),
    );
    write_json(
        &workspace.root.join("specs/cat048-1.1.definition.json"),
        &cat_single_item_fixture_spec_with_edition(1, 1),
    );

    run_in_dir(
        vec![
            "--spec".to_string(),
            "specs/cat048-1.0.definition.json".to_string(),
            "--category".to_string(),
            "48".to_string(),
            "--edition".to_string(),
            "1.0".to_string(),
            "--profile".to_string(),
            "cat".to_string(),
        ]
        .into_iter(),
        &workspace.root,
    )
    .expect("first targeted invocation should succeed");

    run_in_dir(
        vec![
            "--spec".to_string(),
            "specs/cat048-1.1.definition.json".to_string(),
            "--category".to_string(),
            "48".to_string(),
            "--edition".to_string(),
            "1.1".to_string(),
            "--profile".to_string(),
            "cat".to_string(),
        ]
        .into_iter(),
        &workspace.root,
    )
    .expect("second targeted invocation should succeed");

    assert!(
        workspace
            .root
            .join("crates/rusterix-generated/src/cat048/cat/v1_1/mod.rs")
            .is_file(),
        "new raw edition module should be generated"
    );
    assert!(
        workspace.root.join(TYPED_CAT_V1_1_MODULE_PATH).is_file(),
        "new typed edition module should be generated"
    );

    let cat_profile_mod = fs::read_to_string(workspace.root.join(CAT_PROFILE_MOD_PATH))
        .expect("raw CAT profile module should be readable");
    assert!(cat_profile_mod.contains("pub mod v1_0;"));
    assert!(cat_profile_mod.contains("pub mod v1_1;"));

    let typed_cat_profile_mod = fs::read_to_string(workspace.root.join(TYPED_CAT_PROFILE_MOD_PATH))
        .expect("typed CAT profile module should be readable");
    assert!(typed_cat_profile_mod.contains("pub mod v1_0;"));
    assert!(typed_cat_profile_mod.contains("pub mod v1_1;"));
}

#[test]
fn targeted_codegen_regenerates_unrelated_discovered_specs() {
    let workspace = TempWorkspace::new("rusterix-codegen-targeted-unrelated-spec");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    write_default_cat_ref_specs(&workspace.root);
    write_json(
        &workspace.root.join(UNRELATED_CAT_SPEC_PATH),
        &cat_single_item_fixture_spec_with_identity(62, 1, 21),
    );

    run_in_dir(
        vec![
            "--spec".to_string(),
            CAT_SPEC_PATH.to_string(),
            "--category".to_string(),
            "48".to_string(),
            "--edition".to_string(),
            "1.32".to_string(),
            "--profile".to_string(),
            "cat".to_string(),
        ]
        .into_iter(),
        &workspace.root,
    )
    .expect("targeted invocation should regenerate every discovered spec");

    assert!(
        workspace.root.join(UNRELATED_CAT_MODULE_PATH).is_file(),
        "unrelated raw module should be generated"
    );
    assert!(
        workspace
            .root
            .join(TYPED_UNRELATED_CAT_MODULE_PATH)
            .is_file(),
        "unrelated typed module should be generated"
    );

    let generated_lib = fs::read_to_string(workspace.root.join(GENERATED_LIB_PATH))
        .expect("generated lib should be readable");
    assert!(generated_lib.contains("pub mod cat062;"));

    let typed_root_mod = fs::read_to_string(workspace.root.join(TYPED_ROOT_MOD_PATH))
        .expect("typed root module should be readable");
    assert!(typed_root_mod.contains("pub mod cat062;"));

    let unrelated_profile_mod = fs::read_to_string(
        workspace
            .root
            .join("crates/rusterix-generated/src/cat062/cat/mod.rs"),
    )
    .expect("unrelated raw profile module should be readable");
    assert!(unrelated_profile_mod.contains("pub mod v1_21;"));

    let typed_unrelated_profile_mod =
        fs::read_to_string(workspace.root.join(TYPED_UNRELATED_CAT_PROFILE_MOD_PATH))
            .expect("unrelated typed profile module should be readable");
    assert!(typed_unrelated_profile_mod.contains("pub mod v1_21;"));

    let registry = fs::read_to_string(workspace.root.join(REGISTRY_PATH))
        .expect("registry should be readable");
    assert!(registry.contains("specs/cat062-1.21.definition.json;schema="));
}

#[test]
fn targeted_codegen_prefers_requested_spec_when_ast_and_definition_variants_coexist() {
    let workspace = TempWorkspace::new("rusterix-codegen-targeted-duplicate-variants");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    write_json(
        &workspace.root.join(CAT_SPEC_PATH),
        &cat_single_item_fixture_spec("definition"),
    );
    write_json(
        &workspace.root.join(CAT_AST_SPEC_PATH),
        &cat_single_item_fixture_spec("ast"),
    );
    write_json(
        &workspace.root.join(REF_SPEC_PATH),
        &ref_single_item_fixture_spec("ref"),
    );

    run_in_dir(
        vec![
            "--spec".to_string(),
            CAT_AST_SPEC_PATH.to_string(),
            "--category".to_string(),
            "48".to_string(),
            "--edition".to_string(),
            "1.32".to_string(),
            "--profile".to_string(),
            "cat".to_string(),
        ]
        .into_iter(),
        &workspace.root,
    )
    .expect("targeted invocation should prefer the requested spec variant");

    let generated_module = fs::read_to_string(workspace.root.join(CAT_MODULE_PATH))
        .expect("generated CAT module should be readable");
    assert!(
        generated_module.contains(r#"pub const SPEC_PATH: &str = "specs/cat048-1.32.ast.json";"#),
        "generated CAT module should record the requested AST spec as its source"
    );
    assert!(
        !generated_module
            .contains(r#"pub const SPEC_PATH: &str = "specs/cat048-1.32.definition.json";"#),
        "generated CAT module should not switch to the sibling definition spec"
    );
    assert!(
        workspace.root.join(REF_MODULE_PATH).is_file(),
        "sibling REF module should still be generated"
    );
}

#[test]
fn targeted_codegen_prefers_definition_for_equivalent_explicit_profile_sibling_variants() {
    let workspace =
        TempWorkspace::new("rusterix-codegen-targeted-equivalent-explicit-profile-variants");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    write_default_cat_ref_specs(&workspace.root);
    write_json(
        &workspace.root.join(REF_AST_SPEC_PATH),
        &ref_single_item_fixture_spec("ref"),
    );

    run_in_dir(
        vec![
            "--spec".to_string(),
            CAT_SPEC_PATH.to_string(),
            "--category".to_string(),
            "48".to_string(),
            "--edition".to_string(),
            "1.32".to_string(),
            "--profile".to_string(),
            "cat".to_string(),
        ]
        .into_iter(),
        &workspace.root,
    )
    .expect("targeted invocation should canonicalize sibling REF variants to definition");

    let generated_module = fs::read_to_string(workspace.root.join(REF_MODULE_PATH))
        .expect("generated REF module should be readable");
    assert!(
        generated_module
            .contains(r#"pub const SPEC_PATH: &str = "specs/cat048-ref-1.13.definition.json";"#),
        "generated REF module should keep the definition variant as canonical"
    );
    assert!(
        !generated_module
            .contains(r#"pub const SPEC_PATH: &str = "specs/cat048-ref-1.13.ast.json";"#),
        "generated REF module should not switch to the sibling AST spec"
    );

    let typed_module = fs::read_to_string(workspace.root.join(TYPED_REF_MODULE_PATH))
        .expect("generated typed REF module should be readable");
    assert!(
        typed_module.contains("// source: specs/cat048-ref-1.13.definition.json"),
        "generated typed REF module should keep the definition source comment"
    );
    assert!(
        !typed_module.contains("// source: specs/cat048-ref-1.13.ast.json"),
        "generated typed REF module should not switch to the sibling AST source comment"
    );

    let registry = fs::read_to_string(workspace.root.join(REGISTRY_PATH))
        .expect("generated registry should be readable");
    assert!(
        registry.contains("specs/cat048-ref-1.13.definition.json;schema="),
        "generated registry should keep the definition source reference"
    );
    assert!(
        !registry.contains("specs/cat048-ref-1.13.ast.json;schema="),
        "generated registry should not switch to the sibling AST source reference"
    );
}

#[test]
fn targeted_codegen_dedupes_equivalent_unrelated_duplicate_spec_variants() {
    let workspace = TempWorkspace::new("rusterix-codegen-targeted-unrelated-duplicate-variants");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    write_default_cat_ref_specs(&workspace.root);
    write_json(
        &workspace.root.join(UNRELATED_CAT_SPEC_PATH),
        &cat_single_item_fixture_spec_with_identity(62, 1, 21),
    );
    write_json(
        &workspace.root.join(UNRELATED_CAT_AST_SPEC_PATH),
        &cat_single_item_fixture_spec_with_identity(62, 1, 21),
    );

    run_in_dir(
        vec![
            "--spec".to_string(),
            CAT_SPEC_PATH.to_string(),
            "--category".to_string(),
            "48".to_string(),
            "--edition".to_string(),
            "1.32".to_string(),
            "--profile".to_string(),
            "cat".to_string(),
        ]
        .into_iter(),
        &workspace.root,
    )
    .expect("targeted invocation should dedupe equivalent unrelated duplicate variants");

    assert!(
        workspace.root.join(UNRELATED_CAT_MODULE_PATH).is_file(),
        "unrelated raw module should still be generated"
    );
    assert!(
        workspace
            .root
            .join(TYPED_UNRELATED_CAT_MODULE_PATH)
            .is_file(),
        "unrelated typed module should still be generated"
    );

    let generated_module = fs::read_to_string(workspace.root.join(UNRELATED_CAT_MODULE_PATH))
        .expect("unrelated raw module should be readable");
    assert!(
        generated_module
            .contains(r#"pub const SPEC_PATH: &str = "specs/cat062-1.21.definition.json";"#),
        "equivalent duplicate variants should resolve to the canonical unrelated spec path"
    );
}

#[test]
fn targeted_codegen_rejects_divergent_unrelated_duplicate_spec_variants() {
    let workspace = TempWorkspace::new("rusterix-codegen-targeted-divergent-unrelated-duplicates");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    write_default_cat_ref_specs(&workspace.root);
    write_json(
        &workspace.root.join(UNRELATED_CAT_SPEC_PATH),
        &cat_single_item_fixture_spec_with_identity(62, 1, 21),
    );
    write_json(
        &workspace.root.join(UNRELATED_CAT_AST_SPEC_PATH),
        &divergent_cat_single_item_fixture_spec_with_identity(62, 1, 21),
    );

    let err = run_in_dir(
        vec![
            "--spec".to_string(),
            CAT_SPEC_PATH.to_string(),
            "--category".to_string(),
            "48".to_string(),
            "--edition".to_string(),
            "1.32".to_string(),
            "--profile".to_string(),
            "cat".to_string(),
        ]
        .into_iter(),
        &workspace.root,
    )
    .expect_err("targeted invocation should reject divergent unrelated duplicate variants");

    let err = err.to_string();
    assert!(err.contains("duplicate generation target key cat=62.1.21 profile=cat"));
    assert!(err.contains(UNRELATED_CAT_SPEC_PATH));
    assert!(err.contains(UNRELATED_CAT_AST_SPEC_PATH));
}

#[test]
fn codegen_all_categories_regenerates_all_discovered_targets() {
    let workspace = TempWorkspace::new("rusterix-codegen-all-categories");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    write_default_cat_ref_specs(&workspace.root);

    let args = vec!["--all-categories".to_string()];
    run_in_dir(args.into_iter(), &workspace.root)
        .expect("all-categories invocation should regenerate discovered targets");

    assert!(
        workspace.root.join(CAT_MODULE_PATH).is_file(),
        "CAT module should be generated"
    );
    assert!(
        workspace.root.join(REF_MODULE_PATH).is_file(),
        "REF module should be generated"
    );
    assert!(
        workspace.root.join(REGISTRY_PATH).is_file(),
        "registry should be generated"
    );

    let registry = fs::read_to_string(workspace.root.join(REGISTRY_PATH))
        .expect("registry should be readable");
    assert!(registry.contains("profile: ProfileId::Cat"));
    assert!(registry.contains("profile: ProfileId::Ref"));
}

#[test]
fn codegen_all_categories_dedupes_equivalent_duplicate_spec_variants() {
    let workspace = TempWorkspace::new("rusterix-codegen-all-categories-duplicate-variants");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    write_default_cat_ref_specs(&workspace.root);
    write_json(
        &workspace.root.join(UNRELATED_CAT_SPEC_PATH),
        &cat_single_item_fixture_spec_with_identity(62, 1, 21),
    );
    write_json(
        &workspace.root.join(UNRELATED_CAT_AST_SPEC_PATH),
        &cat_single_item_fixture_spec_with_identity(62, 1, 21),
    );

    run_in_dir(
        vec!["--all-categories".to_string()].into_iter(),
        &workspace.root,
    )
    .expect("all-categories invocation should dedupe equivalent duplicate variants");

    let generated_module = fs::read_to_string(workspace.root.join(UNRELATED_CAT_MODULE_PATH))
        .expect("unrelated raw module should be readable");
    assert!(
        generated_module
            .contains(r#"pub const SPEC_PATH: &str = "specs/cat062-1.21.definition.json";"#),
        "all-categories should resolve equivalent duplicate variants to the canonical spec path"
    );
}

#[test]
fn codegen_all_categories_prefers_definition_for_equivalent_explicit_profile_variants() {
    let workspace =
        TempWorkspace::new("rusterix-codegen-all-categories-explicit-profile-duplicate-variants");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    write_default_cat_ref_specs(&workspace.root);
    write_json(
        &workspace.root.join(REF_AST_SPEC_PATH),
        &ref_single_item_fixture_spec("ref"),
    );

    run_in_dir(
        vec!["--all-categories".to_string()].into_iter(),
        &workspace.root,
    )
    .expect("all-categories invocation should canonicalize explicit-profile duplicates");

    let generated_module = fs::read_to_string(workspace.root.join(REF_MODULE_PATH))
        .expect("generated REF module should be readable");
    assert!(
        generated_module
            .contains(r#"pub const SPEC_PATH: &str = "specs/cat048-ref-1.13.definition.json";"#),
        "all-categories should keep the definition variant as canonical"
    );
    assert!(
        !generated_module
            .contains(r#"pub const SPEC_PATH: &str = "specs/cat048-ref-1.13.ast.json";"#),
        "all-categories should not switch to the sibling AST spec"
    );
}

#[test]
fn codegen_all_categories_dedupes_typed_modules_and_keeps_edition_binding_constants() {
    let workspace = TempWorkspace::new("rusterix-codegen-all-categories-typed-dedupe");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    write_json(
        &workspace.root.join("specs/cat048-1.0.definition.json"),
        &cat_single_item_fixture_spec_with_edition(1, 0),
    );
    write_json(
        &workspace.root.join("specs/cat048-1.1.definition.json"),
        &cat_single_item_fixture_spec_with_edition(1, 1),
    );

    run_in_dir(
        vec!["--all-categories".to_string()].into_iter(),
        &workspace.root,
    )
    .expect("all-categories invocation should dedupe typed modules");

    let canonical = fs::read_to_string(workspace.root.join(TYPED_CAT_V1_0_MODULE_PATH))
        .expect("canonical typed module should be readable");
    let deduped = fs::read_to_string(workspace.root.join(TYPED_CAT_V1_1_MODULE_PATH))
        .expect("deduped typed module should be readable");
    assert!(
        canonical.contains(
            "pub const BINDING: crate::typed::Binding = crate::typed::Binding::cat(48, 1, 0);"
        ),
        "canonical module should expose its own binding constant"
    );
    assert!(
        deduped.contains(
            "pub const BINDING: crate::typed::Binding = crate::typed::Binding::cat(48, 1, 1);"
        ),
        "edition module should expose an edition-specific binding constant"
    );
    assert!(
        deduped.contains("pub use super::super::v1_0::spec::*;"),
        "duplicate edition should re-export the canonical raw spec module"
    );
    assert!(
        !deduped.contains("BINDING,"),
        "deduped re-export list must not shadow local binding constant"
    );
}

#[test]
fn codegen_all_categories_emits_raw_alias_module_for_real_cat048_duplicate_pair() {
    let workspace = TempWorkspace::new("rusterix-codegen-real-cat048-raw-dedupe");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");
    copy_repo_file_into_workspace(&workspace.root, REAL_CAT048_V1_27_SPEC_PATH);
    copy_repo_file_into_workspace(&workspace.root, REAL_CAT048_V1_28_SPEC_PATH);

    run_in_dir(
        vec!["--all-categories".to_string()].into_iter(),
        &workspace.root,
    )
    .expect("all-categories invocation should dedupe the real CAT048 raw duplicate pair");

    let canonical = fs::read_to_string(workspace.root.join(REAL_CAT048_V1_27_MODULE_PATH))
        .expect("canonical raw module should be readable");
    let deduped = fs::read_to_string(workspace.root.join(REAL_CAT048_V1_28_MODULE_PATH))
        .expect("deduped raw module should be readable");

    assert!(
        canonical.contains("pub fn selector_project_element_bits"),
        "canonical raw module should retain selector projection implementation"
    );
    assert!(
        !canonical.contains("crate::typed::cat048::cat::v1_27"),
        "canonical raw selector projection should not depend on typed edition paths"
    );
    assert!(
        !canonical.contains("crate::typed::cat048::cat::v1_28"),
        "canonical raw selector projection should stay independent from sibling typed modules"
    );
    assert!(
        deduped.contains("// deduped alias of module v1_27."),
        "later edition should be emitted as a raw alias module"
    );
    assert!(
        deduped.contains("pub use super::v1_27::{"),
        "deduped raw module should re-export the canonical edition"
    );
}

#[test]
fn codegen_all_categories_rejects_unmatched_typed_alias_rules() {
    let workspace = TempWorkspace::new("rusterix-codegen-all-categories-dead-alias-rule");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");
    write_default_cat_ref_specs(&workspace.root);
    write_typed_alias_overrides(
        &workspace.root,
        r#"[[rule]]
match = { profile = "cat", category = 7, frn = 1, item = "010" }
suppress_item_alias = true
suppress_frn_alias = true
"#,
    );

    let err = run_in_dir(
        vec!["--all-categories".to_string()].into_iter(),
        &workspace.root,
    )
    .expect_err("all-categories invocation should reject unmatched alias rules");
    let err = err.to_string();
    assert!(err.contains("typed alias override rule[0]"));
    assert!(err.contains("no generated target exists in this run"));
}

#[test]
fn targeted_codegen_registry_ignores_unrelated_typed_alias_rules() {
    let baseline = TempWorkspace::new("rusterix-codegen-targeted-alias-baseline");
    fs::create_dir_all(baseline.root.join("crates/rusterix-generated/src"))
        .expect("baseline generated output root should be creatable");
    write_default_cat_ref_specs(&baseline.root);

    let with_unrelated = TempWorkspace::new("rusterix-codegen-targeted-alias-unrelated");
    fs::create_dir_all(with_unrelated.root.join("crates/rusterix-generated/src"))
        .expect("unrelated generated output root should be creatable");
    write_default_cat_ref_specs(&with_unrelated.root);
    write_typed_alias_overrides(
        &with_unrelated.root,
        r#"[[rule]]
match = { profile = "cat", category = 7, frn = 1, item = "010" }
suppress_item_alias = true
suppress_frn_alias = true
"#,
    );

    let args = vec![
        "--spec".to_string(),
        CAT_SPEC_PATH.to_string(),
        "--category".to_string(),
        "48".to_string(),
        "--edition".to_string(),
        "1.32".to_string(),
        "--profile".to_string(),
        "cat".to_string(),
    ];

    run_in_dir(args.clone().into_iter(), &baseline.root)
        .expect("baseline targeted invocation should succeed");
    let baseline_registry =
        fs::read(baseline.root.join(REGISTRY_PATH)).expect("baseline registry should be readable");

    run_in_dir(args.into_iter(), &with_unrelated.root)
        .expect("targeted invocation with unrelated alias rule should succeed");
    let unrelated_registry = fs::read(with_unrelated.root.join(REGISTRY_PATH))
        .expect("registry with unrelated alias rule should be readable");

    assert_eq!(baseline_registry, unrelated_registry);
}

#[test]
fn targeted_codegen_rerun_is_byte_identical_on_disk() {
    let workspace = TempWorkspace::new("rusterix-codegen-targeted-rerun");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");
    write_default_cat_ref_specs(&workspace.root);

    let args = vec![
        "--spec".to_string(),
        CAT_SPEC_PATH.to_string(),
        "--category".to_string(),
        "48".to_string(),
        "--edition".to_string(),
        "1.32".to_string(),
        "--profile".to_string(),
        "cat".to_string(),
    ];

    run_in_dir(args.clone().into_iter(), &workspace.root)
        .expect("first targeted invocation should succeed");
    let first_module = fs::read(workspace.root.join(CAT_MODULE_PATH))
        .expect("first generated CAT module should be readable");
    let first_typed = fs::read(workspace.root.join(TYPED_CAT_MODULE_PATH))
        .expect("first generated typed CAT module should be readable");
    let first_registry =
        fs::read(workspace.root.join(REGISTRY_PATH)).expect("first registry should be readable");

    run_in_dir(args.into_iter(), &workspace.root)
        .expect("second targeted invocation should succeed");
    let second_module = fs::read(workspace.root.join(CAT_MODULE_PATH))
        .expect("second generated CAT module should be readable");
    let second_typed = fs::read(workspace.root.join(TYPED_CAT_MODULE_PATH))
        .expect("second generated typed CAT module should be readable");
    let second_registry =
        fs::read(workspace.root.join(REGISTRY_PATH)).expect("second registry should be readable");

    assert_eq!(first_module, second_module);
    assert_eq!(first_typed, second_typed);
    assert_eq!(first_registry, second_registry);
}

#[test]
fn targeted_codegen_rewrites_registry_after_nested_contract_spec_change() {
    let workspace = TempWorkspace::new("rusterix-codegen-targeted-registry-refresh");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");
    write_default_cat_ref_specs(&workspace.root);

    let args = vec![
        "--spec".to_string(),
        CAT_SPEC_PATH.to_string(),
        "--category".to_string(),
        "48".to_string(),
        "--edition".to_string(),
        "1.32".to_string(),
        "--profile".to_string(),
        "cat".to_string(),
    ];

    run_in_dir(args.clone().into_iter(), &workspace.root)
        .expect("first targeted invocation should succeed");
    let first_registry = fs::read_to_string(workspace.root.join(REGISTRY_PATH))
        .expect("first registry should exist");
    assert!(!first_registry.contains("trigger_frn: 2"));

    write_nested_cat_ref_specs(&workspace.root);

    run_in_dir(args.into_iter(), &workspace.root)
        .expect("second targeted invocation should succeed");
    let second_registry = fs::read_to_string(workspace.root.join(REGISTRY_PATH))
        .expect("second registry should exist");
    let second_typed = fs::read_to_string(workspace.root.join(TYPED_CAT_MODULE_PATH))
        .expect("second typed CAT module should be readable");

    assert_ne!(first_registry, second_registry);
    assert!(second_registry.contains("trigger_frn: 2"));
    assert!(second_registry.contains("profile: ProfileId::Ref"));
    assert!(second_typed.contains("crate::typed::cat048::r#ref::v1_13::spec::TypedRecordBuilder"));
}

/// A selector addresses one element with one index, so a field under two
/// repetitions has no unambiguous element to return.
///
/// This must stay a codegen failure rather than becoming output that quietly
/// projects only the outer repetition's first element. Today the rejection comes
/// from the decode-plan lowering — a repetitive variation has to be fixed-size,
/// and a repetition is not — so the guard in the projection helper registry is
/// the second line of defence, not the one this exercises. The test pins the
/// property, not which layer enforces it.
#[test]
fn codegen_rejects_a_field_nested_under_two_repetitions() {
    let workspace = TempWorkspace::new("rusterix-codegen-nested-repetition");
    fs::create_dir_all(workspace.root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    let mut cat_spec = cat_single_item_fixture_spec("cat");
    // I010 becomes a REP-counted list whose element is itself a REP-counted list.
    cat_spec["contents"]["catalogue"][0]["rule"] = json!({
        "tag": "ContextFree",
        "contents": {
            "tag": "Repetitive",
            "contents": {
                "type": {"tag": "RepetitiveRegular", "contents": {"byteSize": 1}},
                "variation": {
                    "tag": "Repetitive",
                    "contents": {
                        "type": {"tag": "RepetitiveRegular", "contents": {"byteSize": 1}},
                        "variation": {
                            "tag": "Element",
                            "contents": {
                                "bitSize": 8,
                                "rule": {"tag": "ContextFree", "contents": {"tag": "ContentRaw", "contents": []}}
                            }
                        }
                    }
                }
            }
        }
    });
    write_json(&workspace.root.join(CAT_SPEC_PATH), &cat_spec);
    write_json(
        &workspace.root.join(REF_SPEC_PATH),
        &ref_single_item_fixture_spec("ref"),
    );

    let err = run_in_dir(
        vec!["--all-categories".to_string()].into_iter(),
        &workspace.root,
    )
    .expect_err("codegen should reject a doubly-nested repetition")
    .to_string();
    assert!(
        err.contains("repetitive variation must be fixed-size")
            || err.contains("nests 2 repetitive levels"),
        "error should point at the nested repetition, got: {err}"
    );
}
