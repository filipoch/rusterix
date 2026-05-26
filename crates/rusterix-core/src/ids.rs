/// Non-zero field reference number used by FSPEC dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Frn(u16);

impl Frn {
    pub fn new(value: u16) -> Option<Self> {
        if value == 0 {
            return None;
        }
        Some(Self(value))
    }

    pub const fn get(self) -> u16 {
        self.0
    }
}

/// Stable item index into generated item tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ItemId(u16);

impl ItemId {
    pub const fn new(value: u16) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u16 {
        self.0
    }
}

/// Stable field identifier used by runtime and selector metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FieldId(u32);

impl FieldId {
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

/// ASTERIX profile namespace for CAT and REF bindings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProfileId {
    Cat,
    Ref,
}
