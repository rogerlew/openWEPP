"""Prospective fixed support matrix. No candidate outputs are used to select cases."""
import copy
import json
import math
from pathlib import Path
import reference as R

P = Path(__file__).resolve().parents[1]


def prepare():
    source = json.loads((R.PRIOR/'inputs/physical.json').read_text())
    samples = {s['case_id']: s for s in source['samples']}
    cases = []

    def add(name, sample, duration=1800., start=0., z=None, role='diagnostic', forcing=None):
        sample = copy.deepcopy(samples[sample])
        boundary = {k: v for k, v in source['boundary'].items() if k not in ('provider', 'terminal_packet')}
        f = {**sample['forcing'], **boundary,
             'provider_id': source['boundary']['provider'], 'canopy_provider_id': None}
        if forcing is not None:
            f.update(forcing)
        f.update(start_s=start, duration_s=duration, interval_id=len(cases)+1)
        row = {'case_id': name, 'role': role, 'geometry': source['geometry'],
               'forcing': f, 'z0': z if z is not None else sample['z'],
               'start_s': start, 'target_s': start+duration}
        cases.append(row)
        return row

    for regime in ('warm', 'frozen'):
        for h in (1800., 900., 450.):
            add(f'{regime}_{int(h)}', regime+'_00', duration=h,
                role='smooth_support_and_work_refinement')
    add('mixed_1800', 'mixed', role='mixed_branch_diagnostic')
    noon = copy.deepcopy(R.physics.PROTOCOL['cases'][1]['daily_forcing_intervals'][12])
    add('litter_phase_crossing', 'mixed', z=[.8, -1000., 274., 275., 276.],
        forcing=noon, role='transition_diagnostic')
    g = source['geometry']
    x = (1000*g['soil_layer_depths_m'][0]*g['soil_porosity']/g['soil_total_water_kg_m2'][0])**g['soil_clapp_hornberger_b']
    onset = R.G.LF_J_KG*R.G.TF_K/(R.G.LF_J_KG+R.G.GRAVITY_M_S2*g['soil_saturated_suction_m']*x)
    warm = samples['warm_00']['z']
    add('soil_cap_onset_crossing', 'warm_00',
        z=[warm[0],warm[1],onset-1e-4,274.,275.], role='transition_diagnostic')
    add('soil_freezing_conductivity_crossing', 'warm_00',
        z=[warm[0],warm[1],R.G.TF_K-1e-4,274.,275.], role='transition_diagnostic')
    add('vapor_zero', 'vapor_lower_deadband', role='vapor_branch_diagnostic')
    t = 280.
    m = .6
    h = R.physics.PARAMS.litter_dry_capacity_j_m2_k*(t-R.G.TF_K)+m*R.G.h_liquid(t)
    qsat = R.G.saturation_specific_humidity(t, source['boundary']['pressure_pa'], 'liquid')
    availability = .5*(1-math.cos(math.pi*m/R.physics.PARAMS.litter_capacity_kg_m2))
    equilibrium = {'temperature_k': t, 'specific_humidity_kg_kg': qsat*(1+availability)/2,
                   'lw_down_w_m2': R.G.SIGMA_W_M2_K4*t**4,
                   'sw_direct_vis_w_m2': 0., 'sw_diffuse_vis_w_m2': 0.,
                   'sw_direct_nir_w_m2': 0., 'sw_diffuse_nir_w_m2': 0.}
    add('forcing_jump_left', 'warm_00', duration=900., z=[m,h,t,t,t],
        forcing=equilibrium, role='forcing_boundary_chain')
    right = add('forcing_jump_right', 'warm_00', duration=900., start=900., z=[m,h,t,t,t],
                forcing={**equilibrium, 'sw_direct_vis_w_m2': 25.}, role='forcing_boundary_chain')
    right['start_from_case'] = 'forcing_jump_left'
    return {'schema_version': 1, 'data_role': 'DIAGNOSTIC_ONLY; ASSUMED_FOR_EXECUTION',
            'cases': cases, 'reference': {'widths_s': [4.,2.,1.],
            'spread': 'full range across all three references; empirical, not rigorous enclosure'},
            'protected': {'temperature_k': .1, 'store_kg_m2': .1, 'phase_vapor_kg_m2': 1.,
                          'max_spread_fraction': .2, 'error_plus_spread_fraction': 1.},
            'local_estimator': {'mass_absolute': .001, 'energy_absolute': 1., 'relative': .01,
                                'norm': 'maximum over conserved and each passive component'},
            'cost': {'repetitions': 7, 'calibration_target_cpu_ns': 100000000,
                     'minimum_measurement_cpu_ns': 50000000, 'subtract_overhead': False},
            'notes': ['900/450 s smooth witnesses prospectively characterize support-size sensitivity; no adaptive retries',
                      'forcing right start consumes admitted left output; no instantaneous state jump',
                      'named transition is intended stress, observed crossing must be checked from independent references']}


if __name__ == '__main__':
    (P/'inputs/cases.json').write_text(json.dumps(prepare(), indent=2, allow_nan=False)+'\n')
