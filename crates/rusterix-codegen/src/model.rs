use serde_json::Value;
use std::collections::BTreeMap;

use crate::{FRN_MISSING_SENTINEL, FSPEC_DISPATCH_RUN_MAX_ENTRIES};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum InternalProfile {
    Cat,
    Ref,
}

impl InternalProfile {
    pub(crate) fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "cat" => Ok(Self::Cat),
            "ref" => Ok(Self::Ref),
            other => Err(format!(
                "unsupported profile `{other}`; expected `cat` or `ref`"
            )),
        }
    }

    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Cat => "cat",
            Self::Ref => "ref",
        }
    }

    pub(crate) const fn module_ident(self) -> &'static str {
        match self {
            Self::Cat => "cat",
            Self::Ref => "r#ref",
        }
    }

    pub(crate) const fn profile_id_const(self) -> &'static str {
        match self {
            Self::Cat => "ProfileId::Cat",
            Self::Ref => "ProfileId::Ref",
        }
    }

    pub(crate) const fn upper_token(self) -> &'static str {
        match self {
            Self::Cat => "CAT",
            Self::Ref => "REF",
        }
    }
}

impl std::fmt::Display for InternalProfile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

pub(crate) struct CatalogueItem {
    pub(crate) path: String,
    pub(crate) rule: Value,
    pub(crate) title: Option<String>,
    pub(crate) documentation: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LocalField {
    pub(crate) name: String,
    pub(crate) bit_offset: u16,
    pub(crate) bit_len: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuleAnalysis {
    pub(crate) fixed_bits: Option<u32>,
    pub(crate) fields: Vec<LocalField>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IrItem {
    pub(crate) frn: u16,
    pub(crate) item_name: String,
    pub(crate) item_kind_tag: String,
    pub(crate) fixed_size_bytes: u16,
    pub(crate) variable: bool,
    pub(crate) field_offset: u32,
    pub(crate) field_len: u16,
    pub(crate) variable_plan: Option<PlanAstProgram>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IrField {
    pub(crate) field_id: u32,
    pub(crate) item_idx: u16,
    pub(crate) item_name: String,
    pub(crate) field_name: String,
    pub(crate) bit_offset: u16,
    pub(crate) bit_len: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IrFspecRun {
    pub(crate) frn: u16,
    pub(crate) item_idx: u16,
    pub(crate) fixed_size_bytes: u16,
    pub(crate) variable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IrFspecDispatchInvalid {
    None,
    Undefined,
    Spare,
    Rfs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct IrFspecDispatchRun {
    pub(crate) len: u8,
    pub(crate) dispatch_idxs: [u16; FSPEC_DISPATCH_RUN_MAX_ENTRIES],
    pub(crate) invalid: IrFspecDispatchInvalid,
    pub(crate) invalid_frn: u16,
}

impl IrFspecDispatchRun {
    pub(crate) const EMPTY: Self = Self {
        len: 0,
        dispatch_idxs: [FRN_MISSING_SENTINEL; FSPEC_DISPATCH_RUN_MAX_ENTRIES],
        invalid: IrFspecDispatchInvalid::None,
        invalid_frn: 0,
    };
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IrUapCase {
    pub(crate) name: String,
    pub(crate) frn_to_item: Vec<u16>,
    pub(crate) frn_missing_invalid: Vec<IrFspecDispatchInvalid>,
    pub(crate) fspec_runs: Vec<IrFspecRun>,
    pub(crate) fspec_dispatch_lut: Vec<[IrFspecDispatchRun; 256]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IrUapSelectorCase {
    pub(crate) value: u64,
    pub(crate) case_idx: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IrUapSelector {
    pub(crate) selector_frn: u16,
    pub(crate) selector_item_idx: u16,
    pub(crate) selector_bit_offset: u16,
    pub(crate) selector_bit_len: u16,
    pub(crate) default_case_idx: u16,
    pub(crate) cases: Vec<IrUapSelectorCase>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LoweredSpec {
    pub(crate) spec_path: String,
    pub(crate) category: u8,
    pub(crate) edition_major: u8,
    pub(crate) edition_minor: u8,
    pub(crate) profile: InternalProfile,
    pub(crate) schema_epoch: String,
    pub(crate) max_fspec_bytes: u8,
    pub(crate) items: Vec<IrItem>,
    pub(crate) fields: Vec<IrField>,
    pub(crate) frn_to_item: Vec<u16>,
    pub(crate) fspec_runs: Vec<IrFspecRun>,
    pub(crate) fspec_dispatch_lut: Vec<[IrFspecDispatchRun; 256]>,
    pub(crate) uap_cases: Vec<IrUapCase>,
    pub(crate) uap_selector: Option<IrUapSelector>,
    pub(crate) typed: TypedIrSpec,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TypedIrSpec {
    pub(crate) naming_policy: TypedNamingPolicy,
    pub(crate) doc_policy: TypedDocPolicy,
    pub(crate) items: Vec<TypedIrItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TypedIrItem {
    pub(crate) item_idx: u16,
    pub(crate) frn: u16,
    pub(crate) item_name: String,
    pub(crate) variation: TypedVariationFamily,
    pub(crate) dependent: Option<TypedDependentMeta>,
    pub(crate) doc: TypedDocText,
    pub(crate) symbol: TypedSymbolMetadata,
    pub(crate) fields: Vec<TypedIrField>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TypedIrField {
    pub(crate) path: String,
    pub(crate) variation: TypedVariationFamily,
    pub(crate) doc: TypedDocText,
    pub(crate) symbol: TypedSymbolMetadata,
    pub(crate) quantity: TypedQuantityMeta,
    pub(crate) projection: Option<TypedProjectionPlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TypedProjectionPlan {
    pub(crate) steps: Vec<TypedProjectionStep>,
    pub(crate) bit_offset: u16,
    pub(crate) bit_len: u16,
    pub(crate) extended_chain: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TypedProjectionStep {
    RepetitiveRegularFirst {
        elem_bytes: u32,
    },
    RepetitiveFxFirst {
        chunk_bytes: u32,
    },
    CompoundSubitem {
        max_map_bytes: u32,
        target_bit_index: u32,
        preceding_bit_indices: Vec<u32>,
        preceding_plans: Vec<PlanAstProgram>,
        target_plan: PlanAstProgram,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypedVariationFamily {
    Fixed,
    Group,
    Compound,
    Extended,
    RepetitiveRegular,
    RepetitiveFx,
    Explicit,
    Dependent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TypedDependentMeta {
    pub(crate) selected_family: TypedVariationFamily,
    pub(crate) case_count: u16,
    pub(crate) has_default_branch: bool,
    pub(crate) fallback_mode: TypedDependentFallbackMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypedDependentFallbackMode {
    TypedWhenStableRawOpaque,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TypedDocText {
    pub(crate) source: TypedDocSource,
    pub(crate) summary: String,
    pub(crate) text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypedDocSource {
    Title,
    Definition,
    Description,
    Remark,
    Fallback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypedDocNormalization {
    TrimAndCollapseWhitespace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TypedDocPolicy {
    pub(crate) source_precedence: [TypedDocSource; 4],
    pub(crate) normalization: TypedDocNormalization,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypedIdentifierNormalization {
    AsciiLowerSnake,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypedKeywordHandling {
    RawIdentifier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypedCollisionStrategy {
    NumericSuffix,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TypedNamingPolicy {
    pub(crate) identifier_normalization: TypedIdentifierNormalization,
    pub(crate) keyword_handling: TypedKeywordHandling,
    pub(crate) collision_strategy: TypedCollisionStrategy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TypedSymbolMetadata {
    pub(crate) input_name: String,
    pub(crate) normalized_base: String,
    pub(crate) collision_index: u16,
    pub(crate) keyword_escaped: bool,
    pub(crate) final_identifier: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct TypedQuantityMeta {
    pub(crate) unit: Option<String>,
    pub(crate) lsb: Option<String>,
    pub(crate) signedness: Option<String>,
    pub(crate) string_kind: Option<String>,
    pub(crate) constraint_count: u16,
}

#[derive(Debug, Default)]
pub(crate) struct SymbolScope {
    pub(crate) collisions: BTreeMap<String, u16>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct TypedDocInput<'a> {
    pub(crate) title: Option<&'a str>,
    pub(crate) documentation: Option<&'a Value>,
}

#[derive(Debug)]
pub(crate) struct TypedRuleSelection<'a> {
    pub(crate) family: TypedVariationFamily,
    pub(crate) dependent: Option<TypedDependentMeta>,
    pub(crate) node: &'a Value,
}

pub(crate) type PlanAstProgram = Vec<PlanAstOp>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PlanAstOp {
    TakeN {
        n_bytes: u32,
    },
    TakeLen8,
    TakeRep8 {
        elem_bytes: u32,
    },
    TakeFxChain {
        first_bytes: u32,
        extent: FxExtent,
    },
    TakeCompound {
        max_map_bytes: u32,
        subitems: Vec<PlanAstCompoundSubitem>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PlanAstCompoundSubitem {
    pub(crate) bit_index: u32,
    pub(crate) plan: PlanAstProgram,
}

/// What follows the first part of an FX-terminated item once its FX bit is set.
///
/// The `.ast.json` `Extended` variation describes the groups the standard spells
/// out, which is not always enough to know how far a continuation reaches. See
/// `specs/decode_overrides.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FxExtent {
    /// Consume this many bytes per extension for as long as FX stays set.
    Repeat { extent_bytes: u32 },
    /// Consume this many bytes exactly once and stop; the group carries no FX
    /// bit of its own. CAT021 I271 ed. 2.1 is the only such item in `specs/`.
    Tail { tail_bytes: u32 },
    /// The spec describes no extension and no override supplied one. Lowering
    /// may produce this; codegen resolves or rejects it before rendering.
    Undescribed,
    /// A one-octet first part, whose extension the spec also leaves undescribed
    /// but which every published document makes one octet.
    ///
    /// Distinct from `Repeat` only so an override rule can still correct it: a
    /// width the spec genuinely describes must not be silently overridden, and a
    /// width this default supplied must not be uncorrectable. `DecodeOverrides`
    /// normalises it to `Repeat` before rendering, so it never reaches codegen
    /// output or the shared-plan registry.
    InferredRepeat { extent_bytes: u32 },
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct TaggedNode<'a> {
    pub(crate) tag: &'a str,
    pub(crate) contents: &'a Value,
}
