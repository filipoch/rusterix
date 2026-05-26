use core::fmt::Write as _;

use super::*;

pub(super) fn render_doc_attributes(out: &mut String, indent: usize, text: &str) {
    for line in text.lines() {
        write_indented_line(out, indent, &format!("#[doc = {line:?}]"));
    }
}

pub(super) fn render_typed_item_doc_macros(out: &mut String, lowered: &LoweredSpec) {
    let mut wrote_any = false;
    for item in &lowered.typed.items {
        let Some(macro_name) = typed_item_doc_macro_name(item) else {
            continue;
        };
        wrote_any = true;
        writeln!(out, "#[doc(hidden)]").unwrap();
        writeln!(out, "macro_rules! {macro_name} {{").unwrap();
        writeln!(out, "    ($($item:tt)*) => {{").unwrap();
        render_doc_attributes(out, 2, &typed_item_doc_text(&item.doc));
        writeln!(out, "        #[doc = \"\"]").unwrap();
        writeln!(out, "        $($item)*").unwrap();
        writeln!(out, "    }};").unwrap();
        writeln!(out, "}}").unwrap();
        writeln!(out).unwrap();
    }
    if wrote_any {
        writeln!(out).unwrap();
    }
}

fn typed_item_doc_macro_name(item: &TypedIrItem) -> Option<String> {
    if matches!(item.doc.source, TypedDocSource::Fallback) {
        return None;
    }
    Some(format!("__typed_item_doc_{}", item.item_idx))
}

pub(super) fn render_item_doc_wrapper_start(
    out: &mut String,
    indent: usize,
    item: &TypedIrItem,
) -> usize {
    let Some(macro_name) = typed_item_doc_macro_name(item) else {
        return indent;
    };
    write_indented_line(out, indent, &format!("{macro_name}! {{"));
    indent + 1
}

pub(super) fn render_item_doc_wrapper_end(out: &mut String, indent: usize, item: &TypedIrItem) {
    if typed_item_doc_macro_name(item).is_some() {
        write_indented_line(out, indent, "}");
    }
}

pub(super) fn render_doc_alias_attribute(out: &mut String, indent: usize, alias: &str) {
    write_indented_line(
        out,
        indent,
        &format!("#[doc(alias = {:?})]", doc_alias_name(alias)),
    );
}

pub(super) fn typed_item_doc_text(doc: &TypedDocText) -> String {
    sanitize_rendered_doc_text(doc.text.as_str())
}

pub(crate) fn typed_doc_summary(doc: &TypedDocText) -> Option<&str> {
    if matches!(doc.source, TypedDocSource::Fallback) {
        return None;
    }
    let summary = doc.summary.trim();
    if summary.is_empty() {
        return None;
    }
    Some(summary)
}

fn doc_alias_name(identifier: &str) -> &str {
    identifier.strip_prefix("r#").unwrap_or(identifier)
}

pub(super) fn spec_oriented_item_doc_text(
    spec_name: &str,
    preferred_alias: Option<impl AsRef<str>>,
    role: &str,
    frn: Option<u16>,
) -> String {
    let mut out = String::new();
    out.push_str(&format!("Spec-oriented {role} for item `{spec_name}`"));
    if let Some(frn) = frn {
        out.push_str(&format!(" (FRN {frn})"));
    }
    out.push('.');
    out.push_str(" Use this when working directly from ASTERIX spec item identifiers.");
    if let Some(alias) = preferred_alias {
        out.push_str(&format!(
            " Prefer `{}()` in normal typed application code.",
            alias.as_ref()
        ));
    }
    out
}

pub(super) fn semantic_item_alias_doc_text(spec_name: &str, role: &str) -> String {
    let mut out = String::new();
    out.push_str(&format!("Semantic {role} for [`Self::{spec_name}`]."));
    out.push_str(" Preferred in normal typed application code.");
    out.push_str(&format!(
        " Use `{spec_name}()` when working directly from ASTERIX spec item identifiers."
    ));
    out
}

pub(super) fn typed_field_doc_text(field: &TypedIrField) -> String {
    let mut doc = field.doc.text.clone();
    if let Some(unit) = field.quantity.unit.as_deref() {
        let _ = write!(doc, "\nUnit: {unit}.");
    }
    if let Some(lsb) = field.quantity.lsb.as_deref() {
        let _ = write!(doc, "\nLSB: {lsb}.");
    }
    if let Some(signedness) = field.quantity.signedness.as_deref() {
        let _ = write!(doc, "\nSignedness: {signedness}.");
    }
    if field.quantity.constraint_count > 0 {
        let _ = write!(
            doc,
            "\nConstraint count: {}.",
            field.quantity.constraint_count
        );
    }
    sanitize_rendered_doc_text(doc.as_str())
}

fn sanitize_rendered_doc_text(raw: &str) -> String {
    let mut lines = Vec::<String>::new();
    let mut previous_blank = true;

    for line in raw.lines() {
        let trimmed = line.trim();
        if is_doc_placeholder_line(trimmed) {
            continue;
        }
        if trimmed.is_empty() {
            if previous_blank {
                continue;
            }
            lines.push(String::new());
            previous_blank = true;
            continue;
        }
        lines.push(line.to_string());
        previous_blank = false;
    }

    while matches!(lines.last(), Some(last) if last.is_empty()) {
        lines.pop();
    }

    lines.join("\n")
}

fn is_doc_placeholder_line(line: &str) -> bool {
    let Some(inner) = line
        .strip_prefix('<')
        .and_then(|text| text.strip_suffix('>'))
    else {
        return false;
    };
    let inner = inner.trim();
    inner
        .get(..4)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("TODO"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_rendered_doc_text_removes_todo_placeholders() {
        let raw = "Heading\n\nBefore table\n<TODO: add table>\n\nAfter table\n";
        assert_eq!(
            sanitize_rendered_doc_text(raw),
            "Heading\n\nBefore table\n\nAfter table"
        );
    }

    #[test]
    fn sanitize_rendered_doc_text_keeps_non_todo_angle_brackets() {
        let raw = "Heading\n\n<table>\n";
        assert_eq!(sanitize_rendered_doc_text(raw), "Heading\n\n<table>");
    }
}
