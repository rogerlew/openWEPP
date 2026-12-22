use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Exact, declaration-ordered native HBP context grammar (SC-INFILE-HBP-001
/// §3c).  `deny_unknown_fields` plus byte-identical reserialization keeps the
/// JSON representation a closed binary boundary rather than advisory text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeContext {
    pub schema: String,
    pub version: u64,
    pub run_id: u64,
    pub hillslope_id: u32,
    pub descriptor_sha256: String,
    pub supplied_v4_sha256: String,
    pub runfile_sha256: String,
    pub producer_binary_sha256: String,
    pub created_utc: String,
    pub lanes: [NativeLaneContext; 2],
    pub terminal_lane_id: u32,
    pub terminal_receiver: NativeReceiver,
    pub expected_days: Vec<NativeExpectedDay>,
    pub groundwater_reservoir: String,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeBinding {
    pub run_id: u64,
    pub source_id: String,
    pub provider_id: String,
    pub tile_id: String,
    pub area_id: String,
    pub area_m2: f64,
    pub calendar: String,
    pub epoch_utc: String,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeSource {
    pub source_uri: String,
    pub sha256: String,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeLaneContext {
    pub lane_id: u32,
    pub binding: NativeBinding,
    pub soil: NativeSource,
    pub slope: NativeSource,
    pub management: NativeSource,
    pub length_m: f64,
    pub width_m: f64,
    pub layer_count: u16,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeReceiver {
    pub runfile_key: String,
    pub source_uri: String,
    pub receiver_profile_sha256: String,
    pub watershed_element_id: u32,
    pub channel_id: u32,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeDayIdentity {
    pub source_id: String,
    pub provider_id: String,
    pub tile_id: String,
    pub area_id: String,
    pub day_ordinal: u64,
    pub utc_date: String,
    pub start_epoch_s: u64,
    pub end_epoch_s: u64,
    pub day_interval_id: u64,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeExpectedDay {
    pub upper: NativeDayIdentity,
    pub lower: NativeDayIdentity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HbpPathResolution {
    Direct,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HbpSchemaProfile {
    Schema1x,
    Schema2x,
    NativeWatershed12,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HbpParseOptions {
    pub expected_hillslope_id: Option<u32>,
}

impl HbpParseOptions {
    #[must_use]
    pub const fn strict() -> Self {
        Self {
            expected_hillslope_id: None,
        }
    }
}

impl Default for HbpParseOptions {
    fn default() -> Self {
        Self::strict()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HbpWarningCode {
    HbpW001,
}

impl HbpWarningCode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::HbpW001 => "HBP-W-001",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HbpWarning {
    pub code: HbpWarningCode,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HbpYearEntry {
    pub sim_year_index: u32,
    pub calendar_year: i32,
    pub days_in_year: u16,
    pub first_julian_day: u16,
    pub last_julian_day: u16,
    pub single_storm_flag: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HbpPayloadLocator {
    Schema1 {
        payload_offset_bytes: u64,
        payload_length_bytes: u32,
        payload_crc32c: u32,
    },
    Schema2 {
        payload_block_id: u32,
        day_in_block_index: u16,
        raw_payload_offset_in_block_bytes: u32,
        raw_payload_length_bytes: u32,
        raw_payload_crc32c: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HbpDirectoryEntry {
    pub sim_year_index: u32,
    pub calendar_year: i32,
    pub julian_day: u16,
    pub event_kind: u8,
    pub payload: HbpPayloadLocator,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HbpPayloadBlock {
    pub payload_block_id: u32,
    pub sim_year_index: u32,
    pub block_day_slot_count: u16,
    pub represented_day_count: u16,
    pub stored_block_offset_bytes: u64,
    pub stored_block_length_bytes: u32,
    pub raw_block_length_bytes: u32,
    pub payload_codec: u8,
    pub stored_block_crc32c: u32,
    pub raw_block_crc32c: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HbpLatestEventPayload {
    pub sim_year_index: u32,
    pub calendar_year: i32,
    pub julian_day: u16,
    pub duration_seconds: f64,
    pub peak_runoff_m3_s: f64,
    pub total_detachment_kg: f64,
    pub total_deposition_kg: f64,
    pub baseflow_volume_m3: f64,
    pub deep_seepage_volume_m3: f64,
    pub particle_diameter_m: Vec<f64>,
    pub sediment_concentration_kg_m3: Vec<f64>,
    pub particle_flow_fraction: Vec<f64>,
    /// SC-INFILE-HBP-001 §3a (payload minor >= 1): hour-integrated exit
    /// runoff volume (m³); empty on minor-0 payloads.
    pub hourly_runoff_volume_m3: Vec<f64>,
    /// SC-INFILE-HBP-001 §3a (payload minor >= 1): hour-integrated exported
    /// sediment mass (kg) on the same time base; empty on minor-0 payloads.
    pub hourly_sediment_mass_kg: Vec<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HbpNoEventKind {
    NoEvent,
    Subevent,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HbpNoEventPayload {
    pub sim_year_index: u32,
    pub calendar_year: i32,
    pub julian_day: u16,
    pub source_event_kind: HbpNoEventKind,
    pub subsurface_flow_depth_m: Option<f64>,
    pub subsurface_flow_volume_m3: Option<f64>,
    pub tile_drainage_depth_m: Option<f64>,
    pub tile_drainage_volume_m3: Option<f64>,
    pub baseflow_volume_m3: f64,
    pub deep_seepage_volume_m3: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HbpLatestEventState {
    EventPayload(HbpLatestEventPayload),
    NoEvent(HbpNoEventPayload),
}

/// Native HBP1.2 never aliases absent groundwater to generated zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroundwaterReservoir {
    Disabled,
}

/// Complete native day history.  It is intentionally distinct from the
/// legacy latest-event surface because terminal lateral flow and disabled
/// groundwater must not be silently discarded by compatibility consumers.
#[derive(Debug, Clone, PartialEq)]
pub struct HbpNativeDay {
    pub sim_year_index: u32,
    pub calendar_year: i32,
    pub julian_day: u16,
    pub event_kind: u8,
    pub expected_day_identity: String,
    pub expected_day: NativeExpectedDay,
    pub native_pair_sha256: [u8; 32],
    pub erosion_day_sha256: [u8; 32],
    pub terminal_surface_volume_m3: f64,
    pub terminal_lateral_volume_m3: f64,
    pub duration_seconds: f64,
    pub peak_surface_runoff_m3_s: f64,
    pub total_detachment_kg: f64,
    pub total_deposition_kg: f64,
    pub sediment_concentration_kg_m3: Vec<f64>,
    pub particle_flow_fraction: Vec<f64>,
    pub hourly_surface_volume_m3: Vec<f64>,
    pub hourly_sediment_mass_kg: Vec<f64>,
    pub hourly_lateral_volume_m3: Vec<f64>,
    pub refusal_receipts: Vec<HbpNativeRefusalReceipt>,
    pub state: NativeStateSnapshot,
    pub groundwater_reservoir: GroundwaterReservoir,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HbpNativeRefusalReceipt {
    pub hour: u8,
    pub upper_active: bool,
    pub widths_m: [f64; 4],
    pub attempted_lower_inflow: [f64; 15],
    pub upper_totals: [f64; 5],
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeStateSnapshot {
    pub litter_water_kg_m2: [f64; 2],
    pub litter_enthalpy_j_m2: [f64; 2],
    pub soil_water_kg_m2: Vec<f64>,
    pub soil_enthalpy_j_m2: Vec<f64>,
    pub rfcum_m: [f64; 2],
    pub daydis_day: [f64; 2],
    pub rill_width_m: [f64; 2],
    pub ifrost: [f64; 2],
}

/// Lossless native-profile readback boundary.  It is intentionally unavailable
/// from legacy latest-day APIs.
#[derive(Debug, Clone, PartialEq)]
pub struct HbpNativeHistory {
    pub hillslope_id: u32,
    pub particle_diameter_m: Vec<f64>,
    pub nofe: u16,
    pub max_layers: u16,
    pub context: NativeContext,
    pub provenance: NativeHeaderProvenance,
    pub days: Vec<HbpNativeDay>,
}

/// Checkpoint-only admission result for a leading native HBP history prefix.
/// This deliberately remains distinct from `HbpNativeHistory`: ordinary
/// watershed dispatch must continue to require the complete declared history.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidatedNativeHbpPrefix {
    pub(crate) packet: Vec<u8>,
    pub(crate) packet_sha256: [u8; 32],
    pub(crate) canonical_context: String,
    pub(crate) history: HbpNativeHistory,
}

impl ValidatedNativeHbpPrefix {
    #[must_use]
    pub fn packet(&self) -> &[u8] {
        &self.packet
    }
    #[must_use]
    pub const fn packet_sha256(&self) -> [u8; 32] {
        self.packet_sha256
    }
    #[must_use]
    pub fn canonical_context(&self) -> &str {
        &self.canonical_context
    }
    #[must_use]
    pub fn days(&self) -> &[HbpNativeDay] {
        &self.history.days
    }
    #[must_use]
    pub fn context(&self) -> &NativeContext {
        &self.history.context
    }
    #[must_use]
    pub fn provenance(&self) -> &NativeHeaderProvenance {
        &self.history.provenance
    }
    #[must_use]
    pub const fn hillslope_id(&self) -> u32 {
        self.history.hillslope_id
    }
    #[must_use]
    pub fn particle_diameter_m(&self) -> &[f64] {
        &self.history.particle_diameter_m
    }
    #[must_use]
    pub const fn nofe(&self) -> u16 {
        self.history.nofe
    }
    #[must_use]
    pub const fn max_layers(&self) -> u16 {
        self.history.max_layers
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeHeaderProvenance {
    pub descriptor_sha256: [u8; 32],
    pub context_sha256: [u8; 32],
    pub profile_label: String,
    pub producer_label: String,
    pub created_utc: String,
    pub units_label: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HbpDayRecord {
    Legacy(HbpLatestEventState),
    Native(Box<HbpNativeDay>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct HbpParseResult {
    pub resolved_path: PathBuf,
    pub path_resolution: HbpPathResolution,
    pub schema_profile: HbpSchemaProfile,
    pub schema_major: u16,
    pub schema_minor: u16,
    pub hillslope_id: u32,
    pub nyear: u32,
    pub begin_year: i32,
    pub npart: u16,
    pub particle_diameter_m: Vec<f64>,
    pub nofe: u16,
    pub max_layers: u16,
    pub simulation_mode: u8,
    pub native_context: Option<String>,
    pub record_count: u32,
    pub block_count: u32,
    pub year_entries: Vec<HbpYearEntry>,
    pub directory_entries: Vec<HbpDirectoryEntry>,
    pub payload_blocks: Vec<HbpPayloadBlock>,
    pub warnings: Vec<HbpWarning>,
}
