#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edition {
pub major: u8,
pub minor: u8,
}

impl Edition {
pub const fn new(major: u8, minor: u8) -> Self {
Self { major, minor }
}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Binding {
pub category: u8,
pub edition: Edition,
pub ref_edition: Option<Edition>,
}

impl Binding {
pub const fn new(category: u8, edition: Edition) -> Self {
Self {
category,
edition,
ref_edition: None,
}
}

pub const fn cat(category: u8, edition_major: u8, edition_minor: u8) -> Self {
Self::new(category, Edition::new(edition_major, edition_minor))
}

pub const fn with_ref_edition(mut self, ref_edition: Edition) -> Self {
self.ref_edition = Some(ref_edition);
self
}

pub const fn with_ref(self, major: u8, minor: u8) -> Self {
self.with_ref_edition(Edition::new(major, minor))
}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefBinding {
pub category: u8,
pub edition: Edition,
}

impl RefBinding {
pub const fn new(category: u8, edition: Edition) -> Self {
Self { category, edition }
}

pub const fn cat(category: u8, edition_major: u8, edition_minor: u8) -> Self {
Self::new(category, Edition::new(edition_major, edition_minor))
}
}
pub trait I250BdsCarrierRef: Copy {
const BDS_CATEGORY: u8;

fn bds_payload56(self) -> Option<u64>;

fn bds_register_major(self) -> Option<u8>;

fn bds_register_minor(self) -> Option<u8>;
}

pub trait Cat062I380BdsCarrierRef: Copy {
fn bds_word64(self) -> Option<u64>;
}

pub trait Cat048I220AddressRef: Copy {
fn i220_address(self) -> Option<u32>;
}

pub trait Cat062I380AddressRef: Copy {
fn i380_address(self) -> Option<u32>;
}

pub trait Cat062I080StatusRef: Copy {
    fn mon(self) -> Option<u8>;
    fn spi(self) -> Option<u8>;
    fn mrh(self) -> Option<u8>;
    fn src(self) -> Option<u8>;
    fn cnf(self) -> Option<u8>;
    fn sim(self) -> Option<u8>;
    fn tse(self) -> Option<u8>;
    fn tsb(self) -> Option<u8>;
    fn fpc(self) -> Option<u8>;
    fn aff(self) -> Option<u8>;
    fn stp(self) -> Option<u8>;
    fn kos(self) -> Option<u8>;
    fn ama(self) -> Option<u8>;
    fn md4(self) -> Option<u8>;
    fn me(self) -> Option<u8>;
    fn mi(self) -> Option<u8>;
    fn md5(self) -> Option<u8>;
    fn cst(self) -> Option<u8>;
    fn psr(self) -> Option<u8>;
    fn ssr(self) -> Option<u8>;
    fn mds(self) -> Option<u8>;
    fn ads(self) -> Option<u8>;
    fn suc(self) -> Option<u8>;
    fn aac(self) -> Option<u8>;
    fn sds(self) -> Option<u8>;
    fn ems(self) -> Option<u8>;
    fn pft(self) -> Option<u8>;
    fn fplt(self) -> Option<u8>;
    fn dupt(self) -> Option<u8>;
    fn dupf(self) -> Option<u8>;
    fn dupm(self) -> Option<u8>;
}

pub trait TypedRecordProvider {
fn raw_item(&self, frn: u16) -> Option<&[u8]>;
}

impl<'a> TypedRecordProvider for &'a [Option<&'a [u8]>] {
fn raw_item(&self, frn: u16) -> Option<&[u8]> {
self.get(usize::from(frn)).and_then(|entry| *entry)
}
}

pub use crate::shared::typed::{OwnedRawRecordSlots, TypedEncodeError};

pub mod cat001;
pub mod cat002;
pub mod cat004;
pub mod cat007;
pub mod cat008;
pub mod cat009;
pub mod cat010;
pub mod cat011;
pub mod cat015;
pub mod cat016;
pub mod cat017;
pub mod cat018;
pub mod cat019;
pub mod cat020;
pub mod cat021;
pub mod cat023;
pub mod cat025;
pub mod cat032;
pub mod cat034;
pub mod cat048;
pub mod cat062;
pub mod cat063;
pub mod cat065;
pub mod cat150;
pub mod cat205;
pub mod cat240;
pub mod cat247;
