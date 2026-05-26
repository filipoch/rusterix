use super::*;
use crate::render::typed::naming::typed_carrier_ref_name;

pub(super) fn render_typed_bds_carrier_impls(out: &mut String, lowered: &LoweredSpec) {
    if lowered.profile == InternalProfile::Cat && matches!(lowered.category, 7 | 10 | 20 | 48) {
        for item in &lowered.typed.items {
            if item.symbol.final_identifier != "i250" {
                continue;
            }
            let Some(payload_accessor) = select_i250_payload_accessor(item) else {
                continue;
            };
            if !typed_item_has_field(item, "bds1") || !typed_item_has_field(item, "bds2") {
                continue;
            }
            let type_name = typed_carrier_ref_name(item);
            writeln!(
                out,
                "impl<'a> crate::typed::I250BdsCarrierRef for {type_name}<'a> {{"
            )
            .unwrap();
            writeln!(out, "    const BDS_CATEGORY: u8 = {};", lowered.category).unwrap();
            writeln!(
                out,
                "    fn bds_payload56(self) -> Option<u64> {{ self.{payload_accessor}() }}"
            )
            .unwrap();
            writeln!(
                out,
                "    fn bds_register_major(self) -> Option<u8> {{ self.bds1() }}"
            )
            .unwrap();
            writeln!(
                out,
                "    fn bds_register_minor(self) -> Option<u8> {{ self.bds2() }}"
            )
            .unwrap();
            writeln!(out, "}}").unwrap();
            writeln!(out).unwrap();
        }
    }

    if lowered.profile == InternalProfile::Cat && lowered.category == 48 {
        for item in &lowered.typed.items {
            if item.symbol.final_identifier != "i220" || !typed_item_has_field(item, "i220") {
                continue;
            }
            let type_name = typed_carrier_ref_name(item);
            writeln!(
                out,
                "impl<'a> crate::typed::Cat048I220AddressRef for {type_name}<'a> {{"
            )
            .unwrap();
            writeln!(
                out,
                "    fn i220_address(self) -> Option<u32> {{ self.i220() }}"
            )
            .unwrap();
            writeln!(out, "}}").unwrap();
            writeln!(out).unwrap();
        }
    }

    if lowered.profile == InternalProfile::Cat && lowered.category == 62 {
        const CAT062_I080_STATUS_FIELDS: &[&str] = &[
            "mon", "spi", "mrh", "src", "cnf", "sim", "tse", "tsb", "fpc", "aff", "stp", "kos",
            "ama", "md4", "me", "mi", "md5", "cst", "psr", "ssr", "mds", "ads", "suc", "aac",
            "sds", "ems", "pft", "fplt", "dupt", "dupf", "dupm",
        ];
        for item in &lowered.typed.items {
            if item.symbol.final_identifier == "i380" {
                let word_accessor = if typed_item_has_field(item, "bdsdata") {
                    Some("bdsdata")
                } else if typed_item_has_field(item, "mb") {
                    Some("mb")
                } else {
                    None
                };
                if let Some(word_accessor) = word_accessor {
                    let type_name = typed_carrier_ref_name(item);
                    writeln!(
                        out,
                        "impl<'a> crate::typed::Cat062I380BdsCarrierRef for {type_name}<'a> {{"
                    )
                    .unwrap();
                    writeln!(
                        out,
                        "    fn bds_word64(self) -> Option<u64> {{ self.{word_accessor}() }}"
                    )
                    .unwrap();
                    writeln!(out, "}}").unwrap();
                    writeln!(out).unwrap();
                }
                if typed_item_has_field(item, "adr") {
                    let type_name = typed_carrier_ref_name(item);
                    writeln!(
                        out,
                        "impl<'a> crate::typed::Cat062I380AddressRef for {type_name}<'a> {{"
                    )
                    .unwrap();
                    writeln!(
                        out,
                        "    fn i380_address(self) -> Option<u32> {{ self.adr() }}"
                    )
                    .unwrap();
                    writeln!(out, "}}").unwrap();
                    writeln!(out).unwrap();
                }
                continue;
            }

            if item.symbol.final_identifier == "i080"
                && typed_item_has_all_fields(item, CAT062_I080_STATUS_FIELDS)
            {
                let type_name = typed_carrier_ref_name(item);
                writeln!(
                    out,
                    "impl<'a> crate::typed::Cat062I080StatusRef for {type_name}<'a> {{"
                )
                .unwrap();
                for field_name in CAT062_I080_STATUS_FIELDS {
                    writeln!(
                        out,
                        "    fn {field_name}(self) -> Option<u8> {{ {type_name}::{field_name}(&self) }}"
                    )
                    .unwrap();
                }
                writeln!(out, "}}").unwrap();
                writeln!(out).unwrap();
            }
        }
    }
}

fn select_i250_payload_accessor(item: &TypedIrItem) -> Option<&'static str> {
    if typed_item_has_field(item, "mbdata") {
        Some("mbdata")
    } else if typed_item_has_field(item, "bdsregister") {
        Some("bdsregister")
    } else if typed_item_has_field(item, "bdsdata") {
        Some("bdsdata")
    } else {
        None
    }
}

pub(crate) fn typed_item_has_field(item: &TypedIrItem, identifier: &str) -> bool {
    item.fields
        .iter()
        .any(|field| field.symbol.final_identifier == identifier)
}

pub(crate) fn typed_item_has_all_fields(item: &TypedIrItem, identifiers: &[&str]) -> bool {
    identifiers
        .iter()
        .copied()
        .all(|identifier| typed_item_has_field(item, identifier))
}
