//! Category-bound typed codecs and generated typed bindings.
//!
//! Preferred entry points:
//!
//! - [`crate::typed::cat048`] for the latest generated CAT048 edition
//! - [`crate::typed::editions::cat048::v1_32`] and the other pinned modules
//! - `typed::catXXX::bind(...)` when you need an explicit REF override on the typed workflow facade
//! - [`crate::typed::TypedCodec::record_builder`] when constructing typed CAT records from an existing codec
//! - [`crate::typed::TypedCodec::project_raw`] or [`crate::typed::TypedCodec::project_ref`] when projecting
//!   already-decoded raw records
//! - [`crate::typed::TypedCodec`] plus the error types under [`crate::error`] as advanced building blocks
//!
//! Surface contract:
//!
//! - `typed::catXXX` modules expose the full generated typed binding surface for
//!   one CAT/edition, including both semantic and spec-oriented names.
//! - `typed::catXXX::Codec` is the category-bound workflow layer over that
//!   generated typed surface.
//! - [`crate::typed::TypedCodec`] stays narrower than [`crate::untyped::Codec`]. Raw/event/view
//!   decode remains on the untyped codec instead of being mirrored here.
//! - Prefer [`crate::typed::TypedCodec::record_builder`] as the primary typed encode path.
//!   Reach for `typed::catXXX::RecordBuilder::new()` or `with_binding(...)` only
//!   when you intentionally want a standalone builder outside a bound codec.
//! - Owned typed records expose the same semantic getters as `RecordRef`.
//!   Use [`crate::typed::cat048::Record::as_ref`] when you specifically want a
//!   borrow-based typed view value.
//! - Owned typed records also expose per-item mutable editors like
//!   `Record::time_of_day_mut` for in-place typed edits.
//! - Full generated spec-faithful bindings and raw/spec constants stay
//!   available under `typed::catXXX::spec`.
//! - [`crate::typed::TypedCodec::project_raw`] and [`crate::typed::TypedCodec::project_ref`] are the preferred
//!   mixed typed/untyped bridges when you already hold a typed codec.
//! - Typed projection matches the full runtime binding, including `REF` overrides.
//! - Use [`crate::typed::TypedCodec::untyped`] for raw/view/event helpers and other
//!   advanced escape hatches.
//!
//! Reach for the typed facade when:
//!
//! - you want category-bound builders and getters
//! - you want the latest or a pinned edition without touching runtime registry
//! - your decode callback should receive typed records directly
//!
//! Reach back to [`crate::typed::TypedCodec::untyped`] when:
//!
//! - you need owned raw slots for rewrite or exact re-encode
//! - you need [`crate::decode::DecodedDataBlockView`] field-bit inspection
//! - you want event-oriented decode on the same bound category
//!
//! Decode result guide:
//!
//! - [`crate::typed::TypedCodec::decode_block`] returns one owned typed block
//! - [`crate::typed::TypedCodec::decode_stream`] returns an owned typed stream and preserves
//!   block framing for re-encode
//! - [`crate::typed::DecodedTypedStream::blocks`] gives borrow-based block views over a typed stream
//! - [`crate::typed::TypedCodec::untyped`] plus [`crate::untyped::Codec::decode_block`] or
//!   [`crate::untyped::Codec::decode_stream`] is the raw-record path
//! - [`crate::typed::TypedCodec::untyped`] plus [`crate::untyped::Codec::decode_view_block`]
//!   is the field-bit inspection path
//!
//! ```no_run
//! use rusterix::typed::cat048;
//!
//! let codec = cat048::codec();
//! let bytes = std::fs::read("cat048.bin")?;
//! let _view = codec.untyped().decode_view_block(&bytes)?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Canonical mixed typed/raw rewrite:
//!
//! ```rust
//! use rusterix::typed::cat048;
//! use rusterix::typed::cat048::frn::FRN_DATA_SOURCE_IDENTIFIER;
//!
//! let typed = cat048::codec();
//! let untyped = typed.untyped();
//!
//! let mut record = typed.record_builder();
//! record.time_of_day().set_seconds(0.0)?;
//! let bytes = typed.encode_block(&[record.build()])?;
//! let mut stream = untyped.decode_stream(&bytes)?;
//!
//! for record in stream.records_mut() {
//!     if typed
//!         .project_raw(record)?
//!         .time_of_day()
//!         .and_then(|item| item.seconds())
//!         == Some(0.0)
//!     {
//!         record.set_item_raw(FRN_DATA_SOURCE_IDENTIFIER, [0x12, 0x34])?;
//!     }
//! }
//!
//! let _ = untyped.encode_stream(&stream)?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Generated typed modules intentionally expose both:
//!
//! - spec-faithful names like `i140()` and `spec::FRN_I140`
//! - semantic aliases like `time_of_day()` and `frn::FRN_TIME_OF_DAY`
//!
//! This is intentional and part of the public API design, not accidental API
//! duplication. For ASTERIX, both naming styles are ergonomic and convenient in
//! practice. The typed API supports two working modes:
//!
//! - semantic-first code that reads naturally in Rust and works well with IDE search
//! - spec-oriented code where the caller is reading ASTERIX item identifiers directly from the spec
//!
//! These styles are equivalent:
//!
//! ```rust
//! use rusterix::typed::cat048;
//!
//! let codec = cat048::codec();
//! let record = codec.record_builder().build();
//! let _ = record.time_of_day();
//! let _ = record.i140();
//! ```
//!
//! When a semantic `FRN_*` alias exists, docs and examples prefer it under the
//! `frn` namespace for normal application code. Spec-faithful constants remain
//! available under `spec` for spec-oriented code and as the fallback when a
//! semantic alias is intentionally suppressed.
//!
//! The semantic aliases are additive sugar over the generated spec surface. They
//! exist to make common typed code read like domain code without hiding the
//! underlying ASTERIX item structure.

/// Typed encode errors returned by generated typed setters and helpers.
pub use rusterix_generated::typed::TypedEncodeError;
/// Borrow-based typed nested-item view helpers re-exported from the runtime layer.
pub use rusterix_runtime::{TypedNestedItemRef, TypedRecordView};

#[path = "private.rs"]
pub(crate) mod __private;
mod binding;
mod codec;
mod decoded;
mod error;

pub use binding::RefBinding;
pub use codec::TypedCodec;
pub use decoded::{DecodedTypedBlock, DecodedTypedBlockView, DecodedTypedStream};
pub use error::TypedProjectionError;

pub(crate) use binding::{
    binding_from_generated, binding_to_generated, encode_nested_ref_item,
    ref_binding_from_generated, ref_binding_to_generated, set_raw_item, validate_raw_item_len,
};
pub(crate) use codec::{same_cat_edition, validate_known_typed_binding};

include!("edition_helpers_macros.rs");
include!("edition_cat_macro.rs");
include!("edition_ref_macro.rs");
include!("edition_catalog_macros.rs");
include!("latest_bindings.rs");
include!("cat_editions.rs");
include!("ref_editions.rs");
