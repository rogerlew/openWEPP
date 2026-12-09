use std::fs;

const CONTRACT: &str =
    "docs/specifications/science-contracts/contracts/SC-LANDSURFACEENERGY-001.md";
const INDEX: &str = "docs/specifications/science-contracts/index.md";

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("read {path}: {error}"))
}

fn row<'a>(contract: &'a str, key: &str) -> &'a str {
    contract
        .lines()
        .find(|line| line.starts_with(&format!("| `{key}` |")))
        .unwrap_or_else(|| panic!("{CONTRACT} missing row {key}"))
}

#[test]
fn contract_binds_control_volume_closure_and_exact_one_custody() {
    let contract = read(CONTRACT);
    for required in [
        "contract_id: SC-LANDSURFACEENERGY-001",
        "E_s,1 - E_s,0 = dt * (R_sw + R_lw + H + LE + Q_p + Q_runon - Q_inf - Q_runoff + G)",
        "M_l,1 - M_l,0 = m_p + m_runon - m_evap - m_inf - m_runoff",
        "LE * dt = -L_v(T_s) * m_evap",
        "INV-LANDSURFACEENERGY-010",
        "INV-LANDSURFACEENERGY-011",
        "INV-LANDSURFACEENERGY-012",
        "INV-LANDSURFACEENERGY-013",
        "INV-LANDSURFACEENERGY-014",
        "INV-LANDSURFACEENERGY-015",
        "| `A` | `m^2` |",
        "| `dt` | `s` |",
        "| `T_s` | `K` |",
        "| `R_sw`, `R_lw` | `W m^-2` |",
        "TOL-LANDSURFACEENERGY-001",
        "TOL-LANDSURFACEENERGY-002",
        "`epsilon_E`, `epsilon_M` | `J m^-2`, `kg m^-2`",
        "`rho_E`, `rho_M` | `dimensionless`",
        "|epsilon_E| <= max(a_E, rho_E*sum_abs_energy_operands)",
        "|epsilon_M| <=\n  max(a_M, rho_M*sum_abs_mass_operands)",
        "validate before mutation and commit energy and\n  water state atomically",
        "surface records\n   `G`, while the sole soil/frost consumer records `-G`",
        "runon to `Q_runon`, infiltration to `Q_inf`, and\n   runoff to `Q_runoff`",
    ] {
        assert!(contract.contains(required), "{CONTRACT} missing {required}");
    }
}

#[test]
fn contract_preserves_adjacent_owners_and_rejects_terminal_payload() {
    let contract = read(CONTRACT);
    for required in [
        "SC-CLIMATE-001",
        "SC-EVAP-001",
        "SC-WATBAL-001",
        "SC-RUNOFFPART-001",
        "SC-SOIL-001",
        "SC-SUBHYD-001",
        "INV-SNOWENERGY-034",
        "Branch priority is `snow_terminal` rejection, then `snow_present` delegation",
        "Schema-v8 terminal liquid, energy, and time are censored",
        "must not mutate ET,\nrunoff, infiltration, soil, or frost",
        "a real scheduler consumer must prove",
        "authoritative upstream state reports zero represented\nsnow at the interval start",
        "legacy `surtmp(hour)` / `Thra` | not an alias of `T_s` in v1",
        "future named `degC <-> K` conversion and atomic cutover required",
    ] {
        assert!(contract.contains(required), "{CONTRACT} missing {required}");
    }
}

#[test]
fn authority_gaps_block_surrogate_or_production_claims() {
    let contract = read(CONTRACT);
    for required in [
        "science_implementation_status = NOT_IMPLEMENTED",
        "calibration_evidence_status = NOT_APPLICABLE",
        "identifiability_status = NOT_APPLICABLE",
        "AUTHORITY_MISSING",
        "NON_PROMOTABLE",
        "GAP-LANDSURFACEENERGY-001",
        "GAP-LANDSURFACEENERGY-006",
        "No production implementation is promotable",
        "provisional, surrogate, heuristic, or comparator-targeted physics",
        "Real-consumer proof remains intentionally unsatisfied",
        "Exact future precondition",
        "Exact future\npostcondition",
    ] {
        assert!(contract.contains(required), "{CONTRACT} missing {required}");
    }
}

#[test]
fn typed_failures_state_surface_and_guard_map_are_complete() {
    let contract = read(CONTRACT);
    for required in [
        "Required future inputs are one state identity",
        "Required outputs are end state",
        "Mutated state is limited to `E_s` and `M_l`",
        "### Invariant Guard Map",
        "| Invariant ID | Enforcement path | Guard class | Failure behavior | Evidence artifact |",
        "LSEB-E-001",
        "LSEB-E-010",
        "LSEB-E-011",
        "LSEB-E-012",
        "LSEB-E-013",
        "LSEB-E-014",
        "LSEB-E-015",
        "LSEB-E-020",
        "LSEB-E-021",
        "`git show\ndac3c950d8b16cc73774bf5ce2e7e11f80baac70:<path>`",
    ] {
        assert!(contract.contains(required), "{CONTRACT} missing {required}");
    }

    let guard_map = contract
        .split("### Invariant Guard Map")
        .nth(1)
        .expect("guard map section")
        .split("## Producer Obligations")
        .next()
        .expect("guard map terminator");
    for id in [
        "001", "002", "010", "011", "012", "013", "014", "015", "020", "021", "022", "030", "031",
        "032", "040", "041",
    ] {
        let invariant = format!("`INV-LANDSURFACEENERGY-{id}`");
        assert!(
            guard_map.contains(&format!("| {invariant} |")),
            "guard map missing {invariant}"
        );
    }

    for (symbol, units) in [
        ("A", "`m^2`"),
        ("dt", "`s`"),
        ("T_s", "`K`"),
        ("E_s,0`, `E_s,1", "`J m^-2`"),
        ("M_l,0`, `M_l,1", "`kg m^-2`"),
        ("R_sw`, `R_lw", "`W m^-2`"),
        ("H", "`W m^-2`"),
        ("LE", "`W m^-2`"),
        ("Q_p`, `Q_runon", "`W m^-2`"),
        ("Q_inf`, `Q_runoff", "`W m^-2`"),
        ("G", "`W m^-2`"),
        ("m_p`, `m_runon", "`kg m^-2`"),
        ("m_evap", "`kg m^-2`"),
        ("m_inf`, `m_runoff", "`kg m^-2`"),
    ] {
        assert!(
            row(&contract, symbol).contains(units),
            "{symbol} units changed"
        );
    }

    for mapping in [
        "non-finite/unit/domain failure | reject before mutation | `LSEB-E-001`",
        "duplicate/missing component lineage | reject | `LSEB-E-010`",
        "energy or water closure exceeds tolerance | reject atomically | `LSEB-E-011` / `LSEB-E-012`",
        "latent mass-energy mismatch | reject | `LSEB-E-013`",
        "ground-flux dual ownership | reject | `LSEB-E-014`",
        "negative end storage beyond tolerance | reject; no clamp/default | `LSEB-E-015`",
        "snow present | delegate exclusively to snow owner; no LSE mutation | `LSEB-E-020` on attempted dual evaluation",
        "snow terminal/censored payload present | reject; there is no v1 recipient | `LSEB-E-021`",
        "future branch selector plus poison vectors | runtime | `LSEB-E-020/021`; currently `HOLD`",
    ] {
        assert!(
            contract.contains(mapping),
            "typed mapping changed: {mapping}"
        );
    }
}

#[test]
fn schema_sections_test_vectors_and_registry_are_bound() {
    let contract = read(CONTRACT);
    let index = read(INDEX);
    for heading in [
        "## Purpose",
        "## Scientific Scope and Explicit Out-of-Scope Boundaries",
        "## Authority Anchors with Top-Down Citations",
        "## Variables and Units Using Canonical Symbols First",
        "## Algorithm State Surfaces",
        "## Algorithm Specification with Step Sequence",
        "## Branch and Guard Table",
        "## Invariants and Invariant Guard Map",
        "## Producer Obligations and Consumer Obligations",
        "## Symbol Alias Map",
        "## Constants and Parameters with Provenance Anchors",
        "## Unit-Governance Map",
        "## Tolerance and Numeric Notes",
        "## Calibration and Identifiability",
        "## Test-Vector Obligations",
        "## Binding Exposure Index",
        "## Gap Register and Promotability Labels",
        "## Change Log",
    ] {
        assert!(contract.contains(heading), "{CONTRACT} missing {heading}");
    }
    for poison in [
        "omit and duplicate precipitation water and",
        "runon water and heat",
        "infiltration water and heat",
        "runoff water and heat",
        "latent",
        "sensible",
        "shortwave",
        "longwave",
        "ground heat",
        "storage change",
        "evaporation",
        "infiltration",
        "runoff",
    ] {
        assert!(contract.contains(poison), "{CONTRACT} missing {poison}");
    }
    assert!(index.contains("| `SC-LANDSURFACEENERGY-001` |"));

    for expected in [
        "| all-zero flux | unchanged energy and water state with positive `dt` | `INV-010/011` |",
        "| terminal schema-v8 payload | reject with no mutation | `INV-021`, `LSEB-E-021` |",
        "| ground sign reversal | surface `G` equals soil/frost `-G` | `INV-013`, `LSEB-E-014` |",
        "| all-distinct operands | independently reconstructed `epsilon_E/epsilon_M` pass | `INV-010/011` |",
    ] {
        assert!(
            contract.contains(expected),
            "vector mapping changed: {expected}"
        );
    }

    for gap in ["001", "002", "003", "004", "005", "006"] {
        let line = row(&contract, &format!("GAP-LANDSURFACEENERGY-{gap}"));
        assert!(
            line.contains("`NON_PROMOTABLE`"),
            "gap {gap} lost NON_PROMOTABLE"
        );
        if gap == "004" {
            assert!(
                line.contains("`IMPLEMENTATION_MISSING`"),
                "gap 004 lost IMPLEMENTATION_MISSING"
            );
        } else {
            assert!(
                line.contains("`AUTHORITY_MISSING`"),
                "gap {gap} lost AUTHORITY_MISSING"
            );
        }
    }
}

#[test]
fn native_ground_contract_binds_admitted_slice_and_holds() {
    let contract = read("docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md");
    for required in [
        "OPENWEPP_NATIVE_GROUND_V1",
        "Murphy & Koop",
        "Q_SW=sum_b",
        "Q_LW=epsilon_l",
        "H_sens=",
        "full litter/top-soil thickness",
        "All-liquid",
        "h<=.5 min",
        "INV-NATIVEGROUND-001",
        "INV-NATIVEGROUND-002",
        "INV-NATIVEGROUND-003",
        "INV-NATIVEGROUND-004",
        "INV-NATIVEGROUND-005",
        "NG-E-004",
        "terminal/snow/rain reject",
        "LTE is distinct",
        "NATIVE-GROUND-V2",
        "Thin-snow node is HOLD",
        "Full C3/ET",
        "kg vapor kg^-1 moist air",
        "theta_l=W/(B_l-I)",
        "I=M-W",
        "log(1000*dz*phi)",
        "H_i'=H_i+h*(G_{i-1}-G_i)",
        "Numbered transaction",
        "Closure operands are floor",
    ] {
        assert!(
            contract.contains(required),
            "native-ground missing {required}"
        );
    }
}

#[test]
fn native_ground_registry_aliases_units_and_lifecycle_match_authority() {
    use openwepp_sim_contract::units::{BoundaryUnitRegistry, TypedBoundaryRequirement};
    let contract = read("docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md");
    let registry = BoundaryUnitRegistry::canonical_registry().expect("canonical registry");
    for (symbol, aliases, unit) in [
        (
            "native_ground_litter_mass",
            [
                "native_ground.litter_liquid_kg_m2",
                "native_ground.litter_ice_kg_m2",
            ],
            "kg m^-2",
        ),
        (
            "native_ground_enthalpy",
            [
                "native_ground.litter_enthalpy_j_m2",
                "native_ground.soil_enthalpy_j_m2",
            ],
            "J m^-2",
        ),
        (
            "native_ground_temperature",
            [
                "native_ground.litter_temperature_k",
                "native_ground.soil_temperature_k",
            ],
            "K",
        ),
    ] {
        for alias in aliases {
            let entry = registry
                .entry_for_boundary_alias(alias)
                .expect("native alias");
            assert_eq!(entry.canonical_symbol(), symbol);
            assert_eq!(entry.unit_label(), unit);
            assert_eq!(entry.contract_id(), "SC-NATIVEGROUND-001");
            assert_eq!(
                entry.typed_boundary(),
                TypedBoundaryRequirement::TypedRequired
            );
            assert!(
                contract.lines().any(
                    |line| line.starts_with(&format!("| `{symbol}` |")) && line.contains(alias)
                ),
                "missing alias {alias}"
            );
        }
    }
    for heading in [
        "## Variables and Units",
        "## Symbol Alias Map",
        "### Unit-governance map",
        "### Calibration and identifiability readiness",
    ] {
        assert!(contract.contains(heading), "missing {heading}");
    }
    let index = read(INDEX);
    let rows: Vec<_> = index
        .lines()
        .filter(|line| line.starts_with("| `SC-NATIVEGROUND-001` |"))
        .collect();
    assert_eq!(rows.len(), 1);
    let cells: Vec<_> = rows[0].split('|').map(str::trim).collect();
    for (name, cell) in [("status", cells[3]), ("maturity", cells[4])] {
        assert!(
            contract
                .lines()
                .any(|line| line == format!("{name}: {}", cell.trim_matches('`')))
        );
    }
    assert_eq!(
        cells[6],
        "`docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md`"
    );
}

#[test]
fn native_ground_hard_invariants_have_guards_and_consumer_vectors() {
    let contract = read("docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md");
    for (id, error) in [
        ("INV-NATIVEGROUND-001", "NG-E-001"),
        ("INV-NATIVEGROUND-002", "NG-E-002"),
        ("INV-NATIVEGROUND-003", "NG-E-003"),
        ("INV-NATIVEGROUND-004", "NG-E-004"),
        ("INV-NATIVEGROUND-005", "NG-E-002"),
    ] {
        assert!(row(&contract, id).contains(error), "missing guard {id}");
    }
    for (id, evidence) in [
        ("NG-V001", "provider provenance"),
        ("NG-V002", "NG-E-003, no mutation"),
        ("NG-V003", "complete batch rollback"),
        ("NG-V004", "every soil poststate"),
        ("NG-V005", "no hidden hydrology"),
        ("NG-V006", "actual donor enthalpy"),
        ("NG-V007", "no fallback/clamp"),
        ("NG-V008", "equal/opposite receipts"),
    ] {
        assert!(
            contract
                .lines()
                .any(|line| line.starts_with(&format!("| {id} |")) && line.contains(evidence)),
            "missing consumer obligation {id}"
        );
    }
    let normalized = contract.split_whitespace().collect::<Vec<_>>().join(" ");
    for tolerance in [
        "1e-9 kg m^-2+1e-8 sum_abs_mass",
        "1e-6 J m^-2+1e-8 sum_abs_energy",
        "1e-3 kg m^-2, 1 J m^-2",
        "relative 1e-2",
    ] {
        assert!(
            normalized.contains(tolerance),
            "missing independent tolerance {tolerance}"
        );
    }
    assert!(normalized.contains("LTE is distinct from"));
    assert!(normalized.contains("terminal/snow/rain reject"));
    assert!(normalized.contains("no draft companion grants runtime permission"));
}

#[test]
fn native_ground_coarse_feasibility_never_owns_physical_events() {
    let contract = read("docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md");
    let vector = contract
        .lines()
        .find(|line| line.starts_with("| NG-V009 |"))
        .expect("NG-V009 vector obligation");
    assert!(vector.contains("coarse-only boundary crossing while fine remains admissible"));
    assert!(vector.contains("estimator support rejection shares budget; no false physical event or missing LTE component"));
    let normalized = contract.split_whitespace().collect::<Vec<_>>().join(" ");
    for required in [
        "Only that trajectory owns physical event identities",
        "coarse-only capacity excursion does not establish physical overflow",
        "LTE requires both trajectories complete/admissible",
        "support-feasibility rejections share the same64-rejection budget",
        "Invalid immutable input, nonfinite arithmetic, failed inversion and closure failure retain immediate typed failure",
        "NG-V009",
    ] {
        assert!(
            normalized.contains(required),
            "missing event/estimator rule {required}"
        );
    }
}

#[test]
fn native_ground_withdrawal_support_is_not_physical_exhaustion() {
    let contract = read("docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md");
    let text = contract.split_whitespace().collect::<Vec<_>>().join(" ");
    for requirement in [
        "applies equally to coarse AND fine",
        "Commit no withdrawal-limit event/receipt",
        "Do not replace a positive remainder with zero",
        "The original Euler integrals",
        "Physical liquid exhaustion by freezing",
        "physical ice exhaustion by melting",
    ] {
        assert!(
            text.contains(requirement),
            "missing support authority {requirement}"
        );
    }
    let vector = contract
        .lines()
        .find(|line| line.starts_with("| NG-V010 |"))
        .expect("withdrawal support vector");
    assert!(vector.contains("either trial"));
    assert!(vector.contains("no phase borrowing or false physical event"));
    assert!(vector.contains("caloric conversion alone supplies finite physical exhaustion"));
}

#[test]
fn native_ground_thermal_stage_admissibility_preserves_hard_guards() {
    let contract = read("docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md");
    let normalized = contract.split_whitespace().collect::<Vec<_>>().join(" ");
    for required in [
        "H_min(M')=(Cd+ci*M')*(250-Tf)",
        "H_max(M')=Cd*(320-Tf)+M'*(Lf+cw*(320-Tf))",
        "ThermalSupportLimited(owner,boundary)",
        "candidate mass, not starting mass",
        "including every owner's",
        "separate integrated flux terms",
        "shared64-rejection budget and1e-9 s minimum",
        "An in-bracket inversion failure remains immediately hard",
        "Hdot-H_max'(M)*Mdot>0",
        "Hdot-H_min'(M)*Mdot<0",
        "Both conditions must hold at the same candidate",
        "meeting width alone does not terminate bisection while residual fails",
        "ThermalSupportLimited(owner,boundary)` BEFORE inversion",
        "Check all available candidate arithmetic",
        "for finiteness before returning a support limitation",
        "coarse, either fine half-stage, or localization replay rejects the whole proposal",
        "Discard tentative state, receipts and event candidates",
        "no temperature clipping or energy debit replacement",
        "No error-string or generic Numerical catch/retry",
        "No alternate solver or fallback is admitted",
        "Mdot=-(E_l+E_i)",
        "Hdot=Q_SW+Q_LW-H_sens-G-(E_l*h_v_donor_l+E_i*h_v_donor_i)",
        "NG-V011",
        "NG-V012",
    ] {
        assert!(
            normalized.contains(required),
            "missing thermal admission obligation: {required}"
        );
    }
}
