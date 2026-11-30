// R0 admission is parse/projection-only evidence.  It intentionally does not
// construct a day frame or execute any model phase.

fn r0_admission_fixture_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures")
        .join(name)
}

fn r0_admission_request(fixture_dir: PathBuf, run_file: &str) -> HillslopeRunRequest {
    HillslopeRunRequest {
        run_dir: fixture_dir,
        run_file: PathBuf::from(run_file),
        output_dir: PathBuf::from("r0-input-admission-not-executed"),
        sidecar_policy: SidecarPolicy::Compat,
        legacy_sidecar_discovery: true,
        manifest_path: None,
    }
}

fn r0_projected_scalar(
    surface: &std::collections::BTreeMap<BoundarySymbol, BoundaryValue>,
    name: &str,
) -> f64 {
    surface
        .get(&BoundarySymbol::from(name))
        .copied()
        .unwrap_or_else(|| panic!("missing projected management scalar {name}"))
        .as_f64()
}

// Admission checks parser/projection identity rather than a computed numerical
// result, so a tolerance could conceal a changed input coefficient.
fn r0_assert_exact_scalar(actual: f64, expected: f64) {
    assert_eq!(actual.to_bits(), expected.to_bits());
}

fn r0_assert_ordered_climate_span(span: &ClimateRunSpanSummary, expected_days: usize) {
    assert_eq!(span.days.len(), expected_days);
    assert!(span.days.windows(2).all(|pair| {
        let left = (pair[0].year, pair[0].month, pair[0].day_of_month);
        let right = (pair[1].year, pair[1].month, pair[1].day_of_month);
        left < right
    }));
}

fn r0_assert_perennial_projection(
    management: &openwepp_input_contract::parsers::management::ManagementParseOutput,
    expected_ofes: usize,
) {
    assert_eq!(management.topology_count, expected_ofes);
    assert_eq!(management.section_counts.nop, 0);
    let projected = build_hillslope_pl_runtime_surfaces_from_management(management)
        .expect("production PL projection should accept unchanged admission management");

    for ofe_index in 1..=expected_ofes {
        let slot = format!("pl_growth_slot_{ofe_index:04}_crop_0001_");
        r0_assert_exact_scalar(
            r0_projected_scalar(&projected.pl_growth_surface, &format!("{slot}imngmt")),
            2.0,
        );
        r0_assert_exact_scalar(
            r0_projected_scalar(&projected.pl_growth_surface, &format!("{slot}jdplt")),
            0.0,
        );
        r0_assert_exact_scalar(
            r0_projected_scalar(&projected.pl_growth_surface, &format!("{slot}jdstop")),
            0.0,
        );
        r0_assert_exact_scalar(
            r0_projected_scalar(&projected.pl_growth_surface, &format!("{slot}gddmax")),
            0.0,
        );
        r0_assert_exact_scalar(
            r0_projected_scalar(&projected.pl_growth_surface, &format!("{slot}beinp")),
            0.0,
        );
        r0_assert_exact_scalar(
            r0_projected_scalar(&projected.pl_growth_surface, &format!("{slot}dlai")),
            0.5,
        );
        r0_assert_exact_scalar(
            r0_projected_scalar(&projected.pl_growth_surface, &format!("{slot}dropfc")),
            1.0,
        );
        r0_assert_exact_scalar(
            r0_projected_scalar(&projected.pl_growth_surface, &format!("{slot}decfct")),
            1.0,
        );
        r0_assert_exact_scalar(
            r0_projected_scalar(&projected.pl_growth_surface, &format!("{slot}spriod")),
            90.0,
        );
        let decomp_slot = format!("pl_decomp_slot_{ofe_index:04}_crop_0001_");
        r0_assert_exact_scalar(
            r0_projected_scalar(
                &projected.pl_decomp_surface,
                &format!("{decomp_slot}mgtopt"),
            ),
            3.0,
        );
        r0_assert_exact_scalar(
            r0_projected_scalar(&projected.pl_decomp_surface, &format!("{decomp_slot}ncut")),
            0.0,
        );
        r0_assert_exact_scalar(
            r0_projected_scalar(
                &projected.pl_decomp_surface,
                &format!("{decomp_slot}ncycle"),
            ),
            0.0,
        );
        r0_assert_exact_scalar(
            r0_projected_scalar(
                &projected.pl_decomp_surface,
                &format!("{decomp_slot}oratea"),
            ),
            0.0,
        );
        r0_assert_exact_scalar(
            r0_projected_scalar(
                &projected.pl_decomp_surface,
                &format!("{decomp_slot}orater"),
            ),
            0.0,
        );
    }
}

fn r0_assert_pmet_selection(
    request: &HillslopeRunRequest,
    inputs: &ParsedHillslopeRunInputs,
    expected_line: i32,
) {
    let targets = resolve_hillslope_output_targets(&inputs.runfile).expect("output targets");
    let sidecars = resolve_hillslope_sidecars(request, inputs, &targets).expect("sidecar intake");
    assert_eq!(sidecars.discovery_mode, "legacy-sidecar-discovery");
    let mut pmetpara = sidecars.pmetpara.clone();
    let projection = crate::hillslope::intake_lane_setup::project_typed_pmetpara_runtime(
        &inputs.management,
        &mut pmetpara,
        sidecars.pmetpara_mode,
    )
    .expect("production PMET projection");
    assert!(projection.sidecar_present);
    assert_eq!(projection.iflget, 2);
    let selected = projection.selected.expect("configured PMET selection");
    assert_eq!(selected.line_index, expected_line);
    assert!(!selected.fallback_first_row_used);
    r0_assert_exact_scalar(selected.kcb, 0.95);
    r0_assert_exact_scalar(selected.rawp, 0.8);
}

#[test]
fn r0_unchanged_p61_and_p102_parser_admission_projects_full_available_spans() {
    let p61_request = r0_admission_request(
        r0_admission_fixture_dir("erosion_single_ofe_p61"),
        "p61.run",
    );
    let p61_inputs =
        load_hillslope_run_inputs(&p61_request).expect("unchanged p61 production intake");
    let p61_span =
        build_climate_run_span_summary(&p61_inputs.climate).expect("p61 span projection");
    r0_assert_ordered_climate_span(&p61_span, 4_018);
    assert_eq!(
        (p61_span.first_day.year, p61_span.first_day.julian_day),
        (2000, 1)
    );
    assert_eq!(
        (p61_span.last_day.year, p61_span.last_day.julian_day),
        (2010, 365)
    );
    assert_eq!(
        p61_span.days.len() * p61_inputs.management.topology_count,
        4_018
    );
    r0_assert_perennial_projection(&p61_inputs.management, 1);
    r0_assert_pmet_selection(&p61_request, &p61_inputs, 3);

    let p102_request = r0_admission_request(
        r0_admission_fixture_dir("erosion_multi_ofe_p102"),
        "p102.run",
    );
    let p102_inputs =
        load_hillslope_run_inputs(&p102_request).expect("unchanged p102 production intake");
    let p102_span =
        build_climate_run_span_summary(&p102_inputs.climate).expect("p102 span projection");
    r0_assert_ordered_climate_span(&p102_span, 3_652);
    assert_eq!(
        (p102_span.first_day.year, p102_span.first_day.julian_day),
        (1, 1)
    );
    assert_eq!(
        (p102_span.last_day.year, p102_span.last_day.julian_day),
        (10, 365)
    );
    assert_eq!(
        p102_span.days.len() * p102_inputs.management.topology_count,
        7_304
    );
    r0_assert_perennial_projection(&p102_inputs.management, 2);
    r0_assert_pmet_selection(&p102_request, &p102_inputs, 15);
}
