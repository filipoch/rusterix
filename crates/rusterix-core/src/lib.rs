#![forbid(unsafe_code)]
//! Low-level shared types used by the generated, runtime, and meta crates.

/// Forward-only byte cursors for low-level decode and encode helpers.
pub mod cursor;
/// Core error types shared by low-level helpers.
pub mod error;
/// Strongly typed ASTERIX identifiers used in generated tables.
pub mod ids;
/// Generated hot-path tables and descriptor types.
pub mod tables;

pub use cursor::{ReadCursor, WriteCursor};
pub use error::{CoreError, CoreErrorKind, CoreResult};
pub use ids::{FieldId, Frn, ItemId, ProfileId};
pub use tables::{
    BoundaryError, DecodeVariableItemBoundaryFn, FspecDispatchInvalid, FspecDispatchRun, FspecRun,
    HotCategorySpec, HotFieldSpec, HotItemSpec, HotRecordSpec, ItemKind, NestedDecodeCoupling,
    NestedPayloadFraming, REF_RUNTIME_FIELD_ID_NAMESPACE_BIT, RuntimeSpecDescriptor,
    SelectorBitSlice, SelectorProjectElementBitsFn, SpecKey, UapCaseDescriptor,
    UapSelectorCaseValue, UapSelectorDescriptor, is_ref_runtime_field_id, profile_runtime_field_id,
    ref_runtime_field_id_to_generated,
};
