use std::fmt::{self, Write as _};

use crate::FieldValue;
use rusterix_runtime::bds::{
    Bds10ExplicitFields, Bds17ExplicitFields, Bds20ExplicitFields, Bds30ExplicitFields,
    Bds31ExplicitFields, Bds40ExplicitFields, Bds44ExplicitFields, Bds44FomSource,
    Bds45ExplicitFields, Bds50ExplicitFields, Bds60ExplicitFields, Bds61ExplicitFields,
    Bds62ExplicitFields, Bds65ExplicitFields, BdsCarrierPath, BdsSemanticPayload, BdsSeverity,
    BdsTargetAltitudeSource,
};
use serde_json::Value;

fn render_field_value(value: &FieldValue) -> String {
    match value {
        FieldValue::Bool(v) => v.to_string(),
        FieldValue::Int(v) => v.to_string(),
        FieldValue::Float(v) => format!("{v}"),
        FieldValue::Hex(v) => format!("0x{v}"),
        FieldValue::Icao6String(v) => v.clone(),
        FieldValue::OctalString(v) => format!("0o{v}"),
        FieldValue::RawBits(bytes) => {
            let mut s = String::from("0x");
            for b in bytes {
                let _ = write!(s, "{b:02X}");
            }
            s
        }
        FieldValue::BdsSemantic(v) => v.to_string(),
    }
}

pub(super) fn render_text_field(
    out: &mut dyn fmt::Write,
    field: &str,
    value: &FieldValue,
) -> fmt::Result {
    match value {
        FieldValue::BdsSemantic(word) => {
            if let Some(explicit) = word.register10_explicit() {
                writeln!(out, "    {field}: {}", word.kind())?;
                write_bds10_explicit_text(out, explicit, word.register_byte)?;
            } else if let Some(explicit) = word.register17_explicit() {
                writeln!(out, "    {field}: {}", word.kind())?;
                write_bds17_explicit_text(out, explicit, word.register_byte)?;
            } else if let Some(explicit) = word.register20_explicit() {
                writeln!(out, "    {field}: {}", word.kind())?;
                write_bds20_explicit_text(out, explicit, word.register_byte)?;
            } else if let Some(explicit) = word.register30_explicit() {
                writeln!(out, "    {field}: {}", word.kind())?;
                write_bds30_explicit_text(out, explicit, word.register_byte)?;
            } else if let Some(explicit) = word.register31_explicit() {
                writeln!(out, "    {field}: {}", word.kind())?;
                write_bds31_explicit_text(out, explicit, word.register_byte)?;
            } else if let Some(explicit) = word.register40_explicit() {
                writeln!(out, "    {field}: {}", word.kind())?;
                write_bds40_explicit_text(out, explicit, word.register_byte)?;
            } else if let Some(explicit) = word.register44_explicit() {
                writeln!(out, "    {field}: {}", word.kind())?;
                write_bds44_explicit_text(out, explicit, word.register_byte)?;
            } else if let Some(explicit) = word.register45_explicit() {
                writeln!(out, "    {field}: {}", word.kind())?;
                write_bds45_explicit_text(out, explicit, word.register_byte)?;
            } else if let Some(explicit) = word.register50_explicit() {
                writeln!(out, "    {field}: {}", word.kind())?;
                write_bds50_explicit_text(out, explicit, word.register_byte)?;
            } else if let Some(explicit) = word.register60_explicit() {
                writeln!(out, "    {field}: {}", word.kind())?;
                write_bds60_explicit_text(out, explicit, word.register_byte)?;
            } else if let Some(explicit) = word.register61_explicit() {
                writeln!(out, "    {field}: {}", word.kind())?;
                write_bds61_explicit_text(out, explicit, word.register_byte)?;
            } else if let Some(explicit) = word.register62_explicit() {
                writeln!(out, "    {field}: {}", word.kind())?;
                write_bds62_explicit_text(out, explicit, word.register_byte)?;
            } else if let Some(explicit) = word.register65_explicit() {
                writeln!(out, "    {field}: {}", word.kind())?;
                write_bds65_explicit_text(out, explicit, word.register_byte)?;
            } else {
                writeln!(out, "    {field}: {}", word.summary())?;
            }
            Ok(())
        }
        _ => writeln!(out, "    {field}: {}", render_field_value(value)),
    }
}

fn write_bds10_explicit_text(
    out: &mut dyn fmt::Write,
    explicit: Bds10ExplicitFields,
    register_byte: u8,
) -> fmt::Result {
    writeln!(
        out,
        "      CONTROL_FLAGS (Control Flags): {}",
        explicit.control_flags
    )?;
    writeln!(
        out,
        "      CAPABILITY_MASK (Capability Mask): 0x{:012X}",
        explicit.capability_mask_raw
    )?;
    writeln!(out, "      BDS (BDS register): {register_byte:02X}")?;
    Ok(())
}

fn write_bds17_explicit_text(
    out: &mut dyn fmt::Write,
    explicit: Bds17ExplicitFields,
    register_byte: u8,
) -> fmt::Result {
    writeln!(
        out,
        "      SUMMARY_FLAGS (Summary Flags): {}",
        explicit.summary_flags
    )?;
    writeln!(
        out,
        "      CAPABILITY_MASK (Capability Mask): 0x{:012X}",
        explicit.capability_mask_raw
    )?;
    writeln!(out, "      BDS (BDS register): {register_byte:02X}")?;
    Ok(())
}

fn write_bds20_explicit_text(
    out: &mut dyn fmt::Write,
    explicit: Bds20ExplicitFields,
    register_byte: u8,
) -> fmt::Result {
    let callsign = explicit.callsign_chars();
    for (idx, code) in explicit.identifier_codes_raw.iter().enumerate() {
        let char_no = idx + 1;
        writeln!(
            out,
            "      ID{char_no}_CODE (Identifier character {char_no} code): {code}"
        )?;
        writeln!(
            out,
            "      ID{char_no}_CHAR (Identifier character {char_no}): {}",
            callsign[idx]
        )?;
    }
    writeln!(
        out,
        "      SOURCE_STATUS (Source Status): {}",
        explicit.source_status_raw
    )?;
    writeln!(out, "      BDS (BDS register): {register_byte:02X}")?;
    Ok(())
}

fn write_bds30_explicit_text(
    out: &mut dyn fmt::Write,
    explicit: Bds30ExplicitFields,
    register_byte: u8,
) -> fmt::Result {
    writeln!(
        out,
        "      ARA (Active Resolution Advisories): {}",
        explicit.active_resolution_advisories_raw
    )?;
    writeln!(
        out,
        "      RAC (RA Complement Record): {}",
        explicit.rac_record_raw
    )?;
    writeln!(
        out,
        "      RAT (RA Terminated): {}",
        explicit.ra_terminated_raw
    )?;
    writeln!(
        out,
        "      MTE (Multiple Threat Encounter): {}",
        explicit.multiple_threat_encounter_raw
    )?;
    writeln!(
        out,
        "      TTI (Threat Type Indicator): {}",
        explicit.threat_type_indicator_raw
    )?;
    writeln!(
        out,
        "      TID (Threat Identity Data): 0x{:09X}",
        explicit.threat_identity_data_raw
    )?;
    writeln!(out, "      BDS (BDS register): {register_byte:02X}")?;
    Ok(())
}

fn write_bds31_explicit_text(
    out: &mut dyn fmt::Write,
    explicit: Bds31ExplicitFields,
    register_byte: u8,
) -> fmt::Result {
    writeln!(
        out,
        "      THREAT_TYPE (Threat Type): {}",
        explicit.threat_type_raw
    )?;
    writeln!(
        out,
        "      THREAT_IDENTITY_DATA (Threat Identity Data): {}",
        explicit.threat_identity_data_raw
    )?;
    writeln!(
        out,
        "      THREAT_ALTITUDE_RAW (Threat Altitude Raw): {}",
        explicit.threat_altitude_raw
    )?;
    writeln!(
        out,
        "      THREAT_ALTITUDE_FT (Threat Altitude): {}",
        explicit.threat_altitude_feet()
    )?;
    writeln!(
        out,
        "      THREAT_RANGE_RAW (Threat Range Raw): {}",
        explicit.threat_range_raw
    )?;
    writeln!(
        out,
        "      THREAT_BEARING_RAW (Threat Bearing Raw): {}",
        explicit.threat_bearing_raw
    )?;
    writeln!(out, "      BDS (BDS register): {register_byte:02X}")?;
    Ok(())
}

fn write_bds40_explicit_text(
    out: &mut dyn fmt::Write,
    explicit: Bds40ExplicitFields,
    register_byte: u8,
) -> fmt::Result {
    writeln!(
        out,
        "      MCP_ALT_STATUS (MCP Altitude Status): {}",
        explicit.mcp_alt_status
    )?;
    writeln!(
        out,
        "      MCP_ALT (MCP/FCU Selected Altitude): {:.1}",
        explicit.mcp_altitude_ft()
    )?;
    writeln!(
        out,
        "      FMS_ALT_STATUS (FMS Altitude Status): {}",
        explicit.fms_alt_status
    )?;
    writeln!(
        out,
        "      FMS_ALT (FMS Selected Altitude): {:.1}",
        explicit.fms_altitude_ft()
    )?;
    writeln!(
        out,
        "      BP_STATUS (Barometric Pressure Status): {}",
        explicit.bp_status
    )?;
    writeln!(
        out,
        "      BP (Barometric Pressure): {:.1}",
        explicit.barometric_pressure_hpa()
    )?;
    writeln!(out, "      RESERVED_1 (Reserved 1): {}", explicit.reserved1)?;
    writeln!(
        out,
        "      MODE_STATUS (Status of MCP/FCU Mode Bits): {}",
        explicit.mode_status
    )?;
    writeln!(
        out,
        "      VNAV (VNAV Mode): {} {}",
        explicit.vnav,
        bds40_mode_bit_meaning(explicit.vnav)
    )?;
    writeln!(
        out,
        "      ALT_HOLD (ALT HOLD Mode): {} {}",
        explicit.altitude_hold,
        bds40_mode_bit_meaning(explicit.altitude_hold)
    )?;
    writeln!(
        out,
        "      APP (APPROACH Mode): {} {}",
        explicit.approach,
        bds40_mode_bit_meaning(explicit.approach)
    )?;
    writeln!(out, "      RESERVED_2 (Reserved 2): {}", explicit.reserved2)?;
    writeln!(
        out,
        "      TARGET_ALT_STATUS (Status of Target ALT source bits): {} {}",
        explicit.target_alt_status,
        bds40_target_alt_status_meaning(explicit.target_alt_status)
    )?;
    writeln!(
        out,
        "      TARGET_ALT_SOURCE (Target ALT source): {} {}",
        explicit.target_alt_source,
        bds40_target_alt_source_meaning(explicit.target_alt_source)
    )?;
    writeln!(out, "      BDS (BDS register): {register_byte:02X}")?;
    Ok(())
}

fn write_bds61_explicit_text(
    out: &mut dyn fmt::Write,
    explicit: Bds61ExplicitFields,
    register_byte: u8,
) -> fmt::Result {
    writeln!(
        out,
        "      EMERGENCY_STATE (Emergency State): {}",
        explicit.emergency_state_raw
    )?;
    writeln!(
        out,
        "      PRIORITY_STATUS (Priority Status): {}",
        explicit.priority_status_raw
    )?;
    writeln!(
        out,
        "      STATUS_FLAGS (Status Flags): {}",
        explicit.status_flags_raw
    )?;
    writeln!(
        out,
        "      EXTENSION_BITS (Extension Bits): 0x{:010X}",
        explicit.extension_bits_raw
    )?;
    writeln!(out, "      BDS (BDS register): {register_byte:02X}")?;
    Ok(())
}

fn write_bds62_explicit_text(
    out: &mut dyn fmt::Write,
    explicit: Bds62ExplicitFields,
    register_byte: u8,
) -> fmt::Result {
    writeln!(
        out,
        "      MODE_FLAGS (Mode Flags): {}",
        explicit.mode_flags_raw
    )?;
    writeln!(
        out,
        "      SELECTED_ALTITUDE (Selected Altitude Raw): {}",
        explicit.selected_altitude_raw
    )?;
    writeln!(
        out,
        "      SELECTED_HEADING (Selected Heading Raw): {}",
        explicit.selected_heading_raw
    )?;
    writeln!(
        out,
        "      AUTOPILOT_STATUS_BITS (Autopilot Status Bits): 0x{:04X}",
        explicit.autopilot_status_bits_raw
    )?;
    writeln!(
        out,
        "      TRAILING_STATUS_BITS (Trailing Status Bits): 0x{:04X}",
        explicit.trailing_status_bits_raw
    )?;
    writeln!(out, "      BDS (BDS register): {register_byte:02X}")?;
    Ok(())
}

fn write_bds65_explicit_text(
    out: &mut dyn fmt::Write,
    explicit: Bds65ExplicitFields,
    register_byte: u8,
) -> fmt::Result {
    writeln!(
        out,
        "      CAPABILITY_FLAGS (Capability Flags): 0x{:04X}",
        explicit.capability_flags_raw
    )?;
    writeln!(out, "      VERSION (Version): {}", explicit.version_raw)?;
    writeln!(out, "      NACP (NACP): {}", explicit.nacp_raw)?;
    writeln!(out, "      SIL (SIL): {}", explicit.sil_raw)?;
    writeln!(
        out,
        "      OPERATIONAL_STATUS_BITS (Operational Status Bits): 0x{:08X}",
        explicit.operational_status_bits_raw
    )?;
    writeln!(out, "      BDS (BDS register): {register_byte:02X}")?;
    Ok(())
}

fn bds40_mode_bit_meaning(value: u8) -> &'static str {
    if value == 0 { "Not active" } else { "Active" }
}

fn bds40_target_alt_status_meaning(value: u8) -> &'static str {
    if value == 0 {
        "No source information provided"
    } else {
        "Source information deliberately provided"
    }
}

fn bds40_target_alt_source_meaning(value: u8) -> &'static str {
    match value {
        0 => "Unknown",
        1 => "Aircraft Altitude",
        2 => "FCU/MCP selected altitude",
        _ => "FMS selected altitude",
    }
}

fn write_bds44_explicit_text(
    out: &mut dyn fmt::Write,
    explicit: Bds44ExplicitFields,
    register_byte: u8,
) -> fmt::Result {
    writeln!(
        out,
        "      FOM_SOURCE (Figure of Merit): {} {}",
        explicit.fom_source_raw,
        bds44_fom_source_meaning(explicit.fom_source())
    )?;
    writeln!(
        out,
        "      STATUS_WIND (Status Wind speed and Direction): {} {}",
        explicit.status_wind,
        bds_validity_meaning(explicit.status_wind)
    )?;
    writeln!(
        out,
        "      WIND_SPEED (Wind speed): {}",
        explicit.wind_speed_raw
    )?;
    writeln!(
        out,
        "      WIND_DIRECTION (Wind direction (True)): {}",
        explicit.wind_direction_degrees()
    )?;
    writeln!(
        out,
        "      STATUS_STATIC_AIR_TEMPERATURE (Status Static Air Temperature): {} {}",
        explicit.status_static_air_temperature,
        bds_validity_meaning(explicit.status_static_air_temperature)
    )?;
    writeln!(
        out,
        "      STATIC_AIR_TEMPERATURE (Static Air Temperature): {}",
        explicit.static_air_temperature_celsius()
    )?;
    writeln!(
        out,
        "      STATUS_AVERAGE_STATIC_PRESSURE (Average Static Pressure Status): {} {}",
        explicit.status_average_static_pressure,
        bds_validity_meaning(explicit.status_average_static_pressure)
    )?;
    writeln!(
        out,
        "      AVERAGE_STATIC_PRESSURE (Average Static Pressure): {}",
        explicit.average_static_pressure_raw_hpa
    )?;
    writeln!(
        out,
        "      STATUS_TURBULENCE (Status Turbulence): {} {}",
        explicit.status_turbulence,
        bds_validity_meaning(explicit.status_turbulence)
    )?;
    writeln!(
        out,
        "      TURBULENCE (Turbulence): {} {}",
        explicit.turbulence_raw,
        bds_severity_meaning(explicit.turbulence())
    )?;
    writeln!(
        out,
        "      STATUS_HUMIDITY (Status Humidity): {} {}",
        explicit.status_humidity,
        bds_validity_meaning(explicit.status_humidity)
    )?;
    writeln!(
        out,
        "      HUMIDITY (Humidity): {}",
        explicit.humidity_percent()
    )?;
    writeln!(out, "      BDS (BDS register): {register_byte:02X}")?;
    Ok(())
}

fn write_bds45_explicit_text(
    out: &mut dyn fmt::Write,
    explicit: Bds45ExplicitFields,
    register_byte: u8,
) -> fmt::Result {
    writeln!(
        out,
        "      STATUS_TURBULENCE (Status Turbulence): {} {}",
        explicit.status_turbulence,
        bds_validity_meaning(explicit.status_turbulence)
    )?;
    writeln!(
        out,
        "      TURBULENCE (Turbulence): {} {}",
        explicit.turbulence_raw,
        bds_severity_meaning(explicit.turbulence())
    )?;
    writeln!(
        out,
        "      STATUS_WIND_SHEAR (Status Wind Shear): {} {}",
        explicit.status_wind_shear,
        bds_validity_meaning(explicit.status_wind_shear)
    )?;
    writeln!(
        out,
        "      WIND_SHEAR (Wind Shear): {} {}",
        explicit.wind_shear_raw,
        bds_severity_meaning(explicit.wind_shear())
    )?;
    writeln!(
        out,
        "      STATUS_MICROBURST (Status Microburst): {} {}",
        explicit.status_microburst,
        bds_validity_meaning(explicit.status_microburst)
    )?;
    writeln!(
        out,
        "      MICROBURST (Microburst): {} {}",
        explicit.microburst_raw,
        bds_severity_meaning(explicit.microburst())
    )?;
    writeln!(
        out,
        "      STATUS_ICING (Status Icing): {} {}",
        explicit.status_icing,
        bds_validity_meaning(explicit.status_icing)
    )?;
    writeln!(
        out,
        "      ICING (Icing): {} {}",
        explicit.icing_raw,
        bds_severity_meaning(explicit.icing())
    )?;
    writeln!(
        out,
        "      STATUS_WAKE_VORTEX (Status Wake Vortex): {} {}",
        explicit.status_wake_vortex,
        bds_validity_meaning(explicit.status_wake_vortex)
    )?;
    writeln!(
        out,
        "      WAKE_VORTEX (Wake Vortex): {} {}",
        explicit.wake_vortex_raw,
        bds_severity_meaning(explicit.wake_vortex())
    )?;
    writeln!(
        out,
        "      STATUS_STATIC_AIR_TEMPERATURE (Status Static Air Temperature): {} {}",
        explicit.status_static_air_temperature,
        bds_validity_meaning(explicit.status_static_air_temperature)
    )?;
    writeln!(
        out,
        "      STATIC_AIR_TEMPERATURE (Static Air Temperature): {}",
        explicit.static_air_temperature_celsius()
    )?;
    writeln!(
        out,
        "      STATUS_AVERAGE_STATIC_PRESSURE (Average Static Pressure Status): {} {}",
        explicit.status_average_static_pressure,
        bds_validity_meaning(explicit.status_average_static_pressure)
    )?;
    writeln!(
        out,
        "      AVERAGE_STATIC_PRESSURE (Average Static Pressure): {}",
        explicit.average_static_pressure_raw_hpa
    )?;
    writeln!(
        out,
        "      STATUS_RADIO_HEIGHT (Status Radio Height): {} {}",
        explicit.status_radio_height,
        bds_validity_meaning(explicit.status_radio_height)
    )?;
    writeln!(
        out,
        "      RADIO_HEIGHT (Radio Height): {}",
        explicit.radio_height_ft()
    )?;
    writeln!(out, "      RESERVED (Reserved): {}", explicit.reserved)?;
    writeln!(out, "      BDS (BDS register): {register_byte:02X}")?;
    Ok(())
}

fn write_bds50_explicit_text(
    out: &mut dyn fmt::Write,
    explicit: Bds50ExplicitFields,
    register_byte: u8,
) -> fmt::Result {
    writeln!(
        out,
        "      RA_STATUS (Roll Angle Status): {} {}",
        explicit.roll_angle_status,
        bds_validity_meaning(explicit.roll_angle_status)
    )?;
    writeln!(
        out,
        "      RA (Roll Angle): {}",
        explicit.roll_angle_degrees()
    )?;
    writeln!(
        out,
        "      TTA_STATUS (True Track Angle Status): {} {}",
        explicit.true_track_angle_status,
        bds_validity_meaning(explicit.true_track_angle_status)
    )?;
    writeln!(
        out,
        "      TTA (True Track Angle): {}",
        explicit.true_track_angle_degrees()
    )?;
    writeln!(
        out,
        "      GS_STATUS (Ground Speed Status): {} {}",
        explicit.ground_speed_status,
        bds_validity_meaning(explicit.ground_speed_status)
    )?;
    writeln!(
        out,
        "      GS (Ground Speed): {}",
        explicit.ground_speed_kt()
    )?;
    writeln!(
        out,
        "      TAR_STATUS (Track Angle Rate Status): {} {}",
        explicit.track_angle_rate_status,
        bds_validity_meaning(explicit.track_angle_rate_status)
    )?;
    writeln!(
        out,
        "      TAR (Track Angle Rate): {}",
        explicit.track_angle_rate_degrees_per_second()
    )?;
    writeln!(
        out,
        "      TAS_STATUS (True Airspeed Status): {} {}",
        explicit.true_airspeed_status,
        bds_validity_meaning(explicit.true_airspeed_status)
    )?;
    writeln!(
        out,
        "      TAS (True Airspeed): {}",
        explicit.true_airspeed_kt()
    )?;
    writeln!(out, "      BDS (BDS register): {register_byte:02X}")?;
    Ok(())
}

fn write_bds60_explicit_text(
    out: &mut dyn fmt::Write,
    explicit: Bds60ExplicitFields,
    register_byte: u8,
) -> fmt::Result {
    writeln!(
        out,
        "      HDG_STATUS (Heading Status): {} {}",
        explicit.heading_status,
        bds_validity_meaning(explicit.heading_status)
    )?;
    writeln!(
        out,
        "      HDG (Magnetic Heading): {}",
        explicit.magnetic_heading_degrees()
    )?;
    writeln!(
        out,
        "      IAS_STAT (Indicated Airspeed Status): {} {}",
        explicit.ias_status,
        bds_validity_meaning(explicit.ias_status)
    )?;
    writeln!(out, "      IAS (Indicated Airspeed): {}", explicit.ias_raw)?;
    writeln!(
        out,
        "      MACH_STATUS (Mach Speed Status): {} {}",
        explicit.mach_status,
        bds_validity_meaning(explicit.mach_status)
    )?;
    writeln!(out, "      MACH (Mach Speed): {}", explicit.mach())?;
    writeln!(
        out,
        "      BAR_STATUS (Barometric Altitude Rate Status): {} {}",
        explicit.barometric_rate_status,
        bds_validity_meaning(explicit.barometric_rate_status)
    )?;
    writeln!(
        out,
        "      BAR (Barometric Altitude Rate): {}",
        explicit.barometric_altitude_rate_ft_min()
    )?;
    writeln!(
        out,
        "      IVV_STATUS (Inertial Vertical Velocity Status): {} {}",
        explicit.ivv_status,
        bds_validity_meaning(explicit.ivv_status)
    )?;
    writeln!(
        out,
        "      IVV (Inertial Vertical Velocity): {}",
        explicit.inertial_vertical_velocity_ft_min()
    )?;
    writeln!(out, "      BDS (BDS register): {register_byte:02X}")?;
    Ok(())
}

fn bds_validity_meaning(value: u8) -> &'static str {
    if value == 0 { "Invalid" } else { "Valid" }
}

fn bds_severity_meaning(level: BdsSeverity) -> &'static str {
    match level {
        BdsSeverity::Nil => "NIL",
        BdsSeverity::Light => "Light",
        BdsSeverity::Moderate => "Moderate",
        BdsSeverity::Severe => "Severe",
    }
}

fn bds44_fom_source_meaning(source: Bds44FomSource) -> String {
    match source {
        Bds44FomSource::Invalid => "Invalid".to_owned(),
        Bds44FomSource::Ins => "INS".to_owned(),
        Bds44FomSource::Gnss => "GNSS".to_owned(),
        Bds44FomSource::DmeDme => "DME/DME".to_owned(),
        Bds44FomSource::VorDme => "VOR/DME".to_owned(),
        Bds44FomSource::Reserved(v) => format!("Reserved ({v})"),
    }
}

pub(super) fn field_value_to_json(value: &FieldValue) -> Value {
    match value {
        FieldValue::Bool(v) => Value::Bool(*v),
        FieldValue::Int(v) => Value::from(*v),
        FieldValue::Float(v) => serde_json::Number::from_f64(*v)
            .map(Value::Number)
            .unwrap_or_else(|| Value::String(v.to_string())),
        FieldValue::Hex(v) => Value::String(format!("0x{v}")),
        FieldValue::Icao6String(v) => Value::String(v.clone()),
        FieldValue::OctalString(v) => Value::String(format!("0o{v}")),
        FieldValue::RawBits(bytes) => {
            let mut s = String::from("0x");
            for b in bytes {
                let _ = write!(s, "{b:02X}");
            }
            Value::String(s)
        }
        FieldValue::BdsSemantic(v) => bds_semantic_to_json(v),
    }
}

fn bds_semantic_to_json(word: &rusterix_runtime::bds::BdsSemanticWord) -> Value {
    let semantic = bds_payload_to_json(word);
    let has_explicit_fields = semantic
        .get("explicit_fields")
        .is_some_and(serde_json::Value::is_object);

    let mut root = serde_json::json!({
        "kind": word.kind(),
        "register": {
            "major": word.register.major(),
            "minor": word.register.minor(),
            "byte": word.register_byte,
            "display": word.register.to_string(),
        },
        "carrier": {
            "category": word.carrier.category,
            "path": bds_carrier_path_token(word.carrier.path),
        },
        "payload56_hex": format!("0x{:014X}", word.payload56),
        "semantic": semantic,
    });

    if !has_explicit_fields {
        root["summary"] = Value::String(word.summary());
    }

    root
}

fn bds_carrier_path_token(path: BdsCarrierPath) -> &'static str {
    match path {
        BdsCarrierPath::CommBData => "comm_b_data",
        BdsCarrierPath::Cat062I380 => "cat062_i380",
    }
}

fn bds_payload_to_json(word: &rusterix_runtime::bds::BdsSemanticWord) -> Value {
    match &word.semantic {
        BdsSemanticPayload::Register10(report) => serde_json::json!({
            "register": "1,0",
            "control_flags": report.control_flags,
            "capability_mask_hex": format!("0x{:012X}", report.capability_mask),
            "explicit_fields": word.register10_explicit().map(|explicit| serde_json::json!({
                "CONTROL_FLAGS": {"value": explicit.control_flags, "description": "Control Flags"},
                "CAPABILITY_MASK": {"value": format!("0x{:012X}", explicit.capability_mask_raw), "description": "Capability Mask"},
                "BDS": {"value": format!("{:02X}", word.register_byte), "description": "BDS register"},
            })),
        }),
        BdsSemanticPayload::Register17(report) => serde_json::json!({
            "register": "1,7",
            "summary_flags": report.summary_flags,
            "capability_mask_hex": format!("0x{:012X}", report.capability_mask),
            "explicit_fields": word.register17_explicit().map(|explicit| serde_json::json!({
                "SUMMARY_FLAGS": {"value": explicit.summary_flags, "description": "Summary Flags"},
                "CAPABILITY_MASK": {"value": format!("0x{:012X}", explicit.capability_mask_raw), "description": "Capability Mask"},
                "BDS": {"value": format!("{:02X}", word.register_byte), "description": "BDS register"},
            })),
        }),
        BdsSemanticPayload::Register20(report) => serde_json::json!({
            "register": "2,0",
            "identifier_codes": report.identifier_codes,
            "callsign": report.callsign_chars().iter().collect::<String>(),
            "source_status": report.source_status,
            "explicit_fields": word.register20_explicit().map(|explicit| serde_json::json!({
                "ID1_CODE": {"value": explicit.identifier_codes_raw[0], "description": "Identifier character 1 code"},
                "ID1_CHAR": {"value": explicit.callsign_chars()[0].to_string(), "description": "Identifier character 1"},
                "ID2_CODE": {"value": explicit.identifier_codes_raw[1], "description": "Identifier character 2 code"},
                "ID2_CHAR": {"value": explicit.callsign_chars()[1].to_string(), "description": "Identifier character 2"},
                "ID3_CODE": {"value": explicit.identifier_codes_raw[2], "description": "Identifier character 3 code"},
                "ID3_CHAR": {"value": explicit.callsign_chars()[2].to_string(), "description": "Identifier character 3"},
                "ID4_CODE": {"value": explicit.identifier_codes_raw[3], "description": "Identifier character 4 code"},
                "ID4_CHAR": {"value": explicit.callsign_chars()[3].to_string(), "description": "Identifier character 4"},
                "ID5_CODE": {"value": explicit.identifier_codes_raw[4], "description": "Identifier character 5 code"},
                "ID5_CHAR": {"value": explicit.callsign_chars()[4].to_string(), "description": "Identifier character 5"},
                "ID6_CODE": {"value": explicit.identifier_codes_raw[5], "description": "Identifier character 6 code"},
                "ID6_CHAR": {"value": explicit.callsign_chars()[5].to_string(), "description": "Identifier character 6"},
                "ID7_CODE": {"value": explicit.identifier_codes_raw[6], "description": "Identifier character 7 code"},
                "ID7_CHAR": {"value": explicit.callsign_chars()[6].to_string(), "description": "Identifier character 7"},
                "ID8_CODE": {"value": explicit.identifier_codes_raw[7], "description": "Identifier character 8 code"},
                "ID8_CHAR": {"value": explicit.callsign_chars()[7].to_string(), "description": "Identifier character 8"},
                "SOURCE_STATUS": {"value": explicit.source_status_raw, "description": "Source Status"},
                "BDS": {"value": format!("{:02X}", word.register_byte), "description": "BDS register"},
            })),
        }),
        BdsSemanticPayload::Register30(report) => serde_json::json!({
            "register": "3,0",
            "active_resolution_advisories": report.active_resolution_advisories,
            "rac_record": report.rac_record,
            "ra_terminated": report.ra_terminated,
            "multiple_threat_encounter": report.multiple_threat_encounter,
            "threat_type_indicator": report.threat_type_indicator,
            "threat_identity_data_hex": format!("0x{:09X}", report.threat_identity_data),
            "explicit_fields": word.register30_explicit().map(|explicit| serde_json::json!({
                "ARA": {"value": explicit.active_resolution_advisories_raw, "description": "Active Resolution Advisories"},
                "RAC": {"value": explicit.rac_record_raw, "description": "RA Complement Record"},
                "RAT": {"value": explicit.ra_terminated_raw, "description": "RA Terminated"},
                "MTE": {"value": explicit.multiple_threat_encounter_raw, "description": "Multiple Threat Encounter"},
                "TTI": {"value": explicit.threat_type_indicator_raw, "description": "Threat Type Indicator"},
                "TID": {"value": format!("0x{:09X}", explicit.threat_identity_data_raw), "description": "Threat Identity Data"},
                "BDS": {"value": format!("{:02X}", word.register_byte), "description": "BDS register"},
            })),
        }),
        BdsSemanticPayload::Register31(report) => serde_json::json!({
            "register": "3,1",
            "threat_type": report.threat_type,
            "threat_identity_data": report.threat_identity_data,
            "threat_altitude_raw": report.threat_altitude_raw,
            "threat_altitude_feet": report.threat_altitude_feet(),
            "threat_range_raw": report.threat_range_raw,
            "threat_bearing_raw": report.threat_bearing_raw,
            "explicit_fields": word.register31_explicit().map(|explicit| serde_json::json!({
                "THREAT_TYPE": {"value": explicit.threat_type_raw, "description": "Threat Type"},
                "THREAT_IDENTITY_DATA": {"value": explicit.threat_identity_data_raw, "description": "Threat Identity Data"},
                "THREAT_ALTITUDE_RAW": {"value": explicit.threat_altitude_raw, "description": "Threat Altitude Raw"},
                "THREAT_ALTITUDE_FT": {"value": explicit.threat_altitude_feet(), "description": "Threat Altitude"},
                "THREAT_RANGE_RAW": {"value": explicit.threat_range_raw, "description": "Threat Range Raw"},
                "THREAT_BEARING_RAW": {"value": explicit.threat_bearing_raw, "description": "Threat Bearing Raw"},
                "BDS": {"value": format!("{:02X}", word.register_byte), "description": "BDS register"},
            })),
        }),
        BdsSemanticPayload::Register40(report) => {
            let explicit = word.register40_explicit();
            serde_json::json!({
                "register": "4,0",
                "mcp_altitude_ft": report.mcp_altitude_ft,
                "fms_altitude_ft": report.fms_altitude_ft,
                "barometric_pressure_hpa": report.barometric_pressure_hpa(),
                "mode_bits": report.mode_bits.map(|bits| serde_json::json!({
                    "vnav_active": bits.vnav_active,
                    "altitude_hold_active": bits.altitude_hold_active,
                    "approach_active": bits.approach_active,
                })),
                "target_altitude_source": report.target_altitude_source.map(bds_target_altitude_source_token),
                "explicit_fields": explicit.map(|explicit| serde_json::json!({
                    "MCP_ALT_STATUS": {"value": explicit.mcp_alt_status, "description": "MCP Altitude Status"},
                    "MCP_ALT": {"value": explicit.mcp_altitude_ft(), "description": "MCP/FCU Selected Altitude"},
                    "FMS_ALT_STATUS": {"value": explicit.fms_alt_status, "description": "FMS Altitude Status"},
                    "FMS_ALT": {"value": explicit.fms_altitude_ft(), "description": "FMS Selected Altitude"},
                    "BP_STATUS": {"value": explicit.bp_status, "description": "Barometric Pressure Status"},
                    "BP": {"value": explicit.barometric_pressure_hpa(), "description": "Barometric Pressure"},
                    "RESERVED_1": {"value": explicit.reserved1, "description": "Reserved 1"},
                    "MODE_STATUS": {"value": explicit.mode_status, "description": "Status of MCP/FCU Mode Bits"},
                    "VNAV": {"value": explicit.vnav, "description": "VNAV Mode", "meaning": bds40_mode_bit_meaning(explicit.vnav)},
                    "ALT_HOLD": {"value": explicit.altitude_hold, "description": "ALT HOLD Mode", "meaning": bds40_mode_bit_meaning(explicit.altitude_hold)},
                    "APP": {"value": explicit.approach, "description": "APPROACH Mode", "meaning": bds40_mode_bit_meaning(explicit.approach)},
                    "RESERVED_2": {"value": explicit.reserved2, "description": "Reserved 2"},
                    "TARGET_ALT_STATUS": {
                        "value": explicit.target_alt_status,
                        "description": "Status of Target ALT source bits",
                        "meaning": bds40_target_alt_status_meaning(explicit.target_alt_status),
                    },
                    "TARGET_ALT_SOURCE": {
                        "value": explicit.target_alt_source,
                        "description": "Target ALT source",
                        "meaning": bds40_target_alt_source_meaning(explicit.target_alt_source),
                    },
                    "BDS": {"value": format!("{:02X}", word.register_byte), "description": "BDS register"},
                })),
            })
        }
        BdsSemanticPayload::Register44(report) => serde_json::json!({
            "register": "4,4",
            "fom_source": bds_fom_source_token(report.fom_source),
            "wind": report.wind.map(|wind| serde_json::json!({
                "speed_kt": wind.speed_kt,
                "direction_deg": wind.direction_degrees(),
            })),
            "static_air_temperature_c": report.static_air_temperature_celsius(),
            "average_static_pressure_hpa": report.average_static_pressure_hpa,
            "turbulence": report.turbulence.map(bds_severity_token),
            "humidity_percent": report.humidity_percent(),
            "explicit_fields": word.register44_explicit().map(|explicit| serde_json::json!({
                "FOM_SOURCE": {
                    "value": explicit.fom_source_raw,
                    "description": "Figure of Merit",
                    "meaning": bds44_fom_source_meaning(explicit.fom_source()),
                },
                "STATUS_WIND": {
                    "value": explicit.status_wind,
                    "description": "Status Wind speed and Direction",
                    "meaning": bds_validity_meaning(explicit.status_wind),
                },
                "WIND_SPEED": {"value": explicit.wind_speed_raw, "description": "Wind speed"},
                "WIND_DIRECTION": {"value": explicit.wind_direction_degrees(), "description": "Wind direction (True)"},
                "STATUS_STATIC_AIR_TEMPERATURE": {
                    "value": explicit.status_static_air_temperature,
                    "description": "Status Static Air Temperature",
                    "meaning": bds_validity_meaning(explicit.status_static_air_temperature),
                },
                "STATIC_AIR_TEMPERATURE": {"value": explicit.static_air_temperature_celsius(), "description": "Static Air Temperature"},
                "STATUS_AVERAGE_STATIC_PRESSURE": {
                    "value": explicit.status_average_static_pressure,
                    "description": "Average Static Pressure Status",
                    "meaning": bds_validity_meaning(explicit.status_average_static_pressure),
                },
                "AVERAGE_STATIC_PRESSURE": {"value": explicit.average_static_pressure_raw_hpa, "description": "Average Static Pressure"},
                "STATUS_TURBULENCE": {
                    "value": explicit.status_turbulence,
                    "description": "Status Turbulence",
                    "meaning": bds_validity_meaning(explicit.status_turbulence),
                },
                "TURBULENCE": {
                    "value": explicit.turbulence_raw,
                    "description": "Turbulence",
                    "meaning": bds_severity_meaning(explicit.turbulence()),
                },
                "STATUS_HUMIDITY": {
                    "value": explicit.status_humidity,
                    "description": "Status Humidity",
                    "meaning": bds_validity_meaning(explicit.status_humidity),
                },
                "HUMIDITY": {"value": explicit.humidity_percent(), "description": "Humidity"},
                "BDS": {"value": format!("{:02X}", word.register_byte), "description": "BDS register"},
            })),
        }),
        BdsSemanticPayload::Register45(report) => serde_json::json!({
            "register": "4,5",
            "turbulence": report.turbulence.map(bds_severity_token),
            "wind_shear": report.wind_shear.map(bds_severity_token),
            "microburst": report.microburst.map(bds_severity_token),
            "icing": report.icing.map(bds_severity_token),
            "wake_vortex": report.wake_vortex.map(bds_severity_token),
            "static_air_temperature_c": report.static_air_temperature_celsius(),
            "average_static_pressure_hpa": report.average_static_pressure_hpa,
            "radio_height_ft": report.radio_height_ft,
            "explicit_fields": word.register45_explicit().map(|explicit| serde_json::json!({
                "STATUS_TURBULENCE": {
                    "value": explicit.status_turbulence,
                    "description": "Status Turbulence",
                    "meaning": bds_validity_meaning(explicit.status_turbulence),
                },
                "TURBULENCE": {
                    "value": explicit.turbulence_raw,
                    "description": "Turbulence",
                    "meaning": bds_severity_meaning(explicit.turbulence()),
                },
                "STATUS_WIND_SHEAR": {
                    "value": explicit.status_wind_shear,
                    "description": "Status Wind Shear",
                    "meaning": bds_validity_meaning(explicit.status_wind_shear),
                },
                "WIND_SHEAR": {
                    "value": explicit.wind_shear_raw,
                    "description": "Wind Shear",
                    "meaning": bds_severity_meaning(explicit.wind_shear()),
                },
                "STATUS_MICROBURST": {
                    "value": explicit.status_microburst,
                    "description": "Status Microburst",
                    "meaning": bds_validity_meaning(explicit.status_microburst),
                },
                "MICROBURST": {
                    "value": explicit.microburst_raw,
                    "description": "Microburst",
                    "meaning": bds_severity_meaning(explicit.microburst()),
                },
                "STATUS_ICING": {
                    "value": explicit.status_icing,
                    "description": "Status Icing",
                    "meaning": bds_validity_meaning(explicit.status_icing),
                },
                "ICING": {
                    "value": explicit.icing_raw,
                    "description": "Icing",
                    "meaning": bds_severity_meaning(explicit.icing()),
                },
                "STATUS_WAKE_VORTEX": {
                    "value": explicit.status_wake_vortex,
                    "description": "Status Wake Vortex",
                    "meaning": bds_validity_meaning(explicit.status_wake_vortex),
                },
                "WAKE_VORTEX": {
                    "value": explicit.wake_vortex_raw,
                    "description": "Wake Vortex",
                    "meaning": bds_severity_meaning(explicit.wake_vortex()),
                },
                "STATUS_STATIC_AIR_TEMPERATURE": {
                    "value": explicit.status_static_air_temperature,
                    "description": "Status Static Air Temperature",
                    "meaning": bds_validity_meaning(explicit.status_static_air_temperature),
                },
                "STATIC_AIR_TEMPERATURE": {"value": explicit.static_air_temperature_celsius(), "description": "Static Air Temperature"},
                "STATUS_AVERAGE_STATIC_PRESSURE": {
                    "value": explicit.status_average_static_pressure,
                    "description": "Average Static Pressure Status",
                    "meaning": bds_validity_meaning(explicit.status_average_static_pressure),
                },
                "AVERAGE_STATIC_PRESSURE": {"value": explicit.average_static_pressure_raw_hpa, "description": "Average Static Pressure"},
                "STATUS_RADIO_HEIGHT": {
                    "value": explicit.status_radio_height,
                    "description": "Status Radio Height",
                    "meaning": bds_validity_meaning(explicit.status_radio_height),
                },
                "RADIO_HEIGHT": {"value": explicit.radio_height_ft(), "description": "Radio Height"},
                "RESERVED": {"value": explicit.reserved, "description": "Reserved"},
                "BDS": {"value": format!("{:02X}", word.register_byte), "description": "BDS register"},
            })),
        }),
        BdsSemanticPayload::Register50(report) => serde_json::json!({
            "register": "5,0",
            "roll_deg": report.roll_angle_degrees(),
            "track_deg": report.true_track_angle_degrees(),
            "ground_speed_kt": report.ground_speed_kt,
            "track_rate_deg_s": report.track_angle_rate_degrees_per_second(),
            "true_airspeed_kt": report.true_airspeed_kt,
            "explicit_fields": word.register50_explicit().map(|explicit| serde_json::json!({
                "RA_STATUS": {"value": explicit.roll_angle_status, "description": "Roll Angle Status", "meaning": bds_validity_meaning(explicit.roll_angle_status)},
                "RA": {"value": explicit.roll_angle_degrees(), "description": "Roll Angle"},
                "TTA_STATUS": {"value": explicit.true_track_angle_status, "description": "True Track Angle Status", "meaning": bds_validity_meaning(explicit.true_track_angle_status)},
                "TTA": {"value": explicit.true_track_angle_degrees(), "description": "True Track Angle"},
                "GS_STATUS": {"value": explicit.ground_speed_status, "description": "Ground Speed Status", "meaning": bds_validity_meaning(explicit.ground_speed_status)},
                "GS": {"value": explicit.ground_speed_kt(), "description": "Ground Speed"},
                "TAR_STATUS": {"value": explicit.track_angle_rate_status, "description": "Track Angle Rate Status", "meaning": bds_validity_meaning(explicit.track_angle_rate_status)},
                "TAR": {"value": explicit.track_angle_rate_degrees_per_second(), "description": "Track Angle Rate"},
                "TAS_STATUS": {"value": explicit.true_airspeed_status, "description": "True Airspeed Status", "meaning": bds_validity_meaning(explicit.true_airspeed_status)},
                "TAS": {"value": explicit.true_airspeed_kt(), "description": "True Airspeed"},
                "BDS": {"value": format!("{:02X}", word.register_byte), "description": "BDS register"},
            })),
        }),
        BdsSemanticPayload::Register60(report) => {
            let explicit = word.register60_explicit();
            match explicit {
                Some(explicit) => serde_json::json!({
                    "explicit_fields": serde_json::json!({
                        "HDG_STATUS": {"value": explicit.heading_status, "description": "Heading Status", "meaning": bds_validity_meaning(explicit.heading_status)},
                        "HDG": {"value": explicit.magnetic_heading_degrees(), "description": "Magnetic Heading"},
                        "IAS_STAT": {"value": explicit.ias_status, "description": "Indicated Airspeed Status", "meaning": bds_validity_meaning(explicit.ias_status)},
                        "IAS": {"value": explicit.ias_raw, "description": "Indicated Airspeed"},
                        "MACH_STATUS": {"value": explicit.mach_status, "description": "Mach Speed Status", "meaning": bds_validity_meaning(explicit.mach_status)},
                        "MACH": {"value": explicit.mach(), "description": "Mach Speed"},
                        "BAR_STATUS": {"value": explicit.barometric_rate_status, "description": "Barometric Altitude Rate Status", "meaning": bds_validity_meaning(explicit.barometric_rate_status)},
                        "BAR": {"value": explicit.barometric_altitude_rate_ft_min(), "description": "Barometric Altitude Rate"},
                        "IVV_STATUS": {"value": explicit.ivv_status, "description": "Inertial Vertical Velocity Status", "meaning": bds_validity_meaning(explicit.ivv_status)},
                        "IVV": {"value": explicit.inertial_vertical_velocity_ft_min(), "description": "Inertial Vertical Velocity"},
                        "BDS": {"value": format!("{:02X}", word.register_byte), "description": "BDS register"},
                    }),
                }),
                None => serde_json::json!({
                    "heading_deg": report.magnetic_heading_degrees(),
                    "ias_kt": report.indicated_airspeed_kt,
                    "mach": report.mach(),
                    "baro_rate_ft_min": report.barometric_altitude_rate_ft_min,
                    "inertial_rate_ft_min": report.inertial_vertical_velocity_ft_min,
                }),
            }
        }
        BdsSemanticPayload::Register61(report) => serde_json::json!({
            "register": "6,1",
            "emergency_state": report.emergency_state,
            "priority_status": report.priority_status,
            "status_flags": report.status_flags,
            "extension_bits_hex": format!("0x{:010X}", report.extension_bits),
            "explicit_fields": word.register61_explicit().map(|explicit| serde_json::json!({
                "EMERGENCY_STATE": {"value": explicit.emergency_state_raw, "description": "Emergency State"},
                "PRIORITY_STATUS": {"value": explicit.priority_status_raw, "description": "Priority Status"},
                "STATUS_FLAGS": {"value": explicit.status_flags_raw, "description": "Status Flags"},
                "EXTENSION_BITS": {"value": format!("0x{:010X}", explicit.extension_bits_raw), "description": "Extension Bits"},
                "BDS": {"value": format!("{:02X}", word.register_byte), "description": "BDS register"},
            })),
        }),
        BdsSemanticPayload::Register62(report) => serde_json::json!({
            "register": "6,2",
            "mode_flags": report.mode_flags,
            "selected_altitude_raw": report.selected_altitude_raw,
            "selected_heading_raw": report.selected_heading_raw,
            "autopilot_status_bits_hex": format!("0x{:04X}", report.autopilot_status_bits),
            "trailing_status_bits_hex": format!("0x{:04X}", report.trailing_status_bits),
            "explicit_fields": word.register62_explicit().map(|explicit| serde_json::json!({
                "MODE_FLAGS": {"value": explicit.mode_flags_raw, "description": "Mode Flags"},
                "SELECTED_ALTITUDE": {"value": explicit.selected_altitude_raw, "description": "Selected Altitude Raw"},
                "SELECTED_HEADING": {"value": explicit.selected_heading_raw, "description": "Selected Heading Raw"},
                "AUTOPILOT_STATUS_BITS": {"value": format!("0x{:04X}", explicit.autopilot_status_bits_raw), "description": "Autopilot Status Bits"},
                "TRAILING_STATUS_BITS": {"value": format!("0x{:04X}", explicit.trailing_status_bits_raw), "description": "Trailing Status Bits"},
                "BDS": {"value": format!("{:02X}", word.register_byte), "description": "BDS register"},
            })),
        }),
        BdsSemanticPayload::Register65(report) => serde_json::json!({
            "register": "6,5",
            "capability_flags_hex": format!("0x{:04X}", report.capability_flags),
            "version": report.version,
            "nacp": report.nacp,
            "sil": report.sil,
            "operational_status_bits_hex": format!("0x{:08X}", report.operational_status_bits),
            "explicit_fields": word.register65_explicit().map(|explicit| serde_json::json!({
                "CAPABILITY_FLAGS": {"value": format!("0x{:04X}", explicit.capability_flags_raw), "description": "Capability Flags"},
                "VERSION": {"value": explicit.version_raw, "description": "Version"},
                "NACP": {"value": explicit.nacp_raw, "description": "NACP"},
                "SIL": {"value": explicit.sil_raw, "description": "SIL"},
                "OPERATIONAL_STATUS_BITS": {"value": format!("0x{:08X}", explicit.operational_status_bits_raw), "description": "Operational Status Bits"},
                "BDS": {"value": format!("{:02X}", word.register_byte), "description": "BDS register"},
            })),
        }),
    }
}

fn bds_target_altitude_source_token(source: BdsTargetAltitudeSource) -> &'static str {
    match source {
        BdsTargetAltitudeSource::Unknown => "unknown",
        BdsTargetAltitudeSource::AircraftAltitude => "aircraft_altitude",
        BdsTargetAltitudeSource::FcuMcpSelectedAltitude => "fcu_mcp_selected_altitude",
        BdsTargetAltitudeSource::FmsSelectedAltitude => "fms_selected_altitude",
    }
}

fn bds_fom_source_token(source: Bds44FomSource) -> String {
    match source {
        Bds44FomSource::Invalid => "invalid".to_owned(),
        Bds44FomSource::Ins => "ins".to_owned(),
        Bds44FomSource::Gnss => "gnss".to_owned(),
        Bds44FomSource::DmeDme => "dme_dme".to_owned(),
        Bds44FomSource::VorDme => "vor_dme".to_owned(),
        Bds44FomSource::Reserved(v) => format!("reserved_{v}"),
    }
}

fn bds_severity_token(level: BdsSeverity) -> &'static str {
    match level {
        BdsSeverity::Nil => "nil",
        BdsSeverity::Light => "light",
        BdsSeverity::Moderate => "moderate",
        BdsSeverity::Severe => "severe",
    }
}
