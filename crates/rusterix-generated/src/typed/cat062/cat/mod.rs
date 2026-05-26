pub mod v1_16;
pub mod v1_17;
pub mod v1_18;
pub mod v1_19;
pub mod v1_20;
pub mod v1_21;

/// Dispatches CAT062 I380 (target address) extraction for an edition.
pub fn i380_address_from_slots(
    edition_major: u8,
    edition_minor: u8,
    slots: &[Option<&[u8]>],
) -> Option<u32> {
    match (edition_major, edition_minor) {
        (1, 16) => v1_16::spec::TypedRecordRef::new(slots).i380().and_then(crate::typed::Cat062I380AddressRef::i380_address),
        (1, 17) => v1_17::spec::TypedRecordRef::new(slots).i380().and_then(crate::typed::Cat062I380AddressRef::i380_address),
        (1, 18) => v1_18::spec::TypedRecordRef::new(slots).i380().and_then(crate::typed::Cat062I380AddressRef::i380_address),
        (1, 19) => v1_19::spec::TypedRecordRef::new(slots).i380().and_then(crate::typed::Cat062I380AddressRef::i380_address),
        (1, 20) => v1_20::spec::TypedRecordRef::new(slots).i380().and_then(crate::typed::Cat062I380AddressRef::i380_address),
        (1, 21) => v1_21::spec::TypedRecordRef::new(slots).i380().and_then(crate::typed::Cat062I380AddressRef::i380_address),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct I080StatusSnapshot {
    pub mon: Option<u8>,
    pub spi: Option<u8>,
    pub mrh: Option<u8>,
    pub src: Option<u8>,
    pub cnf: Option<u8>,
    pub sim: Option<u8>,
    pub tse: Option<u8>,
    pub tsb: Option<u8>,
    pub fpc: Option<u8>,
    pub aff: Option<u8>,
    pub stp: Option<u8>,
    pub kos: Option<u8>,
    pub ama: Option<u8>,
    pub md4: Option<u8>,
    pub me: Option<u8>,
    pub mi: Option<u8>,
    pub md5: Option<u8>,
    pub cst: Option<u8>,
    pub psr: Option<u8>,
    pub ssr: Option<u8>,
    pub mds: Option<u8>,
    pub ads: Option<u8>,
    pub suc: Option<u8>,
    pub aac: Option<u8>,
    pub sds: Option<u8>,
    pub ems: Option<u8>,
    pub pft: Option<u8>,
    pub fplt: Option<u8>,
    pub dupt: Option<u8>,
    pub dupf: Option<u8>,
    pub dupm: Option<u8>,
}

impl crate::typed::Cat062I080StatusRef for I080StatusSnapshot {
    fn mon(self) -> Option<u8> { self.mon }
    fn spi(self) -> Option<u8> { self.spi }
    fn mrh(self) -> Option<u8> { self.mrh }
    fn src(self) -> Option<u8> { self.src }
    fn cnf(self) -> Option<u8> { self.cnf }
    fn sim(self) -> Option<u8> { self.sim }
    fn tse(self) -> Option<u8> { self.tse }
    fn tsb(self) -> Option<u8> { self.tsb }
    fn fpc(self) -> Option<u8> { self.fpc }
    fn aff(self) -> Option<u8> { self.aff }
    fn stp(self) -> Option<u8> { self.stp }
    fn kos(self) -> Option<u8> { self.kos }
    fn ama(self) -> Option<u8> { self.ama }
    fn md4(self) -> Option<u8> { self.md4 }
    fn me(self) -> Option<u8> { self.me }
    fn mi(self) -> Option<u8> { self.mi }
    fn md5(self) -> Option<u8> { self.md5 }
    fn cst(self) -> Option<u8> { self.cst }
    fn psr(self) -> Option<u8> { self.psr }
    fn ssr(self) -> Option<u8> { self.ssr }
    fn mds(self) -> Option<u8> { self.mds }
    fn ads(self) -> Option<u8> { self.ads }
    fn suc(self) -> Option<u8> { self.suc }
    fn aac(self) -> Option<u8> { self.aac }
    fn sds(self) -> Option<u8> { self.sds }
    fn ems(self) -> Option<u8> { self.ems }
    fn pft(self) -> Option<u8> { self.pft }
    fn fplt(self) -> Option<u8> { self.fplt }
    fn dupt(self) -> Option<u8> { self.dupt }
    fn dupf(self) -> Option<u8> { self.dupf }
    fn dupm(self) -> Option<u8> { self.dupm }
}

/// Dispatches CAT062 I080 status extraction for an edition.
pub fn i080_status_from_slots(
    edition_major: u8,
    edition_minor: u8,
    slots: &[Option<&[u8]>],
) -> Option<I080StatusSnapshot> {
    match (edition_major, edition_minor) {
        (1, 16) => v1_16::spec::TypedRecordRef::new(slots).i080().map(|item| I080StatusSnapshot {
            mon: item.mon(),
            spi: item.spi(),
            mrh: item.mrh(),
            src: item.src(),
            cnf: item.cnf(),
            sim: item.sim(),
            tse: item.tse(),
            tsb: item.tsb(),
            fpc: item.fpc(),
            aff: item.aff(),
            stp: item.stp(),
            kos: item.kos(),
            ama: item.ama(),
            md4: item.md4(),
            me: item.me(),
            mi: item.mi(),
            md5: item.md5(),
            cst: item.cst(),
            psr: item.psr(),
            ssr: item.ssr(),
            mds: item.mds(),
            ads: item.ads(),
            suc: item.suc(),
            aac: item.aac(),
            sds: item.sds(),
            ems: item.ems(),
            pft: item.pft(),
            fplt: item.fplt(),
            dupt: item.dupt(),
            dupf: item.dupf(),
            dupm: item.dupm(),
        }),
        (1, 17) => v1_17::spec::TypedRecordRef::new(slots).i080().map(|item| I080StatusSnapshot {
            mon: item.mon(),
            spi: item.spi(),
            mrh: item.mrh(),
            src: item.src(),
            cnf: item.cnf(),
            sim: item.sim(),
            tse: item.tse(),
            tsb: item.tsb(),
            fpc: item.fpc(),
            aff: item.aff(),
            stp: item.stp(),
            kos: item.kos(),
            ama: item.ama(),
            md4: item.md4(),
            me: item.me(),
            mi: item.mi(),
            md5: item.md5(),
            cst: item.cst(),
            psr: item.psr(),
            ssr: item.ssr(),
            mds: item.mds(),
            ads: item.ads(),
            suc: item.suc(),
            aac: item.aac(),
            sds: item.sds(),
            ems: item.ems(),
            pft: item.pft(),
            fplt: item.fplt(),
            dupt: item.dupt(),
            dupf: item.dupf(),
            dupm: item.dupm(),
        }),
        (1, 18) => v1_18::spec::TypedRecordRef::new(slots).i080().map(|item| I080StatusSnapshot {
            mon: item.mon(),
            spi: item.spi(),
            mrh: item.mrh(),
            src: item.src(),
            cnf: item.cnf(),
            sim: item.sim(),
            tse: item.tse(),
            tsb: item.tsb(),
            fpc: item.fpc(),
            aff: item.aff(),
            stp: item.stp(),
            kos: item.kos(),
            ama: item.ama(),
            md4: item.md4(),
            me: item.me(),
            mi: item.mi(),
            md5: item.md5(),
            cst: item.cst(),
            psr: item.psr(),
            ssr: item.ssr(),
            mds: item.mds(),
            ads: item.ads(),
            suc: item.suc(),
            aac: item.aac(),
            sds: item.sds(),
            ems: item.ems(),
            pft: item.pft(),
            fplt: item.fplt(),
            dupt: item.dupt(),
            dupf: item.dupf(),
            dupm: item.dupm(),
        }),
        (1, 19) => v1_19::spec::TypedRecordRef::new(slots).i080().map(|item| I080StatusSnapshot {
            mon: item.mon(),
            spi: item.spi(),
            mrh: item.mrh(),
            src: item.src(),
            cnf: item.cnf(),
            sim: item.sim(),
            tse: item.tse(),
            tsb: item.tsb(),
            fpc: item.fpc(),
            aff: item.aff(),
            stp: item.stp(),
            kos: item.kos(),
            ama: item.ama(),
            md4: item.md4(),
            me: item.me(),
            mi: item.mi(),
            md5: item.md5(),
            cst: item.cst(),
            psr: item.psr(),
            ssr: item.ssr(),
            mds: item.mds(),
            ads: item.ads(),
            suc: item.suc(),
            aac: item.aac(),
            sds: item.sds(),
            ems: item.ems(),
            pft: item.pft(),
            fplt: item.fplt(),
            dupt: item.dupt(),
            dupf: item.dupf(),
            dupm: item.dupm(),
        }),
        (1, 20) => v1_20::spec::TypedRecordRef::new(slots).i080().map(|item| I080StatusSnapshot {
            mon: item.mon(),
            spi: item.spi(),
            mrh: item.mrh(),
            src: item.src(),
            cnf: item.cnf(),
            sim: item.sim(),
            tse: item.tse(),
            tsb: item.tsb(),
            fpc: item.fpc(),
            aff: item.aff(),
            stp: item.stp(),
            kos: item.kos(),
            ama: item.ama(),
            md4: item.md4(),
            me: item.me(),
            mi: item.mi(),
            md5: item.md5(),
            cst: item.cst(),
            psr: item.psr(),
            ssr: item.ssr(),
            mds: item.mds(),
            ads: item.ads(),
            suc: item.suc(),
            aac: item.aac(),
            sds: item.sds(),
            ems: item.ems(),
            pft: item.pft(),
            fplt: item.fplt(),
            dupt: item.dupt(),
            dupf: item.dupf(),
            dupm: item.dupm(),
        }),
        (1, 21) => v1_21::spec::TypedRecordRef::new(slots).i080().map(|item| I080StatusSnapshot {
            mon: item.mon(),
            spi: item.spi(),
            mrh: item.mrh(),
            src: item.src(),
            cnf: item.cnf(),
            sim: item.sim(),
            tse: item.tse(),
            tsb: item.tsb(),
            fpc: item.fpc(),
            aff: item.aff(),
            stp: item.stp(),
            kos: item.kos(),
            ama: item.ama(),
            md4: item.md4(),
            me: item.me(),
            mi: item.mi(),
            md5: item.md5(),
            cst: item.cst(),
            psr: item.psr(),
            ssr: item.ssr(),
            mds: item.mds(),
            ads: item.ads(),
            suc: item.suc(),
            aac: item.aac(),
            sds: item.sds(),
            ems: item.ems(),
            pft: item.pft(),
            fplt: item.fplt(),
            dupt: item.dupt(),
            dupf: item.dupf(),
            dupm: item.dupm(),
        }),
        _ => None,
    }
}
