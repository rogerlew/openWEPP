#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ws10NodeClass {
    Channel,
    Impoundment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ws10GuardClass {
    MissingRequiredInput,
    NonFinite,
    DomainViolation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ws11IpeakBranch {
    Rational,
    Creams,
    KinematicWave,
    MuskingumCunge,
    MuskingumCungeVariable,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Ws11WaveRoutingState {
    q1: f64,
    qin: f64,
    qlat: f64,
    c0: f64,
    c1: f64,
    c2: f64,
    c3: f64,
    c4: f64,
}

#[derive(Debug, Clone, PartialEq)]
struct Ws11BaselineWaveSeries {
    q1_m3_s: Vec<f64>,
    storage_change_m3: Vec<f64>,
    representative: Option<Ws11WaveRoutingState>,
    terminal_spatial_m3_s: Vec<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Ws12ImpoundmentCoefficients {
    a: [f64; 15],
    b: [f64; 15],
    c: [f64; 15],
    d: [f64; 15],
    e: [f64; 15],
    ha: [f64; 15],
    a0: f64,
    a1: f64,
    a2: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Ws15ChannelSedimentControls {
    ishape: f64,
    ctlz: f64,
    chnz: f64,
    chnnbr: f64,
    chntcr: f64,
    chnedm: f64,
    chneds: f64,
}

#[derive(Debug, Clone, PartialEq)]
struct Ws18HillslopeSedimentPayload {
    mass_kg: f64,
    fractions: Vec<f64>,
    particle_diameters_m: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq)]
struct Ws19ChannelSedimentPublication {
    qsed: f64,
    tc: f64,
    particle_flow_fractions: Vec<f64>,
    particle_diameters_m: Vec<f64>,
    ws29_widb_points_ft: Option<Vec<f64>>,
    ws31_wida_points_ft: Option<Vec<f64>>,
    ws20_case1_segments: u32,
    ws20_case2_segments: u32,
    ws24_case2_detach_segments: u32,
    ws21_case3_segments: u32,
    ws21_case4_segments: u32,
    ws21_enddet_segments: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Ws20IncomingPeakPartition {
    hillslope_peak_cms: f64,
    dependency_peak_cms: f64,
    hillslope_volume_m3: f64,
    dependency_volume_m3: f64,
    hillslope_duration_s: f64,
    dependency_duration_s: f64,
    /// INV-ROUTE-005(a): whether the hillslope limb was superposed on the
    /// minor-1 hourly pair (all contributors carried it, no dependency
    /// nodes at the inlet); `false` = the Eq. [13.4.1]-[13.4.2] fallback.
    hourly_resolved: bool,
    /// INV-ROUTE-005(a): the superposed inlet sediment timing
    /// (`Σ_contributors S_h`, kg per hour slot); all-zero when not
    /// hourly-resolved. Sets the quasi-steady sediment-rate time base and
    /// is carried for the future channel-hourly extension.
    hourly_sediment_inlet_kg: [f64; 24],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Ws10ChannelBaseflowPartition {
    pub peak_m3_s: f64,
    pub volume_m3: f64,
    pub deep_seepage_m3: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(clippy::struct_field_names)]
struct Ws20SegmentRoutingDiagnostics {
    case1_segments: u32,
    case2_segments: u32,
    ws24_case2_detach_segments: u32,
    case3_segments: u32,
    case4_segments: u32,
    enddet_segments: u32,
}

#[derive(Debug, Clone, PartialEq)]
struct Ws20SegmentRoutingResult {
    routed_class_masses_kg: Vec<f64>,
    detached_class_masses_kg: Vec<f64>,
    deposited_class_masses_kg: Vec<f64>,
    diagnostics: Ws20SegmentRoutingDiagnostics,
    depth_a_points_ft: Vec<f64>,
    depth_b_points_ft: Vec<f64>,
    widb_points_ft: Vec<f64>,
    wida_points_ft: Vec<f64>,
    werb_points_ft: Vec<f64>,
    wera_points_ft: Vec<f64>,
    max_effective_shear_lb_ft2: f64,
    outlet_transport_capacity_kg_s: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::struct_field_names)]
struct Ws11IntervalGeometry {
    depth_a_points_ft: Vec<f64>,
    depth_b_points_ft: Vec<f64>,
    width_a_points_ft: Vec<f64>,
    width_b_points_ft: Vec<f64>,
    eroded_width_a_points_ft: Vec<f64>,
    eroded_width_b_points_ft: Vec<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Ws11IntervalHydraulicOperands {
    qe_m3_s: f64,
    qt_m3_s: f64,
    qlat_total_m3_s: f64,
    qe_cfs: f64,
    qt_cfs: f64,
    qlat_total_cfs: f64,
    channel_length_ft: f64,
    leff_ft: f64,
    qu_top_cfs: f64,
    qlat_eff_cfs_per_ft: f64,
}

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::struct_field_names)]
struct Ws11IntervalMassLedger {
    inlet_kg: Vec<f64>,
    lateral_kg: Vec<f64>,
    detached_kg: Vec<f64>,
    egress_kg: Vec<f64>,
    deposited_kg: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq)]
struct Ws11ZeroFlowOutcome {
    geometry_end: Ws11IntervalGeometry,
    detached_kg: Vec<f64>,
    deposited_kg: Vec<f64>,
    egress_kg: Vec<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Ws11GridEndDisposition {
    water_storage_m3: f64,
    suspended_sediment_storage_kg: f64,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg(test)]
struct Ws11CrossDayState {
    geometry: Ws11IntervalGeometry,
    suspended_class_mass_kg: Vec<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg(test)]
struct Ws11ContactBudget {
    timpot_s: f64,
    timex_s: f64,
}

#[derive(Debug, Clone, PartialEq)]
struct Ws11IntervalSedimentSources {
    particle_diameter_m: Vec<f64>,
    class_numbers: Vec<usize>,
    inlet_kg: Vec<Vec<f64>>,
    lateral_kg: Vec<Vec<f64>>,
    projected_lateral_daily_kg: Vec<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Ws27EnddetBracketProgress {
    pub(crate) used_xdbig_rebracket: bool,
    pub(crate) used_midpoint_rebracket: bool,
    pub(crate) iteration_count: u8,
    pub(crate) detachment_span_ft: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Ws26DcapOutcome {
    pub(crate) df_lbs_s_ft2: Vec<f64>,
    pub(crate) depmid_ft: f64,
    pub(crate) werod_ft: f64,
}

pub(crate) struct DirectWatershedKernelInput<'a> {
    pub(crate) step: &'a DispatchStep,
    pub(crate) frame: &'a WatershedNetworkFrame,
}

pub(crate) enum DirectWatershedKernelOutput {
    Channel(Box<RoutedChannelState>),
    Impoundment(RoutedImpoundmentState),
}

pub(crate) struct DirectWatershedKernelResponse {
    pub(crate) status: SimulationStatus,
    pub(crate) output: Option<DirectWatershedKernelOutput>,
}

#[derive(Debug, Clone, PartialEq)]
struct Ws23DetachClosureOutcome {
    next_gstu_lbs_s: Vec<f64>,
    df_lbs_s_ft2: Vec<f64>,
    depmid_ft: f64,
    werod_ft: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Ws15ChannelSedimentScaffold {
    chz: f64,
    nbarch: f64,
    crsh: f64,
    depmid: f64,
    depsid: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Ws10GuardError {
    node_class: Ws10NodeClass,
    guard_class: Ws10GuardClass,
    symbol: BoundarySymbol,
    value: Option<f64>,
}

impl Ws10GuardError {
    #[must_use]
    fn message_id(&self) -> &'static str {
        match (self.node_class, self.guard_class) {
            (Ws10NodeClass::Channel, Ws10GuardClass::MissingRequiredInput) => {
                WS10_CHANNEL_GUARD_MISSING_SYMBOL
            }
            (Ws10NodeClass::Channel, Ws10GuardClass::NonFinite) => WS10_CHANNEL_GUARD_NON_FINITE,
            (Ws10NodeClass::Channel, Ws10GuardClass::DomainViolation) => WS10_CHANNEL_GUARD_DOMAIN,
            (Ws10NodeClass::Impoundment, Ws10GuardClass::MissingRequiredInput) => {
                WS10_IMPOUNDMENT_GUARD_MISSING_SYMBOL
            }
            (Ws10NodeClass::Impoundment, Ws10GuardClass::NonFinite) => {
                WS10_IMPOUNDMENT_GUARD_NON_FINITE
            }
            (Ws10NodeClass::Impoundment, Ws10GuardClass::DomainViolation) => {
                WS10_IMPOUNDMENT_GUARD_DOMAIN
            }
        }
    }

    #[must_use]
    const fn boundary_class(&self) -> BoundaryClass {
        match self.guard_class {
            Ws10GuardClass::MissingRequiredInput => BoundaryClass::MissingRequiredInput,
            Ws10GuardClass::NonFinite => BoundaryClass::NonFinite,
            Ws10GuardClass::DomainViolation => BoundaryClass::DomainViolation,
        }
    }
}

/// WS10 production watershed kernel for channel and impoundment execution.
#[derive(Debug, Default, Clone, Copy)]
pub struct Ws10ChannelImpoundmentKernel;
