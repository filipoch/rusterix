use super::selectors::is_repetitive_projection_step;
use super::*;
use crate::GeneratedArtifact;

type GeneratedCategoryTree = BTreeMap<u8, BTreeMap<InternalProfile, Vec<(u8, u8)>>>;

const CAT062_I080_STATUS_FIELDS: &[&str] = &[
    "mon", "spi", "mrh", "src", "cnf", "sim", "tse", "tsb", "fpc", "aff", "stp", "kos", "ama",
    "md4", "me", "mi", "md5", "cst", "psr", "ssr", "mds", "ads", "suc", "aac", "sds", "ems", "pft",
    "fplt", "dupt", "dupf", "dupm",
];

pub(crate) fn render_generated_tree_artifacts(
    lowered_specs: &[LoweredSpec],
) -> Result<Vec<GeneratedArtifact>, String> {
    let categories = collect_generated_categories(lowered_specs);
    let mut artifacts = Vec::<GeneratedArtifact>::new();
    render_shared_tree_artifacts(&mut artifacts, lowered_specs)?;
    push_generated_artifact(
        &mut artifacts,
        OUTPUT_GENERATED_LIB_PATH,
        render_generated_lib_module(&categories),
    );
    let typed_root_mod_path = format!("{OUTPUT_TYPED_ROOT_PATH}/mod.rs");
    push_generated_artifact(
        &mut artifacts,
        typed_root_mod_path,
        render_typed_root_module(&categories),
    );
    render_category_tree_artifacts(&mut artifacts, lowered_specs, &categories);
    Ok(artifacts)
}

fn collect_generated_categories(lowered_specs: &[LoweredSpec]) -> GeneratedCategoryTree {
    let mut categories = GeneratedCategoryTree::new();
    for lowered in lowered_specs {
        let profile_map = categories.entry(lowered.category).or_default();
        let versions = profile_map.entry(lowered.profile).or_default();
        versions.push((lowered.edition_major, lowered.edition_minor));
    }
    categories
}

fn render_shared_tree_artifacts(
    artifacts: &mut Vec<GeneratedArtifact>,
    lowered_specs: &[LoweredSpec],
) -> Result<(), String> {
    push_generated_artifact(
        artifacts,
        OUTPUT_SHARED_HELPERS_PATH,
        render_shared_helpers_module().to_string(),
    );
    push_generated_artifact(
        artifacts,
        OUTPUT_SHARED_DECODE_PLANS_PATH,
        render_shared_decode_plan_module(lowered_specs)?,
    );
    push_generated_artifact(
        artifacts,
        OUTPUT_SHARED_TYPED_PLANS_PATH,
        render_shared_typed_plan_module(lowered_specs)?,
    );
    push_generated_artifact(
        artifacts,
        OUTPUT_SHARED_TYPED_PROJECTION_HELPERS_PATH,
        render_shared_typed_projection_helper_module(lowered_specs)?,
    );
    Ok(())
}

fn render_generated_lib_module(categories: &GeneratedCategoryTree) -> String {
    let mut lib = String::new();
    writeln!(lib, "#![forbid(unsafe_code)]").unwrap();
    writeln!(lib).unwrap();
    writeln!(lib, "include!(\"shared.rs\");").unwrap();
    writeln!(lib, "include!(\"shared_decode_plans.rs\");").unwrap();
    writeln!(lib, "include!(\"shared_typed_plans.rs\");").unwrap();
    writeln!(lib, "include!(\"shared_typed_projection_helpers.rs\");").unwrap();
    writeln!(lib).unwrap();
    for category in categories.keys() {
        writeln!(lib, "pub mod cat{category:03};").unwrap();
    }
    writeln!(lib, "pub mod registry;").unwrap();
    writeln!(lib, "pub mod typed;").unwrap();
    lib
}

fn render_typed_root_module(categories: &GeneratedCategoryTree) -> String {
    let mut typed_root_mod = String::new();
    render_typed_root_core_types(&mut typed_root_mod);
    writeln!(typed_root_mod).unwrap();
    render_typed_root_domain_traits(&mut typed_root_mod);
    writeln!(typed_root_mod).unwrap();
    render_typed_root_provider_support(&mut typed_root_mod);
    writeln!(typed_root_mod).unwrap();
    render_typed_root_category_modules(&mut typed_root_mod, categories.keys().copied());
    typed_root_mod
}

fn render_typed_root_core_types(out: &mut String) {
    out.push_str(
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n\
pub struct Edition {\n\
    pub major: u8,\n\
    pub minor: u8,\n\
}\n\
\n\
impl Edition {\n\
    pub const fn new(major: u8, minor: u8) -> Self {\n\
        Self { major, minor }\n\
    }\n\
}\n\
\n\
#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n\
pub struct Binding {\n\
    pub category: u8,\n\
    pub edition: Edition,\n\
    pub ref_edition: Option<Edition>,\n\
}\n\
\n\
impl Binding {\n\
    pub const fn new(category: u8, edition: Edition) -> Self {\n\
        Self {\n\
            category,\n\
            edition,\n\
            ref_edition: None,\n\
        }\n\
    }\n\
\n\
    pub const fn cat(category: u8, edition_major: u8, edition_minor: u8) -> Self {\n\
        Self::new(category, Edition::new(edition_major, edition_minor))\n\
    }\n\
\n\
    pub const fn with_ref_edition(mut self, ref_edition: Edition) -> Self {\n\
        self.ref_edition = Some(ref_edition);\n\
        self\n\
    }\n\
\n\
    pub const fn with_ref(self, major: u8, minor: u8) -> Self {\n\
        self.with_ref_edition(Edition::new(major, minor))\n\
    }\n\
}\n\
\n\
#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n\
pub struct RefBinding {\n\
    pub category: u8,\n\
    pub edition: Edition,\n\
}\n\
\n\
impl RefBinding {\n\
    pub const fn new(category: u8, edition: Edition) -> Self {\n\
        Self { category, edition }\n\
    }\n\
\n\
    pub const fn cat(category: u8, edition_major: u8, edition_minor: u8) -> Self {\n\
        Self::new(category, Edition::new(edition_major, edition_minor))\n\
    }\n\
}",
    );
}

fn render_typed_root_domain_traits(out: &mut String) {
    out.push_str(
        "pub trait I250BdsCarrierRef: Copy {\n\
    const BDS_CATEGORY: u8;\n\
\n\
    fn bds_payload56(self) -> Option<u64>;\n\
\n\
    fn bds_register_major(self) -> Option<u8>;\n\
\n\
    fn bds_register_minor(self) -> Option<u8>;\n\
}",
    );
    writeln!(out).unwrap();
    writeln!(out).unwrap();
    out.push_str(
        "pub trait Cat062I380BdsCarrierRef: Copy {\n\
    fn bds_word64(self) -> Option<u64>;\n\
}",
    );
    writeln!(out).unwrap();
    writeln!(out).unwrap();
    out.push_str(
        "pub trait Cat048I220AddressRef: Copy {\n\
    fn i220_address(self) -> Option<u32>;\n\
}",
    );
    writeln!(out).unwrap();
    writeln!(out).unwrap();
    out.push_str(
        "pub trait Cat062I380AddressRef: Copy {\n\
    fn i380_address(self) -> Option<u32>;\n\
}",
    );
    writeln!(out).unwrap();
    writeln!(out).unwrap();
    render_cat062_i080_status_trait(out);
}

fn render_cat062_i080_status_trait(out: &mut String) {
    writeln!(out, "pub trait Cat062I080StatusRef: Copy {{").unwrap();
    for field_name in CAT062_I080_STATUS_FIELDS {
        writeln!(out, "    fn {field_name}(self) -> Option<u8>;").unwrap();
    }
    writeln!(out, "}}").unwrap();
}

fn render_typed_root_provider_support(out: &mut String) {
    out.push_str(
        "pub trait TypedRecordProvider {\n\
    fn raw_item(&self, frn: u16) -> Option<&[u8]>;\n\
}",
    );
    writeln!(out).unwrap();
    writeln!(out).unwrap();
    out.push_str(
        "impl<'a> TypedRecordProvider for &'a [Option<&'a [u8]>] {\n\
    fn raw_item(&self, frn: u16) -> Option<&[u8]> {\n\
        self.get(usize::from(frn)).and_then(|entry| *entry)\n\
    }\n\
}",
    );
    writeln!(out).unwrap();
    writeln!(out).unwrap();
    writeln!(
        out,
        "pub use crate::shared::typed::{{OwnedRawRecordSlots, TypedEncodeError}};"
    )
    .unwrap();
}

fn render_typed_root_category_modules(out: &mut String, categories: impl IntoIterator<Item = u8>) {
    for category in categories {
        writeln!(out, "pub mod cat{category:03};").unwrap();
    }
}

fn render_category_tree_artifacts(
    artifacts: &mut Vec<GeneratedArtifact>,
    lowered_specs: &[LoweredSpec],
    categories: &GeneratedCategoryTree,
) {
    for (category, profile_map) in categories {
        let category_dir = format!("crates/rusterix-generated/src/cat{category:03}");
        push_generated_artifact(
            artifacts,
            format!("{category_dir}/mod.rs"),
            render_profile_reexport_module(profile_map.keys().copied()),
        );

        let typed_category_dir = format!("{OUTPUT_TYPED_ROOT_PATH}/cat{category:03}");
        push_generated_artifact(
            artifacts,
            format!("{typed_category_dir}/mod.rs"),
            render_profile_reexport_module(profile_map.keys().copied()),
        );

        for (profile, versions_raw) in profile_map {
            let versions = dedup_sorted_versions(versions_raw);
            push_generated_artifact(
                artifacts,
                format!("{category_dir}/{}/mod.rs", profile.as_str()),
                render_version_reexport_module(&versions),
            );
            push_generated_artifact(
                artifacts,
                format!("{typed_category_dir}/{}/mod.rs", profile.as_str()),
                render_typed_profile_module(lowered_specs, *category, *profile, &versions),
            );
        }
    }
}

fn render_profile_reexport_module(profiles: impl IntoIterator<Item = InternalProfile>) -> String {
    let mut out = String::new();
    for profile in profiles {
        writeln!(out, "pub mod {};", profile.module_ident()).unwrap();
    }
    out
}

fn render_version_reexport_module(versions: &[(u8, u8)]) -> String {
    let mut out = String::new();
    for (edition_major, edition_minor) in versions {
        writeln!(out, "pub mod v{edition_major}_{edition_minor};").unwrap();
    }
    out
}

fn dedup_sorted_versions(versions_raw: &[(u8, u8)]) -> Vec<(u8, u8)> {
    let mut versions = versions_raw.to_vec();
    versions.sort_unstable();
    versions.dedup();
    versions
}

fn render_typed_profile_module(
    lowered_specs: &[LoweredSpec],
    category: u8,
    profile: InternalProfile,
    versions: &[(u8, u8)],
) -> String {
    let mut typed_profile_mod = render_version_reexport_module(versions);
    if profile == InternalProfile::Cat && category == 48 {
        render_cat048_i220_dispatch(
            &mut typed_profile_mod,
            lowered_specs,
            category,
            profile,
            versions,
        );
    }
    if profile == InternalProfile::Cat && category == 62 {
        render_cat062_i380_dispatch(
            &mut typed_profile_mod,
            lowered_specs,
            category,
            profile,
            versions,
        );
        render_cat062_i080_status_snapshot(&mut typed_profile_mod);
        render_cat062_i080_status_dispatch(
            &mut typed_profile_mod,
            lowered_specs,
            category,
            profile,
            versions,
        );
    }
    typed_profile_mod
}

fn render_cat048_i220_dispatch(
    out: &mut String,
    lowered_specs: &[LoweredSpec],
    category: u8,
    profile: InternalProfile,
    versions: &[(u8, u8)],
) {
    let supported_versions = supported_versions_for_item_field(
        lowered_specs,
        category,
        profile,
        versions,
        "i220",
        "i220",
    );
    writeln!(out).unwrap();
    render_slots_dispatch_header(
        out,
        "Dispatches CAT048 I220 (target address) extraction for an edition.",
        "i220_address_from_slots",
        "u32",
    );
    for (edition_major, edition_minor) in supported_versions {
        writeln!(
            out,
            "        ({edition_major}, {edition_minor}) => v{edition_major}_{edition_minor}::spec::TypedRecordRef::new(slots).i220().and_then(crate::typed::Cat048I220AddressRef::i220_address),"
        )
        .unwrap();
    }
    render_slots_dispatch_footer(out);
}

fn render_cat062_i380_dispatch(
    out: &mut String,
    lowered_specs: &[LoweredSpec],
    category: u8,
    profile: InternalProfile,
    versions: &[(u8, u8)],
) {
    let supported_versions = supported_versions_for_item_field(
        lowered_specs,
        category,
        profile,
        versions,
        "i380",
        "adr",
    );
    writeln!(out).unwrap();
    render_slots_dispatch_header(
        out,
        "Dispatches CAT062 I380 (target address) extraction for an edition.",
        "i380_address_from_slots",
        "u32",
    );
    for (edition_major, edition_minor) in supported_versions {
        writeln!(
            out,
            "        ({edition_major}, {edition_minor}) => v{edition_major}_{edition_minor}::spec::TypedRecordRef::new(slots).i380().and_then(crate::typed::Cat062I380AddressRef::i380_address),"
        )
        .unwrap();
    }
    render_slots_dispatch_footer(out);
    writeln!(out).unwrap();
}

fn render_cat062_i080_status_snapshot(out: &mut String) {
    render_cat062_i080_status_snapshot_struct(out);
    writeln!(out).unwrap();
    render_cat062_i080_status_snapshot_trait_impl(out);
    writeln!(out).unwrap();
}

fn render_cat062_i080_status_snapshot_struct(out: &mut String) {
    writeln!(out, "#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]").unwrap();
    writeln!(out, "pub struct I080StatusSnapshot {{").unwrap();
    for field_name in CAT062_I080_STATUS_FIELDS {
        writeln!(out, "    pub {field_name}: Option<u8>,").unwrap();
    }
    writeln!(out, "}}").unwrap();
}

fn render_cat062_i080_status_snapshot_trait_impl(out: &mut String) {
    writeln!(
        out,
        "impl crate::typed::Cat062I080StatusRef for I080StatusSnapshot {{"
    )
    .unwrap();
    for field_name in CAT062_I080_STATUS_FIELDS {
        writeln!(
            out,
            "    fn {field_name}(self) -> Option<u8> {{ self.{field_name} }}"
        )
        .unwrap();
    }
    writeln!(out, "}}").unwrap();
}

fn render_cat062_i080_status_dispatch(
    out: &mut String,
    lowered_specs: &[LoweredSpec],
    category: u8,
    profile: InternalProfile,
    versions: &[(u8, u8)],
) {
    let supported_versions = supported_versions_for_item_fields(
        lowered_specs,
        category,
        profile,
        versions,
        "i080",
        CAT062_I080_STATUS_FIELDS,
    );
    render_slots_dispatch_header(
        out,
        "Dispatches CAT062 I080 status extraction for an edition.",
        "i080_status_from_slots",
        "I080StatusSnapshot",
    );
    for (edition_major, edition_minor) in supported_versions {
        writeln!(
            out,
            "        ({edition_major}, {edition_minor}) => v{edition_major}_{edition_minor}::spec::TypedRecordRef::new(slots).i080().map(|item| I080StatusSnapshot {{"
        )
        .unwrap();
        for field_name in CAT062_I080_STATUS_FIELDS {
            writeln!(out, "            {field_name}: item.{field_name}(),").unwrap();
        }
        writeln!(out, "        }}),").unwrap();
    }
    render_slots_dispatch_footer(out);
}

fn render_slots_dispatch_header(out: &mut String, doc: &str, fn_name: &str, return_ty: &str) {
    writeln!(out, "/// {doc}").unwrap();
    writeln!(out, "pub fn {fn_name}(").unwrap();
    writeln!(out, "    edition_major: u8,").unwrap();
    writeln!(out, "    edition_minor: u8,").unwrap();
    writeln!(out, "    slots: &[Option<&[u8]>],").unwrap();
    writeln!(out, ") -> Option<{return_ty}> {{").unwrap();
    writeln!(out, "    match (edition_major, edition_minor) {{").unwrap();
}

fn render_slots_dispatch_footer(out: &mut String) {
    writeln!(out, "        _ => None,").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}").unwrap();
}

fn supported_versions_for_item_field(
    lowered_specs: &[LoweredSpec],
    category: u8,
    profile: InternalProfile,
    versions: &[(u8, u8)],
    item_ident: &str,
    field_ident: &str,
) -> Vec<(u8, u8)> {
    versions
        .iter()
        .copied()
        .filter(|(edition_major, edition_minor)| {
            find_typed_item(
                lowered_specs,
                category,
                profile,
                *edition_major,
                *edition_minor,
                item_ident,
            )
            .is_some_and(|item| typed_item_has_field(item, field_ident))
        })
        .collect()
}

fn supported_versions_for_item_fields(
    lowered_specs: &[LoweredSpec],
    category: u8,
    profile: InternalProfile,
    versions: &[(u8, u8)],
    item_ident: &str,
    field_idents: &[&str],
) -> Vec<(u8, u8)> {
    versions
        .iter()
        .copied()
        .filter(|(edition_major, edition_minor)| {
            find_typed_item(
                lowered_specs,
                category,
                profile,
                *edition_major,
                *edition_minor,
                item_ident,
            )
            .is_some_and(|item| typed_item_has_all_fields(item, field_idents))
        })
        .collect()
}

fn find_typed_item<'a>(
    lowered_specs: &'a [LoweredSpec],
    category: u8,
    profile: InternalProfile,
    edition_major: u8,
    edition_minor: u8,
    item_ident: &str,
) -> Option<&'a TypedIrItem> {
    lowered_specs
        .iter()
        .find(|lowered| {
            lowered.category == category
                && lowered.profile == profile
                && lowered.edition_major == edition_major
                && lowered.edition_minor == edition_minor
        })
        .and_then(|lowered| {
            lowered
                .typed
                .items
                .iter()
                .find(|item| item.symbol.final_identifier == item_ident)
        })
}

fn push_generated_artifact(
    artifacts: &mut Vec<GeneratedArtifact>,
    path: impl Into<String>,
    contents: String,
) {
    let path = path.into();
    let dir_label = if path.starts_with(OUTPUT_TYPED_ROOT_PATH) {
        "typed output directory"
    } else {
        "output directory"
    };
    artifacts.push(GeneratedArtifact::new(path, contents, dir_label));
}

fn render_shared_helpers_module() -> &'static str {
    r#"mod shared {
    #[allow(dead_code)]
    pub(crate) mod decode {
        use rusterix_core::BoundaryError;

        #[inline(always)]
        pub const fn boundary_error(context_key: &'static str, offset: usize) -> BoundaryError {
            BoundaryError {
                context_key,
                offset,
            }
        }

        #[inline(always)]
        pub fn consume_payload_bytes(
            payload: &[u8],
            cursor: &mut usize,
            count: usize,
            bounds_context: &'static str,
        ) -> Result<(), BoundaryError> {
            let end = cursor
                .checked_add(count)
                .ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            if end > payload.len() {
                return Err(boundary_error(bounds_context, *cursor));
            }
            *cursor = end;
            Ok(())
        }

        #[inline(always)]
        pub fn take_n(payload: &[u8], cursor: &mut usize, n_bytes: usize) -> Result<(), BoundaryError> {
            consume_payload_bytes(payload, cursor, n_bytes, "TAKE_N exceeds payload bounds")
        }

        #[inline(always)]
        pub fn take_len8(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
            let start = *cursor;
            let len = *payload
                .get(start)
                .ok_or_else(|| boundary_error("truncated TAKE_LEN8 length octet", start))?;
            if len == 0 {
                return Err(boundary_error("TAKE_LEN8 length octet is zero", start));
            }
            let end = start
                .checked_add(usize::from(len))
                .ok_or_else(|| boundary_error("item boundary overflow", start))?;
            if end > payload.len() {
                return Err(boundary_error("TAKE_LEN8 exceeds payload bounds", start));
            }
            *cursor = end;
            Ok(())
        }

        #[inline(always)]
        pub fn take_rep8(
            payload: &[u8],
            cursor: &mut usize,
            elem_bytes: usize,
        ) -> Result<(), BoundaryError> {
            let start = *cursor;
            let rep = usize::from(
                *payload
                    .get(start)
                    .ok_or_else(|| boundary_error("truncated TAKE_REP8 rep octet", start))?,
            );
            let total = rep
                .checked_mul(elem_bytes)
                .and_then(|bytes| bytes.checked_add(1))
                .ok_or_else(|| boundary_error("TAKE_REP8 byte count overflow", start))?;
            let end = start
                .checked_add(total)
                .ok_or_else(|| boundary_error("item boundary overflow", start))?;
            if end > payload.len() {
                return Err(boundary_error("TAKE_REP8 exceeds payload bounds", start));
            }
            *cursor = end;
            Ok(())
        }

        /// Consume an FX-terminated item.
        ///
        /// `first_bytes` is the size of the first part. When its FX bit is set,
        /// what follows depends on which continuation the spec describes:
        /// `extent_bytes > 0` repeats a group of that size for as long as FX
        /// stays set, while `tail_bytes > 0` consumes one final group that
        /// carries no FX bit. Both zero means the standard describes no
        /// continuation for this item, so a set FX bit is a decode error rather
        /// than a guess.
        #[inline(always)]
        pub fn take_fx_chain(
            payload: &[u8],
            cursor: &mut usize,
            first_bytes: usize,
            extent_bytes: usize,
            tail_bytes: usize,
        ) -> Result<(), BoundaryError> {
            let payload_len = payload.len();

            let mut take = |group_bytes: usize| -> Result<bool, BoundaryError> {
                let start = *cursor;
                let end = start
                    .checked_add(group_bytes)
                    .ok_or_else(|| boundary_error("item boundary overflow", start))?;
                if end > payload_len {
                    return Err(boundary_error("TAKE_FX_CHAIN exceeds payload bounds", start));
                }
                let fx = payload[end - 1] & 0x01;
                *cursor = end;
                Ok(fx != 0)
            };

            if !take(first_bytes)? {
                return Ok(());
            }
            if extent_bytes > 0 {
                while take(extent_bytes)? {}
                return Ok(());
            }
            if tail_bytes > 0 {
                let start = *cursor;
                let end = start
                    .checked_add(tail_bytes)
                    .ok_or_else(|| boundary_error("item boundary overflow", start))?;
                if end > payload_len {
                    return Err(boundary_error("TAKE_FX_CHAIN exceeds payload bounds", start));
                }
                *cursor = end;
                return Ok(());
            }
            Err(boundary_error(
                "TAKE_FX_CHAIN extension is not described by the spec",
                *cursor,
            ))
        }
    }

    #[allow(dead_code)]
    pub(crate) mod typed {
        use std::fmt;

        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
        struct SlotEntry {
            offset: u32,
            len: u16,
        }

        impl SlotEntry {
            const ABSENT: Self = Self { offset: u32::MAX, len: 0 };

            #[inline(always)]
            const fn is_present(self) -> bool {
                self.offset != u32::MAX
            }
        }

        /// Maximum number of slots supported by the `u64` presence bitmap.
        /// Valid slot indices are `0..MAX_SLOTS` (i.e. 0..=63). Slot 0 is
        /// reserved and always absent, giving a usable FRN range of 1..=63
        /// which covers all current ASTERIX category specs.
        const MAX_SLOTS: usize = 64;
        const MAX_SLOT_BYTES: usize = u16::MAX as usize;

        #[inline(always)]
        fn checked_slot_len(len: usize) -> u16 {
            u16::try_from(len)
                .unwrap_or_else(|_| panic!("slot payload length {len} exceeds u16::MAX ({MAX_SLOT_BYTES})"))
        }

        #[derive(Debug, Clone, Default)]
        pub struct OwnedRawRecordSlots {
            data: Vec<u8>,
            index: Vec<SlotEntry>,
            /// Bitmap of present slot indices (bit `i` set = slot `i` present).
            /// Covers slots 0..63 which handles all real ASTERIX categories.
            presence: u64,
        }

        impl OwnedRawRecordSlots {
            /// Creates a new empty instance with pre-allocated capacity.
            ///
            /// # Panics
            /// Panics if `slot_count` exceeds `MAX_SLOTS` (64).
            #[inline(always)]
            pub fn with_capacity(slot_count: usize, data_bytes: usize) -> Self {
                assert!(slot_count <= MAX_SLOTS, "slot_count {slot_count} exceeds MAX_SLOTS ({MAX_SLOTS})");
                let mut index = Vec::with_capacity(slot_count);
                index.resize(slot_count, SlotEntry::ABSENT);
                Self {
                    data: Vec::with_capacity(data_bytes),
                    index,
                    presence: 0,
                }
            }

            /// Number of slot positions (including the reserved slot 0).
            #[inline(always)]
            pub fn slot_count(&self) -> usize {
                self.index.len()
            }

            /// Fast-path: appends raw bytes for a slot known to be ABSENT.
            /// The caller must guarantee `idx < self.slot_count()`, `idx < MAX_SLOTS`,
            /// and the slot at `idx` is currently ABSENT.
            #[inline(always)]
            pub fn append_slot_unchecked(&mut self, idx: usize, raw: &[u8]) {
                debug_assert!(idx < MAX_SLOTS, "append_slot_unchecked: idx {idx} >= MAX_SLOTS");
                let offset = self.data.len();
                self.data.extend_from_slice(raw);
                self.index[idx] = SlotEntry {
                    offset: offset as u32,
                    len: checked_slot_len(raw.len()),
                };
                self.presence |= 1u64 << (idx as u32);
            }

            /// Fast-path: marks a slot present using bytes already copied into
            /// the shared data buffer. The caller must guarantee the slot is
            /// currently ABSENT, `idx < MAX_SLOTS`, and that `offset..offset+len`
            /// is valid data.
            #[inline(always)]
            pub fn set_slot_span_unchecked(&mut self, idx: usize, offset: usize, len: usize) {
                debug_assert!(idx < MAX_SLOTS, "set_slot_span_unchecked: idx {idx} >= MAX_SLOTS");
                self.index[idx] = SlotEntry {
                    offset: offset as u32,
                    len: checked_slot_len(len),
                };
                self.presence |= 1u64 << (idx as u32);
            }

            /// Appends raw bytes to the shared data buffer without touching the index.
            #[inline(always)]
            pub fn extend_data(&mut self, raw: &[u8]) {
                self.data.extend_from_slice(raw);
            }

            #[inline(always)]
            fn shift_slot_offsets_after(&mut self, offset: usize, delta: isize) {
                if delta == 0 {
                    return;
                }
                for entry in &mut self.index {
                    if entry.is_present() && entry.offset as usize >= offset {
                        let new_offset = entry.offset as isize + delta;
                        debug_assert!(new_offset >= 0);
                        entry.offset = new_offset as u32;
                    }
                }
            }

            #[inline(always)]
            fn resize_slot_storage(&mut self, idx: usize, new_len: usize) -> &mut [u8] {
                let new_len_u16 = checked_slot_len(new_len);
                let entry = self.index[idx];
                if !entry.is_present() {
                    let offset = self.data.len();
                    self.data.resize(offset + new_len, 0);
                    self.index[idx] = SlotEntry {
                        offset: offset as u32,
                        len: new_len_u16,
                    };
                    self.presence |= 1u64 << (idx as u32);
                    return &mut self.data[offset..offset + new_len];
                }

                let start = entry.offset as usize;
                let old_len = entry.len as usize;
                if new_len == old_len {
                    return &mut self.data[start..start + old_len];
                }

                let end = start + old_len;
                if end == self.data.len() {
                    self.data.resize(start + new_len, 0);
                } else if new_len > old_len {
                    let grow_by = new_len - old_len;
                    let data_len = self.data.len();
                    self.data.resize(data_len + grow_by, 0);
                    self.data.copy_within(end..data_len, end + grow_by);
                    self.data[end..end + grow_by].fill(0);
                    self.shift_slot_offsets_after(end, grow_by as isize);
                } else {
                    let shrink_by = old_len - new_len;
                    let data_len = self.data.len();
                    self.data.copy_within(end..data_len, start + new_len);
                    self.data.truncate(data_len - shrink_by);
                    self.shift_slot_offsets_after(end, -(shrink_by as isize));
                }

                self.index[idx] = SlotEntry {
                    offset: start as u32,
                    len: new_len_u16,
                };
                &mut self.data[start..start + new_len]
            }

            /// Returns the raw bytes for a given FRN slot, or `None` if absent.
            #[inline(always)]
            pub fn get(&self, idx: usize) -> Option<&[u8]> {
                let entry = self.index.get(idx)?;
                if !entry.is_present() {
                    return None;
                }
                let start = entry.offset as usize;
                let end = start + entry.len as usize;
                self.data.get(start..end)
            }

            /// Returns a mutable reference to the raw bytes for a given FRN slot.
            /// Returns None if the slot is absent.
            #[inline(always)]
            pub fn get_mut(&mut self, idx: usize) -> Option<&mut [u8]> {
                let entry = self.index.get(idx)?;
                if !entry.is_present() {
                    return None;
                }
                let start = entry.offset as usize;
                let end = start + entry.len as usize;
                self.data.get_mut(start..end)
            }

            /// Returns true if the slot at `idx` is present (has data).
            #[inline(always)]
            pub fn is_present(&self, idx: usize) -> bool {
                self.index.get(idx).is_some_and(|e| e.is_present())
            }

            /// Sets or replaces the raw bytes for a given FRN slot.
            ///
            /// # Panics
            /// Panics if `idx >= MAX_SLOTS` (64). The `u64` presence bitmap
            /// cannot track slots beyond this limit, or if `raw.len() > u16::MAX`.
            #[inline(always)]
            pub fn set_slot(&mut self, idx: usize, raw: &[u8]) {
                assert!(idx < MAX_SLOTS, "slot index {idx} >= MAX_SLOTS ({MAX_SLOTS})");
                if idx >= self.index.len() {
                    self.index.resize(idx + 1, SlotEntry::ABSENT);
                }
                self.resize_slot_storage(idx, raw.len()).copy_from_slice(raw);
            }

            /// Ensures a slot exists with at least `required_bytes` bytes, zero-filled
            /// if newly created. Returns a mutable slice to the slot's bytes.
            ///
            /// # Panics
            /// Panics if `idx >= MAX_SLOTS` (64). The `u64` presence bitmap
            /// cannot track slots beyond this limit, or if `required_bytes > u16::MAX`.
            #[inline(always)]
            pub fn ensure_slot(&mut self, idx: usize, required_bytes: usize) -> &mut [u8] {
                assert!(idx < MAX_SLOTS, "slot index {idx} >= MAX_SLOTS ({MAX_SLOTS})");
                if idx >= self.index.len() {
                    self.index.resize(idx + 1, SlotEntry::ABSENT);
                }
                let entry = self.index[idx];
                if entry.is_present() && entry.len as usize >= required_bytes {
                    let start = entry.offset as usize;
                    let end = start + entry.len as usize;
                    return &mut self.data[start..end];
                }
                self.resize_slot_storage(idx, required_bytes)
            }

            /// Marks a slot as absent.
            ///
            /// # Panics
            /// Panics if `idx >= MAX_SLOTS` (64).
            #[inline(always)]
            pub fn clear_slot(&mut self, idx: usize) {
                assert!(idx < MAX_SLOTS, "slot index {idx} >= MAX_SLOTS ({MAX_SLOTS})");
                if let Some(entry) = self.index.get_mut(idx) {
                    *entry = SlotEntry::ABSENT;
                }
                self.presence &= !(1u64 << (idx as u32));
            }

            /// Clears all slots.
            pub fn clear(&mut self) {
                self.data.clear();
                self.index.clear();
                self.presence = 0;
            }

            /// Resets for reuse with the given slot count, reusing existing
            /// heap allocations when large enough. Data is cleared and all
            /// index entries are set to ABSENT.
            ///
            /// # Panics
            /// Panics if `slot_count` exceeds `MAX_SLOTS` (64).
            #[inline(always)]
            pub fn reset_for_reuse(&mut self, slot_count: usize) {
                assert!(slot_count <= MAX_SLOTS, "slot_count {slot_count} exceeds MAX_SLOTS ({MAX_SLOTS})");
                self.data.clear();
                self.index.clear();
                self.index.resize(slot_count, SlotEntry::ABSENT);
                self.presence = 0;
            }

            /// Returns the presence bitmap (bit `i` set = slot `i` present).
            #[inline(always)]
            pub fn presence_bitmap(&self) -> u64 {
                self.presence
            }

            /// Returns the highest present FRN (slot index), or 0 if none present.
            /// Slot 0 is excluded (reserved/always absent).
            #[inline(always)]
            pub fn highest_present_frn(&self) -> u16 {
                // Mask out bit 0, then find highest set bit.
                let bits = self.presence & !1u64;
                if bits == 0 {
                    return 0;
                }
                (63 - bits.leading_zeros()) as u16
            }

            /// Iterates over present slots, yielding `(frn_index, &[u8])`.
            /// Uses bitmap-driven iteration: O(present) cost, no branch
            /// mispredictions on absent entries.
            pub fn present_items(&self) -> impl Iterator<Item = (u16, &[u8])> + '_ {
                // Mask out bit 0 (slot 0 is reserved/always absent).
                let mut bits = self.presence & !1u64;
                std::iter::from_fn(move || {
                    if bits != 0 {
                        let idx = bits.trailing_zeros() as usize;
                        bits &= bits - 1; // clear lowest set bit
                        let entry = self.index[idx];
                        let start = entry.offset as usize;
                        let end = start + entry.len as usize;
                        Some((idx as u16, &self.data[start..end]))
                    } else {
                        None
                    }
                })
            }

            /// Constructs from the legacy `Vec<Option<Vec<u8>>>` layout (for tests/compat).
            pub fn into_vec(self) -> Vec<Option<Vec<u8>>> {
                self.index.iter().map(|entry| {
                    if !entry.is_present() {
                        None
                    } else {
                        let start = entry.offset as usize;
                        let end = start + entry.len as usize;
                        Some(self.data[start..end].to_vec())
                    }
                }).collect()
            }
        }

        impl PartialEq for OwnedRawRecordSlots {
            fn eq(&self, other: &Self) -> bool {
                if self.index.len() != other.index.len() || self.presence != other.presence {
                    return false;
                }

                let mut bits = self.presence;
                while bits != 0 {
                    let idx = bits.trailing_zeros() as usize;
                    bits &= bits - 1;
                    if self.get(idx) != other.get(idx) {
                        return false;
                    }
                }

                true
            }
        }

        impl Eq for OwnedRawRecordSlots {}

        impl From<Vec<Option<Vec<u8>>>> for OwnedRawRecordSlots {
            fn from(slots: Vec<Option<Vec<u8>>>) -> Self {
                assert!(
                    slots.len() <= MAX_SLOTS,
                    "slot vec length {} exceeds MAX_SLOTS ({MAX_SLOTS})",
                    slots.len(),
                );
                let total_bytes: usize = slots.iter().filter_map(|s| s.as_ref()).map(|v| v.len()).sum();
                let mut data = Vec::with_capacity(total_bytes);
                let mut index = Vec::with_capacity(slots.len());
                let mut presence = 0u64;
                for (i, slot) in slots.iter().enumerate() {
                    match slot {
                        Some(raw) => {
                            let offset = data.len();
                            data.extend_from_slice(raw);
                            index.push(SlotEntry { offset: offset as u32, len: checked_slot_len(raw.len()) });
                            presence |= 1u64 << (i as u32);
                        }
                        None => {
                            index.push(SlotEntry::ABSENT);
                        }
                    }
                }
                Self { data, index, presence }
            }
        }

        impl From<OwnedRawRecordSlots> for Vec<Option<Vec<u8>>> {
            fn from(value: OwnedRawRecordSlots) -> Self {
                value.into_vec()
            }
        }

        impl AsRef<OwnedRawRecordSlots> for OwnedRawRecordSlots {
            fn as_ref(&self) -> &OwnedRawRecordSlots {
                self
            }
        }

        impl AsMut<OwnedRawRecordSlots> for OwnedRawRecordSlots {
            fn as_mut(&mut self) -> &mut OwnedRawRecordSlots {
                self
            }
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum TypedEncodeError {
            InvalidFrn { frn: u16 },
            MalformedSetterTarget,
            EmptyRawItem,
            RawItemTooLong { len: usize },
            ValueOutOfRange,
            InvalidScaledValue,
            NestedPayloadTooLong,
            NestedBindingMismatch,
        }

        impl fmt::Display for TypedEncodeError {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self {
                    TypedEncodeError::InvalidFrn { frn } => {
                        write!(f, "invalid typed record FRN {frn}")
                    }
                    TypedEncodeError::MalformedSetterTarget => {
                        write!(f, "typed setter target field slot is malformed")
                    }
                    TypedEncodeError::EmptyRawItem => {
                        write!(f, "empty raw item is invalid")
                    }
                    TypedEncodeError::RawItemTooLong { len } => {
                        write!(f, "raw item length {len} exceeds u16::MAX")
                    }
                    TypedEncodeError::ValueOutOfRange => {
                        write!(f, "typed semantic setter value exceeds field width")
                    }
                    TypedEncodeError::InvalidScaledValue => {
                        write!(
                            f,
                            "typed semantic setter value must be finite and exactly representable"
                        )
                    }
                    TypedEncodeError::NestedPayloadTooLong => {
                        write!(f, "nested LEN8 payload exceeds single-octet capacity")
                    }
                    TypedEncodeError::NestedBindingMismatch => {
                        write!(f, "typed nested binding mismatch")
                    }
                }
            }
        }

        impl std::error::Error for TypedEncodeError {}

        #[derive(Debug, Clone, Copy)]
        pub struct FieldBitsRef<'a> {
            bytes: &'a [u8],
            bit_offset: u16,
            bit_len: u16,
        }

        impl<'a> FieldBitsRef<'a> {
            pub const fn new(bytes: &'a [u8], bit_offset: u16, bit_len: u16) -> Self {
                Self {
                    bytes,
                    bit_offset,
                    bit_len,
                }
            }

            pub const fn bytes(&self) -> &'a [u8] {
                self.bytes
            }

            pub const fn bit_offset(&self) -> u16 {
                self.bit_offset
            }

            pub const fn bit_len(&self) -> u16 {
                self.bit_len
            }
        }

        #[inline(always)]
        pub fn field_bits(raw: &[u8], bit_offset: u16, bit_len: u16) -> Option<FieldBitsRef<'_>> {
            let total_bits = raw.len().saturating_mul(8);
            let start = usize::from(bit_offset);
            let end = start.checked_add(usize::from(bit_len))?;
            if end > total_bits {
                return None;
            }
            Some(FieldBitsRef::new(raw, bit_offset, bit_len))
        }

        #[inline(always)]
        fn byte_aligned_span(bit_offset: u16, bit_len: u16) -> Option<(usize, usize)> {
            if (bit_offset & 7) != 0 || (bit_len & 7) != 0 {
                return None;
            }
            let byte_len = usize::from(bit_len / 8);
            if byte_len == 0 || byte_len > 8 {
                return None;
            }
            Some((usize::from(bit_offset / 8), byte_len))
        }

        #[inline(always)]
        pub fn bits_to_u64(raw: &[u8], bit_offset: u16, bit_len: u16) -> Option<u64> {
            if bit_len == 0 || bit_len > 64 {
                return None;
            }
            let total_bits = raw.len().saturating_mul(8);
            let start = usize::from(bit_offset);
            let len = usize::from(bit_len);
            let end = start.checked_add(len)?;
            if end > total_bits {
                return None;
            }
            if let Some((byte_start, byte_len)) = byte_aligned_span(bit_offset, bit_len) {
                let bytes = raw.get(byte_start..byte_start + byte_len)?;
                let mut buffer = [0u8; 8];
                buffer[8 - byte_len..].copy_from_slice(bytes);
                return Some(u64::from_be_bytes(buffer));
            }
            let mut value = 0u64;
            for idx in 0..len {
                let bit_offset = start + idx;
                let byte = *raw.get(bit_offset / 8).unwrap_or(&0u8);
                let bit_in_byte = bit_offset % 8;
                let bit = (byte >> (7 - bit_in_byte)) & 1;
                value = (value << 1) | u64::from(bit);
            }
            Some(value)
        }

        #[inline(always)]
        pub fn bits_to_i64(raw: &[u8], bit_offset: u16, bit_len: u16) -> Option<i64> {
            let value = bits_to_u64(raw, bit_offset, bit_len)?;
            let width = u32::from(bit_len);
            if width == 64 {
                return Some(value as i64);
            }
            let sign_bit = 1u64 << (width - 1);
            if (value & sign_bit) == 0 {
                return i64::try_from(value).ok();
            }
            let extend_mask = (!0u64) << width;
            Some((value | extend_mask) as i64)
        }

        #[inline(always)]
        pub fn projection_take_n(payload: &[u8], cursor: &mut usize, n_bytes: usize) -> Option<()> {
            let end = cursor.checked_add(n_bytes)?;
            if end > payload.len() {
                return None;
            }
            *cursor = end;
            Some(())
        }

        #[inline(always)]
        pub fn projection_take_len8(payload: &[u8], cursor: &mut usize) -> Option<()> {
            let start = *cursor;
            let len = usize::from(*payload.get(start)?);
            if len == 0 {
                return None;
            }
            let end = start.checked_add(len)?;
            if end > payload.len() {
                return None;
            }
            *cursor = end;
            Some(())
        }

        #[inline(always)]
        pub fn projection_take_rep8(
            payload: &[u8],
            cursor: &mut usize,
            elem_bytes: usize,
        ) -> Option<()> {
            let start = *cursor;
            let rep = usize::from(*payload.get(start)?);
            let total = rep
                .checked_mul(elem_bytes)
                .and_then(|bytes| bytes.checked_add(1))?;
            let end = start.checked_add(total)?;
            if end > payload.len() {
                return None;
            }
            *cursor = end;
            Some(())
        }

        /// Projection-side counterpart of `take_fx_chain`; see its documentation
        /// for how `extent_bytes` and `tail_bytes` describe the continuation.
        #[inline(always)]
        pub fn projection_take_fx_chain(
            payload: &[u8],
            cursor: &mut usize,
            first_bytes: usize,
            extent_bytes: usize,
            tail_bytes: usize,
        ) -> Option<()> {
            let mut take = |group_bytes: usize| -> Option<bool> {
                let start = *cursor;
                let end = start.checked_add(group_bytes)?;
                if end > payload.len() {
                    return None;
                }
                let fx = payload[end - 1] & 0x01;
                *cursor = end;
                Some(fx != 0)
            };

            if !take(first_bytes)? {
                return Some(());
            }
            if extent_bytes > 0 {
                while take(extent_bytes)? {}
                return Some(());
            }
            if tail_bytes > 0 {
                let start = *cursor;
                let end = start.checked_add(tail_bytes)?;
                if end > payload.len() {
                    return None;
                }
                *cursor = end;
                return Some(());
            }
            None
        }

        #[inline(always)]
        pub fn projection_take_compound_presence(
            payload: &[u8],
            cursor: &mut usize,
            max_map_bytes: usize,
            presence: &mut [u8; 32],
        ) -> Option<usize> {
            let mut len = 0usize;
            loop {
                if len >= max_map_bytes || len >= presence.len() {
                    return None;
                }
                let octet = *payload.get(*cursor)?;
                *cursor = cursor.checked_add(1)?;
                presence[len] = octet;
                len += 1;
                if (octet & 0x01) == 0 {
                    break;
                }
            }
            Some(len)
        }

        #[inline(always)]
        pub fn projection_compound_bit_set(presence: &[u8], bit_index: u32) -> bool {
            let Ok(bit_index) = usize::try_from(bit_index) else {
                return false;
            };
            let byte_idx = bit_index / 7;
            let bit_in_byte = bit_index % 7;
            presence
                .get(byte_idx)
                .is_some_and(|octet| (octet & (0x80_u8 >> bit_in_byte)) != 0)
        }

        #[inline(always)]
        pub fn projection_explicit_body(raw: &[u8]) -> Option<&[u8]> {
            let len = usize::from(*raw.first()?);
            if len == 0 {
                return None;
            }
            raw.get(1..len)
        }

        #[inline(always)]
        pub fn projection_repetitive_regular_first(
            raw: &[u8],
            elem_bytes: usize,
        ) -> Option<&[u8]> {
            projection_repetitive_regular_nth(raw, elem_bytes, 0)
        }

        /// Element `element_idx` of a REP-counted repetitive item, or `None`
        /// once the index reaches the repetition count.
        #[inline(always)]
        pub fn projection_repetitive_regular_nth(
            raw: &[u8],
            elem_bytes: usize,
            element_idx: u32,
        ) -> Option<&[u8]> {
            let rep = usize::from(*raw.first()?);
            let idx = usize::try_from(element_idx).ok()?;
            if idx >= rep {
                return None;
            }
            let start = 1usize.checked_add(idx.checked_mul(elem_bytes)?)?;
            let end = start.checked_add(elem_bytes)?;
            raw.get(start..end)
        }

        #[inline(always)]
        pub fn projection_repetitive_fx_first(raw: &[u8], chunk_bytes: usize) -> Option<&[u8]> {
            projection_repetitive_fx_nth(raw, chunk_bytes, 0)
        }

        /// Chunk `element_idx` of an FX-chained repetitive item.
        ///
        /// Chunks are fixed width, so the offset is arithmetic. `raw` is the
        /// slice the structural decode produced by following the FX chain to its
        /// end, so it holds whole chunks and nothing after them: a chunk that
        /// fits inside it is a chunk that exists. Checking the preceding chunk's
        /// FX bit keeps the local invariant without rescanning the chain, which
        /// is what made walking every element quadratic in the element count.
        #[inline(always)]
        pub fn projection_repetitive_fx_nth(
            raw: &[u8],
            chunk_bytes: usize,
            element_idx: u32,
        ) -> Option<&[u8]> {
            if chunk_bytes == 0 {
                return None;
            }
            let index = usize::try_from(element_idx).ok()?;
            let start = index.checked_mul(chunk_bytes)?;
            if index > 0 {
                let previous = raw.get(start.checked_sub(chunk_bytes)?..start)?;
                if (previous[chunk_bytes - 1] & 0x01) == 0 {
                    return None;
                }
            }
            let end = start.checked_add(chunk_bytes)?;
            raw.get(start..end)
        }

        #[inline(always)]
        pub fn encode_single_record_payload_from_slots(
            slots: &OwnedRawRecordSlots,
        ) -> Result<Vec<u8>, TypedEncodeError> {
            let highest_frn = usize::from(slots.highest_present_frn());
            let fspec_len = if highest_frn == 0 {
                1usize
            } else {
                ((highest_frn - 1) / 7) + 1
            };
            let mut payload = vec![0u8; fspec_len];
            for (frn, raw) in slots.present_items() {
                if raw.is_empty() {
                    return Err(TypedEncodeError::EmptyRawItem);
                }
                let frn_idx = usize::from(frn);
                let bit_idx = frn_idx - 1;
                payload[bit_idx / 7] |= 0x80_u8 >> (bit_idx % 7);
            }
            for octet in payload.iter_mut().take(fspec_len.saturating_sub(1)) {
                *octet |= 0x01;
            }
            for (_frn, raw) in slots.present_items() {
                payload.extend_from_slice(raw);
            }
            Ok(payload)
        }

        #[inline(always)]
        pub fn frame_len8_payload(payload: &[u8]) -> Result<Vec<u8>, TypedEncodeError> {
            let total_len = payload
                .len()
                .checked_add(1)
                .ok_or(TypedEncodeError::NestedPayloadTooLong)?;
            let len =
                u8::try_from(total_len).map_err(|_| TypedEncodeError::NestedPayloadTooLong)?;
            let mut framed = Vec::with_capacity(total_len);
            framed.push(len);
            framed.extend_from_slice(payload);
            Ok(framed)
        }

        #[inline(always)]
        pub fn set_bits_u64(
            raw: &mut [u8],
            bit_offset: u16,
            bit_len: u16,
            value: u64,
        ) -> Option<()> {
            if bit_len == 0 || bit_len > 64 {
                return None;
            }
            let total_bits = raw.len().saturating_mul(8);
            let start = usize::from(bit_offset);
            let len = usize::from(bit_len);
            let end = start.checked_add(len)?;
            if end > total_bits {
                return None;
            }
            let max_value = if len == 64 {
                u64::MAX
            } else {
                (1u64 << len) - 1
            };
            if value > max_value {
                return None;
            }
            if let Some((byte_start, byte_len)) = byte_aligned_span(bit_offset, bit_len) {
                let bytes = value.to_be_bytes();
                raw.get_mut(byte_start..byte_start + byte_len)?
                    .copy_from_slice(&bytes[8 - byte_len..]);
                return Some(());
            }
            for idx in 0..len {
                let absolute_bit = start + idx;
                let byte_idx = absolute_bit / 8;
                let bit_idx = absolute_bit % 8;
                let shift = 7u32.checked_sub(u32::try_from(bit_idx).ok()?)?;
                let mask = 1u8 << shift;
                let bit = (value >> (len - 1 - idx)) & 1;
                if bit == 0 {
                    raw[byte_idx] &= !mask;
                } else {
                    raw[byte_idx] |= mask;
                }
            }
            Some(())
        }

        #[inline(always)]
        pub fn set_bits_i64(
            raw: &mut [u8],
            bit_offset: u16,
            bit_len: u16,
            value: i64,
        ) -> Option<()> {
            if bit_len == 0 || bit_len > 64 {
                return None;
            }
            let width = u32::from(bit_len);
            let value = i128::from(value);
            let (min, max) = if width == 64 {
                (i128::from(i64::MIN), i128::from(i64::MAX))
            } else {
                let sign_mask = 1i128 << (width - 1);
                (-sign_mask, sign_mask - 1)
            };
            if value < min || value > max {
                return None;
            }
            let mask = if width == 64 {
                u64::MAX
            } else {
                (1u64 << width) - 1
            };
            let raw_bits = (value as i64 as u64) & mask;
            set_bits_u64(raw, bit_offset, bit_len, raw_bits)
        }

        #[inline(always)]
        pub fn set_bits_u64_checked(
            raw: &mut [u8],
            bit_offset: u16,
            bit_len: u16,
            value: u64,
        ) -> Result<(), TypedEncodeError> {
            set_bits_u64(raw, bit_offset, bit_len, value).ok_or(TypedEncodeError::ValueOutOfRange)
        }

        #[inline(always)]
        pub fn set_bits_i64_checked(
            raw: &mut [u8],
            bit_offset: u16,
            bit_len: u16,
            value: i64,
        ) -> Result<(), TypedEncodeError> {
            set_bits_i64(raw, bit_offset, bit_len, value).ok_or(TypedEncodeError::ValueOutOfRange)
        }

        #[inline(always)]
        pub fn scaled_f64_to_u64_exact(value: f64, scale: f64) -> Result<u64, TypedEncodeError> {
            if !value.is_finite() || !scale.is_finite() || scale == 0.0 {
                return Err(TypedEncodeError::InvalidScaledValue);
            }
            let scaled = value / scale;
            if !scaled.is_finite() || scaled < 0.0 {
                return Err(TypedEncodeError::InvalidScaledValue);
            }
            let rounded = scaled.round();
            if rounded != scaled || rounded > (u64::MAX as f64) {
                return Err(TypedEncodeError::InvalidScaledValue);
            }
            let raw_value = rounded as u64;
            if (raw_value as f64) != rounded {
                return Err(TypedEncodeError::InvalidScaledValue);
            }
            Ok(raw_value)
        }

        #[inline(always)]
        pub fn scaled_f64_to_i64_exact(value: f64, scale: f64) -> Result<i64, TypedEncodeError> {
            if !value.is_finite() || !scale.is_finite() || scale == 0.0 {
                return Err(TypedEncodeError::InvalidScaledValue);
            }
            let scaled = value / scale;
            if !scaled.is_finite() {
                return Err(TypedEncodeError::InvalidScaledValue);
            }
            let rounded = scaled.round();
            if rounded != scaled {
                return Err(TypedEncodeError::InvalidScaledValue);
            }
            if rounded < (i64::MIN as f64) || rounded > (i64::MAX as f64) {
                return Err(TypedEncodeError::InvalidScaledValue);
            }
            let raw_value = rounded as i64;
            if (raw_value as f64) != rounded {
                return Err(TypedEncodeError::InvalidScaledValue);
            }
            Ok(raw_value)
        }

        #[cfg(test)]
        mod tests {
            use super::*;

            #[test]
            fn bits_to_u64_reads_byte_aligned_values() {
                assert_eq!(bits_to_u64(&[0x12], 0, 8), Some(0x12));
                assert_eq!(bits_to_u64(&[0x12, 0x34, 0x56], 0, 24), Some(0x123456));
                assert_eq!(bits_to_u64(&[0xAA, 0x34, 0x56, 0xBB], 8, 16), Some(0x3456));
                assert_eq!(
                    bits_to_u64(&[0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF], 0, 64),
                    Some(0x0123_4567_89AB_CDEF)
                );
            }

            #[test]
            fn bits_to_u64_reads_unaligned_values() {
                let raw = [0b1011_0110, 0b0101_1100, 0];
                assert_eq!(bits_to_u64(&raw, 3, 10), Some(0b1011001011));
                assert_eq!(bits_to_u64(&raw, 4, 4), Some(0b0110));
            }

            #[test]
            fn bits_to_u64_rejects_invalid_inputs() {
                assert_eq!(bits_to_u64(&[0x12], 0, 0), None);
                assert_eq!(bits_to_u64(&[0x12], 0, 65), None);
                assert_eq!(bits_to_u64(&[0x12], 4, 8), None);
            }

            #[test]
            fn bits_to_i64_sign_extends_values() {
                assert_eq!(bits_to_i64(&[0b1110_0000], 0, 3), Some(-1));
                assert_eq!(bits_to_i64(&[0b1000_0000], 0, 1), Some(-1));
                assert_eq!(bits_to_i64(&[0b0110_0000], 0, 3), Some(3));
                assert_eq!(bits_to_i64(&[0xFF, 0xFC], 2, 14), Some(-4));
            }

            #[test]
            fn set_bits_u64_writes_byte_aligned_values() {
                let mut raw = [0xAA, 0x00, 0x00, 0xBB];
                assert_eq!(set_bits_u64(&mut raw, 8, 16, 0x3456), Some(()));
                assert_eq!(raw, [0xAA, 0x34, 0x56, 0xBB]);

                let mut raw = [0; 8];
                assert_eq!(
                    set_bits_u64(&mut raw, 0, 64, 0x0123_4567_89AB_CDEF),
                    Some(())
                );
                assert_eq!(raw, [0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF]);
            }

            #[test]
            fn set_bits_u64_writes_unaligned_values() {
                let mut raw = [0; 3];
                assert_eq!(set_bits_u64(&mut raw, 3, 10, 0b1011001011), Some(()));
                assert_eq!(raw, [0x16, 0x58, 0x00]);
            }

            #[test]
            fn set_bits_u64_roundtrips_selected_values() {
                let cases = [
                    (0u16, 8u16, 0x12u64),
                    (8, 16, 0x3456),
                    (3, 10, 0b1011001011),
                    (4, 12, 0xABC),
                    (0, 56, 0x0001_2345_6789_ABCD_u64),
                    (0, 64, 0x0123_4567_89AB_CDEFu64),
                ];
                for (bit_offset, bit_len, value) in cases {
                    let raw_len = (usize::from(bit_offset) + usize::from(bit_len)).div_ceil(8);
                    let mut raw = vec![0u8; raw_len];
                    assert_eq!(set_bits_u64(&mut raw, bit_offset, bit_len, value), Some(()));
                    assert_eq!(bits_to_u64(&raw, bit_offset, bit_len), Some(value));
                }
            }

            #[test]
            fn set_bits_u64_rejects_out_of_range_or_bounds() {
                let mut raw = [0u8; 1];
                assert_eq!(set_bits_u64(&mut raw, 0, 8, 0x1FF), None);
                assert_eq!(set_bits_u64(&mut raw, 5, 8, 0x12), None);
                assert_eq!(set_bits_u64(&mut raw, 0, 0, 1), None);
            }

            #[test]
            fn set_bits_i64_roundtrips_selected_values() {
                let cases = [
                    (0u16, 1u16, -1i64),
                    (0, 1, 0),
                    (2, 6, -7),
                    (1, 6, 15),
                    (0, 8, -128),
                    (0, 8, 127),
                    (1, 14, -1234),
                    (0, 64, i64::MIN),
                    (0, 64, i64::MAX),
                ];
                for (bit_offset, bit_len, value) in cases {
                    let raw_len = (usize::from(bit_offset) + usize::from(bit_len)).div_ceil(8);
                    let mut raw = vec![0u8; raw_len];
                    assert_eq!(set_bits_i64(&mut raw, bit_offset, bit_len, value), Some(()));
                    assert_eq!(bits_to_i64(&raw, bit_offset, bit_len), Some(value));
                }
            }

            #[test]
            fn set_bits_i64_rejects_out_of_range_values() {
                let mut raw = [0u8; 1];
                assert_eq!(set_bits_i64(&mut raw, 0, 8, -129), None);
                assert_eq!(set_bits_i64(&mut raw, 0, 8, 128), None);
                assert_eq!(set_bits_i64(&mut raw, 0, 1, 1), None);
            }
        }
    }
}
"#
}

#[derive(Debug, Clone)]
struct SharedDecodePlanEntry {
    name: String,
    program: PlanAstProgram,
}

fn collect_shared_decode_plan_registry(
    lowered_specs: &[LoweredSpec],
) -> Result<Vec<SharedDecodePlanEntry>, String> {
    let mut by_name = BTreeMap::<String, PlanAstProgram>::new();
    for lowered in lowered_specs {
        for item in &lowered.items {
            let Some(plan) = item.variable_plan.as_ref() else {
                continue;
            };
            let name = shared_decode_plan_fn_name(plan);
            if let Some(existing) = by_name.get(name.as_str()) {
                if existing != plan {
                    return Err(format!("shared decode plan hash collision for `{name}`"));
                }
                continue;
            }
            by_name.insert(name, plan.clone());
        }
    }

    Ok(by_name
        .into_iter()
        .map(|(name, program)| SharedDecodePlanEntry { name, program })
        .collect())
}

fn render_shared_decode_plan_module(lowered_specs: &[LoweredSpec]) -> Result<String, String> {
    let registry = collect_shared_decode_plan_registry(lowered_specs)?;
    if registry.is_empty() {
        return Ok(String::new());
    }

    let mut out = String::new();
    render_shared_module_prelude(
        &mut out,
        "shared_decode_plans",
        &[
            "use rusterix_core::BoundaryError;",
            "#[allow(unused_imports)]",
            "use crate::shared::decode::{boundary_error, take_fx_chain, take_len8, take_n, take_rep8};",
        ],
    );

    for entry in &registry {
        render_shared_decode_plan_entry(&mut out, entry);
    }

    render_shared_module_footer(&mut out);
    Ok(out)
}

fn collect_shared_typed_plan_registry(
    lowered_specs: &[LoweredSpec],
) -> Result<Vec<ProjectionPlanRegistryEntry>, String> {
    let mut by_name = BTreeMap::<String, PlanAstProgram>::new();
    for lowered in lowered_specs {
        for entry in collect_projection_plan_registry(lowered) {
            if let Some(existing) = by_name.get(entry.name.as_str()) {
                if existing != &entry.program {
                    return Err(format!(
                        "shared typed projection plan hash collision for `{}`",
                        entry.name
                    ));
                }
                continue;
            }
            by_name.insert(entry.name, entry.program);
        }
    }

    Ok(by_name
        .into_iter()
        .map(|(name, program)| ProjectionPlanRegistryEntry { name, program })
        .collect())
}

fn render_shared_typed_plan_module(lowered_specs: &[LoweredSpec]) -> Result<String, String> {
    let registry = collect_shared_typed_plan_registry(lowered_specs)?;
    if registry.is_empty() {
        return Ok(String::new());
    }

    let mut out = String::new();
    render_shared_module_prelude(
        &mut out,
        "shared_typed_plans",
        &[
            "#[allow(unused_imports)]",
            "use crate::shared::typed::{projection_compound_bit_set, projection_take_compound_presence, projection_take_fx_chain, projection_take_len8, projection_take_n, projection_take_rep8};",
        ],
    );

    for entry in &registry {
        render_shared_typed_plan_entry(&mut out, entry, &registry);
    }

    render_shared_module_footer(&mut out);
    Ok(out)
}

struct ProjectionHelperRegistryEntry {
    name: String,
    steps: Vec<TypedProjectionStep>,
}

fn collect_shared_typed_projection_helper_registry(
    lowered_specs: &[LoweredSpec],
) -> Result<Vec<ProjectionHelperRegistryEntry>, String> {
    let mut by_name = BTreeMap::<String, (Vec<TypedProjectionStep>, bool)>::new();
    for lowered in lowered_specs {
        for item in &lowered.typed.items {
            for field in &item.fields {
                let Some(projection) = field.projection.as_ref() else {
                    continue;
                };
                // A selector addresses elements with a single index, so a field
                // buried under two repetitions has no unambiguous element to
                // return. Unreachable while a repetitive variation is required to
                // be fixed-size — a repetition is not — but that rule lives in
                // the decode-plan lowering, far from here; keep the check so
                // relaxing it surfaces as an error instead of as output that
                // silently projects only the outer repetition's first element.
                let repetitive_levels = projection
                    .steps
                    .iter()
                    .filter(|step| is_repetitive_projection_step(step))
                    .count();
                if repetitive_levels > 1 {
                    return Err(format!(
                        "cat{:03} {} typed projection for `{}` nests {repetitive_levels} repetitive levels; \
                         selector element indexing addresses one",
                        lowered.category, lowered.profile, field.path
                    ));
                }
                let name = shared_typed_projection_helper_fn_name(
                    &projection.steps,
                    projection.extended_chain,
                );
                if let Some((existing_steps, existing_extended_chain)) = by_name.get(name.as_str())
                {
                    if existing_steps != &projection.steps
                        || *existing_extended_chain != projection.extended_chain
                    {
                        return Err(format!(
                            "shared typed projection helper hash collision for `{name}`"
                        ));
                    }
                    continue;
                }
                by_name.insert(name, (projection.steps.clone(), projection.extended_chain));
            }
        }
    }

    Ok(by_name
        .into_iter()
        .map(|(name, (steps, _extended_chain))| ProjectionHelperRegistryEntry { name, steps })
        .collect())
}

fn render_shared_typed_projection_helper_module(
    lowered_specs: &[LoweredSpec],
) -> Result<String, String> {
    let registry = collect_shared_typed_projection_helper_registry(lowered_specs)?;
    let mut out = String::new();
    render_shared_module_prelude(&mut out, "shared_typed_projection_helpers", &[]);
    if registry.is_empty() {
        render_shared_module_footer(&mut out);
        return Ok(out);
    }

    render_shared_module_imports(
        &mut out,
        &[
            "#[allow(unused_imports)]",
            "use crate::shared::typed::{projection_compound_bit_set, projection_repetitive_fx_first, projection_repetitive_fx_nth, projection_repetitive_regular_first, projection_repetitive_regular_nth, projection_take_compound_presence};",
        ],
    );

    for entry in &registry {
        render_shared_typed_projection_helper_entry(&mut out, entry);
    }

    render_shared_module_footer(&mut out);
    Ok(out)
}

fn render_shared_module_prelude(out: &mut String, module_name: &str, imports: &[&str]) {
    writeln!(out, "mod {module_name} {{").unwrap();
    render_shared_module_imports(out, imports);
}

fn render_shared_module_imports(out: &mut String, imports: &[&str]) {
    if imports.is_empty() {
        return;
    }
    for import in imports {
        write_indented_line(out, 1, import);
    }
    writeln!(out).unwrap();
}

fn render_shared_module_footer(out: &mut String) {
    writeln!(out, "}}").unwrap();
}

fn render_shared_decode_plan_entry(out: &mut String, entry: &SharedDecodePlanEntry) {
    write_indented_line(out, 1, "#[inline(always)]");
    write_indented_line(
        out,
        1,
        &format!(
            "pub(crate) fn {}(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {{",
            entry.name
        ),
    );
    let mut ctx = RenderPlanCtx {
        compound_counter: 0,
    };
    render_plan_program(out, &entry.program, 2, &mut ctx);
    write_indented_line(out, 2, "Ok(())");
    write_indented_line(out, 1, "}");
    writeln!(out).unwrap();
}

fn render_shared_typed_plan_entry(
    out: &mut String,
    entry: &ProjectionPlanRegistryEntry,
    registry: &[ProjectionPlanRegistryEntry],
) {
    write_indented_line(out, 1, "#[inline(always)]");
    write_indented_line(
        out,
        1,
        &format!(
            "pub(crate) fn {}(payload: &[u8], cursor: &mut usize) -> Option<()> {{",
            entry.name
        ),
    );
    let mut ctx = RenderProjectionPlanCtx {
        compound_counter: 0,
    };
    render_projection_plan_program(out, &entry.program, 2, &mut ctx, registry);
    write_indented_line(out, 2, "Some(())");
    write_indented_line(out, 1, "}");
    writeln!(out).unwrap();
}

fn render_shared_typed_projection_helper_entry(
    out: &mut String,
    entry: &ProjectionHelperRegistryEntry,
) {
    let element_param = if indexed_repetitive_step(&entry.steps).is_some() {
        "element_idx"
    } else {
        "_element_idx"
    };
    write_indented_line(out, 1, "#[inline(always)]");
    write_indented_line(
        out,
        1,
        &format!(
            "pub(crate) fn {}(raw: &[u8], {element_param}: u32) -> Option<&[u8]> {{",
            entry.name
        ),
    );
    render_shared_projection_helper_steps(out, 2, &entry.steps);
    write_indented_line(out, 2, "Some(projected)");
    write_indented_line(out, 1, "}");
    writeln!(out).unwrap();
}

/// The repetitive step an element index addresses. Step lists carrying more than
/// one repetitive level are rejected when the registry is collected, so there is
/// never a choice to make here.
fn indexed_repetitive_step(steps: &[TypedProjectionStep]) -> Option<usize> {
    steps.iter().position(is_repetitive_projection_step)
}

fn render_shared_projection_helper_steps(
    out: &mut String,
    indent: usize,
    steps: &[TypedProjectionStep],
) {
    if steps.is_empty() {
        write_indented_line(out, indent, "let projected = raw;");
    } else {
        write_indented_line(out, indent, "let mut projected = raw;");
    }
    let indexed_step = indexed_repetitive_step(steps);
    for (step_idx, step) in steps.iter().enumerate() {
        match step {
            TypedProjectionStep::RepetitiveRegularFirst { elem_bytes } => {
                let line = if indexed_step == Some(step_idx) {
                    format!(
                        "projected = projection_repetitive_regular_nth(projected, usize::try_from({elem_bytes}u32).ok()?, element_idx)?;"
                    )
                } else {
                    format!(
                        "projected = projection_repetitive_regular_first(projected, usize::try_from({elem_bytes}u32).ok()?)?;"
                    )
                };
                write_indented_line(out, indent, &line);
            }
            TypedProjectionStep::RepetitiveFxFirst { chunk_bytes } => {
                let line = if indexed_step == Some(step_idx) {
                    format!(
                        "projected = projection_repetitive_fx_nth(projected, usize::try_from({chunk_bytes}u32).ok()?, element_idx)?;"
                    )
                } else {
                    format!(
                        "projected = projection_repetitive_fx_first(projected, usize::try_from({chunk_bytes}u32).ok()?)?;"
                    )
                };
                write_indented_line(out, indent, &line);
            }
            TypedProjectionStep::CompoundSubitem {
                max_map_bytes,
                target_bit_index,
                preceding_bit_indices,
                preceding_plans,
                target_plan,
            } => {
                let compound_step = CompoundProjectionStep {
                    step_idx,
                    max_map_bytes: *max_map_bytes,
                    target_bit_index: *target_bit_index,
                    preceding_bit_indices,
                    preceding_plans,
                    target_plan,
                };
                render_shared_projection_helper_compound_step(out, indent, compound_step);
            }
        }
    }
}

#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn render_shared_projection_helper_compound_step(
    out: &mut String,
    indent: usize,
    step: CompoundProjectionStep<'_>,
) {
    if step.preceding_bit_indices.len() != step.preceding_plans.len() {
        write_indented_line(out, indent, "return None;");
        return;
    }

    let target_plan_name = shared_typed_projection_plan_fn_name(step.target_plan);
    let preceding_plan_entries = step
        .preceding_bit_indices
        .iter()
        .zip(step.preceding_plans.iter())
        .map(|(bit_index, plan)| (*bit_index, shared_typed_projection_plan_fn_name(plan)))
        .collect::<Vec<_>>();

    let presence_name = format!("compound_presence_{}", step.step_idx);
    let cursor_name = format!("compound_cursor_{}", step.step_idx);
    let map_len_name = format!("compound_map_len_{}", step.step_idx);
    let bit_idx_name = format!("compound_bit_idx_{}", step.step_idx);
    let target_start_name = format!("compound_target_start_{}", step.step_idx);

    write_indented_line(
        out,
        indent,
        &format!("let mut {presence_name} = [0_u8; 32];"),
    );
    write_indented_line(out, indent, &format!("let mut {cursor_name} = 0usize;"));
    write_indented_line(
        out,
        indent,
        &format!(
            "let {map_len_name} = projection_take_compound_presence(projected, &mut {cursor_name}, usize::try_from({}u32).ok()?, &mut {presence_name})?;",
            step.max_map_bytes
        ),
    );
    write_indented_line(
        out,
        indent,
        &format!(
            "if !projection_compound_bit_set(&{presence_name}[..{map_len_name}], {}u32) {{",
            step.target_bit_index
        ),
    );
    write_indented_line(out, indent + 1, "return None;");
    write_indented_line(out, indent, "}");
    if step.target_bit_index > 0 {
        write_indented_line(
            out,
            indent,
            &format!("for {bit_idx_name} in 0..{}u32 {{", step.target_bit_index),
        );
        write_indented_line(
            out,
            indent + 1,
            &format!(
                "if projection_compound_bit_set(&{presence_name}[..{map_len_name}], {bit_idx_name}) {{"
            ),
        );
        if preceding_plan_entries.is_empty() {
            write_indented_line(out, indent + 2, "return None;");
        } else {
            write_indented_line(out, indent + 2, &format!("match {bit_idx_name} {{"));
            for (bit_index, plan_name) in &preceding_plan_entries {
                write_indented_line(
                    out,
                    indent + 3,
                    &format!(
                        "{bit_index}u32 => crate::shared_typed_plans::{plan_name}(projected, &mut {cursor_name})?,"
                    ),
                );
            }
            write_indented_line(out, indent + 3, "_ => return None,");
            write_indented_line(out, indent + 2, "}");
        }
        write_indented_line(out, indent + 1, "}");
        write_indented_line(out, indent, "}");
    }
    write_indented_line(
        out,
        indent,
        &format!("let {target_start_name} = {cursor_name};"),
    );
    write_indented_line(
        out,
        indent,
        &format!("crate::shared_typed_plans::{target_plan_name}(projected, &mut {cursor_name})?;"),
    );
    write_indented_line(
        out,
        indent,
        &format!("projected = projected.get({target_start_name}..{cursor_name})?;"),
    );
}
