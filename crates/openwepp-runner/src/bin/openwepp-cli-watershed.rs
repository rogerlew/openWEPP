use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use openwepp_hillslope_orchestrator::{ErosionTextureInputs, erosion_particle_composition};
use openwepp_input_contract::parsers::chaninp::{
    ChaninpParseOptions, ChaninpWarning, parse_chaninp_from_path,
};
use openwepp_input_contract::parsers::gwcoeff::parse_gwcoeff_from_path;
use openwepp_input_contract::parsers::hbp::HbpLatestEventState;
use openwepp_input_contract::parsers::slope::{SlopeParserOptions, parse_slope_file};
use openwepp_input_contract::parsers::soil::{SoilParserOptions, parse_soil};
use openwepp_input_contract::parsers::watershed_channel::{
    WatershedChannelParseMode, WatershedChannelParseOptions, parse_watershed_channel_from_path,
};
use openwepp_input_contract::parsers::watershed_impoundment::{
    ParseMode as WatershedImpoundmentParseMode, WatershedImpoundmentParseOptions,
    parse_watershed_impoundment_from_path,
};
use openwepp_input_contract::parsers::watershed_structure::{
    ParseMode as WatershedStructureParseMode, WatershedStructureFile,
    WatershedStructureParseOptions, parse_watershed_structure_from_path,
};
use openwepp_legacy_bridge::sidecar::{
    SidecarAdapterRequest, SidecarBinding, SidecarContract, SidecarDiscovery, SidecarId,
    SidecarRequirement, adapt_sidecar_bindings,
};
use openwepp_runner::{
    HillslopeJob, HillslopeWorkerPoolReport, PassInventoryExpectation, SidecarPolicy,
    WatershedRunPlan,
};
use openwepp_topology::{
    ContributorTriplet, TopologyContributors, TopologyGraph, TopologyNode, TopologyNodeKey,
    TopologyNodeKind, TopologyValidationReport, validate_pre_execution_topology,
};
use openwepp_watershed_orchestrator::{
    HillslopeContribution, NativeImpermeableReceiverDay, WatershedChannelControlRecord,
    WatershedGroundwaterRoutingAuthority, WatershedNetworkFrame,
    execute_watershed_dispatch_with_frame,
};
use openwepp_watershed_output::contracts::{WatershedOutputConfig, validate_output_contract};
use openwepp_watershed_output::writers::{
    NativeChannelLossOperands, NativeHillLossOperands, NativeLossPublicationFrame,
    write_native_typed_publication_parquet_outputs, write_typed_publication_parquet_outputs,
};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const WATERSHED_RUNFILE_SCHEMA_ID: &str = "openwepp-watershed-runfile-v1";
const HILLSLOPE_RUN_MANIFEST_SCHEMA_ID: &str = "openwepp-hillslope-run-manifest-v1";
const DEFAULT_DTCHR_SECONDS: f64 = 3_600.0;
const DEFAULT_NTCHR: f64 = 24.0;
const SQUARE_FEET_TO_SQUARE_METERS: f64 = 0.092_903_04;
const MOFE04_PUBLICATION_OFE_POLICY: &str = "single-row-canonicalized-hillslope-aggregate";
const MF_PUBLICATION_OFE_POLICY: &str = "per-ofe-dynamic-water-balance-state";
const MOFE04_PUBLICATION_AREA_POLICY: &str = "sum-ofe-geometry-area";
const MF_STORAGE_LINEAGE_POLICY: &str = "per-ofe-dynamic-wb-state";
const MF_PER_OFE_STATE_POLICY: &str = "published-per-ofe-wb13-records";
const MF_IDENTITY_STATUS: &str = "pass-published-per-ofe-wb13-records";
const MI_HILLSLOPE_TOTAL_IDENTITY_TOLERANCE_MM: f64 = 1.0e-9;
const MOFE_HOURLY_CARRY_POLICY: &str = "baseline-wathour-24-slot-copy-forward";
const MOFE_HOURLY_CARRY_ARRAY_COUNT: u64 = 24;
const MOFE_HOURLY_REQUIRED_ARRAYS: [&str; 4] = ["ui_SUrunf", "ui_SCrunf", "ui_LfUrf", "ui_LfCrf"];

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

// TODO(CQR-20260709-b02-04): Do not add CRAP/coverage special-case exceptions
// for this watershed CLI. The held CQR package proved the blocker is missing
// real-CLI testability/fixture coverage across runfile, manifest, HBP,
// topology, MOFE, and groundwater-authority branches. Add a reusable real CLI
// fixture/driver package first, then retry the CQR target.
#[allow(clippy::too_many_lines, clippy::similar_names)]
fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let Some(options) = parse_cli_options(&args)? else {
        return Ok(());
    };
    let CliOptions {
        run_dir,
        run_file,
        output_dir,
        sidecar_policy,
        legacy_sidecar_discovery,
        jobs,
        hillslope_binary,
    } = options;

    let output_dir = resolve_cli_output_dir(&output_dir)?;

    if !run_dir.is_dir() {
        return Err(format!(
            "CLIWAT-E-002 run directory does not exist: {}",
            run_dir.display()
        ));
    }
    fs::create_dir_all(&output_dir).map_err(|error| {
        format!(
            "CLIWAT-E-003 failed creating output directory {}: {error}",
            output_dir.display()
        )
    })?;
    let supervisor_started = Instant::now();

    let run_file_path = resolve_run_file(&run_dir, &run_file);
    if !run_file_path.is_file() {
        return Err(format!(
            "CLIWAT-E-004 run file does not exist: {}",
            run_file_path.display()
        ));
    }

    let runfile = parse_watershed_runfile(
        &run_file_path,
        sidecar_policy,
        legacy_sidecar_discovery,
        &run_dir,
        &output_dir,
    )?;
    let hillslope_binary = match hillslope_binary {
        Some(path) => path,
        None => default_hillslope_binary()?,
    };
    let run_plan =
        build_watershed_run_plan(runfile.run_name.as_str(), jobs, hillslope_binary, &runfile)?;

    run_watershed_plan(
        &run_dir,
        &output_dir,
        sidecar_policy,
        legacy_sidecar_discovery,
        runfile,
        &run_plan,
        supervisor_started,
    )
}

struct CliOptions {
    run_dir: PathBuf,
    run_file: PathBuf,
    output_dir: PathBuf,
    sidecar_policy: SidecarPolicy,
    legacy_sidecar_discovery: bool,
    jobs: usize,
    hillslope_binary: Option<PathBuf>,
}

fn parse_cli_options(args: &[String]) -> Result<Option<CliOptions>, String> {
    let mut run_dir: Option<PathBuf> = None;
    let mut run_file: Option<PathBuf> = None;
    let mut output_dir: Option<PathBuf> = None;
    let mut sidecar_policy = SidecarPolicy::Compat;
    let mut legacy_sidecar_discovery = false;
    let mut jobs = 1usize;
    let mut hillslope_binary: Option<PathBuf> = None;

    let mut cursor = 1usize;
    while cursor < args.len() {
        match args[cursor].as_str() {
            "--run-dir" => {
                cursor += 1;
                let Some(value) = args.get(cursor) else {
                    return Err("CLIWAT-E-001 missing value for --run-dir".to_string());
                };
                run_dir = Some(PathBuf::from(value));
            }
            "--run-file" => {
                cursor += 1;
                let Some(value) = args.get(cursor) else {
                    return Err("CLIWAT-E-001 missing value for --run-file".to_string());
                };
                run_file = Some(PathBuf::from(value));
            }
            "--output-dir" => {
                cursor += 1;
                let Some(value) = args.get(cursor) else {
                    return Err("CLIWAT-E-001 missing value for --output-dir".to_string());
                };
                output_dir = Some(PathBuf::from(value));
            }
            "--policy" => {
                cursor += 1;
                let Some(value) = args.get(cursor) else {
                    return Err("CLIWAT-E-001 missing value for --policy".to_string());
                };
                sidecar_policy = value.parse().map_err(|detail: String| {
                    format!("CLIWAT-E-001 invalid --policy value: {detail}")
                })?;
            }
            "--legacy-sidecar-discovery" => {
                legacy_sidecar_discovery = true;
            }
            "--jobs" => {
                cursor += 1;
                let Some(value) = args.get(cursor) else {
                    return Err("CLIWAT-E-001 missing value for --jobs".to_string());
                };
                jobs = parse_jobs_arg(value)?;
            }
            "--hillslope-binary" => {
                cursor += 1;
                let Some(value) = args.get(cursor) else {
                    return Err("CLIWAT-E-001 missing value for --hillslope-binary".to_string());
                };
                hillslope_binary = Some(PathBuf::from(value));
            }
            "--help" | "-h" => {
                print_help();
                return Ok(None);
            }
            flag => {
                return Err(format!("CLIWAT-E-001 unrecognized argument {flag}"));
            }
        }
        cursor += 1;
    }

    let Some(run_dir) = run_dir else {
        return Err("CLIWAT-E-001 missing --run-dir".to_string());
    };
    let Some(run_file) = run_file else {
        return Err("CLIWAT-E-001 missing --run-file".to_string());
    };
    let Some(output_dir) = output_dir else {
        return Err("CLIWAT-E-001 missing --output-dir".to_string());
    };
    Ok(Some(CliOptions {
        run_dir,
        run_file,
        output_dir,
        sidecar_policy,
        legacy_sidecar_discovery,
        jobs,
        hillslope_binary,
    }))
}

#[allow(clippy::too_many_lines, clippy::similar_names)]
fn run_watershed_plan(
    run_dir: &Path,
    output_dir: &Path,
    sidecar_policy: SidecarPolicy,
    legacy_sidecar_discovery: bool,
    mut runfile: WatershedRunfileResolved,
    run_plan: &WatershedRunPlan,
    supervisor_started: Instant,
) -> Result<(), String> {
    let structure_line_count = logical_watershed_structure_line_count(
        &runfile.watershed_structure_path,
    )
    .map_err(|error| {
        format!(
            "CLIWAT-E-005 failed reading watershed structure {}: {error}",
            runfile.watershed_structure_path.display()
        )
    })?;

    let expected_structure_rows = structure_line_count.checked_sub(1).ok_or_else(|| {
        format!(
            "CLIWAT-E-006 watershed structure {} has no row payload",
            runfile.watershed_structure_path.display()
        )
    })?;

    let structure_options = WatershedStructureParseOptions {
        mode: WatershedStructureParseMode::Compatibility,
        nhill: runfile.hillslope_blocks_by_id.len(),
        expected_rows: Some(expected_structure_rows),
        expected_channel_count: None,
        expected_impoundment_count: None,
    };

    let structure =
        parse_watershed_structure_from_path(&runfile.watershed_structure_path, structure_options)
            .map_err(|error| {
            format!(
                "CLIWAT-E-007 failed parsing watershed structure {}: {error}",
                runfile.watershed_structure_path.display()
            )
        })?;

    let topology = build_topology_from_watershed_structure(&structure)?;
    let topology_validation = validate_pre_execution_topology(&topology)
        .map_err(|error| format!("CLIWAT-E-008 topology validation failed: {error}"))?;
    if !topology_validation.is_valid() {
        return Err(format!(
            "CLIWAT-E-008 topology precondition report is not valid (message_id={})",
            topology_validation.status.message_id()
        ));
    }

    let chaninp_path_for_parse = runfile
        .chaninp_path
        .clone()
        .unwrap_or_else(|| run_dir.join("chan.inp"));
    let chaninp_sidecar_exists = chaninp_path_for_parse.is_file();

    let channel_options = WatershedChannelParseOptions {
        mode: WatershedChannelParseMode::Compatibility,
        expected_channel_count: Some(structure.summary.channel_count),
        chan_inp_present: chaninp_sidecar_exists,
        tcr_overlay_present: runfile.tcr_overlay_present,
        slplst_override: None,
    };

    let watershed_channel =
        parse_watershed_channel_from_path(&runfile.watershed_channel_path, channel_options)
            .map_err(|error| {
                format!(
                    "CLIWAT-E-009 failed parsing watershed channel {}: {error}",
                    runfile.watershed_channel_path.display()
                )
            })?;
    let slope = parse_slope_file(&runfile.slope_path, SlopeParserOptions::compatibility())
        .map_err(|error| {
            format!(
                "CLIWAT-E-038 failed parsing watershed slope {}: {error}",
                runfile.slope_path.display()
            )
        })?;

    let impoundment_options = WatershedImpoundmentParseOptions {
        mode: WatershedImpoundmentParseMode::Compatibility,
        expected_structural_count: Some(structure.summary.impoundment_count),
        ..WatershedImpoundmentParseOptions::default()
    };

    let watershed_impoundment = parse_watershed_impoundment_from_path(
        &runfile.watershed_impoundment_path,
        impoundment_options,
    )
    .map_err(|error| {
        format!(
            "CLIWAT-E-010 failed parsing watershed impoundment {}: {error}",
            runfile.watershed_impoundment_path.display()
        )
    })?;

    let mut sidecar_warnings = std::mem::take(&mut runfile.runfile_warnings);

    let valid_channel_element_ids = structure
        .rows
        .iter()
        .filter(|row| row.element_type_code == 2)
        .map(|row| row.element_id)
        .map(|id| {
            if id <= 0 {
                Err(format!(
                    "CLIWAT-E-011 invalid channel element id {id} in watershed structure"
                ))
            } else {
                Ok(id)
            }
        })
        .collect::<Result<BTreeSet<_>, _>>()?;

    let chaninp_options =
        ChaninpParseOptions::compatibility(watershed_channel.ipeak, watershed_channel.nchan);

    let chaninp = parse_chaninp_from_path(
        &chaninp_path_for_parse,
        chaninp_options,
        &valid_channel_element_ids,
    )
    .map_err(|error| {
        format!(
            "CLIWAT-E-012 failed parsing chan.inp {}: {error}",
            chaninp_path_for_parse.display()
        )
    })?;
    sidecar_warnings.extend(chaninp.warnings.iter().map(format_chaninp_warning));
    let chaninp = Some(chaninp);
    let groundwater_authority = watershed_groundwater_authority_from_gwcoeff(
        runfile.gwcoeff_path.as_deref(),
        sidecar_policy,
    )?;

    let mut network_frame = WatershedNetworkFrame::from_parsed_inputs(
        topology.clone(),
        chaninp,
        watershed_channel,
        slope,
        watershed_impoundment,
        DEFAULT_DTCHR_SECONDS,
        DEFAULT_NTCHR,
    )
    .map_err(|error| {
        format!("CLIWAT-E-013 failed building typed watershed network frame: {error}")
    })?;
    network_frame.configure_groundwater_baseflow_routing(groundwater_authority);

    let contributor_hillslopes = contributor_hillslope_ids(&topology);
    for hillslope_id in &contributor_hillslopes {
        if !runfile.hillslope_blocks_by_id.contains_key(hillslope_id) {
            return Err(format!(
                "CLIWAT-E-016 missing hillslopes_block entry for contributor hillslope id {hillslope_id}"
            ));
        }
    }

    finish_watershed_plan(
        output_dir,
        sidecar_policy,
        legacy_sidecar_discovery,
        runfile,
        run_plan,
        supervisor_started,
        topology_validation,
        network_frame,
        sidecar_warnings,
    )
}

#[allow(
    clippy::needless_pass_by_value,
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::similar_names
)]
fn finish_watershed_plan(
    output_dir: &Path,
    sidecar_policy: SidecarPolicy,
    legacy_sidecar_discovery: bool,
    runfile: WatershedRunfileResolved,
    run_plan: &WatershedRunPlan,
    supervisor_started: Instant,
    topology_validation: TopologyValidationReport,
    mut network_frame: WatershedNetworkFrame,
    sidecar_warnings: Vec<String>,
) -> Result<(), String> {
    let worker_report =
        run_plan.execute_hillslope_jobs(sidecar_policy, legacy_sidecar_discovery)?;
    let pass_inventory_started = Instant::now();
    let pass_inventory = run_plan.validate_pass_inventory()?;
    let pass_inventory_elapsed_ms = pass_inventory_started.elapsed().as_millis();

    if pass_inventory
        .entries()
        .iter()
        .any(|entry| entry.native_history.is_some())
    {
        return finish_native_watershed_history(
            output_dir,
            sidecar_policy,
            legacy_sidecar_discovery,
            &runfile,
            run_plan,
            supervisor_started,
            &topology_validation,
            network_frame,
            &sidecar_warnings,
            &worker_report,
            &pass_inventory,
            pass_inventory_elapsed_ms,
        );
    }

    let routing_input_started = Instant::now();
    let mut routed_particle_class_count = 0_usize;
    for entry in pass_inventory.entries() {
        let hillslope_id = entry.hillslope_id;
        let class_count = usize::from(entry.npart);
        routed_particle_class_count = routed_particle_class_count.max(class_count);
        let manifest_area_m2 = validate_contributor_mofe_metadata(
            hillslope_id,
            entry.nofe,
            entry.manifest_file_path.as_deref(),
        )?;

        let block = runfile
            .hillslope_blocks_by_id
            .get(&hillslope_id)
            .ok_or_else(|| {
                format!(
                    "CLIWAT-E-016 missing hillslopes_block entry for hillslope id {hillslope_id}"
                )
            })?;
        let area_m2 = if let Some(source_runfile) = block.run_file_path.as_deref() {
            Some(hillslope_area_m2_from_source_runfile(source_runfile)?)
        } else {
            manifest_area_m2
        };
        let (
            peak,
            duration,
            generated_baseflow_m3,
            groundwater_deep_seepage_m3,
            total_detachment,
            total_deposition,
            typed_sediment_concentrations,
            typed_particle_diameters,
            typed_particle_flow_fractions,
            hourly_runoff_volume_m3,
            hourly_lateral_volume_m3,
            hourly_sediment_mass_kg,
        ) = match entry.latest_event_state.as_ref().ok_or_else(|| format!(
            "CLIWAT-E-051 native HBP inventory reached legacy latest-event routing for hillslope {hillslope_id}"
        ))? {
            HbpLatestEventState::EventPayload(payload) => {
                let sediment_concentrations = &payload.sediment_concentration_kg_m3;
                let particle_diameters = &payload.particle_diameter_m;
                let particle_flow_fractions = &payload.particle_flow_fraction;
                let mut typed_sediment_concentrations = Vec::with_capacity(class_count);
                let mut typed_particle_diameters = Vec::with_capacity(class_count);
                let mut typed_particle_flow_fractions = Vec::with_capacity(class_count);

                for class_index in 1..=class_count {
                    let concentration = sediment_concentrations
                        .get(class_index - 1)
                        .copied()
                        .ok_or_else(|| {
                            format!(
                                "CLIWAT-E-018 missing sediment_concentration_kg_m3 class={class_index} for hillslope {hillslope_id}"
                            )
                        })?;
                    let particle_diameter = particle_diameters
                        .get(class_index - 1)
                        .copied()
                        .ok_or_else(|| {
                            format!(
                                "CLIWAT-E-018 missing particle_diameter_m class={class_index} for hillslope {hillslope_id}"
                            )
                        })?;
                    let fraction = particle_flow_fractions
                        .get(class_index - 1)
                        .copied()
                        .ok_or_else(|| {
                            format!(
                                "CLIWAT-E-018 missing particle_flow_fraction class={class_index} for hillslope {hillslope_id}"
                            )
                        })?;
                    typed_sediment_concentrations.push(concentration);
                    typed_particle_diameters.push(particle_diameter);
                    typed_particle_flow_fractions.push(fraction);
                }

                (
                    payload.peak_runoff_m3_s,
                    payload.duration_seconds,
                    payload.baseflow_volume_m3,
                    payload.deep_seepage_volume_m3,
                    payload.total_detachment_kg,
                    payload.total_deposition_kg,
                    typed_sediment_concentrations,
                    typed_particle_diameters,
                    typed_particle_flow_fractions,
                    payload.hourly_runoff_volume_m3.clone(),
                    Vec::new(),
                    payload.hourly_sediment_mass_kg.clone(),
                )
            }
            HbpLatestEventState::NoEvent(no_event) => (
                0.0,
                0.0,
                no_event.baseflow_volume_m3,
                no_event.deep_seepage_volume_m3,
                0.0,
                0.0,
                vec![0.0; class_count],
                entry.particle_diameter_m.clone(),
                vec![0.0; class_count],
                Vec::new(),
                Vec::new(),
                Vec::new(),
            ),
        };

        network_frame.add_hillslope_contribution(HillslopeContribution {
            hillslope_id,
            area_m2,
            peak_runoff_m3_s: peak,
            duration_seconds: duration,
            generated_baseflow_m3,
            groundwater_deep_seepage_m3,
            total_detachment_kg: total_detachment,
            total_deposition_kg: total_deposition,
            sediment_concentration_kg_m3: typed_sediment_concentrations,
            particle_diameter_m: typed_particle_diameters,
            particle_flow_fraction: typed_particle_flow_fractions,
            hourly_runoff_volume_m3,
            hourly_lateral_volume_m3,
            hourly_sediment_mass_kg,
        });
    }
    if routed_particle_class_count > 1 {
        project_channel_crfrac_from_watershed_soil(
            &mut network_frame,
            &runfile.soil_path,
            routed_particle_class_count,
            sidecar_policy,
        )?;
    }
    let routing_input_elapsed_ms = routing_input_started.elapsed().as_millis();

    let watershed_dispatch_started = Instant::now();
    let report = execute_watershed_dispatch_with_frame(&mut network_frame, &topology_validation)
        .map_err(|error| format!("CLIWAT-E-019 watershed execution failed: {error}"))?;
    let watershed_dispatch_elapsed_ms = watershed_dispatch_started.elapsed().as_millis();

    if !report.dispatch_report.is_success() {
        return Err(format!(
            "CLIWAT-E-020 watershed dispatch reported failure (message_id={})",
            report.dispatch_report.dispatch_status.message_id()
        ));
    }

    for warning in sidecar_warnings {
        eprintln!("sidecar-warning: {warning}");
    }

    let publication_frame = network_frame
        .publish_typed_routing_report(&report)
        .map_err(|error| format!("CLIWAT-E-019 watershed publication failed: {error}"))?;
    let output_publication_started = Instant::now();
    write_typed_publication_parquet_outputs(&runfile.outputs, &[publication_frame])
        .map_err(|error| format!("CLIWAT-E-034 watershed output writer failure: {error}"))?;
    let output_publication_elapsed_ms = output_publication_started.elapsed().as_millis();
    write_watershed_supervisor_timing(
        output_dir,
        runfile.run_name.as_str(),
        sidecar_policy,
        legacy_sidecar_discovery,
        &worker_report,
        WatershedSupervisorTiming {
            pass_inventory: pass_inventory_elapsed_ms,
            routing_input: routing_input_elapsed_ms,
            watershed_dispatch: watershed_dispatch_elapsed_ms,
            output_publication: output_publication_elapsed_ms,
            total: supervisor_started.elapsed().as_millis(),
        },
    )?;

    Ok(())
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
#[expect(
    clippy::float_cmp,
    reason = "Frozen native receiver routing globals are exact authenticated profile primitives."
)]
fn finish_native_watershed_history(
    output_dir: &Path,
    sidecar_policy: SidecarPolicy,
    legacy_sidecar_discovery: bool,
    runfile: &WatershedRunfileResolved,
    _run_plan: &WatershedRunPlan,
    supervisor_started: Instant,
    topology_validation: &TopologyValidationReport,
    mut network_frame: WatershedNetworkFrame,
    sidecar_warnings: &[String],
    worker_report: &HillslopeWorkerPoolReport,
    pass_inventory: &openwepp_runner::PassInventory,
    pass_inventory_elapsed_ms: u128,
) -> Result<(), String> {
    use std::io::Write;
    if pass_inventory.entries().len() != 1 {
        return Err(
            "CLIWAT-E-051 native receiver requires exactly one complete native HBP inventory entry"
                .to_string(),
        );
    }
    let entry = &pass_inventory.entries()[0];
    let history = entry
        .native_history
        .as_ref()
        .ok_or_else(|| "CLIWAT-E-051 native/legacy inventory mix is unsupported".to_string())?;
    let receiver = runfile.native_receiver.as_ref().ok_or_else(|| {
        "CLIWAT-E-051 native HBP requires retained validated receiver authority".to_string()
    })?;
    if receiver.hillslope_id != entry.hillslope_id
        || history.context.run_id != receiver.native_run_id
        || history.context.descriptor_sha256 != receiver.descriptor_sha256
        || history.context.terminal_receiver.receiver_profile_sha256 != receiver.profile_sha256
        || history.context.terminal_receiver.channel_id != receiver.channel_id
        || history.context.terminal_receiver.watershed_element_id != receiver.structure_element_id
        || history.context.expected_days.len() != receiver.days.len()
    {
        return Err("CLIWAT-E-051 native HBP/receiver identity custody mismatch".to_string());
    }
    if history.days.len() != 2 || history.context.expected_days.len() != history.days.len() {
        return Err(
            "CLIWAT-E-051 native receiver requires the declared complete two-day chronology"
                .to_string(),
        );
    }
    if !runfile
        .hillslope_blocks_by_id
        .contains_key(&entry.hillslope_id)
    {
        return Err(format!(
            "CLIWAT-E-016 missing hillslopes_block entry for native hillslope {}",
            entry.hillslope_id
        ));
    }
    let native_area_m2 = history
        .context
        .lanes
        .iter()
        .try_fold(0.0_f64, |sum, lane| {
            if !lane.binding.area_m2.is_finite() || lane.binding.area_m2 <= 0.0 {
                Err("CLIWAT-E-051 native HBP has invalid lane contributing area".to_string())
            } else {
                Ok(sum + lane.binding.area_m2)
            }
        })?;
    if !native_area_m2.is_finite() || native_area_m2 <= 0.0 {
        return Err("CLIWAT-E-051 native HBP contributing area is invalid".to_string());
    }
    let area_m2 = Some(native_area_m2);
    if (native_area_m2 - receiver.contributing_hillslope_area_m2).abs() > 1.0e-12 {
        return Err(
            "CLIWAT-E-051 native HBP lane-area sum differs from receiver authority".to_string(),
        );
    }
    if !exact_positive_zero(network_frame.routing_globals.cbase)
        || !matches!(
            network_frame.routing_globals.groundwater_baseflow,
            WatershedGroundwaterRoutingAuthority::Disabled
        )
    {
        return Err(
            "CLIWAT-E-051 native receiver requires parsed cbase=+0 and disabled groundwater"
                .to_string(),
        );
    }
    if network_frame.routing_globals.ipeak != 3
        || network_frame.routing_globals.dtchr_seconds != 600.0
        || network_frame.routing_globals.ntchr != 144.0
    {
        return Err(
            "CLIWAT-E-051 native receiver routing globals differ from frozen profile".to_string(),
        );
    }
    let channel = network_frame
        .channel_controls
        .get(&receiver.channel_id)
        .ok_or_else(|| {
            "CLIWAT-E-051 native receiver channel is absent from parsed controls".to_string()
        })?;
    let terminal = channel
        .segment_points
        .last()
        .ok_or_else(|| "CLIWAT-E-051 native receiver channel has no parsed geometry".to_string())?;
    // Parsed channel controls retain the pinned WEPP 3.281 ft/m projection.
    let width_m = terminal.width_b_ft / 3.281;
    if (channel.length_m - receiver.channel_length_m).abs() > 1.0e-12
        || (width_m - receiver.channel_bottom_width_m).abs() > 1.0e-12
        || (terminal.slope - receiver.channel_slope).abs() > 1.0e-12
        || (channel.length_m * width_m - receiver.channel_bed_area_m2).abs() > 1.0e-12
    {
        return Err(format!(
            "CLIWAT-E-051 parsed channel geometry differs from native receiver authority: parsed_length={} expected_length={} parsed_width={} expected_width={} parsed_slope={} expected_slope={}",
            channel.length_m,
            receiver.channel_length_m,
            width_m,
            receiver.channel_bottom_width_m,
            terminal.slope,
            receiver.channel_slope
        ));
    }
    if channel.ishape != 2
        || channel.icntrl != 1
        || channel.ienslp != 1
        || channel.flgout != 0
        || channel.chnz != 1.0
        || !exact_positive_zero(channel.chnk)
        || channel.chnedm != 0.0
        || channel.chneds != 0.0
        || (channel.chnn - 0.04).abs() > 1.0e-12
        || (channel.chnnbr - 0.04).abs() > 1.0e-12
        || (channel.ctlz - 1.0).abs() > 1.0e-12
        || (channel.chntcr - 19.0).abs() > 1.0e-12
        || (channel.ctlslp - 0.02).abs() > 1.0e-12
        || (channel.ctln - 0.04).abs() > 1.0e-12
    {
        return Err("CLIWAT-E-051 parsed channel material/shape controls differ from impermeable receiver authority".to_string());
    }
    let class_count = history.particle_diameter_m.len();
    validate_routed_particle_class_count(class_count)?;
    project_channel_crfrac_from_watershed_soil(
        &mut network_frame,
        &runfile.soil_path,
        class_count,
        sidecar_policy,
    )?;

    let routing_input_started = Instant::now();
    let mut publication_frames = Vec::with_capacity(history.days.len());
    let mut receipt_days = Vec::with_capacity(history.days.len());
    network_frame.begin_native_impermeable_receiver_dispatch();
    let watershed_dispatch_started = Instant::now();
    for (day_index, day) in history.days.iter().enumerate() {
        let receiver_day = receiver.days.get(day_index).ok_or_else(|| {
            format!("CLIWAT-E-051 receiver day missing at native chronology index {day_index}")
        })?;
        if day.expected_day.lower.utc_date != receiver_day.date {
            return Err(format!(
                "CLIWAT-E-051 native HBP/receiver date mismatch at index {day_index}"
            ));
        }
        let receiver_capsule = NativeImpermeableReceiverDay::admitted(
            receiver.profile_sha256.clone(),
            receiver.channel_id,
            receiver_day.date.clone(),
            0.0,
            receiver.xsm_m,
            0.0,
            [
                receiver_day.p_m,
                receiver_day.plaint_m,
                receiver_day.resint_m,
                receiver_day.snowmelt_m,
                receiver_day.irrigation_m,
                receiver_day.evaporation_m,
                receiver_day.condensation_m,
            ],
            receiver.cbase_m3_s_m2,
            receiver.channel_length_m,
            receiver.channel_bottom_width_m,
            receiver.channel_slope,
            receiver.channel_bed_area_m2,
        )
        .map_err(|error| {
            format!("CLIWAT-E-051 native receiver authority admission failed: {error}")
        })?;
        network_frame
            .bind_native_impermeable_receiver_day(receiver_capsule)
            .map_err(|error| {
                format!("CLIWAT-E-051 native receiver authority bind failed: {error}")
            })?;
        if day.hourly_surface_volume_m3.len() != 24
            || day.hourly_lateral_volume_m3.len() != 24
            || day.hourly_sediment_mass_kg.len() != 24
        {
            return Err(format!(
                "CLIWAT-E-051 native day {day_index} has malformed hourly cardinality"
            ));
        }
        for (field, values) in [
            ("surface", &day.hourly_surface_volume_m3),
            ("lateral", &day.hourly_lateral_volume_m3),
            ("sediment", &day.hourly_sediment_mass_kg),
        ] {
            if values
                .iter()
                .any(|value| !value.is_finite() || *value < 0.0)
            {
                return Err(format!(
                    "CLIWAT-E-051 native day {day_index} has invalid hourly {field} value"
                ));
            }
        }
        network_frame.hillslope_contributions.clear();
        network_frame.add_hillslope_contribution(HillslopeContribution {
            hillslope_id: entry.hillslope_id,
            area_m2,
            peak_runoff_m3_s: day.peak_surface_runoff_m3_s,
            duration_seconds: day.duration_seconds,
            generated_baseflow_m3: 0.0,
            groundwater_deep_seepage_m3: 0.0,
            total_detachment_kg: day.total_detachment_kg,
            total_deposition_kg: day.total_deposition_kg,
            sediment_concentration_kg_m3: day.sediment_concentration_kg_m3.clone(),
            particle_diameter_m: history.particle_diameter_m.clone(),
            particle_flow_fraction: day.particle_flow_fraction.clone(),
            hourly_runoff_volume_m3: day.hourly_surface_volume_m3.clone(),
            hourly_lateral_volume_m3: day.hourly_lateral_volume_m3.clone(),
            hourly_sediment_mass_kg: day.hourly_sediment_mass_kg.clone(),
        });
        let report = execute_watershed_dispatch_with_frame(&mut network_frame, topology_validation)
            .map_err(|error| {
                format!("CLIWAT-E-019 native day {day_index} watershed execution failed: {error}")
            })?;
        if !report.dispatch_report.is_success() {
            return Err(format!(
                "CLIWAT-E-020 native day {day_index} watershed dispatch failure"
            ));
        }
        let mut publication = network_frame
            .publish_typed_routing_report(&report)
            .map_err(|error| {
                format!("CLIWAT-E-019 native day {day_index} watershed publication failed: {error}")
            })?;
        let date = &day.expected_day.lower.utc_date;
        let mut pieces = date.split('-');
        let year = pieces.next().and_then(|value| value.parse::<i16>().ok());
        let month = pieces.next().and_then(|value| value.parse::<i8>().ok());
        let day_of_month = pieces.next().and_then(|value| value.parse::<i8>().ok());
        let (Some(year), Some(month), Some(day_of_month)) = (year, month, day_of_month) else {
            return Err(format!(
                "CLIWAT-E-051 native day {day_index} has invalid calendar date {date}"
            ));
        };
        if pieces.next().is_some() {
            return Err(format!(
                "CLIWAT-E-051 native day {day_index} has invalid calendar date {date}"
            ));
        }
        publication.year = year;
        publication.water_year = year;
        publication.element_id = i32::try_from(receiver.structure_element_id)
            .map_err(|_| "CLIWAT-E-051 native receiver structure element overflow".to_string())?;
        if publication.element_id
            != i32::try_from(receiver.structure_element_id).map_err(|_| {
                "CLIWAT-E-051 native receiver structure element overflow".to_string()
            })?
        {
            return Err(
                "CLIWAT-E-051 native receiver public element identity mismatch".to_string(),
            );
        }
        publication.simulation_year = i16::try_from(day.sim_year_index)
            .map_err(|_| format!("CLIWAT-E-051 native day {day_index} simulation year overflow"))?;
        publication.sim_day_index = i32::try_from(day_index + 1)
            .map_err(|_| "CLIWAT-E-051 native day index overflow".to_string())?;
        publication.julian = i16::try_from(day.julian_day)
            .map_err(|_| format!("CLIWAT-E-051 native day {day_index} Julian overflow"))?;
        publication.month = month;
        publication.day_of_month = day_of_month;
        let routed = network_frame
            .routed_channels
            .get(&receiver.channel_id)
            .ok_or_else(|| {
                "CLIWAT-E-051 native receiver routed channel state is missing".to_string()
            })?;
        let water = routed.interval_water_state.as_ref().ok_or_else(|| {
            "CLIWAT-E-051 native receiver interval water observation is missing".to_string()
        })?;
        let sediment = routed.interval_sediment_state.as_ref().ok_or_else(|| {
            "CLIWAT-E-051 native receiver interval sediment observation is missing".to_string()
        })?;
        if water.qin_m3_s.len() != 144
            || water.qlat_total_m3_s.len() != 144
            || water.q1_m3_s.len() != 144
            || water.storage_change_m3.len() != 144
            || sediment.intervals.len() != 144
        {
            return Err(
                "CLIWAT-E-051 native receiver requires a complete 144-slot channel grid"
                    .to_string(),
            );
        }
        if water.hourly_local_surface_m3.len() != 24 || water.hourly_local_lateral_m3.len() != 24 {
            return Err(
                "CLIWAT-E-051 native receiver lacks separate consumed hourly water operands"
                    .to_string(),
            );
        }
        let intervals = (0..144).map(|index| {
            let ledger = &sediment.intervals[index];
            json!({"index":index,"hbp_hour_index":index / 6,"dt_s":water.dtchr_seconds,
                "qin_m3_s":water.qin_m3_s[index],"qlat_m3_s":water.qlat_total_m3_s[index],
                "qout_m3_s":water.q1_m3_s[index],"storage_change_m3":water.storage_change_m3[index],
                "ingress_kg":ledger.inlet_kg,"lateral_ingress_kg":ledger.lateral_kg,
                "detachment_kg":ledger.detached_kg,"deposition_kg":ledger.deposited_kg,"egress_kg":ledger.egress_kg})
        }).collect::<Vec<_>>();
        let transmission = water.transmission_receipt.as_ref().ok_or_else(|| {
            "CLIWAT-E-051 native receiver routed channel lacks transmission receipt".to_string()
        })?;
        if transmission.profile_digest != receiver.profile_sha256
            || transmission.channel_id != receiver.channel_id
            || transmission.date != receiver_day.date
        {
            return Err(
                "CLIWAT-E-051 native receiver transmission receipt identity mismatch".to_string(),
            );
        }
        let storage_closure_kind = if routed.peak_discharge_m3_s <= 1.0e-12 {
            "zero_peak_retention"
        } else {
            "kw_terminal_manning_mean"
        };
        receipt_days.push(json!({"date": receiver_day.date,
            "physical_surface_inflow_m3": day.terminal_surface_volume_m3,
            "physical_lateral_inflow_m3": day.terminal_lateral_volume_m3,
            "hourly_local_surface_m3":water.hourly_local_surface_m3,
            "hourly_local_lateral_m3":water.hourly_local_lateral_m3,
            "initial_storage_m3": water.initial_storage_m3,
            "final_storage_m3":water.final_storage_m3,"outlet_m3":routed.channel_outflow_m3,
            "transmission_receipt":{"profile_digest":transmission.profile_digest,"channel_id":transmission.channel_id,"date":transmission.date,"external_volume_m3":transmission.external_volume_m3,"tstar":transmission.tstar,"potinf_m3":transmission.potinf_m3,"avwat_m":transmission.avwat_m,"pre_routing_runoff_volume_m3":transmission.pre_routing_runoff_volume_m3,"transmission_loss_m3":transmission.transmission_loss_m3,"closure_residual_m3":transmission.closure_residual_m3},
            "transmission_loss_m3":routed.channel_loss_m3,"baseflow_m3":routed.channel_baseflow_m3,"storage_closure_kind":storage_closure_kind,
            "excluded_fluxes":{"p_m":receiver_day.p_m,"plaint_m":receiver_day.plaint_m,"resint_m":receiver_day.resint_m,"snowmelt_m":receiver_day.snowmelt_m,"irrigation_m":receiver_day.irrigation_m,"evaporation_m":receiver_day.evaporation_m,"condensation_m":receiver_day.condensation_m},
            "class_ingress_kg":sediment.daily_inlet_kg,"class_lateral_ingress_kg":sediment.daily_lateral_kg,
            "class_detachment_kg":sediment.daily_detached_kg,"class_deposition_kg":sediment.daily_deposited_kg,"class_egress_kg":sediment.daily_egress_kg,
            "wave1_diagnostic_refusals":day.refusal_receipts.iter().map(|receipt| json!({
                "hour":receipt.hour,"upper_lane":0,"refusing_lane":1,
                "diagnostic":"erosion.wave1.flux_closure","refusal_count":1,
                "discarded_lane_quanta":2,"upper_candidate_disposition":"discarded",
                "upper_active":receipt.upper_active,"lower_result_status":"unavailable",
                "widths_m":receipt.widths_m,"attempted_lower_inflow":receipt.attempted_lower_inflow,
                "discarded_upper_totals":receipt.upper_totals,
            })).collect::<Vec<_>>(),
            "terminal_spatial_m3_s":water.terminal_spatial_m3_s,"intervals":intervals}));
        let class_egress_kg: [f64; 5] =
            sediment.daily_egress_kg.clone().try_into().map_err(|_| {
                "CLIWAT-E-051 native receiver requires exactly five routed sediment classes"
                    .to_string()
            })?;
        let particle_diameter_m: [f64; 5] = history
            .particle_diameter_m
            .clone()
            .try_into()
            .map_err(|_| {
                "CLIWAT-E-051 native receiver requires exactly five particle diameters".to_string()
            })?;
        publication_frames.push(NativeLossPublicationFrame {
            // `channel_inflow_m3` includes carried `sinit`; loss-table upland
            // charge is the authenticated external rvolon receipt only.
            hill: NativeHillLossOperands {
                hillslope_id: i32::try_from(entry.hillslope_id)
                    .map_err(|_| "CLIWAT-E-051 hillslope id overflow".to_string())?,
                area_m2: native_area_m2,
                runoff_m3: day.terminal_surface_volume_m3,
                subrunoff_m3: day.terminal_lateral_volume_m3,
                baseflow_m3: 0.0,
                detachment_kg: day.total_detachment_kg,
                deposition_kg: day.total_deposition_kg,
                yield_kg: day.hourly_sediment_mass_kg.iter().sum(),
            },
            channel: NativeChannelLossOperands {
                element_id: publication.element_id,
                channel_id: publication.channel_id,
                discharge_m3: routed.channel_outflow_m3,
                subrunoff_m3: water.hourly_local_lateral_m3.iter().sum(),
                yield_kg: routed.sediment_yield_kg,
                soil_loss_kg: sediment.daily_detached_kg.iter().sum(),
                external_runon_m3: transmission.external_volume_m3,
            },
            class_egress_kg,
            particle_diameter_m,
            daily: publication,
        });
    }
    let watershed_dispatch_elapsed_ms = watershed_dispatch_started.elapsed().as_millis();
    let routing_input_elapsed_ms = routing_input_started.elapsed().as_millis();
    for warning in sidecar_warnings {
        eprintln!("sidecar-warning: {warning}");
    }
    let output_publication_started = Instant::now();
    let declared_simulation_years = history
        .days
        .iter()
        .map(|day| day.sim_year_index)
        .collect::<BTreeSet<_>>()
        .len();
    let expected_dates = history
        .days
        .iter()
        .map(|day| {
            let mut parts = day.expected_day.lower.utc_date.split('-');
            let year = parts.next().and_then(|value| value.parse::<i16>().ok());
            let month = parts.next().and_then(|value| value.parse::<i8>().ok());
            let day_of_month = parts.next().and_then(|value| value.parse::<i8>().ok());
            match (year, month, day_of_month, parts.next()) {
                (Some(year), Some(month), Some(day_of_month), None) => {
                    Ok((year, month, day_of_month))
                }
                _ => Err(
                    "CLIWAT-E-051 native HBP has invalid authenticated expected date".to_string(),
                ),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    let expected_simulation_years = history
        .days
        .iter()
        .map(|day| {
            i16::try_from(day.sim_year_index)
                .map_err(|_| "CLIWAT-E-051 native expected simulation year overflow".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    write_native_typed_publication_parquet_outputs(
        &runfile.outputs,
        &publication_frames,
        declared_simulation_years,
        &expected_dates,
        &expected_simulation_years,
    )
    .map_err(|error| format!("CLIWAT-E-034 native watershed output writer failure: {error}"))?;
    let receipt_path = entry
        .pass_file_path
        .parent()
        .ok_or_else(|| "CLIWAT-E-051 native pass has no receipt parent".to_string())?
        .join("receiver-receipt.json");
    let receipt = json!({"schema":"openwepp.native-watershed-receiver-receipt","version":1,
        "hbp_path":entry.pass_file_path,"hbp_sha256":entry.pass_sha256,"profile_path":receiver.profile_path,"receiver_profile_sha256":receiver.profile_sha256,
        "native_run_id":receiver.native_run_id,"hillslope_id":entry.hillslope_id,"channel_id":receiver.channel_id,
        "structure_element_id":receiver.structure_element_id,"days":receipt_days});
    let receipt_bytes = serde_json::to_vec_pretty(&receipt)
        .map_err(|error| format!("CLIWAT-E-034 native receipt serialization: {error}"))?;
    let receipt_stage = receipt_path.with_extension("json.stage");
    let mut receipt_file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&receipt_stage)
        .map_err(|error| {
            format!(
                "CLIWAT-E-034 native receipt stage create {}: {error}",
                receipt_stage.display()
            )
        })?;
    receipt_file.write_all(&receipt_bytes).map_err(|error| {
        format!(
            "CLIWAT-E-034 native receipt stage write {}: {error}",
            receipt_stage.display()
        )
    })?;
    receipt_file.sync_all().map_err(|error| {
        format!(
            "CLIWAT-E-034 native receipt stage sync {}: {error}",
            receipt_stage.display()
        )
    })?;
    drop(receipt_file);
    fs::hard_link(&receipt_stage, &receipt_path).map_err(|error| {
        format!(
            "CLIWAT-E-034 native receipt create-only publish {}: {error}",
            receipt_path.display()
        )
    })?;
    fs::remove_file(&receipt_stage).map_err(|error| {
        format!(
            "CLIWAT-E-034 native receipt stage cleanup {}: {error}",
            receipt_stage.display()
        )
    })?;
    let output_publication_elapsed_ms = output_publication_started.elapsed().as_millis();
    write_watershed_supervisor_timing(
        output_dir,
        runfile.run_name.as_str(),
        sidecar_policy,
        legacy_sidecar_discovery,
        worker_report,
        WatershedSupervisorTiming {
            pass_inventory: pass_inventory_elapsed_ms,
            routing_input: routing_input_elapsed_ms,
            watershed_dispatch: watershed_dispatch_elapsed_ms,
            output_publication: output_publication_elapsed_ms,
            total: supervisor_started.elapsed().as_millis(),
        },
    )?;
    Ok(())
}

fn format_chaninp_warning(warning: &ChaninpWarning) -> String {
    match warning.line {
        Some(line) => format!(
            "chan.inp {} line {} {}",
            warning.code.as_str(),
            line,
            warning.message
        ),
        None => format!("chan.inp {} {}", warning.code.as_str(), warning.message),
    }
}

fn project_channel_crfrac_from_watershed_soil(
    frame: &mut WatershedNetworkFrame,
    soil_path: &Path,
    routed_particle_class_count: usize,
    sidecar_policy: SidecarPolicy,
) -> Result<(), String> {
    validate_routed_particle_class_count(routed_particle_class_count)?;
    let soil = parse_watershed_crfrac_soil(soil_path, sidecar_policy)?;
    project_channel_crfrac_from_soil_profile(&mut frame.channel_controls, &soil)
}

fn project_channel_crfrac_from_soil_profile(
    channel_controls: &mut BTreeMap<u32, WatershedChannelControlRecord>,
    soil: &openwepp_input_contract::parsers::soil::SoilProfile,
) -> Result<(), String> {
    for (channel_offset, (channel_id, control)) in channel_controls.iter_mut().enumerate() {
        let ofe = soil.ofes.get(channel_offset).ok_or_else(|| {
            format!(
                "CLIWAT-E-018 watershed soil authority has {} OFEs but channel {channel_id} requires channel index {}",
                soil.ofes.len(),
                channel_offset + 1
            )
        })?;
        let layer = ofe.layers.first().ok_or_else(|| {
            format!(
                "CLIWAT-E-018 watershed soil authority OFE {} has no surface layer for channel {channel_id}",
                channel_offset + 1
            )
        })?;
        let sand = layer.sand_pct / 100.0;
        let clay = layer.clay_pct / 100.0;
        let silt = 1.0 - sand - clay;
        let classes = erosion_particle_composition(&ErosionTextureInputs {
            sand,
            clay,
            silt,
            orgmat: layer.orgmat_pct / 100.0,
        })
        .map_err(|error| {
            format!(
                "CLIWAT-E-018 failed deriving channel {channel_id} prtcmp/crfrac authority: {error}"
            )
        })?;
        control.crfrac = classes.iter().map(|class| class.frac).collect();
    }
    Ok(())
}

fn validate_routed_particle_class_count(routed_particle_class_count: usize) -> Result<(), String> {
    if routed_particle_class_count > 5 {
        return Err(format!(
            "CLIWAT-E-018 watershed channel particle class count {routed_particle_class_count} exceeds the five-class prtcmp authority"
        ));
    }
    Ok(())
}

fn parse_watershed_crfrac_soil(
    soil_path: &Path,
    sidecar_policy: SidecarPolicy,
) -> Result<openwepp_input_contract::parsers::soil::SoilProfile, String> {
    let soil_payload = fs::read_to_string(soil_path).map_err(|error| {
        format!(
            "CLIWAT-E-018 failed reading watershed soil authority {}: {error}",
            soil_path.display()
        )
    })?;
    parse_soil(
        &soil_payload,
        SoilParserOptions {
            mode: sidecar_policy.as_soil_parser_mode(),
            allow_legacy_aliases: true,
            expected_topology_count: None,
            topology_scope: None,
        },
    )
    .map_err(|error| {
        format!(
            "CLIWAT-E-018 failed parsing watershed soil authority {}: {error}",
            soil_path.display()
        )
    })
}

#[derive(Debug, Clone, Copy)]
struct WatershedSupervisorTiming {
    pass_inventory: u128,
    routing_input: u128,
    watershed_dispatch: u128,
    output_publication: u128,
    total: u128,
}

fn write_watershed_supervisor_timing(
    output_dir: &Path,
    run_name: &str,
    sidecar_policy: SidecarPolicy,
    legacy_sidecar_discovery: bool,
    worker_report: &HillslopeWorkerPoolReport,
    timing: WatershedSupervisorTiming,
) -> Result<(), String> {
    let path = output_dir.join("watershed-supervisor.timing.json");
    let payload = json!({
        "schema": "openwepp-watershed-supervisor-timing-v1",
        "run_name": run_name,
        "sidecar_policy": format!("{sidecar_policy:?}"),
        "legacy_sidecar_discovery": legacy_sidecar_discovery,
        "worker_pool": {
            "requested_jobs": worker_report.requested_jobs,
            "worker_count": worker_report.worker_count,
            "launched_jobs": worker_report.launched_jobs,
            "completed_jobs": worker_report.completed_jobs,
            "skipped_jobs": worker_report.skipped_jobs,
            "elapsed_ms": worker_report.elapsed_ms,
        },
        "pass_inventory_elapsed_ms": timing.pass_inventory,
        "routing_input_elapsed_ms": timing.routing_input,
        "watershed_dispatch_elapsed_ms": timing.watershed_dispatch,
        "output_publication_elapsed_ms": timing.output_publication,
        "total_elapsed_ms": timing.total,
    });
    let text = serde_json::to_string_pretty(&payload).map_err(|error| {
        format!("CLIWAT-E-034 failed serializing watershed supervisor timing: {error}")
    })?;
    fs::write(&path, text).map_err(|error| {
        format!(
            "CLIWAT-E-034 failed writing watershed supervisor timing {}: {error}",
            path.display()
        )
    })
}

fn resolve_run_file(run_dir: &Path, run_file: &Path) -> PathBuf {
    if run_file.is_absolute() {
        run_file.to_path_buf()
    } else {
        run_dir.join(run_file)
    }
}

fn resolve_cli_output_dir(output_dir: &Path) -> Result<PathBuf, String> {
    if output_dir.is_absolute() {
        Ok(output_dir.to_path_buf())
    } else {
        let current_dir = std::env::current_dir()
            .map_err(|error| format!("CLIWAT-E-003 failed resolving current directory: {error}"))?;
        Ok(current_dir.join(output_dir))
    }
}

fn parse_jobs_arg(value: &str) -> Result<usize, String> {
    let jobs = value
        .parse::<usize>()
        .map_err(|_| format!("CLIWAT-E-041 invalid --jobs value '{value}'"))?;
    if jobs == 0 {
        return Err("CLIWAT-E-041 --jobs must be greater than zero".to_string());
    }
    Ok(jobs)
}

fn default_hillslope_binary() -> Result<PathBuf, String> {
    let current_exe = std::env::current_exe()
        .map_err(|error| format!("CLIWAT-E-042 failed resolving current executable: {error}"))?;
    let binary_name = if cfg!(windows) {
        "openwepp-cli-hill.exe"
    } else {
        "openwepp-cli-hill"
    };
    let Some(parent) = current_exe.parent() else {
        return Err(format!(
            "CLIWAT-E-042 current executable has no parent directory: {}",
            current_exe.display()
        ));
    };
    Ok(parent.join(binary_name))
}

fn generated_hillslope_output_root(output_dir: &Path, hillslope_id: u32) -> PathBuf {
    output_dir
        .join("hillslope-jobs")
        .join(format!("H{hillslope_id}"))
}

fn build_watershed_run_plan(
    run_id: &str,
    jobs: usize,
    hillslope_binary: PathBuf,
    runfile: &WatershedRunfileResolved,
) -> Result<WatershedRunPlan, String> {
    let mut hillslope_jobs = Vec::new();
    let mut expected_passes = Vec::new();
    for (hillslope_id, block) in &runfile.hillslope_blocks_by_id {
        if !block.use_existing_pass_file {
            let Some(source_run_file_path) = block.run_file_path.as_ref() else {
                return Err(format!(
                    "CLIWAT-E-042 generated hillslope block {hillslope_id} is missing run_file"
                ));
            };
            let output_root = block
                .pass_file_path
                .parent()
                .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
            let Some(expected_manifest_file) = block.manifest_file_path.clone() else {
                return Err(format!(
                    "CLIWAT-E-042 generated hillslope block {hillslope_id} is missing manifest path"
                ));
            };
            let generated_run_file_name = if source_run_file_path
                .extension()
                .is_some_and(|extension| extension == "rme-plant-free")
            {
                format!("H{hillslope_id}.rme-plant-free")
            } else {
                format!("H{hillslope_id}.run.toml")
            };
            hillslope_jobs.push(HillslopeJob {
                hillslope_id: *hillslope_id,
                source_run_file_path: source_run_file_path.clone(),
                generated_run_file_path: output_root.join(generated_run_file_name),
                output_root: output_root.clone(),
                expected_pass_file: block.pass_file_path.clone(),
                expected_manifest_file,
                stdout_log_path: output_root.join(format!("H{hillslope_id}.stdout.log")),
                stderr_log_path: output_root.join(format!("H{hillslope_id}.stderr.log")),
                timing_path: output_root.join(format!("H{hillslope_id}.timing.json")),
                freshness_marker_path: output_root.join(format!("H{hillslope_id}.freshness")),
            });
        }
        let generated_output_root = generated_hillslope_output_root_for_pass(&block.pass_file_path);
        let native_history_required = !block.use_existing_pass_file
            && block
                .run_file_path
                .as_deref()
                .is_some_and(native_hillslope_runfile_selected);
        expected_passes.push(PassInventoryExpectation {
            hillslope_id: *hillslope_id,
            pass_file_path: block.pass_file_path.clone(),
            manifest_file_path: block.manifest_file_path.clone(),
            produced_by_job: !block.use_existing_pass_file,
            freshness_marker_path: (!block.use_existing_pass_file)
                .then(|| generated_output_root.join(format!("H{hillslope_id}.freshness"))),
            timing_path: (!block.use_existing_pass_file)
                .then(|| generated_output_root.join(format!("H{hillslope_id}.timing.json"))),
            native_history_required,
        });
    }

    WatershedRunPlan::new(
        run_id.to_string(),
        jobs,
        hillslope_binary,
        hillslope_jobs,
        expected_passes,
    )
}

fn native_hillslope_runfile_selected(path: &Path) -> bool {
    fs::read_to_string(path)
        .ok()
        .and_then(|payload| payload.parse::<toml::Value>().ok())
        .and_then(|document| {
            document
                .get("inputs")
                .and_then(toml::Value::as_table)
                .map(|inputs| inputs.contains_key("supplied_native_ground_v4"))
        })
        .unwrap_or(false)
}

fn hillslope_area_m2_from_source_runfile(source_runfile: &Path) -> Result<f64, String> {
    let payload = fs::read_to_string(source_runfile).map_err(|error| {
        format!(
            "CLIWAT-E-035 failed reading hillslope source runfile {} for area publication: {error}",
            source_runfile.display()
        )
    })?;
    let document = payload.parse::<toml::Value>().map_err(|error| {
        format!(
            "CLIWAT-E-035 invalid TOML in hillslope source runfile {} for area publication: {error}",
            source_runfile.display()
        )
    })?;
    let (unit_system, slope_path) = hillslope_source_area_inputs(source_runfile, &document)?;
    let slope = parse_slope_file(&slope_path, SlopeParserOptions::compatibility()).map_err(|error| {
        format!(
            "CLIWAT-E-035 failed parsing hillslope source slope {} for area publication: {error}",
            slope_path.display()
        )
    })?;
    let area_native = slope
        .ofes
        .iter()
        .map(|ofe| ofe.fwidth * ofe.slplen)
        .sum::<f64>();
    hillslope_area_m2_from_native(source_runfile, unit_system, area_native)
}

fn hillslope_source_area_inputs<'a>(
    source_runfile: &Path,
    document: &'a toml::Value,
) -> Result<(&'a str, PathBuf), String> {
    let unit_system = document
        .get("unit_system")
        .and_then(toml::Value::as_str)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-035 hillslope source runfile {} missing string unit_system",
                source_runfile.display()
            )
        })?;
    let slope_path = document
        .get("inputs")
        .and_then(toml::Value::as_table)
        .and_then(|inputs| inputs.get("slope"))
        .and_then(toml::Value::as_str)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-035 hillslope source runfile {} missing string inputs.slope",
                source_runfile.display()
            )
        })
        .map(|slope| resolve_runfile_relative_path(source_runfile, slope))?;
    Ok((unit_system, slope_path))
}

fn hillslope_area_m2_from_native(
    source_runfile: &Path,
    unit_system: &str,
    area_native: f64,
) -> Result<f64, String> {
    let area_m2 = match unit_system.trim().to_ascii_lowercase().as_str() {
        "metric" | "m" => area_native,
        "english" | "e" => area_native * SQUARE_FEET_TO_SQUARE_METERS,
        other => {
            return Err(format!(
                "CLIWAT-E-035 hillslope source runfile {} has unsupported unit_system '{}' for area publication",
                source_runfile.display(),
                other
            ));
        }
    };
    if !area_m2.is_finite() || area_m2 <= 0.0 {
        return Err(format!(
            "CLIWAT-E-035 hillslope source runfile {} produced invalid area_m2 {area_m2}",
            source_runfile.display()
        ));
    }
    Ok(area_m2)
}

fn generated_hillslope_output_root_for_pass(pass_file_path: &Path) -> PathBuf {
    pass_file_path
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

fn resolve_runfile_relative_path(run_file_path: &Path, candidate: &str) -> PathBuf {
    let candidate_path = PathBuf::from(candidate);
    if candidate_path.is_absolute() {
        candidate_path
    } else {
        run_file_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(candidate_path)
    }
}

fn resolve_required_runfile_path(
    run_file_path: &Path,
    candidate: &str,
    field: &'static str,
) -> Result<PathBuf, String> {
    let trimmed = candidate.trim();
    if trimmed.is_empty() {
        return Err(format!("CLIWAT-E-021 missing required non-empty {field}"));
    }
    Ok(resolve_runfile_relative_path(run_file_path, trimmed))
}

fn resolve_required_output_path(
    output_dir: &Path,
    candidate: &str,
    field: &'static str,
) -> Result<PathBuf, String> {
    let trimmed = candidate.trim();
    if trimmed.is_empty() {
        return Err(format!("CLIWAT-E-021 missing required non-empty {field}"));
    }
    let candidate_path = PathBuf::from(trimmed);
    if candidate_path.is_absolute() {
        Ok(candidate_path)
    } else {
        Ok(output_dir.join(candidate_path))
    }
}

fn resolve_optional_runfile_path(
    run_file_path: &Path,
    candidate: Option<&str>,
    field: &'static str,
) -> Result<Option<PathBuf>, String> {
    candidate.map_or(Ok(None), |value| {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            Err(format!("CLIWAT-E-021 {field} cannot be an empty string"))
        } else {
            Ok(Some(resolve_runfile_relative_path(run_file_path, trimmed)))
        }
    })
}

#[derive(Debug, Deserialize, Default)]
struct WatershedRunfileDocument {
    schema: String,
    run_name: String,
    unit_system: String,
    #[serde(default)]
    inputs: WatershedRunfileInputs,
    #[serde(default)]
    outputs: WatershedRunfileOutputs,
}

#[derive(Debug, Deserialize, Default)]
struct WatershedRunfileInputs {
    #[serde(default)]
    pw0_str: String,
    #[serde(default)]
    pw0_chn: String,
    #[serde(default)]
    pw0_imp: String,
    #[serde(default)]
    pw0_man: String,
    #[serde(default)]
    pw0_slp: String,
    #[serde(default)]
    pw0_cli: String,
    #[serde(default)]
    pw0_sol: String,
    #[serde(default)]
    native_watershed_receiver_profile: Option<String>,
    #[serde(default)]
    hillslopes_block: Vec<WatershedHillslopeBlock>,
    #[serde(default)]
    applicability: WatershedRunfileApplicability,
    chaninp: Option<String>,
    gwcoeff: Option<String>,
    tcr: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct WatershedRunfileApplicability {
    #[serde(default)]
    chapter13_small_watershed_intent: Option<bool>,
    #[serde(default)]
    allow_partial_area_response: Option<bool>,
    #[serde(default)]
    allow_headcutting: Option<bool>,
    #[serde(default)]
    allow_bank_sloughing: Option<bool>,
    #[serde(default)]
    allow_perennial_streams: Option<bool>,
}

#[derive(Debug, Deserialize, Default)]
struct WatershedRunfileOutputs {
    ebe_pw0: String,
    chan_out: String,
    chanwb: String,
    chnwb: String,
    soil_pw0: String,
    #[serde(default)]
    totalwatsed3: Option<String>,
    loss_hill: String,
    loss_chn: String,
    loss_out: String,
    loss_class_data: String,
    loss_all_years_hill: String,
    loss_all_years_chn: String,
    loss_all_years_out: String,
    loss_all_years_class_data: String,
}

#[derive(Debug, Deserialize)]
struct WatershedHillslopeBlock {
    hillslope_id: u32,
    #[serde(default)]
    pass_file: Option<String>,
    #[serde(default)]
    manifest_file: Option<String>,
    #[serde(default)]
    run_file: Option<String>,
    #[serde(default)]
    unit_system: Option<String>,
    #[serde(default)]
    use_existing_pass_file: Option<bool>,
}

#[derive(Debug)]
struct WatershedHillslopeBlockResolved {
    pass_file_path: PathBuf,
    manifest_file_path: Option<PathBuf>,
    run_file_path: Option<PathBuf>,
    use_existing_pass_file: bool,
}

type WatershedOutputsResolved = WatershedOutputConfig;

#[derive(Debug)]
struct WatershedRunfileResolved {
    run_name: String,
    watershed_structure_path: PathBuf,
    watershed_channel_path: PathBuf,
    watershed_impoundment_path: PathBuf,
    slope_path: PathBuf,
    soil_path: PathBuf,
    chaninp_path: Option<PathBuf>,
    gwcoeff_path: Option<PathBuf>,
    tcr_overlay_present: bool,
    hillslope_blocks_by_id: BTreeMap<u32, WatershedHillslopeBlockResolved>,
    runfile_warnings: Vec<String>,
    native_receiver: Option<NativeReceiverAuthority>,
    outputs: WatershedOutputsResolved,
}

#[allow(clippy::too_many_lines)]
fn parse_watershed_runfile(
    run_file_path: &Path,
    sidecar_policy: SidecarPolicy,
    legacy_sidecar_discovery: bool,
    run_dir: &Path,
    output_dir: &Path,
) -> Result<WatershedRunfileResolved, String> {
    let payload = fs::read_to_string(run_file_path).map_err(|error| {
        format!(
            "CLIWAT-E-022 failed reading run file {}: {error}",
            run_file_path.display()
        )
    })?;

    let runfile: WatershedRunfileDocument = toml::from_str(&payload).map_err(|error| {
        format!(
            "CLIWAT-E-023 invalid TOML in {}: {error}",
            run_file_path.display()
        )
    })?;

    validate_watershed_runfile_document(&runfile)?;

    // The native receiver profile is an explicit, closed alternative to the
    // legacy pw0 family.  Do this before resolving legacy required strings so
    // a native job cannot be admitted by padding it with fictitious inputs.
    if let Some(profile) = runfile.inputs.native_watershed_receiver_profile.clone() {
        return parse_native_receiver_runfile(
            run_file_path,
            sidecar_policy,
            legacy_sidecar_discovery,
            run_dir,
            output_dir,
            runfile,
            &profile,
        );
    }

    let watershed_structure_path =
        resolve_required_runfile_path(run_file_path, &runfile.inputs.pw0_str, "inputs.pw0_str")?;
    let watershed_channel_path =
        resolve_required_runfile_path(run_file_path, &runfile.inputs.pw0_chn, "inputs.pw0_chn")?;
    let watershed_impoundment_path =
        resolve_required_runfile_path(run_file_path, &runfile.inputs.pw0_imp, "inputs.pw0_imp")?;
    let management_path =
        resolve_required_runfile_path(run_file_path, &runfile.inputs.pw0_man, "inputs.pw0_man")?;
    let slope_path =
        resolve_required_runfile_path(run_file_path, &runfile.inputs.pw0_slp, "inputs.pw0_slp")?;
    let climate_path =
        resolve_required_runfile_path(run_file_path, &runfile.inputs.pw0_cli, "inputs.pw0_cli")?;
    let soil_path =
        resolve_required_runfile_path(run_file_path, &runfile.inputs.pw0_sol, "inputs.pw0_sol")?;

    for (field, path) in [
        ("inputs.pw0_str", &watershed_structure_path),
        ("inputs.pw0_chn", &watershed_channel_path),
        ("inputs.pw0_imp", &watershed_impoundment_path),
        ("inputs.pw0_man", &management_path),
        ("inputs.pw0_slp", &slope_path),
        ("inputs.pw0_cli", &climate_path),
        ("inputs.pw0_sol", &soil_path),
    ] {
        if !path.is_file() {
            return Err(format!(
                "CLIWAT-E-025 required {field} path '{}' is not a readable file",
                path.display()
            ));
        }
    }

    parse_watershed_runfile_hillslopes(
        run_file_path,
        sidecar_policy,
        legacy_sidecar_discovery,
        run_dir,
        output_dir,
        runfile,
        watershed_structure_path,
        watershed_channel_path,
        watershed_impoundment_path,
        management_path,
        slope_path,
        climate_path,
        soil_path,
    )
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeReceiverProfile {
    schema: String,
    version: u32,
    hillslope_id: u32,
    channel_id: u32,
    structure_element_id: u32,
    #[allow(dead_code)]
    native_run_id: u64,
    native_handoff_descriptor_sha256: String,
    start_utc: String,
    end_utc_exclusive: String,
    contributing_hillslope_area_m2: f64,
    channel_length_m: f64,
    channel_bottom_width_m: f64,
    channel_bed_area_m2: f64,
    channel_slope: f64,
    xks_m_s: f64,
    xsm_m: f64,
    depression_storage_m: f64,
    cbase_m3_s_m2: f64,
    sources: BTreeMap<String, String>,
    days: Vec<NativeReceiverDay>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
struct NativeReceiverAuthority {
    profile_path: PathBuf,
    profile_sha256: String,
    hillslope_id: u32,
    channel_id: u32,
    structure_element_id: u32,
    native_run_id: u64,
    descriptor_sha256: String,
    start_utc: String,
    end_utc_exclusive: String,
    contributing_hillslope_area_m2: f64,
    channel_length_m: f64,
    channel_bottom_width_m: f64,
    channel_bed_area_m2: f64,
    channel_slope: f64,
    cbase_m3_s_m2: f64,
    xsm_m: f64,
    source_digests: BTreeMap<String, String>,
    days: Vec<NativeReceiverDay>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeReceiverDay {
    date: String,
    p_m: f64,
    plaint_m: f64,
    resint_m: f64,
    snowmelt_m: f64,
    irrigation_m: f64,
    evaporation_m: f64,
    condensation_m: f64,
}

#[allow(clippy::too_many_arguments)]
#[expect(
    clippy::too_many_lines,
    reason = "Native receiver admission retains ordered profile, chronology, and custody refusal checks."
)]
fn parse_native_receiver_runfile(
    run_file_path: &Path,
    sidecar_policy: SidecarPolicy,
    legacy_sidecar_discovery: bool,
    run_dir: &Path,
    output_dir: &Path,
    mut runfile: WatershedRunfileDocument,
    profile_reference: &str,
) -> Result<WatershedRunfileResolved, String> {
    if legacy_sidecar_discovery {
        return Err("CLIWAT-E-050 native receiver forbids legacy sidecar discovery".to_string());
    }
    if runfile.inputs.gwcoeff.is_some() || run_dir.join("gwcoeff.txt").is_file() {
        return Err(
            "CLIWAT-E-050 native receiver forbids configured or discovered groundwater authority"
                .to_string(),
        );
    }
    let profile_path = resolve_required_runfile_path(
        run_file_path,
        profile_reference,
        "inputs.native_watershed_receiver_profile",
    )?;
    let profile_bytes = fs::read(&profile_path).map_err(|error| {
        format!(
            "CLIWAT-E-050 failed reading native receiver profile {}: {error}",
            profile_path.display()
        )
    })?;
    let profile: NativeReceiverProfile =
        serde_json::from_slice(&profile_bytes).map_err(|error| {
            format!(
                "CLIWAT-E-050 invalid native receiver profile {}: {error}",
                profile_path.display()
            )
        })?;
    if profile.schema != "openwepp.native-watershed-receiver" || profile.version != 1 {
        return Err("CLIWAT-E-050 unsupported native receiver profile schema/version".to_string());
    }
    if profile.native_handoff_descriptor_sha256.len() != 64
        || !profile
            .native_handoff_descriptor_sha256
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
        || profile.days.len() != 2
        || !profile.contributing_hillslope_area_m2.is_finite()
        || profile.contributing_hillslope_area_m2 <= 0.0
        || !profile.channel_length_m.is_finite()
        || profile.channel_length_m <= 0.0
        || !profile.channel_bottom_width_m.is_finite()
        || profile.channel_bottom_width_m <= 0.0
        || !profile.channel_bed_area_m2.is_finite()
        || profile.channel_bed_area_m2 <= 0.0
        || !profile.channel_slope.is_finite()
        || profile.channel_slope <= 0.0
        || !exact_positive_zero(profile.xks_m_s)
        || !profile.xsm_m.is_finite()
        || profile.xsm_m <= 0.0
        || !exact_positive_zero(profile.depression_storage_m)
        || !exact_positive_zero(profile.cbase_m3_s_m2)
        || profile.start_utc.trim().is_empty()
        || profile.end_utc_exclusive.trim().is_empty()
    {
        return Err(
            "CLIWAT-E-050 native receiver profile violates impermeable admission domain"
                .to_string(),
        );
    }
    if profile.days[0].date >= profile.days[1].date
        || profile.start_utc != format!("{}T00:00:00Z", profile.days[0].date)
        || profile.end_utc_exclusive != next_utc_midnight(&profile.days[1].date)?
    {
        return Err(
            "CLIWAT-E-050 native receiver chronology does not bind its two-day profile".to_string(),
        );
    }
    for day in &profile.days {
        if day.date.trim().is_empty()
            || [
                day.p_m,
                day.plaint_m,
                day.resint_m,
                day.snowmelt_m,
                day.irrigation_m,
                day.evaporation_m,
                day.condensation_m,
            ]
            .iter()
            .any(|value| !exact_positive_zero(*value))
        {
            return Err(
                "CLIWAT-E-050 native receiver atmospheric primitives violate impermeable admission"
                    .to_string(),
            );
        }
    }
    let directory = profile_path
        .parent()
        .ok_or_else(|| "CLIWAT-E-050 native receiver profile has no parent".to_string())?;
    let required = [
        ("receiver.str", "pw0_str"),
        ("receiver.chn", "pw0_chn"),
        ("receiver.imp", "pw0_imp"),
        ("receiver.slp", "pw0_slp"),
        ("receiver.sol", "pw0_sol"),
        ("chan.inp", "chaninp"),
    ];
    if profile.sources.len() != required.len() {
        return Err(
            "CLIWAT-E-050 native receiver sources must contain exactly six entries".to_string(),
        );
    }
    let mut paths = BTreeMap::new();
    for (name, field) in required {
        let expected = profile.sources.get(name).ok_or_else(|| {
            format!("CLIWAT-E-050 native receiver profile missing source digest {name}")
        })?;
        if expected.len() != 64 || !expected.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(format!(
                "CLIWAT-E-050 invalid native receiver digest for {name}"
            ));
        }
        let path = directory.join(name);
        let bytes = fs::read(&path).map_err(|error| {
            format!(
                "CLIWAT-E-050 failed reading authenticated receiver source {}: {error}",
                path.display()
            )
        })?;
        let actual = format!("{:x}", Sha256::digest(bytes));
        if actual != *expected {
            return Err(format!(
                "CLIWAT-E-050 native receiver digest mismatch for {name}"
            ));
        }
        paths.insert(field, path);
    }
    if runfile.inputs.hillslopes_block.len() != 1 {
        return Err(
            "CLIWAT-E-050 native receiver supports exactly one hillslope block".to_string(),
        );
    }
    let block_id = runfile.inputs.hillslopes_block[0].hillslope_id;
    if block_id != profile.hillslope_id
        || profile.channel_id != 1
        || profile.structure_element_id != 2
    {
        return Err(
            "CLIWAT-E-050 native receiver profile/runfile topology identity mismatch".to_string(),
        );
    }
    let path = |field: &str| {
        paths
            .get(field)
            .cloned()
            .ok_or_else(|| format!("CLIWAT-E-050 missing resolved receiver {field}"))
    };
    runfile.inputs.chaninp = Some(path("chaninp")?.to_string_lossy().into_owned());
    let authority = NativeReceiverAuthority {
        profile_path: profile_path.clone(),
        profile_sha256: format!("{:x}", Sha256::digest(&profile_bytes)),
        hillslope_id: profile.hillslope_id,
        channel_id: profile.channel_id,
        structure_element_id: profile.structure_element_id,
        native_run_id: profile.native_run_id,
        descriptor_sha256: profile.native_handoff_descriptor_sha256.clone(),
        start_utc: profile.start_utc.clone(),
        end_utc_exclusive: profile.end_utc_exclusive.clone(),
        contributing_hillslope_area_m2: profile.contributing_hillslope_area_m2,
        channel_length_m: profile.channel_length_m,
        channel_bottom_width_m: profile.channel_bottom_width_m,
        channel_bed_area_m2: profile.channel_bed_area_m2,
        channel_slope: profile.channel_slope,
        cbase_m3_s_m2: profile.cbase_m3_s_m2,
        xsm_m: profile.xsm_m,
        source_digests: profile.sources.clone(),
        days: profile.days.clone(),
    };
    // Management and climate are not receiver inputs in this impermeable profile;
    // retain a real authenticated source solely for legacy sidecar exclusion plumbing.
    parse_watershed_runfile_hillslopes(
        run_file_path,
        sidecar_policy,
        false,
        run_dir,
        output_dir,
        runfile,
        path("pw0_str")?,
        path("pw0_chn")?,
        path("pw0_imp")?,
        path("pw0_sol")?,
        path("pw0_slp")?,
        path("pw0_sol")?,
        path("pw0_sol")?,
    )
    .map(|mut resolved| {
        resolved.native_receiver = Some(authority);
        resolved
    })
}

fn exact_positive_zero(value: f64) -> bool {
    value.is_finite() && value.to_bits() == 0
}

fn next_utc_midnight(date: &str) -> Result<String, String> {
    let bytes = date.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(index, value)| index == 4 || index == 7 || value.is_ascii_digit())
    {
        return Err("CLIWAT-E-050 native receiver date is not YYYY-MM-DD".to_string());
    }
    let year = date[0..4]
        .parse::<i32>()
        .map_err(|_| "CLIWAT-E-050 invalid receiver year".to_string())?;
    let month = date[5..7]
        .parse::<u32>()
        .map_err(|_| "CLIWAT-E-050 invalid receiver month".to_string())?;
    let mut day = date[8..10]
        .parse::<u32>()
        .map_err(|_| "CLIWAT-E-050 invalid receiver day".to_string())?;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let month_days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return Err("CLIWAT-E-050 invalid receiver month".to_string()),
    };
    if day == 0 || day > month_days {
        return Err("CLIWAT-E-050 invalid receiver day".to_string());
    }
    let mut next_month = month;
    let mut next_year = year;
    day += 1;
    if day > month_days {
        day = 1;
        next_month += 1;
    }
    if next_month > 12 {
        next_month = 1;
        next_year += 1;
    }
    Ok(format!("{next_year:04}-{next_month:02}-{day:02}T00:00:00Z"))
}

#[allow(
    clippy::needless_pass_by_value,
    clippy::too_many_arguments,
    clippy::too_many_lines
)]
fn parse_watershed_runfile_hillslopes(
    run_file_path: &Path,
    sidecar_policy: SidecarPolicy,
    legacy_sidecar_discovery: bool,
    run_dir: &Path,
    output_dir: &Path,
    runfile: WatershedRunfileDocument,
    watershed_structure_path: PathBuf,
    watershed_channel_path: PathBuf,
    watershed_impoundment_path: PathBuf,
    management_path: PathBuf,
    slope_path: PathBuf,
    climate_path: PathBuf,
    soil_path: PathBuf,
) -> Result<WatershedRunfileResolved, String> {
    let mut hillslope_blocks_by_id = BTreeMap::new();
    for block in &runfile.inputs.hillslopes_block {
        if let Some(unit_system) = block.unit_system.as_deref() {
            let normalized = unit_system.trim().to_ascii_lowercase();
            if normalized != "m" && normalized != "metric" {
                return Err(format!(
                    "CLIWAT-E-026 hillslopes_block[{id}] unit_system must be 'M' or 'metric', observed '{}'",
                    unit_system,
                    id = block.hillslope_id
                ));
            }
        }

        let Some(use_existing_pass_file) = block.use_existing_pass_file else {
            return Err(format!(
                "CLIWAT-E-026 hillslopes_block[{id}] use_existing_pass_file must be explicit",
                id = block.hillslope_id
            ));
        };
        let hillslope_run_file_path = resolve_optional_runfile_path(
            run_file_path,
            block.run_file.as_deref(),
            "inputs.hillslopes_block[].run_file",
        )?;

        let (pass_file_path, manifest_file_path) = if use_existing_pass_file {
            if hillslope_run_file_path.is_some() {
                return Err(format!(
                    "CLIWAT-E-026 hillslopes_block[{id}] cannot combine run_file with use_existing_pass_file=true",
                    id = block.hillslope_id
                ));
            }
            let Some(pass_file) = block.pass_file.as_deref() else {
                return Err(format!(
                    "CLIWAT-E-026 hillslopes_block[{id}] pass_file is required when use_existing_pass_file=true",
                    id = block.hillslope_id
                ));
            };
            let pass_file_path = resolve_required_runfile_path(
                run_file_path,
                pass_file,
                "inputs.hillslopes_block[].pass_file",
            )?;
            if !pass_file_path.is_file() {
                return Err(format!(
                    "CLIWAT-E-027 hillslopes_block[{id}] pass file '{}' is not a readable file",
                    pass_file_path.display(),
                    id = block.hillslope_id
                ));
            }
            let manifest_file_path = resolve_optional_runfile_path(
                run_file_path,
                block.manifest_file.as_deref(),
                "inputs.hillslopes_block[].manifest_file",
            )?;
            if let Some(path) = manifest_file_path.as_ref()
                && !path.is_file()
            {
                return Err(format!(
                    "CLIWAT-E-036 hillslopes_block[{id}] manifest file '{}' is not a readable file",
                    path.display(),
                    id = block.hillslope_id
                ));
            }
            (pass_file_path, manifest_file_path)
        } else {
            let Some(hillslope_run_file_path) = hillslope_run_file_path.as_ref() else {
                return Err(format!(
                    "CLIWAT-E-026 hillslopes_block[{id}] run_file is required when use_existing_pass_file=false",
                    id = block.hillslope_id
                ));
            };
            if !hillslope_run_file_path.is_file() {
                return Err(format!(
                    "CLIWAT-E-026 hillslopes_block[{id}] run_file '{}' is not a readable file",
                    hillslope_run_file_path.display(),
                    id = block.hillslope_id
                ));
            }
            if block.pass_file.is_some() || block.manifest_file.is_some() {
                return Err(format!(
                    "CLIWAT-E-026 hillslopes_block[{id}] generated hillslope mode lets the supervisor own pass_file and manifest_file paths",
                    id = block.hillslope_id
                ));
            }
            let output_root = generated_hillslope_output_root(output_dir, block.hillslope_id);
            (
                output_root.join(format!("H{}.hbp", block.hillslope_id)),
                Some(output_root.join(format!("H{}.manifest.json", block.hillslope_id))),
            )
        };

        if hillslope_blocks_by_id
            .insert(
                block.hillslope_id,
                WatershedHillslopeBlockResolved {
                    pass_file_path,
                    manifest_file_path,
                    run_file_path: hillslope_run_file_path,
                    use_existing_pass_file,
                },
            )
            .is_some()
        {
            return Err(format!(
                "CLIWAT-E-028 duplicate hillslope_id {} in inputs.hillslopes_block",
                block.hillslope_id
            ));
        }
    }

    parse_watershed_runfile_sidecars_and_outputs(
        run_file_path,
        sidecar_policy,
        legacy_sidecar_discovery,
        run_dir,
        output_dir,
        runfile,
        watershed_structure_path,
        watershed_channel_path,
        watershed_impoundment_path,
        management_path,
        slope_path,
        climate_path,
        soil_path,
        hillslope_blocks_by_id,
    )
}

#[allow(
    clippy::needless_pass_by_value,
    clippy::too_many_arguments,
    clippy::too_many_lines
)]
fn parse_watershed_runfile_sidecars_and_outputs(
    run_file_path: &Path,
    sidecar_policy: SidecarPolicy,
    legacy_sidecar_discovery: bool,
    run_dir: &Path,
    output_dir: &Path,
    runfile: WatershedRunfileDocument,
    watershed_structure_path: PathBuf,
    watershed_channel_path: PathBuf,
    watershed_impoundment_path: PathBuf,
    management_path: PathBuf,
    slope_path: PathBuf,
    climate_path: PathBuf,
    soil_path: PathBuf,
    hillslope_blocks_by_id: BTreeMap<u32, WatershedHillslopeBlockResolved>,
) -> Result<WatershedRunfileResolved, String> {
    let mut runfile_warnings = Vec::new();
    let (chaninp_path, gwcoeff_path, tcr_overlay_present) = if legacy_sidecar_discovery {
        if runfile.inputs.chaninp.is_some() {
            runfile_warnings.push(
                "legacy-sidecar-discovery is active; ignoring configured inputs.chaninp and probing run_dir/chan.inp".to_string(),
            );
        }
        if runfile.inputs.gwcoeff.is_some() {
            runfile_warnings.push(
                "legacy-sidecar-discovery is active; ignoring configured inputs.gwcoeff and probing run_dir/gwcoeff.txt".to_string(),
            );
        }
        if runfile.inputs.tcr.is_some() {
            runfile_warnings.push(
                "legacy-sidecar-discovery is active; ignoring configured inputs.tcr and probing run_dir/tcr.txt".to_string(),
            );
        }

        let mut excluded_files = vec![
            file_name_string(run_file_path),
            file_name_string(&watershed_structure_path),
            file_name_string(&watershed_channel_path),
            file_name_string(&watershed_impoundment_path),
            file_name_string(&management_path),
            file_name_string(&slope_path),
            file_name_string(&climate_path),
            file_name_string(&soil_path),
        ];
        excluded_files.extend(
            hillslope_blocks_by_id
                .values()
                .map(|block| file_name_string(&block.pass_file_path)),
        );
        excluded_files.extend(
            hillslope_blocks_by_id
                .values()
                .filter_map(|block| block.manifest_file_path.as_ref())
                .map(|path| file_name_string(path)),
        );
        excluded_files.extend(watershed_output_file_names(&runfile.outputs));

        let discovered_sidecars = discover_sidecars(run_dir, &excluded_files)?;
        let sidecar_contracts = watershed_sidecar_contracts(true)?;
        let sidecar_response = adapt_sidecar_bindings(&SidecarAdapterRequest {
            policy: sidecar_policy.as_legacy_bridge_policy(),
            contracts: sidecar_contracts,
            discovered: discovered_sidecars,
        })
        .map_err(|error| format!("CLIWAT-E-035 sidecar adaptation failed: {error}"))?;

        runfile_warnings.extend(
            sidecar_response
                .warnings
                .iter()
                .map(|warning| format!("{} {}", warning.code.message_id(), warning.detail)),
        );

        let chaninp_path = optional_sidecar_binding_path(&sidecar_response.bindings, "chaninp")
            .unwrap_or_else(|| run_dir.join("chan.inp"));
        let gwcoeff_path = optional_sidecar_binding_path(&sidecar_response.bindings, "gwcoeff")
            .unwrap_or_else(|| run_dir.join("gwcoeff.txt"));
        let tcr_path = optional_sidecar_binding_path(&sidecar_response.bindings, "tcr")
            .unwrap_or_else(|| run_dir.join("tcr.txt"));

        let chaninp_path = if chaninp_path.is_file() {
            Some(chaninp_path)
        } else {
            None
        };
        let gwcoeff_path = if gwcoeff_path.is_file() {
            Some(gwcoeff_path)
        } else {
            None
        };
        (chaninp_path, gwcoeff_path, tcr_path.is_file())
    } else {
        resolve_configured_watershed_sidecars(run_file_path, run_dir, &runfile.inputs)?
    };

    finish_watershed_runfile_outputs(
        output_dir,
        runfile,
        watershed_structure_path,
        watershed_channel_path,
        watershed_impoundment_path,
        slope_path,
        soil_path,
        chaninp_path,
        gwcoeff_path,
        tcr_overlay_present,
        hillslope_blocks_by_id,
        runfile_warnings,
    )
}

#[allow(clippy::too_many_arguments)]
fn finish_watershed_runfile_outputs(
    output_dir: &Path,
    runfile: WatershedRunfileDocument,
    watershed_structure_path: PathBuf,
    watershed_channel_path: PathBuf,
    watershed_impoundment_path: PathBuf,
    slope_path: PathBuf,
    soil_path: PathBuf,
    chaninp_path: Option<PathBuf>,
    gwcoeff_path: Option<PathBuf>,
    tcr_overlay_present: bool,
    hillslope_blocks_by_id: BTreeMap<u32, WatershedHillslopeBlockResolved>,
    runfile_warnings: Vec<String>,
) -> Result<WatershedRunfileResolved, String> {
    let outputs = WatershedOutputsResolved {
        ebe_pw0: resolve_required_output_path(
            output_dir,
            &runfile.outputs.ebe_pw0,
            "outputs.ebe_pw0",
        )?,
        chan_out: resolve_required_output_path(
            output_dir,
            &runfile.outputs.chan_out,
            "outputs.chan_out",
        )?,
        chanwb: resolve_required_output_path(
            output_dir,
            &runfile.outputs.chanwb,
            "outputs.chanwb",
        )?,
        chnwb: resolve_required_output_path(output_dir, &runfile.outputs.chnwb, "outputs.chnwb")?,
        soil_pw0: resolve_required_output_path(
            output_dir,
            &runfile.outputs.soil_pw0,
            "outputs.soil_pw0",
        )?,
        loss_hill: resolve_required_output_path(
            output_dir,
            &runfile.outputs.loss_hill,
            "outputs.loss_hill",
        )?,
        loss_chn: resolve_required_output_path(
            output_dir,
            &runfile.outputs.loss_chn,
            "outputs.loss_chn",
        )?,
        loss_out: resolve_required_output_path(
            output_dir,
            &runfile.outputs.loss_out,
            "outputs.loss_out",
        )?,
        loss_class_data: resolve_required_output_path(
            output_dir,
            &runfile.outputs.loss_class_data,
            "outputs.loss_class_data",
        )?,
        loss_all_years_hill: resolve_required_output_path(
            output_dir,
            &runfile.outputs.loss_all_years_hill,
            "outputs.loss_all_years_hill",
        )?,
        loss_all_years_chn: resolve_required_output_path(
            output_dir,
            &runfile.outputs.loss_all_years_chn,
            "outputs.loss_all_years_chn",
        )?,
        loss_all_years_out: resolve_required_output_path(
            output_dir,
            &runfile.outputs.loss_all_years_out,
            "outputs.loss_all_years_out",
        )?,
        loss_all_years_class_data: resolve_required_output_path(
            output_dir,
            &runfile.outputs.loss_all_years_class_data,
            "outputs.loss_all_years_class_data",
        )?,
    };
    validate_output_contract(&outputs)
        .map_err(|error| format!("CLIWAT-E-034 invalid watershed output contract: {error}"))?;

    Ok(WatershedRunfileResolved {
        run_name: runfile.run_name,
        watershed_structure_path,
        watershed_channel_path,
        watershed_impoundment_path,
        slope_path,
        soil_path,
        chaninp_path,
        gwcoeff_path,
        tcr_overlay_present,
        hillslope_blocks_by_id,
        runfile_warnings,
        native_receiver: None,
        outputs,
    })
}

fn resolve_configured_watershed_sidecars(
    run_file_path: &Path,
    run_dir: &Path,
    inputs: &WatershedRunfileInputs,
) -> Result<(Option<PathBuf>, Option<PathBuf>, bool), String> {
    let configured_chaninp =
        resolve_optional_runfile_path(run_file_path, inputs.chaninp.as_deref(), "inputs.chaninp")?;
    if let Some(path) = configured_chaninp.as_ref()
        && !path.is_file()
    {
        return Err(format!(
            "CLIWAT-E-029 configured inputs.chaninp path '{}' is not a readable file",
            path.display()
        ));
    }
    let configured_gwcoeff =
        resolve_optional_runfile_path(run_file_path, inputs.gwcoeff.as_deref(), "inputs.gwcoeff")?;
    if let Some(path) = configured_gwcoeff.as_ref()
        && !path.is_file()
    {
        return Err(format!(
            "CLIWAT-E-029 configured inputs.gwcoeff path '{}' is not a readable file",
            path.display()
        ));
    }
    let default_gwcoeff = run_dir.join("gwcoeff.txt");
    let gwcoeff_path =
        configured_gwcoeff.or_else(|| default_gwcoeff.is_file().then_some(default_gwcoeff));
    let configured_tcr =
        resolve_optional_runfile_path(run_file_path, inputs.tcr.as_deref(), "inputs.tcr")?;
    if let Some(path) = configured_tcr.as_ref()
        && !path.is_file()
    {
        return Err(format!(
            "CLIWAT-E-029 configured inputs.tcr path '{}' is not a readable file",
            path.display()
        ));
    }
    Ok((configured_chaninp, gwcoeff_path, configured_tcr.is_some()))
}

fn validate_watershed_runfile_document(runfile: &WatershedRunfileDocument) -> Result<(), String> {
    if runfile.outputs.totalwatsed3.is_some() {
        return Err(
            "CLIWAT-E-049 outputs.totalwatsed3 is unsupported by openwepp-cli-watershed; use openwepp-cli-totalwatsed3 with completed hillslope PASS/WAT parquet inputs".to_string(),
        );
    }
    if runfile.schema != WATERSHED_RUNFILE_SCHEMA_ID {
        return Err(format!(
            "CLIWAT-E-024 unsupported schema '{}' (expected '{}')",
            runfile.schema, WATERSHED_RUNFILE_SCHEMA_ID
        ));
    }
    if runfile.run_name.trim().is_empty() {
        return Err("CLIWAT-E-024 missing required non-empty run_name".to_string());
    }
    if runfile.unit_system.trim() != "metric" {
        return Err(format!(
            "CLIWAT-E-024 unsupported unit_system '{}' (expected 'metric')",
            runfile.unit_system
        ));
    }
    if runfile.inputs.hillslopes_block.is_empty() {
        return Err(
            "CLIWAT-E-024 inputs.hillslopes_block must contain at least one hillslope entry"
                .to_string(),
        );
    }
    validate_watershed_runfile_applicability(&runfile.inputs.applicability)
}

fn watershed_groundwater_authority_from_gwcoeff(
    gwcoeff_path: Option<&Path>,
    sidecar_policy: SidecarPolicy,
) -> Result<WatershedGroundwaterRoutingAuthority, String> {
    let Some(gwcoeff_path) = gwcoeff_path else {
        return Ok(WatershedGroundwaterRoutingAuthority::disabled());
    };
    let gwcoeff = parse_gwcoeff_from_path(gwcoeff_path, sidecar_policy.as_gwcoeff_parse_options())
        .map_err(|error| {
            format!(
                "CLIWAT-E-048 failed parsing gwcoeff {}: {error}",
                gwcoeff_path.display()
            )
        })?;
    groundwater_authority_from_values(gwcoeff_path, gwcoeff.lr_bf, gwcoeff.bftharea)
}

fn groundwater_authority_from_values(
    gwcoeff_path: &Path,
    lr_bf: i32,
    bftharea: Option<f64>,
) -> Result<WatershedGroundwaterRoutingAuthority, String> {
    match lr_bf {
        0 => Ok(WatershedGroundwaterRoutingAuthority::disabled()),
        1 => {
            let bftharea = bftharea.ok_or_else(|| {
                format!(
                    "CLIWAT-E-048 parsed gwcoeff {} lr_bf=1 missing bftharea",
                    gwcoeff_path.display()
                )
            })?;
            WatershedGroundwaterRoutingAuthority::linear_reservoir(bftharea)
                .map_err(|error| format!("CLIWAT-E-048 invalid gwcoeff authority: {error}"))
        }
        observed => Err(format!(
            "CLIWAT-E-048 gwcoeff lr_bf must be 0 or 1, observed {observed}"
        )),
    }
}

fn validate_watershed_runfile_applicability(
    applicability: &WatershedRunfileApplicability,
) -> Result<(), String> {
    let Some(chapter13_small_watershed_intent) = applicability.chapter13_small_watershed_intent
    else {
        return Err(
            "CLIWAT-E-040 missing required inputs.applicability.chapter13_small_watershed_intent"
                .to_string(),
        );
    };
    if !chapter13_small_watershed_intent {
        return Err("CLIWAT-E-040 inputs.applicability.chapter13_small_watershed_intent must be true to enforce Chapter-13 small-watershed intent".to_string());
    }

    let Some(allow_partial_area_response) = applicability.allow_partial_area_response else {
        return Err(
            "CLIWAT-E-040 missing required inputs.applicability.allow_partial_area_response"
                .to_string(),
        );
    };
    if allow_partial_area_response {
        return Err("CLIWAT-E-040 inputs.applicability.allow_partial_area_response must be false (Chapter-13 excludes partial-area response)".to_string());
    }

    let Some(allow_headcutting) = applicability.allow_headcutting else {
        return Err(
            "CLIWAT-E-040 missing required inputs.applicability.allow_headcutting".to_string(),
        );
    };
    if allow_headcutting {
        return Err("CLIWAT-E-040 inputs.applicability.allow_headcutting must be false (Chapter-13 excludes headcutting)".to_string());
    }

    let Some(allow_bank_sloughing) = applicability.allow_bank_sloughing else {
        return Err(
            "CLIWAT-E-040 missing required inputs.applicability.allow_bank_sloughing".to_string(),
        );
    };
    if allow_bank_sloughing {
        return Err("CLIWAT-E-040 inputs.applicability.allow_bank_sloughing must be false (Chapter-13 excludes bank sloughing)".to_string());
    }

    let Some(allow_perennial_streams) = applicability.allow_perennial_streams else {
        return Err(
            "CLIWAT-E-040 missing required inputs.applicability.allow_perennial_streams"
                .to_string(),
        );
    };
    if allow_perennial_streams {
        return Err("CLIWAT-E-040 inputs.applicability.allow_perennial_streams must be false (Chapter-13 excludes perennial streams)".to_string());
    }

    Ok(())
}

fn logical_watershed_structure_line_count(path: &Path) -> Result<usize, std::io::Error> {
    let content = fs::read_to_string(path)?;
    Ok(content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .count())
}

fn file_name_string(path: &Path) -> String {
    path.file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_string()
}

fn path_has_extension_case_insensitive(path: &Path, extension: &str) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.eq_ignore_ascii_case(extension))
}

fn discover_sidecars(
    run_dir: &Path,
    excluded_file_names: &[String],
) -> Result<Vec<SidecarDiscovery>, String> {
    let mut discoveries = Vec::new();
    let entries = fs::read_dir(run_dir)
        .map_err(|error| format!("CLIWAT-E-035 failed reading run directory sidecars: {error}"))?;

    for entry_result in entries {
        let entry = entry_result.map_err(|error| {
            format!("CLIWAT-E-035 failed scanning run directory sidecars: {error}")
        })?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        let file_name = file_name_string(&path);
        if excluded_file_names
            .iter()
            .any(|excluded| excluded == &file_name)
        {
            continue;
        }
        if path_has_extension_case_insensitive(&path, "hbp") {
            continue;
        }

        discoveries.push(SidecarDiscovery::new(file_name, path));
    }

    discoveries.sort_by(|left, right| left.file_name.cmp(&right.file_name));
    Ok(discoveries)
}

fn watershed_sidecar_contracts(
    legacy_optional_core_sidecars: bool,
) -> Result<Vec<SidecarContract>, String> {
    let core_sidecars = [
        ("frost", "frost.txt"),
        ("snow", "snow.txt"),
        ("wepp_ui", "wepp_ui.txt"),
        ("pmetpara", "pmetpara.txt"),
    ];

    let optional = [
        ("irrigation_depletion", "irrigation_depletion.txt"),
        ("irrigation_fixeddate", "irrigation_fixeddate.ifd"),
        ("gwcoeff", "gwcoeff.txt"),
        ("phosphorus", "phosphorus.txt"),
        ("tc", "tc.txt"),
        ("tcr", "tcr.txt"),
        ("lcwb", "lcwb.txt"),
        ("chaninp", "chan.inp"),
    ];

    let mut contracts = Vec::new();
    for (id, file_name) in core_sidecars {
        let requirement = if legacy_optional_core_sidecars {
            SidecarRequirement::Optional
        } else {
            SidecarRequirement::Required
        };
        contracts.push(build_sidecar_contract(id, file_name, requirement)?);
    }
    for (id, file_name) in optional {
        contracts.push(build_sidecar_contract(
            id,
            file_name,
            SidecarRequirement::Optional,
        )?);
    }

    Ok(contracts)
}

fn build_sidecar_contract(
    id: &'static str,
    file_name: &'static str,
    requirement: SidecarRequirement,
) -> Result<SidecarContract, String> {
    let sidecar_id =
        SidecarId::new(id).map_err(|error| format!("CLIWAT-E-035 invalid sidecar id: {error}"))?;
    Ok(SidecarContract::new(
        sidecar_id,
        file_name,
        Vec::new(),
        requirement,
    ))
}

fn optional_sidecar_binding_path(
    bindings: &[SidecarBinding],
    sidecar_id: &'static str,
) -> Option<PathBuf> {
    bindings
        .iter()
        .find(|binding| binding.sidecar_id.as_str() == sidecar_id)
        .map(|binding| binding.resolved_path.clone())
}

fn watershed_output_file_names(outputs: &WatershedRunfileOutputs) -> Vec<String> {
    [
        outputs.ebe_pw0.as_str(),
        outputs.chan_out.as_str(),
        outputs.chanwb.as_str(),
        outputs.chnwb.as_str(),
        outputs.soil_pw0.as_str(),
        outputs.loss_hill.as_str(),
        outputs.loss_chn.as_str(),
        outputs.loss_out.as_str(),
        outputs.loss_class_data.as_str(),
        outputs.loss_all_years_hill.as_str(),
        outputs.loss_all_years_chn.as_str(),
        outputs.loss_all_years_out.as_str(),
        outputs.loss_all_years_class_data.as_str(),
    ]
    .iter()
    .map(|path| file_name_string(Path::new(path.trim())))
    .filter(|name| !name.is_empty())
    .collect()
}

fn contributor_hillslope_ids(topology: &TopologyGraph) -> BTreeSet<u32> {
    let mut ids = BTreeSet::new();
    for edge in topology.edges() {
        if edge.from.kind == TopologyNodeKind::Hillslope && edge.from.id > 0 {
            ids.insert(edge.from.id);
        }
    }
    ids
}

fn validate_contributor_mofe_metadata(
    hillslope_id: u32,
    contributor_nofe: u16,
    manifest_file_path: Option<&Path>,
) -> Result<Option<f64>, String> {
    if contributor_nofe > 1 {
        let Some(path) = manifest_file_path else {
            return Err(format!(
                "CLIWAT-E-036 hillslope {hillslope_id} requires inputs.hillslopes_block[].manifest_file when pass nofe={contributor_nofe} > 1"
            ));
        };
        return validate_manifest_publication_metadata(hillslope_id, contributor_nofe, path)
            .map(Some);
    } else if let Some(path) = manifest_file_path {
        return validate_manifest_publication_metadata(hillslope_id, contributor_nofe, path)
            .map(Some);
    }

    Ok(None)
}

fn validate_manifest_publication_metadata(
    hillslope_id: u32,
    contributor_nofe: u16,
    manifest_file_path: &Path,
) -> Result<f64, String> {
    let manifest_text = fs::read_to_string(manifest_file_path).map_err(|error| {
        format!(
            "CLIWAT-E-036 failed reading hillslope {hillslope_id} manifest_file '{}': {error}",
            manifest_file_path.display()
        )
    })?;
    let manifest: Value = serde_json::from_str(&manifest_text).map_err(|error| {
        format!(
            "CLIWAT-E-037 invalid JSON in hillslope {hillslope_id} manifest_file '{}': {error}",
            manifest_file_path.display()
        )
    })?;

    validate_manifest_schema(hillslope_id, manifest_file_path, &manifest)?;
    let publication_policy =
        validate_manifest_publication_policy(hillslope_id, manifest_file_path, &manifest)?;
    let contributor_ofe_count = validate_manifest_contributor_count(
        hillslope_id,
        contributor_nofe,
        manifest_file_path,
        &manifest,
    )?;
    let publication_area_m2 =
        validate_manifest_publication_area(hillslope_id, manifest_file_path, &manifest)?;

    if publication_policy == MF_PUBLICATION_OFE_POLICY {
        validate_manifest_per_ofe_wb13_publication_metadata(
            hillslope_id,
            contributor_ofe_count,
            manifest_file_path,
            &manifest,
        )?;
    }
    validate_manifest_mofe_hourly_carry_metadata(
        hillslope_id,
        contributor_nofe,
        manifest_file_path,
        &manifest,
    )?;
    Ok(publication_area_m2)
}

fn validate_manifest_schema(
    hillslope_id: u32,
    manifest_file_path: &Path,
    manifest: &Value,
) -> Result<(), String> {
    let schema = manifest
        .pointer("/schema")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing string /schema",
                manifest_file_path.display()
            )
        })?;
    if schema != HILLSLOPE_RUN_MANIFEST_SCHEMA_ID {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' has unsupported schema '{}' (expected '{}')",
            manifest_file_path.display(),
            schema,
            HILLSLOPE_RUN_MANIFEST_SCHEMA_ID
        ));
    }

    Ok(())
}

fn validate_manifest_publication_policy<'a>(
    hillslope_id: u32,
    manifest_file_path: &Path,
    manifest: &'a Value,
) -> Result<&'a str, String> {
    let publication_policy = manifest
        .pointer("/wb13_publication/publication_ofe_policy")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing string /wb13_publication/publication_ofe_policy",
                manifest_file_path.display()
            )
        })?;
    if !matches!(
        publication_policy,
        MOFE04_PUBLICATION_OFE_POLICY | MF_PUBLICATION_OFE_POLICY
    ) {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' has unsupported publication_ofe_policy '{}' (expected '{}' or '{}')",
            manifest_file_path.display(),
            publication_policy,
            MOFE04_PUBLICATION_OFE_POLICY,
            MF_PUBLICATION_OFE_POLICY
        ));
    }

    Ok(publication_policy)
}

fn validate_manifest_contributor_count(
    hillslope_id: u32,
    contributor_nofe: u16,
    manifest_file_path: &Path,
    manifest: &Value,
) -> Result<u64, String> {
    let contributor_ofe_count = manifest
            .pointer("/wb13_publication/contributor_ofe_count")
            .and_then(Value::as_u64)
            .ok_or_else(|| {
                format!(
                    "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing integer /wb13_publication/contributor_ofe_count",
                    manifest_file_path.display()
                )
            })?;
    if contributor_ofe_count == 0 {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' has contributor_ofe_count=0",
            manifest_file_path.display()
        ));
    }
    if contributor_ofe_count != u64::from(contributor_nofe) {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} contributor_ofe_count mismatch: manifest={contributor_ofe_count} vs pass_nofe={contributor_nofe}"
        ));
    }

    Ok(contributor_ofe_count)
}

fn validate_manifest_publication_area(
    hillslope_id: u32,
    manifest_file_path: &Path,
    manifest: &Value,
) -> Result<f64, String> {
    let area_policy = manifest
        .pointer("/wb13_publication/area_policy")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing string /wb13_publication/area_policy",
                manifest_file_path.display()
            )
        })?;
    if area_policy != MOFE04_PUBLICATION_AREA_POLICY {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' has unsupported area_policy '{}' (expected '{}')",
            manifest_file_path.display(),
            area_policy,
            MOFE04_PUBLICATION_AREA_POLICY
        ));
    }

    let publication_area_m2 = manifest
        .pointer("/wb13_publication/publication_area_m2")
        .and_then(Value::as_f64)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing numeric /wb13_publication/publication_area_m2",
                manifest_file_path.display()
            )
        })?;
    if !publication_area_m2.is_finite() || publication_area_m2 <= 0.0 {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' invalid publication_area_m2 {} (must be finite and > 0)",
            manifest_file_path.display(),
            publication_area_m2
        ));
    }

    Ok(publication_area_m2)
}

fn validate_manifest_per_ofe_wb13_publication_metadata(
    hillslope_id: u32,
    contributor_ofe_count: u64,
    manifest_file_path: &Path,
    manifest: &Value,
) -> Result<(), String> {
    validate_manifest_per_ofe_wb13_publication_policies(
        hillslope_id,
        manifest_file_path,
        manifest,
    )?;
    validate_manifest_per_ofe_wb13_publication_counts(
        hillslope_id,
        contributor_ofe_count,
        manifest_file_path,
        manifest,
    )?;
    validate_manifest_per_ofe_wb13_publication_keys(
        hillslope_id,
        contributor_ofe_count,
        manifest_file_path,
        manifest,
    )
}

fn validate_manifest_per_ofe_wb13_publication_policies(
    hillslope_id: u32,
    manifest_file_path: &Path,
    manifest: &Value,
) -> Result<(), String> {
    let storage_lineage = manifest
        .pointer("/wb13_publication/storage_lineage_policy")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing string /wb13_publication/storage_lineage_policy",
                manifest_file_path.display()
            )
        })?;
    if storage_lineage != MF_STORAGE_LINEAGE_POLICY {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' has unsupported storage_lineage_policy '{}' (expected '{}')",
            manifest_file_path.display(),
            storage_lineage,
            MF_STORAGE_LINEAGE_POLICY
        ));
    }

    let state_policy = manifest
        .pointer("/wb13_publication/per_ofe_state_policy")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing string /wb13_publication/per_ofe_state_policy",
                manifest_file_path.display()
            )
        })?;
    if state_policy != MF_PER_OFE_STATE_POLICY {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' has unsupported per_ofe_state_policy '{}' (expected '{}')",
            manifest_file_path.display(),
            state_policy,
            MF_PER_OFE_STATE_POLICY
        ));
    }

    validate_manifest_per_ofe_identity_statuses(hillslope_id, manifest_file_path, manifest)?;
    validate_manifest_hillslope_total_residual(hillslope_id, manifest_file_path, manifest)
}

fn validate_manifest_per_ofe_identity_statuses(
    hillslope_id: u32,
    manifest_file_path: &Path,
    manifest: &Value,
) -> Result<(), String> {
    for pointer in [
        "/wb13_publication/transfer_identity_status",
        "/wb13_publication/per_element_identity_status",
        "/wb13_publication/aggregate_identity_status",
    ] {
        let status = manifest.pointer(pointer).and_then(Value::as_str).ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing string {pointer}",
                manifest_file_path.display()
            )
        })?;
        if status != MF_IDENTITY_STATUS {
            return Err(format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' has unsupported {pointer} '{}' (expected '{}')",
                manifest_file_path.display(),
                status,
                MF_IDENTITY_STATUS
            ));
        }
    }
    Ok(())
}

fn validate_manifest_hillslope_total_residual(
    hillslope_id: u32,
    manifest_file_path: &Path,
    manifest: &Value,
) -> Result<(), String> {
    let hillslope_total_residual = manifest
        .pointer("/wb13_publication/hillslope_total_identity_max_abs_mm")
        .and_then(Value::as_f64)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing numeric /wb13_publication/hillslope_total_identity_max_abs_mm",
                manifest_file_path.display()
            )
        })?;
    if !hillslope_total_residual.is_finite()
        || hillslope_total_residual > MI_HILLSLOPE_TOTAL_IDENTITY_TOLERANCE_MM
    {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' has hillslope_total_identity_max_abs_mm={hillslope_total_residual} above tolerance {MI_HILLSLOPE_TOTAL_IDENTITY_TOLERANCE_MM}",
            manifest_file_path.display()
        ));
    }

    Ok(())
}

fn validate_manifest_per_ofe_wb13_publication_counts(
    hillslope_id: u32,
    contributor_ofe_count: u64,
    manifest_file_path: &Path,
    manifest: &Value,
) -> Result<(), String> {
    let row_count = manifest
        .pointer("/wb13_publication/row_count")
        .and_then(Value::as_u64)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing integer /wb13_publication/row_count",
                manifest_file_path.display()
            )
        })?;
    let per_ofe_record_count = manifest
        .pointer("/wb13_publication/per_ofe_record_count")
        .and_then(Value::as_u64)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing integer /wb13_publication/per_ofe_record_count",
                manifest_file_path.display()
            )
        })?;
    let expected_record_count = manifest
        .pointer("/wb13_publication/per_ofe_expected_record_count")
        .and_then(Value::as_u64)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing integer /wb13_publication/per_ofe_expected_record_count",
                manifest_file_path.display()
            )
        })?;
    let day_count = manifest
        .pointer("/wb13_publication/per_ofe_internal_day_count")
        .and_then(Value::as_u64)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing integer /wb13_publication/per_ofe_internal_day_count",
                manifest_file_path.display()
            )
        })?;

    if row_count == 0 || per_ofe_record_count == 0 {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' has empty per-OFE WB13 publication row counts",
            manifest_file_path.display()
        ));
    }
    if row_count != per_ofe_record_count || row_count != expected_record_count {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' per-OFE WB13 row counts disagree: row_count={row_count}, per_ofe_record_count={per_ofe_record_count}, expected_record_count={expected_record_count}",
            manifest_file_path.display()
        ));
    }
    let expected_from_days = day_count
        .checked_mul(contributor_ofe_count)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' per-OFE WB13 expected row count overflowed",
                manifest_file_path.display()
            )
        })?;
    if row_count != expected_from_days {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' per-OFE WB13 row_count={row_count} does not equal day_count={day_count} * contributor_ofe_count={contributor_ofe_count}",
            manifest_file_path.display()
        ));
    }

    Ok(())
}

fn validate_manifest_per_ofe_wb13_publication_keys(
    hillslope_id: u32,
    contributor_ofe_count: u64,
    manifest_file_path: &Path,
    manifest: &Value,
) -> Result<(), String> {
    let monotonic = manifest
        .pointer("/wb13_publication/sim_day_index_monotonic")
        .and_then(Value::as_bool)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing bool /wb13_publication/sim_day_index_monotonic",
                manifest_file_path.display()
            )
        })?;
    if !monotonic {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' marks per-OFE WB13 row keys non-monotonic",
            manifest_file_path.display()
        ));
    }

    let first_ofe = manifest
        .pointer("/wb13_publication/first_row_key/ofe")
        .and_then(Value::as_u64)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing integer /wb13_publication/first_row_key/ofe",
                manifest_file_path.display()
            )
        })?;
    let last_ofe = manifest
        .pointer("/wb13_publication/last_row_key/ofe")
        .and_then(Value::as_u64)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing integer /wb13_publication/last_row_key/ofe",
                manifest_file_path.display()
            )
        })?;
    if first_ofe != 1 || last_ofe != contributor_ofe_count {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' per-OFE WB13 first/last OFE keys are {first_ofe}/{last_ofe}; expected 1/{contributor_ofe_count}",
            manifest_file_path.display()
        ));
    }

    Ok(())
}

fn validate_manifest_mofe_hourly_carry_metadata(
    hillslope_id: u32,
    contributor_nofe: u16,
    manifest_file_path: &Path,
    manifest: &Value,
) -> Result<(), String> {
    let Some((carry_metadata, active, substep_count)) = manifest_mofe_hourly_carry_header(
        hillslope_id,
        contributor_nofe,
        manifest_file_path,
        manifest,
    )?
    else {
        return Ok(());
    };
    if contributor_nofe == 1 && !active && substep_count == 0 {
        validate_manifest_mofe_hourly_carry_inactive_single_ofe(
            hillslope_id,
            manifest_file_path,
            carry_metadata,
        )?;
        validate_manifest_mofe_hourly_carry_totals(
            hillslope_id,
            manifest_file_path,
            carry_metadata,
        )?;
        return Ok(());
    }
    if substep_count != MOFE_HOURLY_CARRY_ARRAY_COUNT {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' has mofe_hourly_carry substep_count={} (expected {})",
            manifest_file_path.display(),
            substep_count,
            MOFE_HOURLY_CARRY_ARRAY_COUNT
        ));
    }
    validate_manifest_mofe_hourly_carry_required_arrays(
        hillslope_id,
        manifest_file_path,
        carry_metadata,
    )?;
    validate_manifest_mofe_hourly_carry_totals(hillslope_id, manifest_file_path, carry_metadata)
}

fn manifest_mofe_hourly_carry_header<'a>(
    hillslope_id: u32,
    contributor_nofe: u16,
    manifest_file_path: &Path,
    manifest: &'a Value,
) -> Result<Option<(&'a Value, bool, u64)>, String> {
    let Some(carry_metadata) = manifest.pointer("/mofe_hourly_carry") else {
        if contributor_nofe > 1 {
            return Err(format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing /mofe_hourly_carry for multi-OFE contributor",
                manifest_file_path.display()
            ));
        }
        return Ok(None);
    };
    if !carry_metadata.is_object() {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' has non-object /mofe_hourly_carry",
            manifest_file_path.display()
        ));
    }

    let policy = carry_metadata
        .pointer("/policy")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing string /mofe_hourly_carry/policy",
                manifest_file_path.display()
            )
        })?;
    if policy != MOFE_HOURLY_CARRY_POLICY {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' has unsupported mofe_hourly_carry policy '{}' (expected '{}')",
            manifest_file_path.display(),
            policy,
            MOFE_HOURLY_CARRY_POLICY
        ));
    }

    let active = carry_metadata
        .pointer("/active")
        .and_then(Value::as_bool)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing bool /mofe_hourly_carry/active",
                manifest_file_path.display()
            )
        })?;
    if contributor_nofe > 1 && !active {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' has inactive mofe_hourly_carry for multi-OFE contributor",
            manifest_file_path.display()
        ));
    }

    let substep_count = carry_metadata
        .pointer("/substep_count")
        .and_then(Value::as_u64)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing integer /mofe_hourly_carry/substep_count",
                manifest_file_path.display()
            )
        })?;
    Ok(Some((carry_metadata, active, substep_count)))
}

fn validate_manifest_mofe_hourly_carry_inactive_single_ofe(
    hillslope_id: u32,
    manifest_file_path: &Path,
    carry_metadata: &Value,
) -> Result<(), String> {
    let required_arrays = carry_metadata
        .pointer("/required_arrays")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing array /mofe_hourly_carry/required_arrays",
                manifest_file_path.display()
            )
        })?;
    if !required_arrays.is_empty() {
        return Err(format!(
            "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' inactive single-OFE mofe_hourly_carry must have empty required_arrays",
            manifest_file_path.display()
        ));
    }
    Ok(())
}

fn validate_manifest_mofe_hourly_carry_required_arrays(
    hillslope_id: u32,
    manifest_file_path: &Path,
    carry_metadata: &Value,
) -> Result<(), String> {
    let required_arrays = carry_metadata
        .pointer("/required_arrays")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing array /mofe_hourly_carry/required_arrays",
                manifest_file_path.display()
            )
        })?;
    let observed_arrays = required_arrays
        .iter()
        .map(|value| {
            value.as_str().ok_or_else(|| {
                format!(
                    "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' has non-string /mofe_hourly_carry/required_arrays entry",
                    manifest_file_path.display()
                )
            })
        })
        .collect::<Result<BTreeSet<_>, _>>()?;
    for required_array in MOFE_HOURLY_REQUIRED_ARRAYS {
        if !observed_arrays.contains(required_array) {
            return Err(format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing mofe_hourly_carry required array '{}'",
                manifest_file_path.display(),
                required_array
            ));
        }
    }
    Ok(())
}

fn validate_manifest_mofe_hourly_carry_totals(
    hillslope_id: u32,
    manifest_file_path: &Path,
    carry_metadata: &Value,
) -> Result<(), String> {
    for pointer in ["/upstream_carry_total_m", "/current_carry_total_m"] {
        let value = carry_metadata
            .pointer(pointer)
            .and_then(Value::as_f64)
            .ok_or_else(|| {
                format!(
                    "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' missing numeric /mofe_hourly_carry{pointer}",
                    manifest_file_path.display()
                )
            })?;
        if !value.is_finite() || value < 0.0 {
            return Err(format!(
                "CLIWAT-E-037 hillslope {hillslope_id} manifest_file '{}' invalid /mofe_hourly_carry{pointer} {} (must be finite and >= 0)",
                manifest_file_path.display(),
                value
            ));
        }
    }
    Ok(())
}

#[allow(clippy::too_many_lines)]
fn build_topology_from_watershed_structure(
    structure: &WatershedStructureFile,
) -> Result<TopologyGraph, String> {
    let mut element_lookup: BTreeMap<i32, TopologyNodeKey> = BTreeMap::new();
    for row in &structure.rows {
        let kind = if row.element_type_code == 2 {
            TopologyNodeKind::Channel
        } else {
            TopologyNodeKind::Impoundment
        };
        element_lookup.insert(
            row.element_id,
            TopologyNodeKey::new(
                kind,
                u32::try_from(row.element_local_index).map_err(|_| {
                    format!(
                        "CLIWAT-E-030 element local index out of range at structure row {}",
                        row.record_index
                    )
                })?,
            ),
        );
    }

    let mut nodes = Vec::with_capacity(structure.rows.len());
    for row in &structure.rows {
        let node_kind = if row.element_type_code == 2 {
            TopologyNodeKind::Channel
        } else {
            TopologyNodeKind::Impoundment
        };
        let node_id = u32::try_from(row.element_local_index).map_err(|_| {
            format!(
                "CLIWAT-E-030 element local index out of range at structure row {}",
                row.record_index
            )
        })?;

        let contributors = TopologyContributors::new(
            ContributorTriplet::new(
                u32::try_from(row.nhleft.max(0)).map_err(|_| {
                    format!(
                        "CLIWAT-E-031 hillslope contributor conversion failed at row {}",
                        row.record_index
                    )
                })?,
                u32::try_from(row.nhrght.max(0)).map_err(|_| {
                    format!(
                        "CLIWAT-E-031 hillslope contributor conversion failed at row {}",
                        row.record_index
                    )
                })?,
                u32::try_from(row.nhtop.max(0)).map_err(|_| {
                    format!(
                        "CLIWAT-E-031 hillslope contributor conversion failed at row {}",
                        row.record_index
                    )
                })?,
            ),
            ContributorTriplet::new(
                resolve_structure_contributor_local_id(
                    row.ncleft,
                    TopologyNodeKind::Channel,
                    &element_lookup,
                )?,
                resolve_structure_contributor_local_id(
                    row.ncrght,
                    TopologyNodeKind::Channel,
                    &element_lookup,
                )?,
                resolve_structure_contributor_local_id(
                    row.nctop,
                    TopologyNodeKind::Channel,
                    &element_lookup,
                )?,
            ),
            ContributorTriplet::new(
                resolve_structure_contributor_local_id(
                    row.nileft,
                    TopologyNodeKind::Impoundment,
                    &element_lookup,
                )?,
                resolve_structure_contributor_local_id(
                    row.nirght,
                    TopologyNodeKind::Impoundment,
                    &element_lookup,
                )?,
                resolve_structure_contributor_local_id(
                    row.nitop,
                    TopologyNodeKind::Impoundment,
                    &element_lookup,
                )?,
            ),
        );

        nodes.push(TopologyNode::new(
            TopologyNodeKey::new(node_kind, node_id),
            contributors,
        ));
    }

    Ok(TopologyGraph::new(
        u32::try_from(structure.nhill)
            .map_err(|_| "CLIWAT-E-032 structure nhill out of range".to_string())?,
        u32::try_from(structure.summary.channel_count)
            .map_err(|_| "CLIWAT-E-032 structure channel_count out of range".to_string())?,
        u32::try_from(structure.summary.impoundment_count)
            .map_err(|_| "CLIWAT-E-032 structure impoundment_count out of range".to_string())?,
        nodes,
    ))
}

fn resolve_structure_contributor_local_id(
    contributor_element_id: i32,
    expected_kind: TopologyNodeKind,
    element_lookup: &BTreeMap<i32, TopologyNodeKey>,
) -> Result<u32, String> {
    if contributor_element_id == 0 {
        return Ok(0);
    }

    let Some(node_key) = element_lookup.get(&contributor_element_id) else {
        return Err(format!(
            "CLIWAT-E-033 unresolved contributor element id {contributor_element_id}"
        ));
    };

    if node_key.kind != expected_kind {
        return Err(format!(
            "CLIWAT-E-033 contributor element id {} maps to kind '{}' but expected '{}'",
            contributor_element_id,
            node_key.kind.as_str(),
            expected_kind.as_str()
        ));
    }

    Ok(node_key.id)
}

fn print_help() {
    println!(
        "openwepp-cli-watershed --run-dir <path> --run-file <path> --output-dir <path> [--policy compat] [--legacy-sidecar-discovery] [--jobs N] [--hillslope-binary <path>]"
    );
}

#[cfg(test)]
#[path = "openwepp-cli-watershed/hb10_tests.rs"]
mod hb10_tests;
