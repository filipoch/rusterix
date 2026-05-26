//! BDS payload normalization and semantic decoding helpers.

use core::fmt;

const PAYLOAD56_MASK: u64 = (1_u64 << 56) - 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BdsRegisterId {
    major: u8,
    minor: u8,
}

impl BdsRegisterId {
    pub fn new(major: u8, minor: u8) -> Result<Self, BdsRegisterIdError> {
        if major > 0x0F {
            return Err(BdsRegisterIdError::MajorOutOfRange { major });
        }
        if minor > 0x0F {
            return Err(BdsRegisterIdError::MinorOutOfRange { minor });
        }
        Ok(Self { major, minor })
    }

    pub const fn from_register_byte(register_byte: u8) -> Self {
        Self {
            major: register_byte >> 4,
            minor: register_byte & 0x0F,
        }
    }

    pub const fn major(self) -> u8 {
        self.major
    }

    pub const fn minor(self) -> u8 {
        self.minor
    }

    pub const fn register_byte(self) -> u8 {
        (self.major << 4) | self.minor
    }
}

impl fmt::Display for BdsRegisterId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.major, self.minor)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BdsRegisterIdError {
    MajorOutOfRange { major: u8 },
    MinorOutOfRange { minor: u8 },
}

impl fmt::Display for BdsRegisterIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BdsRegisterIdError::MajorOutOfRange { major } => {
                write!(f, "BDS register major nibble out of range: {major}")
            }
            BdsRegisterIdError::MinorOutOfRange { minor } => {
                write!(f, "BDS register minor nibble out of range: {minor}")
            }
        }
    }
}

impl std::error::Error for BdsRegisterIdError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BdsCarrierPath {
    CommBData,
    Cat062I380,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BdsI250CarrierCategory {
    Cat007,
    Cat010,
    Cat020,
    Cat048,
}

impl BdsI250CarrierCategory {
    pub const fn category(self) -> u8 {
        match self {
            Self::Cat007 => 7,
            Self::Cat010 => 10,
            Self::Cat020 => 20,
            Self::Cat048 => 48,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BdsCarrierMetadata {
    pub category: u8,
    pub path: BdsCarrierPath,
}

impl BdsCarrierMetadata {
    pub const fn comm_b(category: u8) -> Self {
        Self {
            category,
            path: BdsCarrierPath::CommBData,
        }
    }

    pub const fn cat062_i380() -> Self {
        Self {
            category: 62,
            path: BdsCarrierPath::Cat062I380,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BdsNormalizedWord {
    pub register: BdsRegisterId,
    pub register_byte: u8,
    pub payload56: u64,
    pub carrier: BdsCarrierMetadata,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BdsMalformedWordReason {
    MissingPayload,
    PayloadExceeds56Bits,
    RegisterMajorOutOfRange { major: u8 },
    RegisterMinorOutOfRange { minor: u8 },
}

impl fmt::Display for BdsMalformedWordReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BdsMalformedWordReason::MissingPayload => write!(f, "missing BDS payload"),
            BdsMalformedWordReason::PayloadExceeds56Bits => {
                write!(f, "BDS payload exceeds 56 bits")
            }
            BdsMalformedWordReason::RegisterMajorOutOfRange { major } => {
                write!(f, "BDS major nibble exceeds 4-bit range: {major}")
            }
            BdsMalformedWordReason::RegisterMinorOutOfRange { minor } => {
                write!(f, "BDS minor nibble exceeds 4-bit range: {minor}")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BdsDecodeIssue {
    UnsupportedRegister {
        register: BdsRegisterId,
        raw_payload56: u64,
    },
    UnknownAddress {
        raw_payload56: Option<u64>,
    },
    MalformedWord {
        reason: BdsMalformedWordReason,
        raw_payload56: Option<u64>,
    },
    AddressConflict {
        explicit_register: BdsRegisterId,
        derived_register: BdsRegisterId,
        raw_payload56: u64,
    },
}

impl fmt::Display for BdsDecodeIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BdsDecodeIssue::UnsupportedRegister { register, .. } => {
                write!(f, "unsupported BDS register {register}")
            }
            BdsDecodeIssue::UnknownAddress { .. } => write!(f, "unknown BDS register address"),
            BdsDecodeIssue::MalformedWord { reason, .. } => {
                write!(f, "malformed BDS payload: {reason}")
            }
            BdsDecodeIssue::AddressConflict {
                explicit_register,
                derived_register,
                ..
            } => write!(
                f,
                "BDS register conflict: explicit {explicit_register} differs from derived {derived_register}"
            ),
        }
    }
}

impl std::error::Error for BdsDecodeIssue {}

pub const SUPPORTED_BDS_REGISTERS: [BdsRegisterId; 13] = [
    BdsRegisterId::from_register_byte(0x10),
    BdsRegisterId::from_register_byte(0x17),
    BdsRegisterId::from_register_byte(0x20),
    BdsRegisterId::from_register_byte(0x30),
    BdsRegisterId::from_register_byte(0x31),
    BdsRegisterId::from_register_byte(0x40),
    BdsRegisterId::from_register_byte(0x44),
    BdsRegisterId::from_register_byte(0x45),
    BdsRegisterId::from_register_byte(0x50),
    BdsRegisterId::from_register_byte(0x60),
    BdsRegisterId::from_register_byte(0x61),
    BdsRegisterId::from_register_byte(0x62),
    BdsRegisterId::from_register_byte(0x65),
];

#[inline]
pub fn is_supported_bds_register(register: BdsRegisterId) -> bool {
    SUPPORTED_BDS_REGISTERS.contains(&register)
}

pub fn normalize_comm_b_payload(
    category: u8,
    payload56: Option<u64>,
    major: Option<u8>,
    minor: Option<u8>,
) -> Result<BdsNormalizedWord, BdsDecodeIssue> {
    let payload56 = match payload56 {
        Some(payload56) if payload56 <= PAYLOAD56_MASK => payload56,
        Some(_) => {
            return Err(BdsDecodeIssue::MalformedWord {
                reason: BdsMalformedWordReason::PayloadExceeds56Bits,
                raw_payload56: None,
            });
        }
        None => {
            if major.is_some() || minor.is_some() {
                return Err(BdsDecodeIssue::MalformedWord {
                    reason: BdsMalformedWordReason::MissingPayload,
                    raw_payload56: None,
                });
            }
            return Err(BdsDecodeIssue::UnknownAddress {
                raw_payload56: None,
            });
        }
    };

    let major = match major {
        Some(major) => major,
        None => {
            return Err(BdsDecodeIssue::UnknownAddress {
                raw_payload56: Some(payload56),
            });
        }
    };
    let minor = match minor {
        Some(minor) => minor,
        None => {
            return Err(BdsDecodeIssue::UnknownAddress {
                raw_payload56: Some(payload56),
            });
        }
    };

    let register = match BdsRegisterId::new(major, minor) {
        Ok(register) => register,
        Err(BdsRegisterIdError::MajorOutOfRange { major }) => {
            return Err(BdsDecodeIssue::MalformedWord {
                reason: BdsMalformedWordReason::RegisterMajorOutOfRange { major },
                raw_payload56: Some(payload56),
            });
        }
        Err(BdsRegisterIdError::MinorOutOfRange { minor }) => {
            return Err(BdsDecodeIssue::MalformedWord {
                reason: BdsMalformedWordReason::RegisterMinorOutOfRange { minor },
                raw_payload56: Some(payload56),
            });
        }
    };

    if !is_supported_bds_register(register) {
        return Err(BdsDecodeIssue::UnsupportedRegister {
            register,
            raw_payload56: payload56,
        });
    }

    Ok(BdsNormalizedWord {
        register,
        register_byte: register.register_byte(),
        payload56,
        carrier: BdsCarrierMetadata::comm_b(category),
    })
}

pub fn normalize_cat062_i380_word(
    word64: Option<u64>,
    explicit_register: Option<BdsRegisterId>,
) -> Result<BdsNormalizedWord, BdsDecodeIssue> {
    let word64 = match word64 {
        Some(word64) => word64,
        None => {
            if explicit_register.is_some() {
                return Err(BdsDecodeIssue::MalformedWord {
                    reason: BdsMalformedWordReason::MissingPayload,
                    raw_payload56: None,
                });
            }
            return Err(BdsDecodeIssue::UnknownAddress {
                raw_payload56: None,
            });
        }
    };

    let payload56 = word64 >> 8;
    let register_byte = (word64 & 0xFF) as u8;
    let derived_register = BdsRegisterId::from_register_byte(register_byte);

    if let Some(explicit_register) = explicit_register
        && explicit_register != derived_register
    {
        return Err(BdsDecodeIssue::AddressConflict {
            explicit_register,
            derived_register,
            raw_payload56: payload56,
        });
    }

    if !is_supported_bds_register(derived_register) {
        return Err(BdsDecodeIssue::UnsupportedRegister {
            register: derived_register,
            raw_payload56: payload56,
        });
    }

    Ok(BdsNormalizedWord {
        register: derived_register,
        register_byte,
        payload56,
        carrier: BdsCarrierMetadata::cat062_i380(),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds40ModeBits {
    pub vnav_active: bool,
    pub altitude_hold_active: bool,
    pub approach_active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BdsTargetAltitudeSource {
    Unknown,
    AircraftAltitude,
    FcuMcpSelectedAltitude,
    FmsSelectedAltitude,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds40SelectedVerticalIntention {
    pub mcp_altitude_ft: Option<u32>,
    pub fms_altitude_ft: Option<u32>,
    pub barometric_pressure_tenth_hpa: Option<u16>,
    pub mode_bits: Option<Bds40ModeBits>,
    pub target_altitude_source: Option<BdsTargetAltitudeSource>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds40ExplicitFields {
    pub mcp_alt_status: u8,
    pub mcp_alt_raw: u16,
    pub fms_alt_status: u8,
    pub fms_alt_raw: u16,
    pub bp_status: u8,
    pub bp_raw_tenth_hpa: u16,
    pub reserved1: u8,
    pub mode_status: u8,
    pub vnav: u8,
    pub altitude_hold: u8,
    pub approach: u8,
    pub reserved2: u8,
    pub target_alt_status: u8,
    pub target_alt_source: u8,
}

impl Bds40ExplicitFields {
    pub fn mcp_altitude_ft(self) -> f64 {
        f64::from(self.mcp_alt_raw) * 16.0
    }

    pub fn fms_altitude_ft(self) -> f64 {
        f64::from(self.fms_alt_raw) * 16.0
    }

    pub fn barometric_pressure_hpa(self) -> f64 {
        f64::from(self.bp_raw_tenth_hpa) / 10.0
    }

    pub fn target_altitude_source(self) -> BdsTargetAltitudeSource {
        match self.target_alt_source & 0b11 {
            0 => BdsTargetAltitudeSource::Unknown,
            1 => BdsTargetAltitudeSource::AircraftAltitude,
            2 => BdsTargetAltitudeSource::FcuMcpSelectedAltitude,
            _ => BdsTargetAltitudeSource::FmsSelectedAltitude,
        }
    }
}

impl Bds40SelectedVerticalIntention {
    pub fn barometric_pressure_hpa(self) -> Option<f64> {
        self.barometric_pressure_tenth_hpa
            .map(|value| value as f64 / 10.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bds44FomSource {
    Invalid,
    Ins,
    Gnss,
    DmeDme,
    VorDme,
    Reserved(u8),
}

impl Bds44FomSource {
    fn from_nibble(value: u8) -> Self {
        match value {
            0 => Self::Invalid,
            1 => Self::Ins,
            2 => Self::Gnss,
            3 => Self::DmeDme,
            4 => Self::VorDme,
            reserved => Self::Reserved(reserved),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BdsSeverity {
    Nil,
    Light,
    Moderate,
    Severe,
}

impl BdsSeverity {
    fn from_two_bits(value: u8) -> Self {
        match value & 0b11 {
            0 => Self::Nil,
            1 => Self::Light,
            2 => Self::Moderate,
            _ => Self::Severe,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds44Wind {
    pub speed_kt: u16,
    pub direction_raw: u16,
}

impl Bds44Wind {
    pub fn direction_degrees(self) -> f64 {
        self.direction_raw as f64 * 45.0 / 64.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds44RoutineAirReport {
    pub fom_source: Bds44FomSource,
    pub wind: Option<Bds44Wind>,
    pub static_air_temperature_quarter_c: Option<i16>,
    pub average_static_pressure_hpa: Option<u16>,
    pub turbulence: Option<BdsSeverity>,
    pub humidity_raw: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds44ExplicitFields {
    pub fom_source_raw: u8,
    pub status_wind: u8,
    pub wind_speed_raw: u16,
    pub wind_direction_raw: u16,
    pub status_static_air_temperature: u8,
    pub static_air_temperature_raw_quarter_c: i16,
    pub status_average_static_pressure: u8,
    pub average_static_pressure_raw_hpa: u16,
    pub status_turbulence: u8,
    pub turbulence_raw: u8,
    pub status_humidity: u8,
    pub humidity_raw: u8,
}

impl Bds44ExplicitFields {
    pub fn fom_source(self) -> Bds44FomSource {
        Bds44FomSource::from_nibble(self.fom_source_raw & 0x0F)
    }

    pub fn wind_direction_degrees(self) -> f64 {
        self.wind_direction_raw as f64 * 45.0 / 64.0
    }

    pub fn static_air_temperature_celsius(self) -> f64 {
        self.static_air_temperature_raw_quarter_c as f64 / 4.0
    }

    pub fn turbulence(self) -> BdsSeverity {
        BdsSeverity::from_two_bits(self.turbulence_raw)
    }

    pub fn humidity_percent(self) -> f64 {
        self.humidity_raw as f64 * 25.0 / 16.0
    }
}

impl Bds44RoutineAirReport {
    pub fn static_air_temperature_celsius(self) -> Option<f64> {
        self.static_air_temperature_quarter_c
            .map(|value| value as f64 / 4.0)
    }

    pub fn humidity_percent(self) -> Option<f64> {
        self.humidity_raw.map(|value| value as f64 * 25.0 / 16.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds45MeteorologicalHazardReport {
    pub turbulence: Option<BdsSeverity>,
    pub wind_shear: Option<BdsSeverity>,
    pub microburst: Option<BdsSeverity>,
    pub icing: Option<BdsSeverity>,
    pub wake_vortex: Option<BdsSeverity>,
    pub static_air_temperature_quarter_c: Option<i16>,
    pub average_static_pressure_hpa: Option<u16>,
    pub radio_height_ft: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds45ExplicitFields {
    pub status_turbulence: u8,
    pub turbulence_raw: u8,
    pub status_wind_shear: u8,
    pub wind_shear_raw: u8,
    pub status_microburst: u8,
    pub microburst_raw: u8,
    pub status_icing: u8,
    pub icing_raw: u8,
    pub status_wake_vortex: u8,
    pub wake_vortex_raw: u8,
    pub status_static_air_temperature: u8,
    pub static_air_temperature_raw_quarter_c: i16,
    pub status_average_static_pressure: u8,
    pub average_static_pressure_raw_hpa: u16,
    pub status_radio_height: u8,
    pub radio_height_raw: u16,
    pub reserved: u8,
}

impl Bds45ExplicitFields {
    pub fn turbulence(self) -> BdsSeverity {
        BdsSeverity::from_two_bits(self.turbulence_raw)
    }

    pub fn wind_shear(self) -> BdsSeverity {
        BdsSeverity::from_two_bits(self.wind_shear_raw)
    }

    pub fn microburst(self) -> BdsSeverity {
        BdsSeverity::from_two_bits(self.microburst_raw)
    }

    pub fn icing(self) -> BdsSeverity {
        BdsSeverity::from_two_bits(self.icing_raw)
    }

    pub fn wake_vortex(self) -> BdsSeverity {
        BdsSeverity::from_two_bits(self.wake_vortex_raw)
    }

    pub fn static_air_temperature_celsius(self) -> f64 {
        self.static_air_temperature_raw_quarter_c as f64 / 4.0
    }

    pub fn radio_height_ft(self) -> u32 {
        u32::from(self.radio_height_raw) * 16
    }
}

impl Bds45MeteorologicalHazardReport {
    pub fn static_air_temperature_celsius(self) -> Option<f64> {
        self.static_air_temperature_quarter_c
            .map(|value| value as f64 / 4.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds50TrackAndTurnReport {
    pub roll_angle_raw: Option<i16>,
    pub true_track_angle_raw: Option<i16>,
    pub ground_speed_kt: Option<u16>,
    pub track_angle_rate_raw: Option<i16>,
    pub true_airspeed_kt: Option<i16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds50ExplicitFields {
    pub roll_angle_status: u8,
    pub roll_angle_raw: i16,
    pub true_track_angle_status: u8,
    pub true_track_angle_raw: i16,
    pub ground_speed_status: u8,
    pub ground_speed_raw: u16,
    pub track_angle_rate_status: u8,
    pub track_angle_rate_raw: i16,
    pub true_airspeed_status: u8,
    pub true_airspeed_raw: i16,
}

impl Bds50ExplicitFields {
    pub fn roll_angle_degrees(self) -> f64 {
        self.roll_angle_raw as f64 * 45.0 / 256.0
    }

    pub fn true_track_angle_degrees(self) -> f64 {
        self.true_track_angle_raw as f64 * 45.0 / 256.0
    }

    pub fn ground_speed_kt(self) -> u16 {
        self.ground_speed_raw.saturating_mul(2)
    }

    pub fn track_angle_rate_degrees_per_second(self) -> f64 {
        self.track_angle_rate_raw as f64 / 32.0
    }

    pub fn true_airspeed_kt(self) -> i16 {
        self.true_airspeed_raw.saturating_mul(2)
    }
}

impl Bds50TrackAndTurnReport {
    pub fn roll_angle_degrees(self) -> Option<f64> {
        self.roll_angle_raw.map(|value| value as f64 * 45.0 / 256.0)
    }

    pub fn true_track_angle_degrees(self) -> Option<f64> {
        self.true_track_angle_raw
            .map(|value| value as f64 * 45.0 / 256.0)
    }

    pub fn track_angle_rate_degrees_per_second(self) -> Option<f64> {
        self.track_angle_rate_raw.map(|value| value as f64 / 32.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds60HeadingAndSpeedReport {
    pub magnetic_heading_raw: Option<i16>,
    pub indicated_airspeed_kt: Option<u16>,
    pub mach_raw: Option<u16>,
    pub barometric_altitude_rate_ft_min: Option<i16>,
    pub inertial_vertical_velocity_ft_min: Option<i16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds60ExplicitFields {
    pub heading_status: u8,
    pub magnetic_heading_raw: i16,
    pub ias_status: u8,
    pub ias_raw: u16,
    pub mach_status: u8,
    pub mach_raw: u16,
    pub barometric_rate_status: u8,
    pub barometric_rate_raw: i16,
    pub ivv_status: u8,
    pub ivv_raw: i16,
}

impl Bds60ExplicitFields {
    pub fn magnetic_heading_degrees(self) -> f64 {
        self.magnetic_heading_raw as f64 * 45.0 / 256.0
    }

    pub fn mach(self) -> f64 {
        self.mach_raw as f64 / 250.0
    }

    pub fn barometric_altitude_rate_ft_min(self) -> i16 {
        self.barometric_rate_raw.saturating_mul(32)
    }

    pub fn inertial_vertical_velocity_ft_min(self) -> i16 {
        self.ivv_raw.saturating_mul(32)
    }
}

impl Bds60HeadingAndSpeedReport {
    pub fn magnetic_heading_degrees(self) -> Option<f64> {
        self.magnetic_heading_raw
            .map(|value| value as f64 * 45.0 / 256.0)
    }

    pub fn mach(self) -> Option<f64> {
        self.mach_raw.map(|value| value as f64 / 250.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds10DatalinkCapabilityReport {
    pub control_flags: u8,
    pub capability_mask: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds10ExplicitFields {
    pub control_flags: u8,
    pub capability_mask_raw: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds17GicbCapabilityReport {
    pub summary_flags: u8,
    pub capability_mask: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds17ExplicitFields {
    pub summary_flags: u8,
    pub capability_mask_raw: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds20AircraftIdentificationReport {
    pub identifier_codes: [u8; 8],
    pub source_status: u8,
}

impl Bds20AircraftIdentificationReport {
    pub fn callsign_chars(self) -> [char; 8] {
        self.identifier_codes.map(bds_charset_char)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds20ExplicitFields {
    pub identifier_codes_raw: [u8; 8],
    pub source_status_raw: u8,
}

impl Bds20ExplicitFields {
    pub fn callsign_chars(self) -> [char; 8] {
        self.identifier_codes_raw.map(bds_charset_char)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds30AcasResolutionAdvisoryReport {
    pub active_resolution_advisories: u16,
    pub rac_record: u8,
    pub ra_terminated: bool,
    pub multiple_threat_encounter: bool,
    pub threat_type_indicator: u8,
    pub threat_identity_data: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds30ExplicitFields {
    pub active_resolution_advisories_raw: u16,
    pub rac_record_raw: u8,
    pub ra_terminated_raw: u8,
    pub multiple_threat_encounter_raw: u8,
    pub threat_type_indicator_raw: u8,
    pub threat_identity_data_raw: u64,
}

impl Bds30ExplicitFields {
    pub fn ra_terminated(self) -> bool {
        self.ra_terminated_raw != 0
    }

    pub fn multiple_threat_encounter(self) -> bool {
        self.multiple_threat_encounter_raw != 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds31AcasThreatReport {
    pub threat_type: u8,
    pub threat_identity_data: u32,
    pub threat_altitude_raw: i16,
    pub threat_range_raw: u8,
    pub threat_bearing_raw: u16,
}

impl Bds31AcasThreatReport {
    pub fn threat_altitude_feet(self) -> i32 {
        i32::from(self.threat_altitude_raw) * 25
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds31ExplicitFields {
    pub threat_type_raw: u8,
    pub threat_identity_data_raw: u32,
    pub threat_altitude_raw: i16,
    pub threat_range_raw: u8,
    pub threat_bearing_raw: u16,
}

impl Bds31ExplicitFields {
    pub fn threat_altitude_feet(self) -> i32 {
        i32::from(self.threat_altitude_raw) * 25
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds61EmergencyPriorityStatusReport {
    pub emergency_state: u8,
    pub priority_status: u8,
    pub status_flags: u8,
    pub extension_bits: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds61ExplicitFields {
    pub emergency_state_raw: u8,
    pub priority_status_raw: u8,
    pub status_flags_raw: u8,
    pub extension_bits_raw: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds62TargetStateAndStatusReport {
    pub mode_flags: u8,
    pub selected_altitude_raw: u16,
    pub selected_heading_raw: u16,
    pub autopilot_status_bits: u16,
    pub trailing_status_bits: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds62ExplicitFields {
    pub mode_flags_raw: u8,
    pub selected_altitude_raw: u16,
    pub selected_heading_raw: u16,
    pub autopilot_status_bits_raw: u16,
    pub trailing_status_bits_raw: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds65OperationalStatusReport {
    pub capability_flags: u16,
    pub version: u8,
    pub nacp: u8,
    pub sil: u8,
    pub operational_status_bits: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bds65ExplicitFields {
    pub capability_flags_raw: u16,
    pub version_raw: u8,
    pub nacp_raw: u8,
    pub sil_raw: u8,
    pub operational_status_bits_raw: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BdsSemanticPayload {
    Register10(Bds10DatalinkCapabilityReport),
    Register17(Bds17GicbCapabilityReport),
    Register20(Bds20AircraftIdentificationReport),
    Register30(Bds30AcasResolutionAdvisoryReport),
    Register31(Bds31AcasThreatReport),
    Register40(Bds40SelectedVerticalIntention),
    Register44(Bds44RoutineAirReport),
    Register45(Bds45MeteorologicalHazardReport),
    Register50(Bds50TrackAndTurnReport),
    Register60(Bds60HeadingAndSpeedReport),
    Register61(Bds61EmergencyPriorityStatusReport),
    Register62(Bds62TargetStateAndStatusReport),
    Register65(Bds65OperationalStatusReport),
}

impl BdsSemanticPayload {
    pub fn kind(&self) -> &'static str {
        match self {
            BdsSemanticPayload::Register10(_) => "BDS 1,0",
            BdsSemanticPayload::Register17(_) => "BDS 1,7",
            BdsSemanticPayload::Register20(_) => "BDS 2,0",
            BdsSemanticPayload::Register30(_) => "BDS 3,0",
            BdsSemanticPayload::Register31(_) => "BDS 3,1",
            BdsSemanticPayload::Register40(_) => "BDS 4,0",
            BdsSemanticPayload::Register44(_) => "BDS 4,4",
            BdsSemanticPayload::Register45(_) => "BDS 4,5",
            BdsSemanticPayload::Register50(_) => "BDS 5,0",
            BdsSemanticPayload::Register60(_) => "BDS 6,0",
            BdsSemanticPayload::Register61(_) => "BDS 6,1",
            BdsSemanticPayload::Register62(_) => "BDS 6,2",
            BdsSemanticPayload::Register65(_) => "BDS 6,5",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BdsSemanticWord {
    pub register: BdsRegisterId,
    pub register_byte: u8,
    pub payload56: u64,
    pub carrier: BdsCarrierMetadata,
    pub semantic: BdsSemanticPayload,
}

impl BdsSemanticWord {
    pub fn kind(&self) -> &'static str {
        self.semantic.kind()
    }

    pub fn summary(&self) -> String {
        match &self.semantic {
            BdsSemanticPayload::Register40(report) => format!(
                "{} mcp_alt_ft={:?} fms_alt_ft={:?} baro_hpa={:?} target_src={:?}",
                self.kind(),
                report.mcp_altitude_ft,
                report.fms_altitude_ft,
                report.barometric_pressure_hpa(),
                report.target_altitude_source
            ),
            BdsSemanticPayload::Register44(report) => format!(
                "{} wind={:?} temp_c={:?} pressure_hpa={:?} turbulence={:?}",
                self.kind(),
                report
                    .wind
                    .map(|wind| (wind.speed_kt, wind.direction_degrees())),
                report.static_air_temperature_celsius(),
                report.average_static_pressure_hpa,
                report.turbulence
            ),
            BdsSemanticPayload::Register45(report) => format!(
                "{} turbulence={:?} wind_shear={:?} icing={:?} temp_c={:?}",
                self.kind(),
                report.turbulence,
                report.wind_shear,
                report.icing,
                report.static_air_temperature_celsius()
            ),
            BdsSemanticPayload::Register50(report) => format!(
                "{} roll_deg={:?} track_deg={:?} gs_kt={:?} tas_kt={:?}",
                self.kind(),
                report.roll_angle_degrees(),
                report.true_track_angle_degrees(),
                report.ground_speed_kt,
                report.true_airspeed_kt
            ),
            BdsSemanticPayload::Register60(report) => format!(
                "{} heading_deg={:?} ias_kt={:?} mach={:?} baro_rate_ft_min={:?}",
                self.kind(),
                report.magnetic_heading_degrees(),
                report.indicated_airspeed_kt,
                report.mach(),
                report.barometric_altitude_rate_ft_min
            ),
            _ => format!(
                "{} reg={} payload56=0x{:014X}",
                self.kind(),
                self.register,
                self.payload56
            ),
        }
    }

    pub fn register40_explicit(&self) -> Option<Bds40ExplicitFields> {
        match self.semantic {
            BdsSemanticPayload::Register40(_) => Some(decode_register_40_explicit(self.payload56)),
            _ => None,
        }
    }

    pub fn register10_explicit(&self) -> Option<Bds10ExplicitFields> {
        match self.semantic {
            BdsSemanticPayload::Register10(_) => Some(decode_register_10_explicit(self.payload56)),
            _ => None,
        }
    }

    pub fn register17_explicit(&self) -> Option<Bds17ExplicitFields> {
        match self.semantic {
            BdsSemanticPayload::Register17(_) => Some(decode_register_17_explicit(self.payload56)),
            _ => None,
        }
    }

    pub fn register20_explicit(&self) -> Option<Bds20ExplicitFields> {
        match self.semantic {
            BdsSemanticPayload::Register20(_) => Some(decode_register_20_explicit(self.payload56)),
            _ => None,
        }
    }

    pub fn register30_explicit(&self) -> Option<Bds30ExplicitFields> {
        match self.semantic {
            BdsSemanticPayload::Register30(_) => Some(decode_register_30_explicit(self.payload56)),
            _ => None,
        }
    }

    pub fn register31_explicit(&self) -> Option<Bds31ExplicitFields> {
        match self.semantic {
            BdsSemanticPayload::Register31(_) => Some(decode_register_31_explicit(self.payload56)),
            _ => None,
        }
    }

    pub fn register44_explicit(&self) -> Option<Bds44ExplicitFields> {
        match self.semantic {
            BdsSemanticPayload::Register44(_) => Some(decode_register_44_explicit(self.payload56)),
            _ => None,
        }
    }

    pub fn register45_explicit(&self) -> Option<Bds45ExplicitFields> {
        match self.semantic {
            BdsSemanticPayload::Register45(_) => Some(decode_register_45_explicit(self.payload56)),
            _ => None,
        }
    }

    pub fn register50_explicit(&self) -> Option<Bds50ExplicitFields> {
        match self.semantic {
            BdsSemanticPayload::Register50(_) => Some(decode_register_50_explicit(self.payload56)),
            _ => None,
        }
    }

    pub fn register60_explicit(&self) -> Option<Bds60ExplicitFields> {
        match self.semantic {
            BdsSemanticPayload::Register60(_) => Some(decode_register_60_explicit(self.payload56)),
            _ => None,
        }
    }

    pub fn register61_explicit(&self) -> Option<Bds61ExplicitFields> {
        match self.semantic {
            BdsSemanticPayload::Register61(_) => Some(decode_register_61_explicit(self.payload56)),
            _ => None,
        }
    }

    pub fn register62_explicit(&self) -> Option<Bds62ExplicitFields> {
        match self.semantic {
            BdsSemanticPayload::Register62(_) => Some(decode_register_62_explicit(self.payload56)),
            _ => None,
        }
    }

    pub fn register65_explicit(&self) -> Option<Bds65ExplicitFields> {
        match self.semantic {
            BdsSemanticPayload::Register65(_) => Some(decode_register_65_explicit(self.payload56)),
            _ => None,
        }
    }
}

impl fmt::Display for BdsSemanticWord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.summary())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BdsSemanticDecodeIssue {
    RegisterByteMismatch {
        register: BdsRegisterId,
        register_byte: u8,
        raw_payload56: u64,
    },
    DecoderUnavailable {
        register: BdsRegisterId,
        raw_payload56: u64,
    },
}

impl fmt::Display for BdsSemanticDecodeIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BdsSemanticDecodeIssue::RegisterByteMismatch {
                register,
                register_byte,
                ..
            } => write!(
                f,
                "BDS register byte mismatch: register {} differs from byte 0x{register_byte:02X}",
                register
            ),
            BdsSemanticDecodeIssue::DecoderUnavailable { register, .. } => {
                write!(
                    f,
                    "BDS semantic decoder unavailable for register {register}"
                )
            }
        }
    }
}

impl std::error::Error for BdsSemanticDecodeIssue {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BdsCarrierDecodeIssue {
    Normalize(BdsDecodeIssue),
    Semantic(BdsSemanticDecodeIssue),
}

impl fmt::Display for BdsCarrierDecodeIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Normalize(issue) => write!(f, "{issue}"),
            Self::Semantic(issue) => write!(f, "{issue}"),
        }
    }
}

impl std::error::Error for BdsCarrierDecodeIssue {}

pub fn decode_i250_semantic(
    category: BdsI250CarrierCategory,
    payload56: Option<u64>,
    bds1: Option<u8>,
    bds2: Option<u8>,
) -> Result<BdsSemanticWord, BdsCarrierDecodeIssue> {
    decode_comm_b_semantic(category.category(), payload56, bds1, bds2)
}

pub fn decode_cat007_i250_semantic(
    payload56: Option<u64>,
    bds1: Option<u8>,
    bds2: Option<u8>,
) -> Result<BdsSemanticWord, BdsCarrierDecodeIssue> {
    decode_i250_semantic(BdsI250CarrierCategory::Cat007, payload56, bds1, bds2)
}

pub fn decode_cat010_i250_semantic(
    payload56: Option<u64>,
    bds1: Option<u8>,
    bds2: Option<u8>,
) -> Result<BdsSemanticWord, BdsCarrierDecodeIssue> {
    decode_i250_semantic(BdsI250CarrierCategory::Cat010, payload56, bds1, bds2)
}

pub fn decode_cat020_i250_semantic(
    payload56: Option<u64>,
    bds1: Option<u8>,
    bds2: Option<u8>,
) -> Result<BdsSemanticWord, BdsCarrierDecodeIssue> {
    decode_i250_semantic(BdsI250CarrierCategory::Cat020, payload56, bds1, bds2)
}

pub fn decode_cat048_i250_semantic(
    payload56: Option<u64>,
    bds1: Option<u8>,
    bds2: Option<u8>,
) -> Result<BdsSemanticWord, BdsCarrierDecodeIssue> {
    decode_i250_semantic(BdsI250CarrierCategory::Cat048, payload56, bds1, bds2)
}

pub fn decode_cat062_i380_semantic(
    word64: Option<u64>,
    explicit_register: Option<BdsRegisterId>,
) -> Result<BdsSemanticWord, BdsCarrierDecodeIssue> {
    let normalized = normalize_cat062_i380_word(word64, explicit_register)
        .map_err(BdsCarrierDecodeIssue::Normalize)?;
    decode_bds_semantic(normalized).map_err(BdsCarrierDecodeIssue::Semantic)
}

fn decode_comm_b_semantic(
    category: u8,
    payload56: Option<u64>,
    bds1: Option<u8>,
    bds2: Option<u8>,
) -> Result<BdsSemanticWord, BdsCarrierDecodeIssue> {
    let normalized = normalize_comm_b_payload(category, payload56, bds1, bds2)
        .map_err(BdsCarrierDecodeIssue::Normalize)?;
    decode_bds_semantic(normalized).map_err(BdsCarrierDecodeIssue::Semantic)
}

pub fn decode_bds_semantic(
    normalized: BdsNormalizedWord,
) -> Result<BdsSemanticWord, BdsSemanticDecodeIssue> {
    let expected_register_byte = normalized.register.register_byte();
    if normalized.register_byte != expected_register_byte {
        return Err(BdsSemanticDecodeIssue::RegisterByteMismatch {
            register: normalized.register,
            register_byte: normalized.register_byte,
            raw_payload56: normalized.payload56,
        });
    }

    let semantic = match normalized.register_byte {
        0x10 => BdsSemanticPayload::Register10(decode_register_10(normalized.payload56)),
        0x17 => BdsSemanticPayload::Register17(decode_register_17(normalized.payload56)),
        0x20 => BdsSemanticPayload::Register20(decode_register_20(normalized.payload56)),
        0x30 => BdsSemanticPayload::Register30(decode_register_30(normalized.payload56)),
        0x31 => BdsSemanticPayload::Register31(decode_register_31(normalized.payload56)),
        0x40 => BdsSemanticPayload::Register40(decode_register_40(normalized.payload56)),
        0x44 => BdsSemanticPayload::Register44(decode_register_44(normalized.payload56)),
        0x45 => BdsSemanticPayload::Register45(decode_register_45(normalized.payload56)),
        0x50 => BdsSemanticPayload::Register50(decode_register_50(normalized.payload56)),
        0x60 => BdsSemanticPayload::Register60(decode_register_60(normalized.payload56)),
        0x61 => BdsSemanticPayload::Register61(decode_register_61(normalized.payload56)),
        0x62 => BdsSemanticPayload::Register62(decode_register_62(normalized.payload56)),
        0x65 => BdsSemanticPayload::Register65(decode_register_65(normalized.payload56)),
        _ => {
            return Err(BdsSemanticDecodeIssue::DecoderUnavailable {
                register: normalized.register,
                raw_payload56: normalized.payload56,
            });
        }
    };

    Ok(BdsSemanticWord {
        register: normalized.register,
        register_byte: normalized.register_byte,
        payload56: normalized.payload56,
        carrier: normalized.carrier,
        semantic,
    })
}

fn decode_register_10(payload56: u64) -> Bds10DatalinkCapabilityReport {
    let explicit = decode_register_10_explicit(payload56);

    Bds10DatalinkCapabilityReport {
        control_flags: explicit.control_flags,
        capability_mask: explicit.capability_mask_raw,
    }
}

fn decode_register_10_explicit(payload56: u64) -> Bds10ExplicitFields {
    Bds10ExplicitFields {
        control_flags: payload_bits_unsigned(payload56, 56, 49) as u8,
        capability_mask_raw: payload_bits_unsigned_u64(payload56, 48, 1),
    }
}

fn decode_register_17(payload56: u64) -> Bds17GicbCapabilityReport {
    let explicit = decode_register_17_explicit(payload56);

    Bds17GicbCapabilityReport {
        summary_flags: explicit.summary_flags,
        capability_mask: explicit.capability_mask_raw,
    }
}

fn decode_register_17_explicit(payload56: u64) -> Bds17ExplicitFields {
    Bds17ExplicitFields {
        summary_flags: payload_bits_unsigned(payload56, 56, 49) as u8,
        capability_mask_raw: payload_bits_unsigned_u64(payload56, 48, 1),
    }
}

fn decode_register_20(payload56: u64) -> Bds20AircraftIdentificationReport {
    let explicit = decode_register_20_explicit(payload56);

    Bds20AircraftIdentificationReport {
        identifier_codes: explicit.identifier_codes_raw,
        source_status: explicit.source_status_raw,
    }
}

fn decode_register_20_explicit(payload56: u64) -> Bds20ExplicitFields {
    let mut identifier_codes = [0_u8; 8];
    for (idx, code) in identifier_codes.iter_mut().enumerate() {
        let top = 56 - (idx as u8 * 6);
        let bottom = top - 5;
        *code = payload_bits_unsigned(payload56, top, bottom) as u8;
    }
    Bds20ExplicitFields {
        identifier_codes_raw: identifier_codes,
        source_status_raw: payload_bits_unsigned(payload56, 8, 1) as u8,
    }
}

fn decode_register_30(payload56: u64) -> Bds30AcasResolutionAdvisoryReport {
    let explicit = decode_register_30_explicit(payload56);

    Bds30AcasResolutionAdvisoryReport {
        active_resolution_advisories: explicit.active_resolution_advisories_raw,
        rac_record: explicit.rac_record_raw,
        ra_terminated: explicit.ra_terminated(),
        multiple_threat_encounter: explicit.multiple_threat_encounter(),
        threat_type_indicator: explicit.threat_type_indicator_raw,
        threat_identity_data: explicit.threat_identity_data_raw,
    }
}

fn decode_register_30_explicit(payload56: u64) -> Bds30ExplicitFields {
    Bds30ExplicitFields {
        active_resolution_advisories_raw: payload_bits_unsigned(payload56, 56, 43) as u16,
        rac_record_raw: payload_bits_unsigned(payload56, 42, 39) as u8,
        ra_terminated_raw: u8::from(payload_bit(payload56, 38)),
        multiple_threat_encounter_raw: u8::from(payload_bit(payload56, 37)),
        threat_type_indicator_raw: payload_bits_unsigned(payload56, 36, 35) as u8,
        threat_identity_data_raw: payload_bits_unsigned_u64(payload56, 34, 1),
    }
}

fn decode_register_31(payload56: u64) -> Bds31AcasThreatReport {
    let explicit = decode_register_31_explicit(payload56);

    Bds31AcasThreatReport {
        threat_type: explicit.threat_type_raw,
        threat_identity_data: explicit.threat_identity_data_raw,
        threat_altitude_raw: explicit.threat_altitude_raw,
        threat_range_raw: explicit.threat_range_raw,
        threat_bearing_raw: explicit.threat_bearing_raw,
    }
}

fn decode_register_31_explicit(payload56: u64) -> Bds31ExplicitFields {
    Bds31ExplicitFields {
        threat_type_raw: payload_bits_unsigned(payload56, 56, 55) as u8,
        threat_identity_data_raw: payload_bits_unsigned(payload56, 54, 31),
        threat_altitude_raw: payload_bits_signed(payload56, 30, 19) as i16,
        threat_range_raw: payload_bits_unsigned(payload56, 18, 11) as u8,
        threat_bearing_raw: payload_bits_unsigned(payload56, 10, 1) as u16,
    }
}

fn decode_register_40(payload56: u64) -> Bds40SelectedVerticalIntention {
    let explicit = decode_register_40_explicit(payload56);

    Bds40SelectedVerticalIntention {
        mcp_altitude_ft: status_gated(
            explicit.mcp_alt_status != 0,
            u32::from(explicit.mcp_alt_raw) * 16,
        ),
        fms_altitude_ft: status_gated(
            explicit.fms_alt_status != 0,
            u32::from(explicit.fms_alt_raw) * 16,
        ),
        barometric_pressure_tenth_hpa: status_gated(
            explicit.bp_status != 0,
            explicit.bp_raw_tenth_hpa,
        ),
        mode_bits: status_gated(
            explicit.mode_status != 0,
            Bds40ModeBits {
                vnav_active: explicit.vnav != 0,
                altitude_hold_active: explicit.altitude_hold != 0,
                approach_active: explicit.approach != 0,
            },
        ),
        target_altitude_source: status_gated(
            explicit.target_alt_status != 0,
            explicit.target_altitude_source(),
        ),
    }
}

fn decode_register_40_explicit(payload56: u64) -> Bds40ExplicitFields {
    Bds40ExplicitFields {
        mcp_alt_status: u8::from(payload_bit(payload56, 56)),
        mcp_alt_raw: payload_bits_unsigned(payload56, 55, 44) as u16,
        fms_alt_status: u8::from(payload_bit(payload56, 43)),
        fms_alt_raw: payload_bits_unsigned(payload56, 42, 31) as u16,
        bp_status: u8::from(payload_bit(payload56, 30)),
        bp_raw_tenth_hpa: payload_bits_unsigned(payload56, 29, 18) as u16,
        reserved1: payload_bits_unsigned(payload56, 17, 10) as u8,
        mode_status: u8::from(payload_bit(payload56, 9)),
        vnav: u8::from(payload_bit(payload56, 8)),
        altitude_hold: u8::from(payload_bit(payload56, 7)),
        approach: u8::from(payload_bit(payload56, 6)),
        reserved2: payload_bits_unsigned(payload56, 5, 4) as u8,
        target_alt_status: u8::from(payload_bit(payload56, 3)),
        target_alt_source: payload_bits_unsigned(payload56, 2, 1) as u8,
    }
}

fn decode_register_44(payload56: u64) -> Bds44RoutineAirReport {
    let explicit = decode_register_44_explicit(payload56);

    Bds44RoutineAirReport {
        fom_source: explicit.fom_source(),
        wind: status_gated(
            explicit.status_wind != 0,
            Bds44Wind {
                speed_kt: explicit.wind_speed_raw,
                direction_raw: explicit.wind_direction_raw,
            },
        ),
        static_air_temperature_quarter_c: status_gated(
            explicit.status_static_air_temperature != 0,
            explicit.static_air_temperature_raw_quarter_c,
        ),
        average_static_pressure_hpa: status_gated(
            explicit.status_average_static_pressure != 0,
            explicit.average_static_pressure_raw_hpa,
        ),
        turbulence: status_gated(explicit.status_turbulence != 0, explicit.turbulence()),
        humidity_raw: status_gated(explicit.status_humidity != 0, explicit.humidity_raw),
    }
}

fn decode_register_44_explicit(payload56: u64) -> Bds44ExplicitFields {
    Bds44ExplicitFields {
        fom_source_raw: payload_bits_unsigned(payload56, 56, 53) as u8,
        status_wind: u8::from(payload_bit(payload56, 52)),
        wind_speed_raw: payload_bits_unsigned(payload56, 51, 43) as u16,
        wind_direction_raw: payload_bits_unsigned(payload56, 42, 34) as u16,
        status_static_air_temperature: u8::from(payload_bit(payload56, 33)),
        static_air_temperature_raw_quarter_c: payload_bits_signed(payload56, 32, 23) as i16,
        status_average_static_pressure: u8::from(payload_bit(payload56, 22)),
        average_static_pressure_raw_hpa: payload_bits_unsigned(payload56, 21, 11) as u16,
        status_turbulence: u8::from(payload_bit(payload56, 10)),
        turbulence_raw: payload_bits_unsigned(payload56, 9, 8) as u8,
        status_humidity: u8::from(payload_bit(payload56, 7)),
        humidity_raw: payload_bits_unsigned(payload56, 6, 1) as u8,
    }
}

fn decode_register_45(payload56: u64) -> Bds45MeteorologicalHazardReport {
    let explicit = decode_register_45_explicit(payload56);

    Bds45MeteorologicalHazardReport {
        turbulence: status_gated(explicit.status_turbulence != 0, explicit.turbulence()),
        wind_shear: status_gated(explicit.status_wind_shear != 0, explicit.wind_shear()),
        microburst: status_gated(explicit.status_microburst != 0, explicit.microburst()),
        icing: status_gated(explicit.status_icing != 0, explicit.icing()),
        wake_vortex: status_gated(explicit.status_wake_vortex != 0, explicit.wake_vortex()),
        static_air_temperature_quarter_c: status_gated(
            explicit.status_static_air_temperature != 0,
            explicit.static_air_temperature_raw_quarter_c,
        ),
        average_static_pressure_hpa: status_gated(
            explicit.status_average_static_pressure != 0,
            explicit.average_static_pressure_raw_hpa,
        ),
        radio_height_ft: status_gated(
            explicit.status_radio_height != 0,
            explicit.radio_height_ft(),
        ),
    }
}

fn decode_register_45_explicit(payload56: u64) -> Bds45ExplicitFields {
    Bds45ExplicitFields {
        status_turbulence: u8::from(payload_bit(payload56, 56)),
        turbulence_raw: payload_bits_unsigned(payload56, 55, 54) as u8,
        status_wind_shear: u8::from(payload_bit(payload56, 53)),
        wind_shear_raw: payload_bits_unsigned(payload56, 52, 51) as u8,
        status_microburst: u8::from(payload_bit(payload56, 50)),
        microburst_raw: payload_bits_unsigned(payload56, 49, 48) as u8,
        status_icing: u8::from(payload_bit(payload56, 47)),
        icing_raw: payload_bits_unsigned(payload56, 46, 45) as u8,
        status_wake_vortex: u8::from(payload_bit(payload56, 44)),
        wake_vortex_raw: payload_bits_unsigned(payload56, 43, 42) as u8,
        status_static_air_temperature: u8::from(payload_bit(payload56, 41)),
        static_air_temperature_raw_quarter_c: payload_bits_signed(payload56, 40, 31) as i16,
        status_average_static_pressure: u8::from(payload_bit(payload56, 30)),
        average_static_pressure_raw_hpa: payload_bits_unsigned(payload56, 29, 19) as u16,
        status_radio_height: u8::from(payload_bit(payload56, 18)),
        radio_height_raw: payload_bits_unsigned(payload56, 17, 6) as u16,
        reserved: payload_bits_unsigned(payload56, 5, 1) as u8,
    }
}

fn decode_register_50(payload56: u64) -> Bds50TrackAndTurnReport {
    let explicit = decode_register_50_explicit(payload56);

    Bds50TrackAndTurnReport {
        roll_angle_raw: status_gated(explicit.roll_angle_status != 0, explicit.roll_angle_raw),
        true_track_angle_raw: status_gated(
            explicit.true_track_angle_status != 0,
            explicit.true_track_angle_raw,
        ),
        ground_speed_kt: status_gated(
            explicit.ground_speed_status != 0,
            explicit.ground_speed_kt(),
        ),
        track_angle_rate_raw: status_gated(
            explicit.track_angle_rate_status != 0,
            explicit.track_angle_rate_raw,
        ),
        true_airspeed_kt: status_gated(
            explicit.true_airspeed_status != 0,
            explicit.true_airspeed_kt(),
        ),
    }
}

fn decode_register_50_explicit(payload56: u64) -> Bds50ExplicitFields {
    Bds50ExplicitFields {
        roll_angle_status: u8::from(payload_bit(payload56, 56)),
        roll_angle_raw: payload_bits_signed(payload56, 55, 46) as i16,
        true_track_angle_status: u8::from(payload_bit(payload56, 45)),
        true_track_angle_raw: payload_bits_signed(payload56, 44, 34) as i16,
        ground_speed_status: u8::from(payload_bit(payload56, 33)),
        ground_speed_raw: payload_bits_unsigned(payload56, 32, 23) as u16,
        track_angle_rate_status: u8::from(payload_bit(payload56, 22)),
        track_angle_rate_raw: payload_bits_signed(payload56, 21, 12) as i16,
        true_airspeed_status: u8::from(payload_bit(payload56, 11)),
        true_airspeed_raw: payload_bits_signed(payload56, 10, 1) as i16,
    }
}

fn decode_register_60(payload56: u64) -> Bds60HeadingAndSpeedReport {
    let explicit = decode_register_60_explicit(payload56);

    Bds60HeadingAndSpeedReport {
        magnetic_heading_raw: status_gated(
            explicit.heading_status != 0,
            explicit.magnetic_heading_raw,
        ),
        indicated_airspeed_kt: status_gated(explicit.ias_status != 0, explicit.ias_raw),
        mach_raw: status_gated(explicit.mach_status != 0, explicit.mach_raw),
        barometric_altitude_rate_ft_min: status_gated(
            explicit.barometric_rate_status != 0,
            explicit.barometric_altitude_rate_ft_min(),
        ),
        inertial_vertical_velocity_ft_min: status_gated(
            explicit.ivv_status != 0,
            explicit.inertial_vertical_velocity_ft_min(),
        ),
    }
}

fn decode_register_60_explicit(payload56: u64) -> Bds60ExplicitFields {
    Bds60ExplicitFields {
        heading_status: u8::from(payload_bit(payload56, 56)),
        magnetic_heading_raw: payload_bits_signed(payload56, 55, 45) as i16,
        ias_status: u8::from(payload_bit(payload56, 44)),
        ias_raw: payload_bits_unsigned(payload56, 43, 34) as u16,
        mach_status: u8::from(payload_bit(payload56, 33)),
        mach_raw: payload_bits_unsigned(payload56, 32, 23) as u16,
        barometric_rate_status: u8::from(payload_bit(payload56, 22)),
        barometric_rate_raw: payload_bits_signed(payload56, 21, 12) as i16,
        ivv_status: u8::from(payload_bit(payload56, 11)),
        ivv_raw: payload_bits_signed(payload56, 10, 1) as i16,
    }
}

fn decode_register_61(payload56: u64) -> Bds61EmergencyPriorityStatusReport {
    let explicit = decode_register_61_explicit(payload56);

    Bds61EmergencyPriorityStatusReport {
        emergency_state: explicit.emergency_state_raw,
        priority_status: explicit.priority_status_raw,
        status_flags: explicit.status_flags_raw,
        extension_bits: explicit.extension_bits_raw,
    }
}

fn decode_register_61_explicit(payload56: u64) -> Bds61ExplicitFields {
    Bds61ExplicitFields {
        emergency_state_raw: payload_bits_unsigned(payload56, 56, 53) as u8,
        priority_status_raw: payload_bits_unsigned(payload56, 52, 49) as u8,
        status_flags_raw: payload_bits_unsigned(payload56, 48, 41) as u8,
        extension_bits_raw: payload_bits_unsigned_u64(payload56, 40, 1),
    }
}

fn decode_register_62(payload56: u64) -> Bds62TargetStateAndStatusReport {
    let explicit = decode_register_62_explicit(payload56);

    Bds62TargetStateAndStatusReport {
        mode_flags: explicit.mode_flags_raw,
        selected_altitude_raw: explicit.selected_altitude_raw,
        selected_heading_raw: explicit.selected_heading_raw,
        autopilot_status_bits: explicit.autopilot_status_bits_raw,
        trailing_status_bits: explicit.trailing_status_bits_raw,
    }
}

fn decode_register_62_explicit(payload56: u64) -> Bds62ExplicitFields {
    Bds62ExplicitFields {
        mode_flags_raw: payload_bits_unsigned(payload56, 56, 49) as u8,
        selected_altitude_raw: payload_bits_unsigned(payload56, 48, 37) as u16,
        selected_heading_raw: payload_bits_unsigned(payload56, 36, 26) as u16,
        autopilot_status_bits_raw: payload_bits_unsigned(payload56, 25, 16) as u16,
        trailing_status_bits_raw: payload_bits_unsigned(payload56, 15, 1) as u16,
    }
}

fn decode_register_65(payload56: u64) -> Bds65OperationalStatusReport {
    let explicit = decode_register_65_explicit(payload56);

    Bds65OperationalStatusReport {
        capability_flags: explicit.capability_flags_raw,
        version: explicit.version_raw,
        nacp: explicit.nacp_raw,
        sil: explicit.sil_raw,
        operational_status_bits: explicit.operational_status_bits_raw,
    }
}

fn decode_register_65_explicit(payload56: u64) -> Bds65ExplicitFields {
    Bds65ExplicitFields {
        capability_flags_raw: payload_bits_unsigned(payload56, 56, 41) as u16,
        version_raw: payload_bits_unsigned(payload56, 40, 37) as u8,
        nacp_raw: payload_bits_unsigned(payload56, 36, 33) as u8,
        sil_raw: payload_bits_unsigned(payload56, 32, 31) as u8,
        operational_status_bits_raw: payload_bits_unsigned(payload56, 30, 1),
    }
}

#[inline]
fn payload_bit(payload56: u64, bit: u8) -> bool {
    debug_assert!((1..=56).contains(&bit));
    ((payload56 >> (bit - 1)) & 1) != 0
}

#[inline]
fn payload_bits_unsigned(payload56: u64, from: u8, to: u8) -> u32 {
    debug_assert!((1..=56).contains(&from));
    debug_assert!((1..=56).contains(&to));
    debug_assert!(from >= to);
    let width = (from - to + 1) as u32;
    let mask = (1_u64 << width) - 1;
    ((payload56 >> (to - 1)) & mask) as u32
}

#[inline]
fn payload_bits_signed(payload56: u64, from: u8, to: u8) -> i32 {
    let width = (from - to + 1) as u32;
    let value = payload_bits_unsigned(payload56, from, to) as u64;
    let sign_bit = 1_u64 << (width - 1);
    if (value & sign_bit) == 0 {
        value as i32
    } else {
        (value as i64 - (1_i64 << width)) as i32
    }
}

#[inline]
fn payload_bits_unsigned_u64(payload56: u64, from: u8, to: u8) -> u64 {
    debug_assert!((1..=56).contains(&from));
    debug_assert!((1..=56).contains(&to));
    debug_assert!(from >= to);
    let width = (from - to + 1) as u32;
    let mask = if width == 64 {
        u64::MAX
    } else {
        (1_u64 << width) - 1
    };
    (payload56 >> (to - 1)) & mask
}

#[inline]
fn status_gated<T>(status: bool, value: T) -> Option<T> {
    if status { Some(value) } else { None }
}

#[inline]
fn bds_charset_char(code: u8) -> char {
    match code {
        1..=26 => (b'A' + (code - 1)) as char,
        48..=57 => (b'0' + (code - 48)) as char,
        _ => ' ',
    }
}

pub trait I250ElemBdsSemanticExt {
    fn bds(self) -> Result<BdsSemanticWord, BdsCarrierDecodeIssue>;
}

pub trait Cat062I380BdsSemanticExt {
    fn bds(self) -> Result<BdsSemanticWord, BdsCarrierDecodeIssue>;

    fn bds_with_explicit(
        self,
        explicit_register: Option<BdsRegisterId>,
    ) -> Result<BdsSemanticWord, BdsCarrierDecodeIssue>;
}

impl<T> I250ElemBdsSemanticExt for T
where
    T: rusterix_generated::typed::I250BdsCarrierRef,
{
    fn bds(self) -> Result<BdsSemanticWord, BdsCarrierDecodeIssue> {
        decode_comm_b_semantic(
            T::BDS_CATEGORY,
            self.bds_payload56(),
            self.bds_register_major(),
            self.bds_register_minor(),
        )
    }
}

impl<T> Cat062I380BdsSemanticExt for T
where
    T: rusterix_generated::typed::Cat062I380BdsCarrierRef,
{
    fn bds(self) -> Result<BdsSemanticWord, BdsCarrierDecodeIssue> {
        decode_cat062_i380_semantic(self.bds_word64(), None)
    }

    fn bds_with_explicit(
        self,
        explicit_register: Option<BdsRegisterId>,
    ) -> Result<BdsSemanticWord, BdsCarrierDecodeIssue> {
        decode_cat062_i380_semantic(self.bds_word64(), explicit_register)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Bds40ModeBits, Bds44FomSource, BdsCarrierDecodeIssue, BdsCarrierMetadata, BdsCarrierPath,
        BdsDecodeIssue, BdsI250CarrierCategory, BdsMalformedWordReason, BdsNormalizedWord,
        BdsRegisterId, BdsRegisterIdError, BdsSemanticDecodeIssue, BdsSemanticPayload, BdsSeverity,
        BdsTargetAltitudeSource, Cat062I380BdsSemanticExt, I250ElemBdsSemanticExt,
        SUPPORTED_BDS_REGISTERS, decode_bds_semantic, decode_cat007_i250_semantic,
        decode_cat010_i250_semantic, decode_cat020_i250_semantic, decode_cat048_i250_semantic,
        decode_cat062_i380_semantic, decode_i250_semantic, is_supported_bds_register,
        normalize_cat062_i380_word, normalize_comm_b_payload,
    };

    fn set_payload_bits(payload56: &mut u64, from: u8, to: u8, value: u64) {
        assert!(from >= to);
        let width = (from - to + 1) as u32;
        let mask = (1_u64 << width) - 1;
        assert!(value <= mask, "value 0x{value:X} exceeds width {width}");
        let shift = (to - 1) as u32;
        *payload56 &= !(mask << shift);
        *payload56 |= value << shift;
    }

    fn signed_to_bits(value: i32, width: u8) -> u64 {
        if value >= 0 {
            value as u64
        } else {
            ((1_i64 << width) + value as i64) as u64
        }
    }

    fn normalized_word(register_byte: u8, payload56: u64) -> BdsNormalizedWord {
        BdsNormalizedWord {
            register: BdsRegisterId::from_register_byte(register_byte),
            register_byte,
            payload56,
            carrier: BdsCarrierMetadata::comm_b(48),
        }
    }

    fn assert_approx(actual: f64, expected: f64) {
        let delta = (actual - expected).abs();
        assert!(
            delta <= 1.0e-9,
            "expected {expected}, got {actual}, delta={delta}"
        );
    }

    #[test]
    fn bds_register_id_roundtrip_from_byte() {
        let register = BdsRegisterId::from_register_byte(0x65);
        assert_eq!(register.major(), 6);
        assert_eq!(register.minor(), 5);
        assert_eq!(register.register_byte(), 0x65);
        assert_eq!(register.to_string(), "6,5");
    }

    #[test]
    fn bds_register_id_rejects_out_of_range_nibbles() {
        let major_err = BdsRegisterId::new(16, 0).expect_err("major nibble must be 4-bit");
        assert_eq!(major_err, BdsRegisterIdError::MajorOutOfRange { major: 16 });

        let minor_err = BdsRegisterId::new(0, 16).expect_err("minor nibble must be 4-bit");
        assert_eq!(minor_err, BdsRegisterIdError::MinorOutOfRange { minor: 16 });
    }

    #[test]
    fn supported_register_catalog_matches_m20_scope() {
        let expected = [
            0x10_u8, 0x17, 0x20, 0x30, 0x31, 0x40, 0x44, 0x45, 0x50, 0x60, 0x61, 0x62, 0x65,
        ];
        assert_eq!(SUPPORTED_BDS_REGISTERS.len(), expected.len());
        for byte in expected {
            assert!(
                SUPPORTED_BDS_REGISTERS.contains(&BdsRegisterId::from_register_byte(byte)),
                "supported set missing 0x{byte:02X}"
            );
        }
        assert!(!is_supported_bds_register(
            BdsRegisterId::from_register_byte(0x63)
        ));
    }

    #[test]
    fn normalize_comm_b_payload_returns_supported_word() {
        let normalized =
            normalize_comm_b_payload(48, Some(0x01_02_03_04_05_06_07), Some(6), Some(0))
                .expect("6,0 should be supported");

        assert_eq!(normalized.register, BdsRegisterId::from_register_byte(0x60));
        assert_eq!(normalized.register_byte, 0x60);
        assert_eq!(normalized.payload56, 0x01_02_03_04_05_06_07);
        assert_eq!(normalized.carrier.category, 48);
        assert_eq!(normalized.carrier.path, BdsCarrierPath::CommBData);
    }

    #[test]
    fn normalize_comm_b_payload_returns_unknown_address_when_register_is_missing() {
        let err = normalize_comm_b_payload(48, Some(0x11), None, Some(0))
            .expect_err("missing register nibble must return unknown address");
        assert_eq!(
            err,
            BdsDecodeIssue::UnknownAddress {
                raw_payload56: Some(0x11)
            }
        );
    }

    #[test]
    fn normalize_comm_b_payload_returns_unsupported_register() {
        let err = normalize_comm_b_payload(48, Some(0x77), Some(6), Some(3))
            .expect_err("6,3 is out of M20 support set");
        assert_eq!(
            err,
            BdsDecodeIssue::UnsupportedRegister {
                register: BdsRegisterId::from_register_byte(0x63),
                raw_payload56: 0x77,
            }
        );
    }

    #[test]
    fn normalize_comm_b_payload_reports_payload_width_violation() {
        let err = normalize_comm_b_payload(48, Some(1_u64 << 56), Some(4), Some(0))
            .expect_err("payload wider than 56-bit must be malformed");
        assert_eq!(
            err,
            BdsDecodeIssue::MalformedWord {
                reason: BdsMalformedWordReason::PayloadExceeds56Bits,
                raw_payload56: None,
            }
        );
    }

    #[test]
    fn normalize_cat062_i380_word_split_and_conflict_contract() {
        let normalized = normalize_cat062_i380_word(Some(0x01_23_45_67_89_AB_CD_40), None)
            .expect("0x40 should derive register 4,0 and produce supported normalized word");
        assert_eq!(normalized.register, BdsRegisterId::from_register_byte(0x40));
        assert_eq!(normalized.register_byte, 0x40);
        assert_eq!(normalized.payload56, 0x01_23_45_67_89_AB_CD);
        assert_eq!(normalized.carrier.category, 62);
        assert_eq!(normalized.carrier.path, BdsCarrierPath::Cat062I380);

        let conflict = normalize_cat062_i380_word(
            Some(0x01_23_45_67_89_AB_CD_40),
            Some(BdsRegisterId::from_register_byte(0x45)),
        )
        .expect_err("explicit register mismatch must be deterministic conflict");
        assert_eq!(
            conflict,
            BdsDecodeIssue::AddressConflict {
                explicit_register: BdsRegisterId::from_register_byte(0x45),
                derived_register: BdsRegisterId::from_register_byte(0x40),
                raw_payload56: 0x01_23_45_67_89_AB_CD,
            }
        );
    }

    #[test]
    fn normalize_cat062_i380_word_returns_unknown_and_unsupported() {
        let unknown = normalize_cat062_i380_word(None, None)
            .expect_err("missing CAT062 I380 bdsdata must be unknown-address fallback");
        assert_eq!(
            unknown,
            BdsDecodeIssue::UnknownAddress {
                raw_payload56: None
            }
        );

        let missing_payload_with_explicit =
            normalize_cat062_i380_word(None, Some(BdsRegisterId::from_register_byte(0x40)))
                .expect_err("explicit register with missing CAT062 I380 bdsdata must be malformed");
        assert_eq!(
            missing_payload_with_explicit,
            BdsDecodeIssue::MalformedWord {
                reason: BdsMalformedWordReason::MissingPayload,
                raw_payload56: None,
            }
        );

        let unsupported = normalize_cat062_i380_word(Some(0x00_00_00_00_00_00_00_63), None)
            .expect_err("unsupported derived register must be explicit fallback");
        assert_eq!(
            unsupported,
            BdsDecodeIssue::UnsupportedRegister {
                register: BdsRegisterId::from_register_byte(0x63),
                raw_payload56: 0x00_00_00_00_00_00_00,
            }
        );
    }

    #[test]
    fn decode_bds40_selected_vertical_intention_with_status_gating() {
        let mut payload56 = 0_u64;
        set_payload_bits(&mut payload56, 56, 56, 1);
        set_payload_bits(&mut payload56, 55, 44, 0x123);
        set_payload_bits(&mut payload56, 43, 43, 0);
        set_payload_bits(&mut payload56, 42, 31, 0x456);
        set_payload_bits(&mut payload56, 30, 30, 1);
        set_payload_bits(&mut payload56, 29, 18, 2500);
        set_payload_bits(&mut payload56, 9, 9, 1);
        set_payload_bits(&mut payload56, 8, 8, 1);
        set_payload_bits(&mut payload56, 7, 7, 0);
        set_payload_bits(&mut payload56, 6, 6, 1);
        set_payload_bits(&mut payload56, 3, 3, 1);
        set_payload_bits(&mut payload56, 2, 1, 0b10);

        let word =
            decode_bds_semantic(normalized_word(0x40, payload56)).expect("BDS 4,0 should decode");
        let BdsSemanticPayload::Register40(report) = word.semantic else {
            panic!("expected BDS 4,0 semantic payload");
        };
        assert_eq!(report.mcp_altitude_ft, Some(0x123 * 16));
        assert_eq!(report.fms_altitude_ft, None);
        assert_eq!(report.barometric_pressure_tenth_hpa, Some(2500));
        assert_approx(
            report
                .barometric_pressure_hpa()
                .expect("barometric pressure should be available"),
            250.0,
        );
        assert_eq!(
            report.mode_bits,
            Some(Bds40ModeBits {
                vnav_active: true,
                altitude_hold_active: false,
                approach_active: true,
            })
        );
        assert_eq!(
            report.target_altitude_source,
            Some(BdsTargetAltitudeSource::FcuMcpSelectedAltitude)
        );

        let explicit = word
            .register40_explicit()
            .expect("BDS 4,0 should expose explicit status/reserved/raw fields");
        assert_eq!(explicit.mcp_alt_status, 1);
        assert_eq!(explicit.mcp_alt_raw, 0x123);
        assert_eq!(explicit.fms_alt_status, 0);
        assert_eq!(explicit.fms_alt_raw, 0x456);
        assert_eq!(explicit.bp_status, 1);
        assert_eq!(explicit.bp_raw_tenth_hpa, 2500);
        assert_eq!(explicit.reserved1, 0);
        assert_eq!(explicit.mode_status, 1);
        assert_eq!(explicit.vnav, 1);
        assert_eq!(explicit.altitude_hold, 0);
        assert_eq!(explicit.approach, 1);
        assert_eq!(explicit.reserved2, 0);
        assert_eq!(explicit.target_alt_status, 1);
        assert_eq!(explicit.target_alt_source, 2);
        assert_approx(explicit.mcp_altitude_ft(), f64::from(0x123 * 16));
        assert_approx(explicit.fms_altitude_ft(), f64::from(0x456 * 16));
        assert_approx(explicit.barometric_pressure_hpa(), 250.0);
        assert_eq!(
            explicit.target_altitude_source(),
            BdsTargetAltitudeSource::FcuMcpSelectedAltitude
        );
    }

    #[test]
    fn decode_bds44_meteorological_routine_report_with_status_gating() {
        let mut payload56 = 0_u64;
        set_payload_bits(&mut payload56, 56, 53, 2);
        set_payload_bits(&mut payload56, 52, 52, 1);
        set_payload_bits(&mut payload56, 51, 43, 120);
        set_payload_bits(&mut payload56, 42, 34, 200);
        set_payload_bits(&mut payload56, 33, 33, 1);
        set_payload_bits(&mut payload56, 32, 23, signed_to_bits(-12, 10));
        set_payload_bits(&mut payload56, 22, 22, 0);
        set_payload_bits(&mut payload56, 21, 11, 700);
        set_payload_bits(&mut payload56, 10, 10, 1);
        set_payload_bits(&mut payload56, 9, 8, 2);
        set_payload_bits(&mut payload56, 7, 7, 1);
        set_payload_bits(&mut payload56, 6, 1, 32);

        let word =
            decode_bds_semantic(normalized_word(0x44, payload56)).expect("BDS 4,4 should decode");
        let BdsSemanticPayload::Register44(report) = word.semantic else {
            panic!("expected BDS 4,4 semantic payload");
        };
        assert_eq!(report.fom_source, Bds44FomSource::Gnss);
        let wind = report.wind.expect("wind should be valid");
        assert_eq!(wind.speed_kt, 120);
        assert_eq!(wind.direction_raw, 200);
        assert_approx(wind.direction_degrees(), 140.625);
        assert_eq!(report.static_air_temperature_quarter_c, Some(-12));
        assert_approx(
            report
                .static_air_temperature_celsius()
                .expect("temperature should be valid"),
            -3.0,
        );
        assert_eq!(report.average_static_pressure_hpa, None);
        assert_eq!(report.turbulence, Some(BdsSeverity::Moderate));
        assert_eq!(report.humidity_raw, Some(32));
        assert_approx(
            report.humidity_percent().expect("humidity should be valid"),
            50.0,
        );

        let explicit = word
            .register44_explicit()
            .expect("BDS 4,4 should expose explicit status/reserved/raw fields");
        assert_eq!(explicit.fom_source_raw, 2);
        assert_eq!(explicit.status_wind, 1);
        assert_eq!(explicit.wind_speed_raw, 120);
        assert_eq!(explicit.wind_direction_raw, 200);
        assert_eq!(explicit.status_static_air_temperature, 1);
        assert_eq!(explicit.static_air_temperature_raw_quarter_c, -12);
        assert_eq!(explicit.status_average_static_pressure, 0);
        assert_eq!(explicit.average_static_pressure_raw_hpa, 700);
        assert_eq!(explicit.status_turbulence, 1);
        assert_eq!(explicit.turbulence_raw, 2);
        assert_eq!(explicit.status_humidity, 1);
        assert_eq!(explicit.humidity_raw, 32);
        assert_eq!(explicit.fom_source(), Bds44FomSource::Gnss);
        assert_approx(explicit.wind_direction_degrees(), 140.625);
        assert_approx(explicit.static_air_temperature_celsius(), -3.0);
        assert_eq!(explicit.turbulence(), BdsSeverity::Moderate);
        assert_approx(explicit.humidity_percent(), 50.0);
    }

    #[test]
    fn decode_bds45_meteorological_hazard_report_with_status_gating() {
        let mut payload56 = 0_u64;
        set_payload_bits(&mut payload56, 56, 56, 1);
        set_payload_bits(&mut payload56, 55, 54, 3);
        set_payload_bits(&mut payload56, 53, 53, 0);
        set_payload_bits(&mut payload56, 52, 51, 2);
        set_payload_bits(&mut payload56, 50, 50, 1);
        set_payload_bits(&mut payload56, 49, 48, 1);
        set_payload_bits(&mut payload56, 47, 47, 1);
        set_payload_bits(&mut payload56, 46, 45, 2);
        set_payload_bits(&mut payload56, 44, 44, 0);
        set_payload_bits(&mut payload56, 43, 42, 1);
        set_payload_bits(&mut payload56, 41, 41, 1);
        set_payload_bits(&mut payload56, 40, 31, signed_to_bits(-8, 10));
        set_payload_bits(&mut payload56, 30, 30, 1);
        set_payload_bits(&mut payload56, 29, 19, 850);
        set_payload_bits(&mut payload56, 18, 18, 1);
        set_payload_bits(&mut payload56, 17, 6, 300);

        let word =
            decode_bds_semantic(normalized_word(0x45, payload56)).expect("BDS 4,5 should decode");
        let BdsSemanticPayload::Register45(report) = word.semantic else {
            panic!("expected BDS 4,5 semantic payload");
        };
        assert_eq!(report.turbulence, Some(BdsSeverity::Severe));
        assert_eq!(report.wind_shear, None);
        assert_eq!(report.microburst, Some(BdsSeverity::Light));
        assert_eq!(report.icing, Some(BdsSeverity::Moderate));
        assert_eq!(report.wake_vortex, None);
        assert_eq!(report.static_air_temperature_quarter_c, Some(-8));
        assert_approx(
            report
                .static_air_temperature_celsius()
                .expect("temperature should be valid"),
            -2.0,
        );
        assert_eq!(report.average_static_pressure_hpa, Some(850));
        assert_eq!(report.radio_height_ft, Some(300 * 16));

        let explicit = word
            .register45_explicit()
            .expect("BDS 4,5 should expose explicit status/reserved/raw fields");
        assert_eq!(explicit.status_turbulence, 1);
        assert_eq!(explicit.turbulence_raw, 3);
        assert_eq!(explicit.status_wind_shear, 0);
        assert_eq!(explicit.wind_shear_raw, 2);
        assert_eq!(explicit.status_microburst, 1);
        assert_eq!(explicit.microburst_raw, 1);
        assert_eq!(explicit.status_icing, 1);
        assert_eq!(explicit.icing_raw, 2);
        assert_eq!(explicit.status_wake_vortex, 0);
        assert_eq!(explicit.wake_vortex_raw, 1);
        assert_eq!(explicit.status_static_air_temperature, 1);
        assert_eq!(explicit.static_air_temperature_raw_quarter_c, -8);
        assert_eq!(explicit.status_average_static_pressure, 1);
        assert_eq!(explicit.average_static_pressure_raw_hpa, 850);
        assert_eq!(explicit.status_radio_height, 1);
        assert_eq!(explicit.radio_height_raw, 300);
        assert_eq!(explicit.reserved, 0);
        assert_eq!(explicit.turbulence(), BdsSeverity::Severe);
        assert_eq!(explicit.wind_shear(), BdsSeverity::Moderate);
        assert_eq!(explicit.microburst(), BdsSeverity::Light);
        assert_eq!(explicit.icing(), BdsSeverity::Moderate);
        assert_eq!(explicit.wake_vortex(), BdsSeverity::Light);
        assert_approx(explicit.static_air_temperature_celsius(), -2.0);
        assert_eq!(explicit.radio_height_ft(), 300 * 16);
    }

    #[test]
    fn decode_bds50_track_and_turn_report() {
        let mut payload56 = 0_u64;
        set_payload_bits(&mut payload56, 56, 56, 1);
        set_payload_bits(&mut payload56, 55, 46, signed_to_bits(-32, 10));
        set_payload_bits(&mut payload56, 45, 45, 1);
        set_payload_bits(&mut payload56, 44, 34, signed_to_bits(64, 11));
        set_payload_bits(&mut payload56, 33, 33, 1);
        set_payload_bits(&mut payload56, 32, 23, 250);
        set_payload_bits(&mut payload56, 22, 22, 1);
        set_payload_bits(&mut payload56, 21, 12, signed_to_bits(-16, 10));
        set_payload_bits(&mut payload56, 11, 11, 0);
        set_payload_bits(&mut payload56, 10, 1, signed_to_bits(100, 10));

        let word =
            decode_bds_semantic(normalized_word(0x50, payload56)).expect("BDS 5,0 should decode");
        let BdsSemanticPayload::Register50(report) = word.semantic else {
            panic!("expected BDS 5,0 semantic payload");
        };
        assert_eq!(report.roll_angle_raw, Some(-32));
        assert_eq!(report.true_track_angle_raw, Some(64));
        assert_eq!(report.ground_speed_kt, Some(500));
        assert_eq!(report.track_angle_rate_raw, Some(-16));
        assert_eq!(report.true_airspeed_kt, None);
        assert_approx(
            report
                .roll_angle_degrees()
                .expect("roll angle should be available"),
            -5.625,
        );
        assert_approx(
            report
                .true_track_angle_degrees()
                .expect("true track should be available"),
            11.25,
        );
        assert_approx(
            report
                .track_angle_rate_degrees_per_second()
                .expect("track angle rate should be available"),
            -0.5,
        );

        let explicit = word
            .register50_explicit()
            .expect("BDS 5,0 should expose explicit status/reserved/raw fields");
        assert_eq!(explicit.roll_angle_status, 1);
        assert_eq!(explicit.roll_angle_raw, -32);
        assert_eq!(explicit.true_track_angle_status, 1);
        assert_eq!(explicit.true_track_angle_raw, 64);
        assert_eq!(explicit.ground_speed_status, 1);
        assert_eq!(explicit.ground_speed_raw, 250);
        assert_eq!(explicit.track_angle_rate_status, 1);
        assert_eq!(explicit.track_angle_rate_raw, -16);
        assert_eq!(explicit.true_airspeed_status, 0);
        assert_eq!(explicit.true_airspeed_raw, 100);
        assert_eq!(explicit.ground_speed_kt(), 500);
        assert_eq!(explicit.true_airspeed_kt(), 200);
        assert_approx(explicit.roll_angle_degrees(), -5.625);
        assert_approx(explicit.true_track_angle_degrees(), 11.25);
        assert_approx(explicit.track_angle_rate_degrees_per_second(), -0.5);
    }

    #[test]
    fn decode_bds60_heading_and_speed_report() {
        let mut payload56 = 0_u64;
        set_payload_bits(&mut payload56, 56, 56, 1);
        set_payload_bits(&mut payload56, 55, 45, signed_to_bits(200, 11));
        set_payload_bits(&mut payload56, 44, 44, 1);
        set_payload_bits(&mut payload56, 43, 34, 250);
        set_payload_bits(&mut payload56, 33, 33, 1);
        set_payload_bits(&mut payload56, 32, 23, 210);
        set_payload_bits(&mut payload56, 22, 22, 1);
        set_payload_bits(&mut payload56, 21, 12, signed_to_bits(-5, 10));
        set_payload_bits(&mut payload56, 11, 11, 0);
        set_payload_bits(&mut payload56, 10, 1, signed_to_bits(10, 10));

        let word =
            decode_bds_semantic(normalized_word(0x60, payload56)).expect("BDS 6,0 should decode");
        let BdsSemanticPayload::Register60(report) = word.semantic else {
            panic!("expected BDS 6,0 semantic payload");
        };
        assert_eq!(report.magnetic_heading_raw, Some(200));
        assert_eq!(report.indicated_airspeed_kt, Some(250));
        assert_eq!(report.mach_raw, Some(210));
        assert_eq!(report.barometric_altitude_rate_ft_min, Some(-160));
        assert_eq!(report.inertial_vertical_velocity_ft_min, None);
        assert_approx(
            report
                .magnetic_heading_degrees()
                .expect("heading should be available"),
            35.15625,
        );
        assert_approx(report.mach().expect("mach should be available"), 0.84);

        let explicit = word
            .register60_explicit()
            .expect("BDS 6,0 should expose explicit status/reserved/raw fields");
        assert_eq!(explicit.heading_status, 1);
        assert_eq!(explicit.magnetic_heading_raw, 200);
        assert_eq!(explicit.ias_status, 1);
        assert_eq!(explicit.ias_raw, 250);
        assert_eq!(explicit.mach_status, 1);
        assert_eq!(explicit.mach_raw, 210);
        assert_eq!(explicit.barometric_rate_status, 1);
        assert_eq!(explicit.barometric_rate_raw, -5);
        assert_eq!(explicit.ivv_status, 0);
        assert_eq!(explicit.ivv_raw, 10);
        assert_approx(explicit.magnetic_heading_degrees(), 35.15625);
        assert_approx(explicit.mach(), 0.84);
        assert_eq!(explicit.barometric_altitude_rate_ft_min(), -160);
        assert_eq!(explicit.inertial_vertical_velocity_ft_min(), 320);
    }

    #[test]
    fn decode_bds61_emergency_priority_status_report_bitfield_mapping() {
        let mut payload56 = 0_u64;
        set_payload_bits(&mut payload56, 56, 53, 0xA);
        set_payload_bits(&mut payload56, 52, 49, 0x5);
        set_payload_bits(&mut payload56, 48, 41, 0xAC);
        set_payload_bits(&mut payload56, 40, 1, 0x00AB_CDEF_1234);

        let word =
            decode_bds_semantic(normalized_word(0x61, payload56)).expect("BDS 6,1 should decode");
        let BdsSemanticPayload::Register61(report) = word.semantic else {
            panic!("expected BDS 6,1 semantic payload");
        };
        assert_eq!(report.emergency_state, 0xA);
        assert_eq!(report.priority_status, 0x5);
        assert_eq!(report.status_flags, 0xAC);
        assert_eq!(report.extension_bits, 0x00AB_CDEF_1234);

        let explicit = word
            .register61_explicit()
            .expect("BDS 6,1 should expose explicit raw fields");
        assert_eq!(explicit.emergency_state_raw, 0xA);
        assert_eq!(explicit.priority_status_raw, 0x5);
        assert_eq!(explicit.status_flags_raw, 0xAC);
        assert_eq!(explicit.extension_bits_raw, 0x00AB_CDEF_1234);
    }

    #[test]
    fn decode_bds62_target_state_status_report_bitfield_mapping() {
        let mut payload56 = 0_u64;
        set_payload_bits(&mut payload56, 56, 49, 0xCA);
        set_payload_bits(&mut payload56, 48, 37, 0xA55);
        set_payload_bits(&mut payload56, 36, 26, 0x5A3);
        set_payload_bits(&mut payload56, 25, 16, 0x2D5);
        set_payload_bits(&mut payload56, 15, 1, 0x4567);

        let word =
            decode_bds_semantic(normalized_word(0x62, payload56)).expect("BDS 6,2 should decode");
        let BdsSemanticPayload::Register62(report) = word.semantic else {
            panic!("expected BDS 6,2 semantic payload");
        };
        assert_eq!(report.mode_flags, 0xCA);
        assert_eq!(report.selected_altitude_raw, 0xA55);
        assert_eq!(report.selected_heading_raw, 0x5A3);
        assert_eq!(report.autopilot_status_bits, 0x2D5);
        assert_eq!(report.trailing_status_bits, 0x4567);

        let explicit = word
            .register62_explicit()
            .expect("BDS 6,2 should expose explicit raw fields");
        assert_eq!(explicit.mode_flags_raw, 0xCA);
        assert_eq!(explicit.selected_altitude_raw, 0xA55);
        assert_eq!(explicit.selected_heading_raw, 0x5A3);
        assert_eq!(explicit.autopilot_status_bits_raw, 0x2D5);
        assert_eq!(explicit.trailing_status_bits_raw, 0x4567);
    }

    #[test]
    fn decode_bds65_operational_status_report_bitfield_mapping() {
        let mut payload56 = 0_u64;
        set_payload_bits(&mut payload56, 56, 41, 0xBEEF);
        set_payload_bits(&mut payload56, 40, 37, 0xC);
        set_payload_bits(&mut payload56, 36, 33, 0x7);
        set_payload_bits(&mut payload56, 32, 31, 0x2);
        set_payload_bits(&mut payload56, 30, 1, 0x2ABC_DEF0);

        let word =
            decode_bds_semantic(normalized_word(0x65, payload56)).expect("BDS 6,5 should decode");
        let BdsSemanticPayload::Register65(report) = word.semantic else {
            panic!("expected BDS 6,5 semantic payload");
        };
        assert_eq!(report.capability_flags, 0xBEEF);
        assert_eq!(report.version, 0xC);
        assert_eq!(report.nacp, 0x7);
        assert_eq!(report.sil, 0x2);
        assert_eq!(report.operational_status_bits, 0x2ABC_DEF0);

        let explicit = word
            .register65_explicit()
            .expect("BDS 6,5 should expose explicit raw fields");
        assert_eq!(explicit.capability_flags_raw, 0xBEEF);
        assert_eq!(explicit.version_raw, 0xC);
        assert_eq!(explicit.nacp_raw, 0x7);
        assert_eq!(explicit.sil_raw, 0x2);
        assert_eq!(explicit.operational_status_bits_raw, 0x2ABC_DEF0);
    }

    #[test]
    fn decode_bds_semantic_decodes_tier_b_register_batch_b() {
        let register_bytes = [0x10_u8, 0x17, 0x20, 0x30, 0x31, 0x61, 0x62, 0x65];
        for register_byte in register_bytes {
            let word = decode_bds_semantic(normalized_word(register_byte, 0x01_02_03_04_05_06_07))
                .expect("Tier-B register should decode deterministically");
            match (register_byte, word.semantic) {
                (0x10, BdsSemanticPayload::Register10(report)) => {
                    assert_eq!(report.control_flags, 0x01);
                    let explicit = word
                        .register10_explicit()
                        .expect("BDS 1,0 explicit fields should be available");
                    assert_eq!(explicit.control_flags, 0x01);
                    assert_eq!(explicit.capability_mask_raw, 0x02_03_04_05_06_07);
                }
                (0x17, BdsSemanticPayload::Register17(report)) => {
                    assert_eq!(report.summary_flags, 0x01);
                    let explicit = word
                        .register17_explicit()
                        .expect("BDS 1,7 explicit fields should be available");
                    assert_eq!(explicit.summary_flags, 0x01);
                    assert_eq!(explicit.capability_mask_raw, 0x02_03_04_05_06_07);
                }
                (0x20, BdsSemanticPayload::Register20(report)) => {
                    assert_eq!(report.source_status, 0x07);
                    assert_eq!(report.callsign_chars().len(), 8);
                    let explicit = word
                        .register20_explicit()
                        .expect("BDS 2,0 explicit fields should be available");
                    assert_eq!(explicit.source_status_raw, 0x07);
                    assert_eq!(explicit.identifier_codes_raw.len(), 8);
                }
                (0x30, BdsSemanticPayload::Register30(report)) => {
                    assert_eq!(
                        report.threat_type_indicator & 0x03,
                        report.threat_type_indicator
                    );
                    let explicit = word
                        .register30_explicit()
                        .expect("BDS 3,0 explicit fields should be available");
                    assert!(explicit.ra_terminated_raw <= 1);
                    assert!(explicit.multiple_threat_encounter_raw <= 1);
                }
                (0x31, BdsSemanticPayload::Register31(report)) => {
                    assert!(report.threat_bearing_raw <= 1023);
                    let explicit = word
                        .register31_explicit()
                        .expect("BDS 3,1 explicit fields should be available");
                    assert!(explicit.threat_bearing_raw <= 1023);
                }
                (0x61, BdsSemanticPayload::Register61(report)) => {
                    assert_eq!(report.emergency_state & 0x0F, report.emergency_state);
                    let explicit = word
                        .register61_explicit()
                        .expect("BDS 6,1 explicit fields should be available");
                    assert_eq!(
                        explicit.emergency_state_raw & 0x0F,
                        explicit.emergency_state_raw
                    );
                }
                (0x62, BdsSemanticPayload::Register62(report)) => {
                    assert_eq!(report.mode_flags, 0x01);
                    let explicit = word
                        .register62_explicit()
                        .expect("BDS 6,2 explicit fields should be available");
                    assert_eq!(explicit.mode_flags_raw, 0x01);
                }
                (0x65, BdsSemanticPayload::Register65(report)) => {
                    assert_eq!(report.version & 0x0F, report.version);
                    let explicit = word
                        .register65_explicit()
                        .expect("BDS 6,5 explicit fields should be available");
                    assert_eq!(explicit.version_raw & 0x0F, explicit.version_raw);
                }
                _ => panic!("unexpected semantic payload for register 0x{register_byte:02X}"),
            }
        }
    }

    #[test]
    fn bds_semantic_payload_kind_reports_register_labels() {
        assert_eq!(
            BdsSemanticPayload::Register10(super::decode_register_10(0)).kind(),
            "BDS 1,0"
        );
        assert_eq!(
            BdsSemanticPayload::Register40(super::decode_register_40(0)).kind(),
            "BDS 4,0"
        );
        assert_eq!(
            BdsSemanticPayload::Register65(super::decode_register_65(0)).kind(),
            "BDS 6,5"
        );
    }

    #[test]
    fn bds_semantic_word_summary_and_display_are_human_readable() {
        let payload56 = 0x01_02_03_04_05_06_07;
        let word = decode_bds_semantic(normalized_word(0x10, payload56))
            .expect("BDS 1,0 should decode for summary formatting test");
        let summary = word.summary();
        assert_eq!(word.kind(), "BDS 1,0");
        assert_eq!(summary, "BDS 1,0 reg=1,0 payload56=0x01020304050607");
        assert_eq!(summary, word.to_string());
    }

    #[test]
    fn decode_bds_semantic_rejects_register_byte_mismatch() {
        let err = decode_bds_semantic(BdsNormalizedWord {
            register: BdsRegisterId::from_register_byte(0x44),
            register_byte: 0x45,
            payload56: 0x11,
            carrier: BdsCarrierMetadata::cat062_i380(),
        })
        .expect_err("mismatched normalized register metadata must fail");
        assert_eq!(
            err,
            BdsSemanticDecodeIssue::RegisterByteMismatch {
                register: BdsRegisterId::from_register_byte(0x44),
                register_byte: 0x45,
                raw_payload56: 0x11,
            }
        );
    }

    #[test]
    fn i250_carrier_adapter_decodes_across_supported_categories() {
        let categories = [
            BdsI250CarrierCategory::Cat007,
            BdsI250CarrierCategory::Cat010,
            BdsI250CarrierCategory::Cat020,
            BdsI250CarrierCategory::Cat048,
        ];
        for category in categories {
            let semantic =
                decode_i250_semantic(category, Some(0x00_00_00_00_00_00_00), Some(4), Some(0))
                    .expect("I250 adapter should decode Tier-A register 4,0");
            assert_eq!(semantic.carrier.path, BdsCarrierPath::CommBData);
            assert_eq!(semantic.carrier.category, category.category());
            assert_eq!(semantic.register, BdsRegisterId::from_register_byte(0x40));
            assert_eq!(semantic.register_byte, 0x40);
            assert!(matches!(
                semantic.semantic,
                BdsSemanticPayload::Register40(_)
            ));
        }
    }

    #[test]
    fn i250_category_specific_adapter_wrappers_match_base_adapter() {
        let payload56 = Some(0x00_00_00_00_00_00_00);
        let bds1 = Some(4);
        let bds2 = Some(0);
        let expected_007 =
            decode_i250_semantic(BdsI250CarrierCategory::Cat007, payload56, bds1, bds2);
        assert_eq!(
            decode_cat007_i250_semantic(payload56, bds1, bds2),
            expected_007
        );
        let expected_010 =
            decode_i250_semantic(BdsI250CarrierCategory::Cat010, payload56, bds1, bds2);
        assert_eq!(
            decode_cat010_i250_semantic(payload56, bds1, bds2),
            expected_010
        );
        let expected_020 =
            decode_i250_semantic(BdsI250CarrierCategory::Cat020, payload56, bds1, bds2);
        assert_eq!(
            decode_cat020_i250_semantic(payload56, bds1, bds2),
            expected_020
        );
        let expected_048 =
            decode_i250_semantic(BdsI250CarrierCategory::Cat048, payload56, bds1, bds2);
        assert_eq!(
            decode_cat048_i250_semantic(payload56, bds1, bds2),
            expected_048
        );
    }

    #[test]
    fn i250_and_i380_adapters_share_unsupported_register_fallback_semantics() {
        let i250_err = decode_cat048_i250_semantic(Some(0x12_34_56_78_9A_BC_DE), Some(6), Some(3))
            .expect_err("6,3 is unsupported and must fallback deterministically");
        let i380_err = decode_cat062_i380_semantic(Some(0x12_34_56_78_9A_BC_DE_63), None)
            .expect_err("0x63 register byte is unsupported and must fallback deterministically");
        assert_eq!(
            i250_err,
            BdsCarrierDecodeIssue::Normalize(BdsDecodeIssue::UnsupportedRegister {
                register: BdsRegisterId::from_register_byte(0x63),
                raw_payload56: 0x12_34_56_78_9A_BC_DE,
            })
        );
        assert_eq!(i250_err, i380_err);
    }

    #[test]
    fn i250_and_i380_adapters_share_unknown_address_fallback_semantics() {
        let i250_err = decode_cat048_i250_semantic(None, None, None)
            .expect_err("missing I250 payload/address must fallback as unknown-address");
        let i380_err = decode_cat062_i380_semantic(None, None)
            .expect_err("missing I380 word must fallback as unknown-address");
        assert_eq!(
            i250_err,
            BdsCarrierDecodeIssue::Normalize(BdsDecodeIssue::UnknownAddress {
                raw_payload56: None,
            })
        );
        assert_eq!(i250_err, i380_err);
    }

    #[test]
    fn i250_and_i380_adapters_share_decoder_unavailable_semantics_for_tier_b_registers() {
        let payload56 = 0x00_11_22_33_44_55_66;
        let i250 = decode_cat048_i250_semantic(Some(payload56), Some(1), Some(0))
            .expect("register 1,0 should decode via I250 path");
        let i380 = decode_cat062_i380_semantic(Some(0x00_11_22_33_44_55_66_10), None)
            .expect("register 1,0 should decode via I380 path");
        assert_eq!(
            i250.semantic,
            BdsSemanticPayload::Register10(super::decode_register_10(payload56))
        );
        assert_eq!(i250.semantic, i380.semantic);
    }

    #[test]
    fn i250_generated_typed_surface_extension_bds_convenience_decodes_semantic_word() {
        let elem = rusterix_generated::typed::cat048::cat::v1_32::I250ElemRef::new(&[
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40,
        ]);
        let semantic = elem
            .bds()
            .expect("typed I250 element extension should decode semantic payload");
        assert_eq!(semantic.register, BdsRegisterId::from_register_byte(0x40));
        assert!(matches!(
            semantic.semantic,
            BdsSemanticPayload::Register40(_)
        ));
    }

    #[test]
    fn cat062_i380_generated_typed_surface_extension_supports_bds_convenience() {
        let raw: [u8; 0] = [];
        let explicit = Some(BdsRegisterId::from_register_byte(0x40));
        let i380 = rusterix_generated::typed::cat062::cat::v1_21::I380Ref::new(&raw);
        let _ = i380.bds();
        assert!(matches!(
            i380.bds_with_explicit(explicit),
            Err(BdsCarrierDecodeIssue::Normalize(
                BdsDecodeIssue::MalformedWord {
                    reason: BdsMalformedWordReason::MissingPayload,
                    raw_payload56: None,
                }
            ))
        ));
    }

    #[test]
    fn cat062_i380_generated_typed_surface_extension_covers_all_supported_editions() {
        fn assert_extension_parity<T: Cat062I380BdsSemanticExt + Copy>(
            value: T,
            explicit: Option<BdsRegisterId>,
        ) {
            let _ = value.bds();
            let _ = value.bds_with_explicit(explicit);
        }

        let raw: [u8; 0] = [];
        let explicit = Some(BdsRegisterId::from_register_byte(0x40));
        assert_extension_parity(
            rusterix_generated::typed::cat062::cat::v1_16::I380Ref::new(&raw),
            explicit,
        );
        assert_extension_parity(
            rusterix_generated::typed::cat062::cat::v1_17::I380Ref::new(&raw),
            explicit,
        );
        assert_extension_parity(
            rusterix_generated::typed::cat062::cat::v1_18::I380Ref::new(&raw),
            explicit,
        );
        assert_extension_parity(
            rusterix_generated::typed::cat062::cat::v1_19::I380Ref::new(&raw),
            explicit,
        );
        assert_extension_parity(
            rusterix_generated::typed::cat062::cat::v1_20::I380Ref::new(&raw),
            explicit,
        );
        assert_extension_parity(
            rusterix_generated::typed::cat062::cat::v1_21::I380Ref::new(&raw),
            explicit,
        );
    }

    #[test]
    fn bds_public_semantic_paths_do_not_panic_on_malformed_inputs() {
        let outcomes = [
            std::panic::catch_unwind(|| decode_cat048_i250_semantic(None, Some(4), Some(0))),
            std::panic::catch_unwind(|| {
                decode_cat048_i250_semantic(Some(1_u64 << 56), Some(4), Some(0))
            }),
            std::panic::catch_unwind(|| decode_cat062_i380_semantic(None, None)),
            std::panic::catch_unwind(|| {
                decode_cat062_i380_semantic(None, Some(BdsRegisterId::from_register_byte(0x40)))
            }),
            std::panic::catch_unwind(|| {
                decode_cat062_i380_semantic(Some(0x00_00_00_00_00_00_00_FF), None)
            }),
        ];

        for (idx, outcome) in outcomes.into_iter().enumerate() {
            assert!(outcome.is_ok(), "malformed case {idx} should not panic");
        }
    }
}
