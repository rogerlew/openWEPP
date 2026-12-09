//! Forward calorics and analytic derivatives of SC-NATIVEGROUND-001.
use crate::{dual::D, *};
const TF: f64 = 273.15;
const LF: f64 = 333600.;
const CI: f64 = 2106.;
const CW: f64 = 4218.;
const CPV: f64 = 1846.;
const SIGMA: f64 = 5.670374419e-8;
#[derive(Clone, Debug)]
pub(crate) struct GeometryCache {
    cd: f64,
    capacity: f64,
    soil_cd: [f64; 3],
    soil_logcap: [f64; 3],
}
#[derive(Clone, Debug)]
pub(crate) struct ForcingCache {
    rho_g: f64,
    sw: f64,
    hv: f64,
}
fn require(ok: bool, field: &'static str) -> Result<(), RadauProofError> {
    if ok {
        Ok(())
    } else {
        Err(RadauProofError::InvalidInput { field })
    }
}
fn checked(x: D, name: &'static str) -> Result<D, RadauProofError> {
    if x.finite() {
        Ok(x)
    } else {
        Err(RadauProofError::NonFiniteResidual {
            stage: 0,
            operand: name,
        })
    }
}
fn temperature(t: f64) -> bool {
    t.is_finite() && (250.0..=320.0).contains(&t)
}
impl PreparedGeometry {
    pub fn new(input: GeometryInput) -> Result<Self, RadauProofError> {
        for (x, name) in [
            (input.area_m2, "area_m2"),
            (input.litter_depth_m, "litter_depth_m"),
            (input.litter_dry_density_kg_m3, "litter_density"),
            (
                input.litter_dry_specific_heat_j_kg_k,
                "litter_heat_capacity",
            ),
            (
                input.soil_solid_volumetric_heat_capacity_j_m3_k,
                "soil_heat_capacity",
            ),
            (input.soil_saturated_suction_m, "soil_suction"),
            (input.soil_clapp_hornberger_b, "soil_exponent"),
            (input.soil_solid_conductivity_w_m_k, "solid_conductivity"),
            (input.soil_dry_conductivity_w_m_k, "dry_conductivity"),
        ] {
            require(x.is_finite() && x > 0., name)?;
        }
        require(
            input.soil_porosity.is_finite() && input.soil_porosity > 0. && input.soil_porosity < 1.,
            "soil_porosity",
        )?;
        for x in input.soil_layer_depths_m {
            require(x.is_finite() && x > 0., "soil_depth")?;
        }
        for (m, dz) in input
            .soil_total_water_kg_m2
            .into_iter()
            .zip(input.soil_layer_depths_m)
        {
            require(
                m.is_finite() && m >= 0. && m / (1000. * dz) <= input.soil_porosity,
                "soil_mass",
            )?;
        }
        let cd = input.litter_depth_m
            * input.litter_dry_density_kg_m3
            * input.litter_dry_specific_heat_j_kg_k;
        let capacity = 1000. * 0.12 * input.litter_depth_m;
        let soil_cd = input.soil_layer_depths_m.map(|dz| {
            dz * (1. - input.soil_porosity) * input.soil_solid_volumetric_heat_capacity_j_m3_k
        });
        let soil_logcap = input
            .soil_layer_depths_m
            .map(|dz| (1000. * dz * input.soil_porosity).ln());
        require(
            cd.is_finite()
                && cd > 0.
                && capacity.is_finite()
                && capacity > 0.
                && (LF * capacity).is_finite()
                && soil_cd.iter().all(|x| x.is_finite() && *x > 0.)
                && soil_logcap.iter().all(|x| x.is_finite()),
            "geometry_cache",
        )?;
        Ok(Self {
            input,
            cache: GeometryCache {
                cd,
                capacity,
                soil_cd,
                soil_logcap,
            },
        })
    }
}
impl PreparedForcing {
    pub fn new(input: ForcingInput) -> Result<Self, RadauProofError> {
        require(
            !input.provider_id.is_empty() && !input.area_id.is_empty(),
            "boundary_identity",
        )?;
        require(
            input.start_s.is_finite()
                && input.start_s >= 0.
                && input.duration_s.is_finite()
                && input.duration_s > 0.
                && (input.start_s + input.duration_s).is_finite(),
            "forcing_interval",
        )?;
        require(temperature(input.temperature_k), "boundary_temperature")?;
        require(
            input.specific_humidity_kg_kg.is_finite()
                && (0.0..1.0).contains(&input.specific_humidity_kg_kg),
            "specific_humidity",
        )?;
        for (x, name) in [
            (input.pressure_pa, "pressure_pa"),
            (input.wind_m_s, "wind"),
            (input.momentum_roughness_m, "momentum_roughness"),
            (input.ground_roughness_m, "ground_roughness"),
        ] {
            require(x.is_finite() && x > 0., name)?;
        }
        require(
            input.reference_height_m.is_finite()
                && input.reference_height_m > 0.
                && input.displacement_m.is_finite()
                && input.displacement_m >= 0.
                && input.reference_height_m - input.displacement_m > input.momentum_roughness_m,
            "neutral_geometry",
        )?;
        require(input.pai.is_finite() && input.pai >= 0., "pai")?;
        require(
            input.pai == 0.
                || input
                    .canopy_provider_id
                    .as_ref()
                    .is_some_and(|id| !id.trim().is_empty()),
            "canopy_provider_id",
        )?;
        require(
            input.neutral && input.rain_kg_m2_s == 0. && input.ground_snow_kg_m2 == 0.,
            "supported_boundary",
        )?;
        for x in [
            input.sw_direct_vis_w_m2,
            input.sw_diffuse_vis_w_m2,
            input.sw_direct_nir_w_m2,
            input.sw_diffuse_nir_w_m2,
            input.lw_down_w_m2,
        ] {
            require(x.is_finite() && x >= 0., "radiation")?;
        }
        for x in [input.vis_albedo, input.nir_albedo, input.emissivity] {
            require(
                x.is_finite() && (0.0..=1.0).contains(&x),
                "radiative_fraction",
            )?;
        }
        let friction = 0.4 * input.wind_m_s
            / ((input.reference_height_m - input.displacement_m) / input.momentum_roughness_m).ln();
        let bare = (0.4 / 0.13) * (input.ground_roughness_m * friction / 1.5e-5).powf(-0.45);
        let cover = (-input.pai).exp();
        let conductance = (cover * bare + (1. - cover) * 0.004) * friction;
        let rho_g = input.pressure_pa / (287.05 * input.temperature_k) * conductance;
        let sw = (1. - input.vis_albedo) * (input.sw_direct_vis_w_m2 + input.sw_diffuse_vis_w_m2)
            + (1. - input.nir_albedo) * (input.sw_direct_nir_w_m2 + input.sw_diffuse_nir_w_m2);
        let hv = LF + 2501000. + CPV * (input.temperature_k - TF);
        require(
            rho_g.is_finite() && rho_g > 0. && sw.is_finite() && hv.is_finite(),
            "forcing_cache",
        )?;
        Ok(Self {
            input,
            cache: ForcingCache { rho_g, sw, hv },
        })
    }
}

fn qs(t: D, p: f64, ice: bool) -> Result<D, RadauProofError> {
    let logt = t.ln();
    let loge = if ice {
        9.550426 - 5723.265 / t + 3.53068 * logt - 0.00728332 * t
    } else {
        54.842763 - 6763.22 / t - 4.210 * logt
            + 0.000367 * t
            + (0.0415 * (t - 218.8)).tanh() * (53.878 - 1331.22 / t - 9.44523 * logt + 0.014025 * t)
    };
    let e = checked(loge.exp(), "saturation_pressure")?;
    require(p > e.v, "pressure_above_saturation")?;
    checked(0.622 * e / (p - 0.378 * e), "saturation_humidity")
}
const NAMES: [&str; 22] = [
    "internal_conduction.0",
    "internal_conduction.1",
    "internal_owner_debits.0",
    "internal_owner_debits.1",
    "internal_receiver_credits.0",
    "internal_receiver_credits.1",
    "ledger.ice_energy_in",
    "ledger.ice_energy_out",
    "ledger.ice_in",
    "ledger.ice_out",
    "ledger.liquid_energy_in",
    "ledger.liquid_energy_out",
    "ledger.liquid_in",
    "ledger.liquid_out",
    "ledger.vapor_energy_in",
    "ledger.vapor_energy_out",
    "q_lw",
    "q_sw",
    "sensible",
    "top_conduction",
    "top_litter_debit",
    "top_soil_credit",
];
impl ForwardStage {
    pub fn evaluate(
        geometry: &PreparedGeometry,
        forcing: &PreparedForcing,
        coordinate: StageCoordinate,
    ) -> Result<StageOutput, RadauProofError> {
        require(
            coordinate.values.iter().all(|x| x.is_finite()),
            "stage_coordinates",
        )?;
        let g = &geometry.input;
        let gc = &geometry.cache;
        let b = &forcing.input;
        let bc = &forcing.cache;
        let z: [D; 5] = std::array::from_fn(|i| D::variable(coordinate.values[i], i));
        let m = z[0];
        let h = z[1];
        require(m.v >= 0. && m.v <= gc.capacity, "litter_mass")?;
        if m.v == 0. && h.v == 0. {
            return Err(RadauProofError::NondifferentiableStage {
                stage: 0,
                branch: "dry_freezing_intersection",
            });
        }
        let mut branches = BranchMetadata {
            litter: BranchTag::Smooth,
            soil: [BranchTag::Smooth; 3],
            vapor: [BranchTag::Smooth; 2],
            conductivity: [BranchTag::Smooth; 3],
        };
        let (w, ice, t) = if h.v < 0. {
            (D::c(0.), m, TF + h / (gc.cd + CI * m))
        } else if h.v <= LF * m.v {
            (h / LF, m - h / LF, D::c(TF))
        } else {
            (m, D::c(0.), TF + (h - LF * m) / (gc.cd + CW * m))
        };
        if m.v == 0. {
            branches.litter = BranchTag::DryOneSided;
        } else if h.v == 0. {
            branches.litter = BranchTag::LitterMixedAtZero;
        } else if h.v == LF * m.v {
            branches.litter = BranchTag::LitterMixedAtLatentLimit;
        }
        checked(t, "litter_temperature")?;
        require(temperature(t.v), "litter_temperature")?;
        require(w.v >= 0. && ice.v >= 0., "litter_phase")?;
        let mut soil_w = [D::c(0.); 3];
        let mut soil_i = soil_w;
        let mut soil_h = soil_w;
        let mut conductivity = soil_w;
        for i in 0..3 {
            let ti = z[i + 2];
            require(temperature(ti.v), "soil_temperature")?;
            let mass = g.soil_total_water_kg_m2[i];
            let dz = g.soil_layer_depths_m[i];
            let water = if mass == 0. {
                branches.soil[i] = BranchTag::SoilDryAtZeroMass;
                D::c(0.)
            } else if ti.v >= TF {
                if ti.v == TF {
                    branches.soil[i] = BranchTag::SoilCappedAtFreezing;
                }
                D::c(mass)
            } else {
                let x = LF * (TF - ti) / (9.80616 * ti * g.soil_saturated_suction_m);
                let logcap = gc.soil_logcap[i] - x.ln() / g.soil_clapp_hornberger_b;
                if logcap.v >= mass.ln() {
                    if logcap.v == mass.ln() {
                        branches.soil[i] = BranchTag::SoilCappedAtWaterOnset;
                    }
                    D::c(mass)
                } else {
                    logcap.exp()
                }
            };
            soil_w[i] = checked(water, "soil_water")?;
            soil_i[i] = mass - water;
            soil_h[i] = gc.soil_cd[i] * (ti - TF)
                + soil_i[i] * CI * (ti - TF)
                + water * (LF + CW * (ti - TF));
            let tw = water / (1000. * dz);
            let ti_volume = soil_i[i] / (917. * dz);
            let sr = (tw + ti_volume) / g.soil_porosity;
            require(sr.v >= 0. && sr.v <= 1., "soil_saturation")?;
            conductivity[i] = if sr.v <= 1e-7 {
                if sr.v == 1e-7 {
                    branches.conductivity[i] = BranchTag::ConductivityDryAtSr1e7;
                }
                D::c(g.soil_dry_conductivity_w_m_k)
            } else {
                let fw = tw / (tw + ti_volume);
                let saturated = g.soil_solid_conductivity_w_m_k.powf(1. - g.soil_porosity)
                    * (g.soil_porosity * fw).pow_base(0.57)
                    * (g.soil_porosity * (1. - fw)).pow_base(2.29);
                let ke = if ti.v < TF {
                    sr
                } else {
                    let arg = 1. + sr.log10();
                    if arg.v <= 0. {
                        if arg.v == 0. {
                            branches.conductivity[i] = BranchTag::ConductivityWarmZeroAtSr01;
                        }
                        D::c(0.)
                    } else {
                        arg
                    }
                };
                g.soil_dry_conductivity_w_m_k + ke * (saturated - g.soil_dry_conductivity_w_m_k)
            };
            if ti.v == TF {
                branches.conductivity[i] = BranchTag::ConductivityWarmAtFreezing;
            }
            checked(soil_h[i], "soil_enthalpy")?;
            checked(conductivity[i], "soil_conductivity")?;
            require(
                soil_h[i].g[i + 2] > 0. && conductivity[i].v > 0.,
                "positive_caloric_conductivity",
            )?;
        }
        let kl = 0.1 + 0.03 * w / (1000. * g.litter_depth_m);
        let top = (t - z[2]) / (g.litter_depth_m / kl + g.soil_layer_depths_m[0] / conductivity[0]);
        let inner: [D; 2] = std::array::from_fn(|i| {
            (z[i + 2] - z[i + 3])
                / (g.soil_layer_depths_m[i] / (2. * conductivity[i])
                    + g.soil_layer_depths_m[i + 1] / (2. * conductivity[i + 1]))
        });
        let qsw = D::c(bc.sw);
        let qlw = b.emissivity * (b.lw_down_w_m2 - SIGMA * t.powi(4));
        let sensible = bc.rho_g * 1004.64 * (t - b.temperature_k);
        let ice_fraction = if m.v > 0. {
            ice / m
        } else {
            D::c(if t.v < TF { 1. } else { 0. })
        };
        let fraction = [1. - ice_fraction, ice_fraction];
        let theta = [
            if gc.capacity > ice.v {
                w / (gc.capacity - ice)
            } else {
                D::c(0.)
            },
            ice / gc.capacity,
        ];
        let mut mass_in = [D::c(0.); 2];
        let mut mass_out = mass_in;
        let mut energy_in = mass_in;
        let mut energy_out = mass_in;
        let mut vapor = mass_in;
        let mut hv_flux = mass_in;
        for p in 0..2 {
            require(theta[p].v >= 0. && theta[p].v <= 1., "vapor_availability")?;
            let availability = 0.5 * (1. - (std::f64::consts::PI * theta[p]).cos());
            let saturation = qs(t, b.pressure_pa, p == 1)?;
            let lower = availability * saturation;
            let q = b.specific_humidity_kg_kg;
            let exchange = if q < lower.v {
                lower - q
            } else if q <= saturation.v {
                if q == lower.v {
                    branches.vapor[p] = BranchTag::VaporDeadBandLower;
                } else if q == saturation.v {
                    branches.vapor[p] = BranchTag::VaporDeadBandUpper;
                }
                D::c(0.)
            } else {
                saturation - q
            };
            vapor[p] = bc.rho_g * fraction[p] * exchange;
            // Direction at a vanishing phase follows its admissible positive-
            // phase limit; deadband exchange zero retains zero derivatives.
            let donor = if exchange.v < 0. {
                D::c(bc.hv)
            } else {
                LF + 2501000. + CPV * (t - TF)
            };
            hv_flux[p] = vapor[p] * donor;
            if exchange.v < 0. {
                mass_in[p] = -vapor[p];
                energy_in[p] = -hv_flux[p];
            } else if exchange.v > 0. {
                mass_out[p] = vapor[p];
                energy_out[p] = hv_flux[p];
            }
        }
        let y = [m, h, soil_h[0], soil_h[1], soil_h[2]];
        let f = [
            -(vapor[0] + vapor[1]),
            qsw + qlw - sensible - top - hv_flux[0] - hv_flux[1],
            top - inner[0],
            inner[0] - inner[1],
            inner[1],
        ];
        let receipts = [
            qsw,
            qlw,
            sensible,
            top,
            top,
            -top,
            inner[0],
            inner[1],
            inner[0],
            inner[1],
            -inner[0],
            -inner[1],
            mass_in[0],
            mass_out[0],
            mass_in[1],
            mass_out[1],
            energy_in[0],
            energy_out[0],
            energy_in[1],
            energy_out[1],
            energy_in[0] + energy_in[1],
            energy_out[0] + energy_out[1],
        ];
        let receipts = [
            6, 7, 8, 9, 10, 11, 18, 19, 14, 15, 16, 17, 12, 13, 20, 21, 1, 0, 2, 3, 4, 5,
        ]
        .map(|i| receipts[i]);
        for x in y
            .iter()
            .chain(&f)
            .chain(&receipts)
            .chain(&soil_w)
            .chain(&soil_i)
        {
            checked(*x, "stage_output")?;
        }
        Ok(StageOutput {
            y: y.map(|x| x.v),
            f_y: f.map(|x| x.v),
            dy_dz: y.map(|x| x.g),
            jacobian_by_z: f.map(|x| x.g),
            projected: ProjectedState {
                litter: ProjectedLitter {
                    liquid_kg_m2: w.v,
                    ice_kg_m2: ice.v,
                    enthalpy_j_m2: h.v,
                    temperature_k: t.v,
                },
                soil: std::array::from_fn(|i| ProjectedSoil {
                    liquid_kg_m2: soil_w[i].v,
                    ice_kg_m2: soil_i[i].v,
                    enthalpy_j_m2: soil_h[i].v,
                    temperature_k: z[i + 2].v,
                }),
            },
            receipts: receipts.iter().map(|x| x.v).collect(),
            receipt_names: &NAMES,
            passive_derivatives: receipts.iter().map(|x| x.g).collect(),
            passive_derivative_names: &NAMES,
            branches,
        })
    }
}

impl PreparedGeometry {
    /// Diagnostic output-consumption checksum; never used by physical equations.
    pub fn diagnostic_checksum(&self) -> f64 {
        let g = &self.input;
        let c = &self.cache;
        [
            g.area_m2,
            g.litter_depth_m,
            g.litter_dry_density_kg_m3,
            g.litter_dry_specific_heat_j_kg_k,
            g.soil_porosity,
            g.soil_solid_volumetric_heat_capacity_j_m3_k,
            g.soil_saturated_suction_m,
            g.soil_clapp_hornberger_b,
            g.soil_solid_conductivity_w_m_k,
            g.soil_dry_conductivity_w_m_k,
            c.cd,
            c.capacity,
        ]
        .iter()
        .chain(&g.soil_layer_depths_m)
        .chain(&g.soil_total_water_kg_m2)
        .chain(&c.soil_cd)
        .chain(&c.soil_logcap)
        .sum()
    }
}
impl PreparedForcing {
    /// Diagnostic output-consumption checksum; never used by physical equations.
    pub fn diagnostic_checksum(&self) -> f64 {
        let f = &self.input;
        let c = &self.cache;
        let ids = f
            .provider_id
            .bytes()
            .chain(f.area_id.bytes())
            .chain(f.canopy_provider_id.as_deref().unwrap_or("").bytes())
            .map(f64::from)
            .sum::<f64>();
        ids + f.interval_id as f64
            + f64::from(f.neutral)
            + [
                f.start_s,
                f.duration_s,
                f.temperature_k,
                f.specific_humidity_kg_kg,
                f.sw_direct_vis_w_m2,
                f.sw_diffuse_vis_w_m2,
                f.sw_direct_nir_w_m2,
                f.sw_diffuse_nir_w_m2,
                f.lw_down_w_m2,
                f.pressure_pa,
                f.wind_m_s,
                f.reference_height_m,
                f.displacement_m,
                f.momentum_roughness_m,
                f.ground_roughness_m,
                f.pai,
                f.vis_albedo,
                f.nir_albedo,
                f.emissivity,
                f.rain_kg_m2_s,
                f.ground_snow_kg_m2,
                c.rho_g,
                c.sw,
                c.hv,
            ]
            .iter()
            .sum::<f64>()
    }
}
