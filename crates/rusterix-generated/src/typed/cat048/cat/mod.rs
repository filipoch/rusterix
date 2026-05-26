pub mod v1_27;
pub mod v1_28;
pub mod v1_29;
pub mod v1_30;
pub mod v1_31;
pub mod v1_32;

/// Dispatches CAT048 I220 (target address) extraction for an edition.
pub fn i220_address_from_slots(
    edition_major: u8,
    edition_minor: u8,
    slots: &[Option<&[u8]>],
) -> Option<u32> {
    match (edition_major, edition_minor) {
        (1, 27) => v1_27::spec::TypedRecordRef::new(slots).i220().and_then(crate::typed::Cat048I220AddressRef::i220_address),
        (1, 28) => v1_28::spec::TypedRecordRef::new(slots).i220().and_then(crate::typed::Cat048I220AddressRef::i220_address),
        (1, 29) => v1_29::spec::TypedRecordRef::new(slots).i220().and_then(crate::typed::Cat048I220AddressRef::i220_address),
        (1, 30) => v1_30::spec::TypedRecordRef::new(slots).i220().and_then(crate::typed::Cat048I220AddressRef::i220_address),
        (1, 31) => v1_31::spec::TypedRecordRef::new(slots).i220().and_then(crate::typed::Cat048I220AddressRef::i220_address),
        (1, 32) => v1_32::spec::TypedRecordRef::new(slots).i220().and_then(crate::typed::Cat048I220AddressRef::i220_address),
        _ => None,
    }
}
