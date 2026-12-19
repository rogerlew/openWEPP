// Artifact-only draft. Insert inside native_ground.rs::tests after source lease.
mod sc46_physical {
    use super::*;

    fn column(tl: f64, ml: f64, soil: &[(f64, f64)]) -> (NativeGroundParameters, NativeGroundState) {
        let mut p = parameters();
        let n = soil.len();
        p.soil_depth_m = vec![0.1; n];
        p.soil_porosity = vec![0.45; n];
        p.soil_solid_heat_capacity_j_m3_k = vec![2e6; n];
        p.soil_suction_m = vec![0.2; n];
        p.soil_b = vec![4.; n];
        p.soil_solid_k_w_m_k = vec![2.5; n];
        p.soil_dry_k_w_m_k = vec![0.2; n];
        let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
        let (w, i, h) = if tl < TF { (0., ml, (cd + CI * ml) * (tl - TF)) }
            else { (ml, 0., cd * (tl - TF) + ml * (LF + CW * (tl - TF))) };
        let s = NativeGroundState {
            litter: NativeGroundLitter { total_water: mass(ml).unwrap(), capacity_state: NativeGroundCapacityState::Free,
                liquid: mass(w).unwrap(), ice: mass(i).unwrap(), enthalpy: energy(h).unwrap(), temperature: temp(tl).unwrap() },
            soil: soil.iter().enumerate().map(|(j, &(t, m))| NativeGroundSoilLayer {
                total_water: mass(m).unwrap(), temperature: temp(t).unwrap(), enthalpy: energy(soil_phase(t, m, &p, j).unwrap().2).unwrap()
            }).collect(),
        };
        (p, s)
    }
    fn interior(s: &NativeGroundState, p: &NativeGroundParameters) -> NativeGroundForcing {
        let t = s.litter.temperature.as_kelvin();
        let a = 0.5 * (1. - (std::f64::consts::PI * s.litter.total_water.as_kg_m2() / (120. * p.litter_depth_m)).cos());
        let q = qsat(t, boundary().pressure_pa, t < TF || s.litter.ice.as_kg_m2() > 0.).unwrap();
        forcing(t, (a * q + q) * 0.5)
    }
    fn support(s: &NativeGroundState, p: &NativeGroundParameters, f: &NativeGroundForcing, h: f64) {
        let r = stage_rates(s, p, &boundary(), f, None).unwrap();
        assert_eq!(r.el, 0.); assert_eq!(r.ei, 0.);
        match wet_thermal_step_limit(s, p, &boundary(), f, None, &r).unwrap() {
            WetThermalSupport::Limited(limit) => assert!(h <= limit, "h={h}, limit={limit}"),
            WetThermalSupport::NotApplicable => {},
            WetThermalSupport::Rejected => panic!("prospective fixture outside selected support"),
        }
        assert!(h <= cfl_limit(s, p).unwrap());
        assert!(h <= NativeGroundNumericalProfile::practical().proposal_cap_s);
    }
    fn no_material(pre: &NativeGroundState, post: &NativeGroundState, p: &NativeGroundParameters, r: &NativeGroundReceipt) {
        assert_eq!(pre.litter.total_water, post.litter.total_water);
        for (a,b) in pre.soil.iter().zip(&post.soil) { assert_eq!(a.total_water,b.total_water); }
        let l=&r.ledger;
        for x in [l.liquid_in,l.liquid_out,l.ice_in,l.ice_out,l.rain_mass_in,l.rain_energy_in,
            l.drain_mass_out,l.drain_energy_out,l.vapor_energy_in,l.vapor_energy_out,
            l.liquid_energy_in,l.liquid_energy_out,l.ice_energy_in,l.ice_energy_out,
            l.inward_snow_drain_mass,l.inward_snow_drain_energy] { assert_eq!(x,0.); }
        let (t,w,i)=litter_inverse(post.litter.enthalpy.as_j_m2(),post.litter.liquid.as_kg_m2(),post.litter.ice.as_kg_m2(),p).unwrap();
        assert_eq!(post.litter.temperature.as_kelvin(),t); assert_eq!(post.litter.liquid.as_kg_m2(),w); assert_eq!(post.litter.ice.as_kg_m2(),i);
        closure(pre,post,p,r).unwrap();
    }
    fn checked_step(s: &NativeGroundState,p: &NativeGroundParameters,f: &NativeGroundForcing,h:f64) -> (NativeGroundState,NativeGroundReceipt) {
        support(s,p,f,h);
        let before=s.clone();
        let raw=elementary_with_rates(s,p,h,stage_rates(s,p,&boundary(),f,None).unwrap()).unwrap();
        let saved=raw.clone();
        assert!(wet_thermal_candidate_certificate(s,&raw.0,p,&boundary(),f,None,h).unwrap());
        assert_eq!(raw,saved); assert_eq!(*s,before);
        let actual=elementary(s,p,&boundary(),f,None,h).unwrap();
        let zero=hourly_rain(0.,TF);
        assert_eq!(actual,elementary(s,p,&boundary(),f,Some(&zero),h).unwrap());
        assert_eq!(actual,raw); no_material(s,&actual.0,p,&actual.1); actual
    }
    fn fine(s:&NativeGroundState,p:&NativeGroundParameters,f:&NativeGroundForcing,h:f64)->Box<FineTrial> {
        let first=checked_step(s,p,f,h*0.5);
        let second=checked_step(&first.0,p,f,h*0.5);
        let FineOutcome::Complete(result)=fine_probe(s,p,&boundary(),f,None,h).unwrap() else {panic!("physical fine pair not complete")};
        assert_eq!(result.half.state,first.0);assert_eq!(result.half.receipt,first.1);
        assert_eq!(result.end.state,second.0);assert_eq!(result.end.receipt,second.1);
        let zero=hourly_rain(0.,TF);
        let FineOutcome::Complete(parity)=fine_probe(s,p,&boundary(),f,Some(&zero),h).unwrap() else {panic!("zero-rain fine pair")};
        assert_eq!(result.events,parity.events);assert_eq!(result.half.pieces,parity.half.pieces);assert_eq!(result.end.pieces,parity.end.pieces);
        let mut combined=result.half.receipt.clone();add(&mut combined,&result.end.receipt);no_material(s,&result.end.state,p,&combined);
        result
    }
    fn localized(s:&NativeGroundState,p:&NativeGroundParameters,f:&NativeGroundForcing,h:f64,keys:&[NativeGroundEventKey])->(f64,Box<FineTrial>) {
        let saved=s.clone();
        let Localized::Complete(t,result)=localize_boundary(s,p,&boundary(),f,None,h).unwrap() else {panic!("physical localization not complete")};
        assert!(t>0. && t<=h);assert_eq!(*s,saved);
        let replay=fine(s,p,f,t);assert_eq!(result.events,replay.events);assert_eq!(result.half.pieces,replay.half.pieces);assert_eq!(result.end.pieces,replay.end.pieces);
        for key in keys {assert!(result.events.contains(key),"missing {key:?}");}
        if t>1e-6 {let lower=fine(s,p,f,t-1e-6);assert!(lower.events.is_empty(),"lower bracket contains event");}
        let zero=hourly_rain(0.,TF);
        let Localized::Complete(zt,z)=localize_boundary(s,p,&boundary(),f,Some(&zero),h).unwrap() else {panic!("zero-rain localization")};
        assert_eq!(t,zt);assert_eq!(result.events,z.events);assert_eq!(result.half.pieces,z.half.pieces);assert_eq!(result.end.pieces,z.end.pieces);
        (t,result)
    }
    fn crossing(s:&NativeGroundState,p:&NativeGroundParameters,f:&NativeGroundForcing,j:usize)->f64 {
        let r=stage_rates(s,p,&boundary(),f,None).unwrap();let rate=r.faces[j]-r.faces.get(j+1).copied().unwrap_or(0.);
        assert!(rate<0.);let t=(LF*s.soil[j].total_water.as_kg_m2()-s.soil[j].enthalpy.as_j_m2())/rate;assert!(t>0.);t
    }
    #[test]
    fn sc46_physical_top_crossing_both_halves_and_next_cold_route() {
        let (p,s)=column(272.,0.2,&[(TF+1e-6,20.),(TF,20.)]);let f=interior(&s,&p);let tc=crossing(&s,&p,&f,0);
        let key=NativeGroundEventKey::SoilFreezeTransition{layer:0};
        for (factor,first) in [(1.5,false),(2.5,true)] {
            let h=factor*tc;let pair=fine(&s,&p,&f,h);
            assert_eq!(pair.half.state.soil[0].temperature.as_kelvin()<=TF,first);
            assert!(pair.end.state.soil[0].temperature.as_kelvin()<TF);
            let journal=if first {&pair.half.journal}else{&pair.end.journal};assert!(journal.iter().any(|x|x.event_keys.contains(&key)));
            let (_,event)=localized(&s,&p,&f,h,std::slice::from_ref(&key));
            let end=&event.end.state;let rates=stage_rates(end,&p,&boundary(),&f,None).unwrap();
            assert_eq!(wet_thermal_step_limit(end,&p,&boundary(),&f,None,&rates).unwrap(),WetThermalSupport::NotApplicable);
            let after=checked_step(end,&p,&f,0.25*tc);assert!(!event_keys(end,&after.0,&p).contains(&key));
        }
    }
    #[test]
    fn sc46_physical_rounding_witnesses_preserve_candidate_and_receipt() {
        let (p,s)=column(272.,0.2,&[(TF+1e-5,1e-8)]);let f=interior(&s,&p);let tc=crossing(&s,&p,&f,0);
        let upper=1.5*tc;let lower=next_up_nonnegative(next_up_nonnegative(next_up_nonnegative(upper)));
        for (h,negative) in [(upper,false),(lower,true)] {
            let raw=elementary_with_rates(&s,&p,h,stage_rates(&s,&p,&boundary(),&f,None).unwrap()).unwrap();
            let a=s.soil[0].enthalpy.as_j_m2();let b=raw.0.soil[0].enthalpy.as_j_m2();let boundary=LF*s.soil[0].total_water.as_kg_m2();
            let tau=h*(boundary-a)/(b-a);let rounded=a+(tau/h)*(b-a);
            assert_eq!(rounded<boundary,negative,"h={h:?}, rounded={rounded:?}, boundary={boundary:?}");assert_ne!(rounded,boundary);
            assert_eq!(checked_step(&s,&p,&f,h),raw);
            fine(&s,&p,&f,h);localized(&s,&p,&f,h,&[NativeGroundEventKey::SoilFreezeTransition{layer:0}]);
        }
    }
    #[test]
    fn sc46_physical_litter_first_retains_later_soil_crossing() {
        let (p,s)=column(TF-0.01,0.2,&[(TF+1e-8,20.)]);let mut f=interior(&s,&p);let tc=crossing(&s,&p,&f,0);
        let r=stage_rates(&s,&p,&boundary(),&f,None).unwrap();let fl=-2.*s.litter.enthalpy.as_j_m2()/tc;
        f.lw_down_w_m2=SIGMA*s.litter.temperature.as_kelvin().powi(4)+(fl+r.faces[0])/boundary().emissivity;
        let raw=checked_step(&s,&p,&f,1.5*tc);assert!(raw.0.litter.enthalpy.as_j_m2()>0.);assert!(raw.0.soil[0].temperature.as_kelvin()<TF);
        let (_,event)=localized(&s,&p,&f,1.5*tc,&[NativeGroundEventKey::LitterFreezeTransition]);
        assert!(!event.events.contains(&NativeGroundEventKey::SoilFreezeTransition{layer:0}));
    }
    #[test]
    fn sc46_physical_r1_coarse_tie_is_not_a_fine_tie_diagnostic() {
        let (p,s)=column(TF-0.01,0.2,&[(TF+1e-8,20.)]);let mut f=interior(&s,&p);let tc=crossing(&s,&p,&f,0);
        let r=stage_rates(&s,&p,&boundary(),&f,None).unwrap();f.lw_down_w_m2=SIGMA*s.litter.temperature.as_kelvin().powi(4)+(-s.litter.enthalpy.as_j_m2()/tc+r.faces[0])/boundary().emissivity;
        let pair=fine(&s,&p,&f,tc);assert!(pair.events.is_empty());
        eprintln!("R1 fixed coarse tie: tc={tc:?} LW={:?} fine_litter_H={:?} fine_soil_T={:?}",f.lw_down_w_m2,pair.end.state.litter.enthalpy,pair.end.state.soil[0].temperature);
    }
    #[test]
    #[ignore = "Retained original prospective tie premise; execute explicitly as diagnostic expected failure, never acceptance"]
    fn sc46_physical_r1_original_tie_premise_expected_failure() {
        let (p,s)=column(TF-0.01,0.2,&[(TF+1e-8,20.)]);let mut f=interior(&s,&p);let tc=crossing(&s,&p,&f,0);
        let r=stage_rates(&s,&p,&boundary(),&f,None).unwrap();f.lw_down_w_m2=SIGMA*s.litter.temperature.as_kelvin().powi(4)+(-s.litter.enthalpy.as_j_m2()/tc+r.faces[0])/boundary().emissivity;
        localized(&s,&p,&f,1.5*tc,&[NativeGroundEventKey::LitterFreezeTransition,NativeGroundEventKey::SoilFreezeTransition{layer:0}]);
    }
    #[test]
    fn sc46_physical_r2_fine_and_localizer_simultaneous_litter_soil() {
        let (p,s)=column(TF-0.01,0.2,&[(TF+1.238_471_889_443_802e-7,20.)]);let mut f=interior(&s,&p);
        f.lw_down_w_m2=351.507_682_272_435_83;
        let keys=[NativeGroundEventKey::LitterFreezeTransition,NativeGroundEventKey::SoilFreezeTransition{layer:0}];
        let pair=fine(&s,&p,&f,1.);assert!(pair.half.state.litter.enthalpy.as_j_m2()<0.);assert!(pair.half.state.soil[0].temperature.as_kelvin()>TF);
        assert_eq!(pair.events,keys);let (_,result)=localized(&s,&p,&f,1.,&keys);assert_eq!(result.events,keys);
        let coarse=checked_step(&s,&p,&f,1.);let mut combined=pair.half.receipt.clone();add(&mut combined,&pair.end.receipt);
        assert!(lte(&coarse.0,&pair.end.state,&p,&coarse.1,&combined,NativeGroundNumericalProfile::practical()).unwrap()<=1.);
    }
    #[test]
    fn sc46_physical_deeper_existing_route_and_boundary_row_exclusion() {
        let (p,s)=column(272.,0.2,&[(TF+1e-6,20.),(TF,20.),(TF,20.)]);let f=interior(&s,&p);let h=1.5*crossing(&s,&p,&f,0);
        let mut conductances=Vec::new();for (j,soil) in s.soil.iter().enumerate(){let (w,i,_)=soil_phase(soil.temperature.as_kelvin(),soil.total_water.as_kg_m2(),&p,j).unwrap();conductances.push(k_soil(soil.temperature.as_kelvin(),w,i,&p,j).unwrap());}
        let top=1./(p.litter_depth_m/0.1+p.soil_depth_m[0]/conductances[0]);let internal=(0..2).map(|j|1./(p.soil_depth_m[j]/(2.*conductances[j])+p.soil_depth_m[j+1]/(2.*conductances[j+1]))).collect::<Vec<_>>();
        for j in 0..3 {let left=if j==0{top}else{internal[j-1]};let right=internal.get(j).copied().unwrap_or(0.);let c=p.soil_depth_m[j]*(1.-p.soil_porosity[j])*p.soil_solid_heat_capacity_j_m3_k[j]+CW*20.;let weights=[1.-h*(left+right)/c,h*left/c,h*right/c];assert!(weights[0]>=0.5);assert!(weights.iter().all(|w|*w>=0.));assert!((weights.iter().sum::<f64>()-1.).abs()<1e-15);}
        let raw=checked_step(&s,&p,&f,h);assert!(raw.0.soil[0].temperature.as_kelvin()<TF);assert!(raw.0.soil[1..].iter().all(|v|v.temperature.as_kelvin()>=TF));
        let (p,s)=column(272.,0.2,&[(TF-1.,20.),(TF+1e-6,20.),(TF,20.)]);let f=interior(&s,&p);let r=stage_rates(&s,&p,&boundary(),&f,None).unwrap();assert_eq!(wet_thermal_step_limit(&s,&p,&boundary(),&f,None,&r).unwrap(),WetThermalSupport::NotApplicable);
        let h=1.5*crossing(&s,&p,&f,1);fine(&s,&p,&f,h);localized(&s,&p,&f,h,&[NativeGroundEventKey::SoilFreezeTransition{layer:1}]);
    }
    #[test]
    fn sc46_physical_soil_soil_grouped_tie_existing_route() {
        let (p,seed)=column(272.,0.2,&[(TF+1e-6,20.),(272.,20.),(TF,20.)]);let f=interior(&seed,&p);let rates=stage_rates(&seed,&p,&boundary(),&f,None).unwrap();
        let kt=rates.faces[0]/(272.-seed.soil[0].temperature.as_kelvin());let ki=rates.faces[1]/(seed.soil[0].temperature.as_kelvin()-272.);
        let a=ki*(TF-272.);let b=kt*(TF-272.)+a;let delta=1e-6*a/(kt*1e-6+b);
        let (p,s)=column(272.,0.2,&[(TF+1e-6,20.),(272.,20.),(TF+delta,20.)]);let f=interior(&s,&p);let h=1.5*crossing(&s,&p,&f,0);
        let (_,event)=localized(&s,&p,&f,h,&[NativeGroundEventKey::SoilFreezeTransition{layer:0},NativeGroundEventKey::SoilFreezeTransition{layer:2}]);
        assert_eq!(event.events,vec![NativeGroundEventKey::SoilFreezeTransition{layer:0},NativeGroundEventKey::SoilFreezeTransition{layer:2}]);
    }
    #[test]
    fn sc46_physical_exact_tf_direction_matrix_and_fresh_start() {
        for (frozen,direction) in [(true,-1),(true,0),(true,1),(false,-1),(false,0),(false,1)] {
            let tl=if direction==0 {TF}else if frozen {272.}else{280.};
            let layers=if direction<0 && !frozen {vec![(TF,20.),(250.,20.)]}else if direction>0 && frozen {vec![(TF,20.),(280.,20.)]}else{vec![(TF,20.)]};
            let (p,mut s)=column(tl,0.2,&layers);
            if frozen && direction==0 {s.litter.enthalpy=energy(0.).unwrap();s.litter.liquid=mass(0.).unwrap();s.litter.ice=mass(0.2).unwrap();}
            let mut f=interior(&s,&p);
            if direction==0 {let ta=TF+if frozen{-1.}else{1.};f.boundary_temperature=temp(ta).unwrap();f.lw_down_w_m2=SIGMA*ta.powi(4);}
            let r=stage_rates(&s,&p,&boundary(),&f,None).unwrap();let flux=r.faces[0]-r.faces.get(1).copied().unwrap_or(0.);
            assert_eq!(flux.total_cmp(&0.),match direction {-1=>std::cmp::Ordering::Less,0=>std::cmp::Ordering::Equal,_=>std::cmp::Ordering::Greater});
            let selected=wet_thermal_step_limit(&s,&p,&boundary(),&f,None,&r).unwrap();
            if direction<0 {assert_eq!(selected,if frozen{WetThermalSupport::NotApplicable}else{WetThermalSupport::Rejected});}
            else {assert!(matches!(selected,WetThermalSupport::Limited(_)));let next=checked_step(&s,&p,&f,1e-4);let next_rates=stage_rates(&next.0,&p,&boundary(),&f,None).unwrap();let refreshed=wet_thermal_step_limit(&next.0,&p,&boundary(),&f,None,&next_rates).unwrap();if frozen && direction==0 {assert_eq!(refreshed,WetThermalSupport::NotApplicable);} }
        }
    }
    fn norm(a:&NativeGroundState,b:&NativeGroundState)->f64 {
        (a.litter.temperature.as_kelvin()-b.litter.temperature.as_kelvin()).abs().max(a.soil.iter().zip(&b.soil).map(|(a,b)|(a.temperature.as_kelvin()-b.temperature.as_kelvin()).abs()).fold(0.,f64::max))
    }
    #[test]
    fn sc46_physical_two_fresh_halves_both_sign_maxnorm() {
        let (p,origin)=column(272.,0.2,&[(280.,20.),(280.,20.)]);let f=interior(&origin,&p);let half=0.125;
        for coordinate in 0..3 {
            let mut ends=Vec::new();let mut starts=Vec::new();let mut mids=Vec::new();
            for sign in [-1.,1.] {let mut tl=272.;let mut ts=[280.,280.];if coordinate==0 {tl+=sign*1e-6;}else{ts[coordinate-1]+=sign*1e-6;}
                let (_,s)=column(tl,0.2,&[(ts[0],20.),(ts[1],20.)]);let first=checked_step(&s,&p,&f,half);let second=checked_step(&first.0,&p,&f,half);
                starts.push(s);mids.push(first.0);ends.push(second.0);
            }
            let initial=norm(&starts[0],&starts[1]);let first=norm(&mids[0],&mids[1]);let second=norm(&ends[0],&ends[1]);
            assert!(first<=initial+1e-12,"coordinate={coordinate} first={first} initial={initial}");assert!(second<=initial+1e-12,"coordinate={coordinate} composed={second} initial={initial}");
        }
    }
    #[test]
    fn sc46_physical_ice_deadband_endpoints_outside_and_exclusions() {
        let (p,s)=column(272.,0.2,&[(280.,20.)]);let qi=qsat(272.,boundary().pressure_pa,true).unwrap();let a=0.5*(1.-(std::f64::consts::PI*0.2/(120.*p.litter_depth_m)).cos());let lower=a*qi;
        for q in [lower,qi] {let f=forcing(272.,q);let r=stage_rates(&s,&p,&boundary(),&f,None).unwrap();assert_eq!(r.el,0.);assert_eq!(r.ei,0.);assert!(matches!(wet_thermal_step_limit(&s,&p,&boundary(),&f,None,&r).unwrap(),WetThermalSupport::Limited(_)));}
        for q in [next_down_nonnegative(lower),next_up_nonnegative(qi)] {let f=forcing(272.,q);let r=stage_rates(&s,&p,&boundary(),&f,None).unwrap();assert_ne!(r.ei,0.);assert_eq!(wet_thermal_step_limit(&s,&p,&boundary(),&f,None,&r).unwrap(),WetThermalSupport::NotApplicable);let end=elementary(&s,&p,&boundary(),&f,None,1e-6).unwrap();closure(&s,&end.0,&p,&end.1).unwrap();}
        for capacity in [false,true] {let m=if capacity {120.*p.litter_depth_m}else{0.};let (_,mut value)=column(272.,m,&[(280.,20.)]);if capacity {value.litter.capacity_state=NativeGroundCapacityState::CapacityActive;}let f=forcing(272.,if capacity{qi}else{qi*0.5});let r=stage_rates(&value,&p,&boundary(),&f,None).unwrap();assert_eq!(wet_thermal_step_limit(&value,&p,&boundary(),&f,None,&r).unwrap(),WetThermalSupport::NotApplicable);}
    }
    #[test]
    fn sc46_physical_selected_failure_no_fallback_and_public_rollback() {
        let (p,s)=column(272.,0.2,&[(280.,20.)]);let upper=qsat(272.,boundary().pressure_pa,true).unwrap();let mut f=forcing(250.,next_down_nonnegative(upper));
        let h=0.1;support(&s,&p,&f,h);let raw=elementary_with_rates(&s,&p,h,stage_rates(&s,&p,&boundary(),&f,None).unwrap()).unwrap();let saved=raw.clone();
        assert!(!wet_thermal_candidate_certificate(&s,&raw.0,&p,&boundary(),&f,None,h).unwrap());assert_eq!(raw,saved);
        assert!(matches!(elementary(&s,&p,&boundary(),&f,None,h),Err(TrialFailure::NumericalSupportLimited)));
        assert!(matches!(fine_probe(&s,&p,&boundary(),&f,None,h).unwrap(),FineOutcome::NumericalSupportLimited{..}));
        let mut state=s.clone();let mut trace=Vec::new();let result=advance_native_ground(&mut state,&p,&boundary(),&f,&interval(),h,Some(&mut trace));
        assert!(matches!(result,Err(NativeGroundError::Numerical(_))),"{result:?}");assert_eq!(state,s);assert!(trace.is_empty());
        f.lw_down_w_m2=f64::NAN;
        assert!(matches!(elementary(&s,&p,&boundary(),&f,None,h),Err(TrialFailure::Guard(NativeGroundError::Numerical("surface flux domain")))));
        let before=state.clone();assert!(advance_native_ground(&mut state,&p,&boundary(),&f,&interval(),h,Some(&mut trace)).is_err());assert_eq!(state,before);assert!(trace.is_empty());
    }
    #[test]
    fn sc46_physical_above_selected_ceiling_rejects_unchanged() {
        let (p,s)=column(272.,0.2,&[(280.,20.)]);let f=interior(&s,&p);let r=stage_rates(&s,&p,&boundary(),&f,None).unwrap();let WetThermalSupport::Limited(limit)=wet_thermal_step_limit(&s,&p,&boundary(),&f,None,&r).unwrap() else {panic!("selected fixture")};let original=s.clone();
        assert!(matches!(elementary(&s,&p,&boundary(),&f,None,next_up_nonnegative(limit)),Err(TrialFailure::NumericalSupportLimited)));assert_eq!(s,original);
    }
}
