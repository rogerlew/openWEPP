    use openwepp_hillslope_orchestrator::supplied_native_contract::{
        ColdSnowClock, ColdSnowCover, ColdSnowDayV1, ColdSnowMaterial, ColdSnowRawBasis,
        ColdSnowRawSupportV1, ColdSnowSite, DirectGenericColdRunInput, DrySnowProvenance,
        DrySnowReceipt, DrySnowSolverWitness, Provenance,
    };

    fn admission_cold_fixture() -> (ColdSnowRawSupportV1, Vec<ColdSnowDayV1>, Vec<openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeDayEnvelope>) {
        let input = decode(include_bytes!("../../../../tests/fixtures/native_supplied/two_days.json")).expect("common fixture");
        let envelopes = input.days.iter().enumerate().map(|(index, _)| day_envelope(&input, index).expect("valid common envelope")).collect::<Vec<_>>();
        let support = ColdSnowRawSupportV1 { support_id:"cold-support".into(), material:ColdSnowMaterial { density_kg_m3:100., grain_radius_um:100. }, site:ColdSnowSite { area_id:"area".into(), provider_id:"provider".into(), latitude_deg:43., longitude_deg:243., elevation_m:1., timezone:"UTC".into() }, cover:ColdSnowCover { sigma_topo_m:25., provenance:Provenance { producer_id:"test".into(), source_uri:"test".into(), method:"test".into(), assumptions:vec!["test".into()] } }, raw_basis:ColdSnowRawBasis { basis_id:"OPENWEPP_COLD_RAW_BASIS_V1".into(), sha256:"183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7".into(), length_bytes:9_227_603 } };
        let days = envelopes.iter().map(|envelope| ColdSnowDayV1 { control:"ASSUMED_FOR_EXECUTION".into(), support_id:"cold-support".into(), clocks:(0_u64..48).map(|slot| { let ordinal=envelope.identity.day_ordinal*48+slot; let start=envelope.identity.start_epoch_s+slot*1800; ColdSnowClock { clock_ordinal:ordinal, start_epoch_s:start, end_epoch_s:start+1800, thermal_interval_id:1_000_000+ordinal*2, cover_proposal_id:1_000_001+ordinal*2, right_endpoint_dry_snow:None } }).collect() }).collect();
        (support, days, envelopes)
    }

    #[test]
    fn shared_cold_run_qualifier_admits_two_days_and_rejects_global_aliases() {
        let (support, days, envelopes) = admission_cold_fixture();
        assert_eq!(DirectGenericColdRunInput::try_new(&support, &days, &envelopes).expect("qualified").days().len(), 2);
        let mut empty_support = support.clone(); empty_support.support_id.clear();
        assert!(DirectGenericColdRunInput::try_new(&empty_support, &days, &envelopes).is_err());
        let mut nonprintable_support = support.clone(); nonprintable_support.site.provider_id = "bad\nprovider".into();
        assert!(DirectGenericColdRunInput::try_new(&nonprintable_support, &days, &envelopes).is_err());
        let mut malformed_provenance = support.clone(); malformed_provenance.cover.provenance.assumptions.clear();
        assert!(DirectGenericColdRunInput::try_new(&malformed_provenance, &days, &envelopes).is_err());
        let mut positive = days.clone();
        let clock = &positive[1].clocks[0];
        positive[1].clocks[0].right_endpoint_dry_snow = Some(DrySnowReceipt {
            receipt_id: "day-two-positive".into(), run_id: 42, source_id: "source".into(),
            provider_id: "provider".into(), tile_id: "tile".into(), area_id: "area".into(),
            utc_date: envelopes[1].identity.utc_date.clone(), day_ordinal: 1,
            clock_ordinal: clock.clock_ordinal, start_epoch_s: clock.start_epoch_s,
            end_epoch_s: clock.end_epoch_s, phase: "dry_snow_v1".into(),
            producer_profile: "EXTERNAL_HP_CALORIC_V1".into(), caloric_model_id: "EXTERNAL_DRY_SNOW_V1".into(),
            mass_kg_m2: 0.0036, enthalpy_j_m2: -17.540609330314524, temperature_k: Some(270.83642379836516),
            receiver_lineage: "test".into(), provenance: DrySnowProvenance { humidity_convention: "DirectVaporPressure".into(), conversion_method: "direct".into(), conversion_reference: "test".into(), source_identity: "day-two-positive".into(), support: "test-clock".into(), units: "Pa".into() },
            solver_witness: Some(DrySnowSolverWitness { air_temperature_k: 273.7, actual_vapor_pressure_pa: 361.63320359603375, evaluations: 35, midpoint_evaluations: 33, half_width_k: 1.3475016658048844e-09, absolute_residual_kg_m3: 3.279117428978129e-13 }),
        });
        assert!(DirectGenericColdRunInput::try_new(&support, &positive, &envelopes).is_ok());
        let mut local_positive = positive.clone(); local_positive[1].clocks[0].right_endpoint_dry_snow.as_mut().expect("endpoint").clock_ordinal = 0;
        assert!(DirectGenericColdRunInput::try_new(&support, &local_positive, &envelopes).is_err());
        let mut foreign = positive.clone(); foreign[1].clocks[0].right_endpoint_dry_snow.as_mut().expect("endpoint").provider_id = "foreign".into();
        assert!(DirectGenericColdRunInput::try_new(&support, &foreign, &envelopes).is_err());
        let mut foreign_run = positive.clone(); foreign_run[1].clocks[0].right_endpoint_dry_snow.as_mut().expect("endpoint").run_id = 99;
        assert!(DirectGenericColdRunInput::try_new(&support, &foreign_run, &envelopes).is_err());
        let mut provenance = positive.clone(); provenance[1].clocks[0].right_endpoint_dry_snow.as_mut().expect("endpoint").provenance.source_identity = "foreign".into();
        assert!(DirectGenericColdRunInput::try_new(&support, &provenance, &envelopes).is_err());
        let mut crossed = positive.clone(); crossed[1].clocks[0].right_endpoint_dry_snow.as_mut().expect("endpoint").start_epoch_s += 1800;
        assert!(DirectGenericColdRunInput::try_new(&support, &crossed, &envelopes).is_err());
        let mut duplicate_endpoint = positive.clone(); let first = duplicate_endpoint[1].clocks[0].right_endpoint_dry_snow.clone().expect("endpoint");
        let second_clock = &duplicate_endpoint[1].clocks[1];
        duplicate_endpoint[1].clocks[1].right_endpoint_dry_snow = Some(DrySnowReceipt { clock_ordinal: second_clock.clock_ordinal, start_epoch_s: second_clock.start_epoch_s, end_epoch_s: second_clock.end_epoch_s, ..first });
        assert!(DirectGenericColdRunInput::try_new(&support, &duplicate_endpoint, &envelopes).is_err());
        let mut cross_family = positive.clone(); cross_family[1].clocks[0].thermal_interval_id = cross_family[1].clocks[0].cover_proposal_id;
        assert!(DirectGenericColdRunInput::try_new(&support, &cross_family, &envelopes).is_err());
        let mut zero = days.clone(); let zero_clock = &zero[1].clocks[0];
        zero[1].clocks[0].right_endpoint_dry_snow = Some(DrySnowReceipt { receipt_id:"day-two-zero".into(), run_id:42, source_id:"source".into(), provider_id:"provider".into(), tile_id:"tile".into(), area_id:"area".into(), utc_date:envelopes[1].identity.utc_date.clone(), day_ordinal:1, clock_ordinal:zero_clock.clock_ordinal, start_epoch_s:zero_clock.start_epoch_s, end_epoch_s:zero_clock.end_epoch_s, phase:"dry_snow_v1".into(), producer_profile:"EXTERNAL_HP_CALORIC_V1".into(), caloric_model_id:"EXTERNAL_DRY_SNOW_V1".into(), mass_kg_m2:0., enthalpy_j_m2:0., temperature_k:None, receiver_lineage:"test".into(), provenance:DrySnowProvenance { humidity_convention:"DirectVaporPressure".into(), conversion_method:"direct".into(), conversion_reference:"test".into(), source_identity:"day-two-zero".into(), support:"test-clock".into(), units:"Pa".into() }, solver_witness:None });
        assert!(DirectGenericColdRunInput::try_new(&support, &zero, &envelopes).is_ok());
        let mut local = days.clone(); local[1].clocks[0].clock_ordinal = 0;
        assert!(DirectGenericColdRunInput::try_new(&support, &local, &envelopes).is_err());
        let mut duplicate = days.clone(); duplicate[1].clocks[0].thermal_interval_id = days[0].clocks[0].thermal_interval_id;
        assert!(DirectGenericColdRunInput::try_new(&support, &duplicate, &envelopes).is_err());
        let mut future = days.clone(); future[0].clocks[0].thermal_interval_id = envelopes[1].requests()[0].interval_id;
        assert!(DirectGenericColdRunInput::try_new(&support, &future, &envelopes).is_err());
    }

    #[test]
    fn shared_cold_dto_requires_nullable_keys_but_accepts_explicit_null() {
        let receipt = || serde_json::json!({"receipt_id":"zero","run_id":42,"source_id":"source","provider_id":"provider","tile_id":"tile","area_id":"area","utc_date":"2026-01-02","day_ordinal":1,"clock_ordinal":48,"start_epoch_s":86400,"end_epoch_s":88200,"phase":"dry_snow_v1","producer_profile":"EXTERNAL_HP_CALORIC_V1","caloric_model_id":"EXTERNAL_DRY_SNOW_V1","mass_kg_m2":0.0,"enthalpy_j_m2":0.0,"temperature_k":null,"receiver_lineage":"test","provenance":{"humidity_convention":"DirectVaporPressure","conversion_method":"direct","conversion_reference":"test","source_identity":"zero","support":"test-clock","units":"Pa"},"solver_witness":null});
        assert!(serde_json::from_value::<DrySnowReceipt>(receipt()).is_ok());
        for key in ["temperature_k", "solver_witness", "receipt_id"] {
            let mut value = receipt(); value.as_object_mut().expect("receipt").remove(key);
            assert!(serde_json::from_value::<DrySnowReceipt>(value).is_err(), "{key}");
        }
        let clock = || serde_json::json!({"clock_ordinal":48,"start_epoch_s":86400,"end_epoch_s":88200,"thermal_interval_id":1000,"cover_proposal_id":1001,"right_endpoint_dry_snow":null});
        assert!(serde_json::from_value::<ColdSnowClock>(clock()).is_ok());
        let mut missing = clock(); missing.as_object_mut().expect("clock").remove("right_endpoint_dry_snow");
        assert!(serde_json::from_value::<ColdSnowClock>(missing).is_err());
    }
