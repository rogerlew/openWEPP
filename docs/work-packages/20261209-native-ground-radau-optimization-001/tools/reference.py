"""Independent fixed-step conserved RK4 references; never candidate code.

Three prospectively fixed step widths expose numerical spread, not a rigorous
error bound. Physical functions are the previously pinned Python reconstruction.
"""
import argparse
import copy
import hashlib
import json
import math
import subprocess
import sys
from dataclasses import asdict
from pathlib import Path

P = Path(__file__).resolve().parents[1]
PRIOR = P.parent / '20261209-native-ground-radau-proof-001'
sys.path.insert(0, str(PRIOR / 'tools'))
import prepare_physical as physics

G = physics.G


def flatten(value, prefix=''):
    if isinstance(value, dict):
        return {k: v for name, part in value.items()
                for k, v in flatten(part, prefix + ('.' if prefix else '') + name).items()}
    if isinstance(value, list):
        return {k: v for i, part in enumerate(value)
                for k, v in flatten(part, prefix + '.' + str(i)).items()}
    return {prefix: value}


def parameters(case):
    return G._parameters_from_protocol({**physics.PROTOCOL, 'geometry': case['geometry']})


def project(y, case, params):
    litter = G.litter_inverse(y[0], y[1], params.litter_dry_capacity_j_m2_k,
                             params.litter_capacity_kg_m2)
    soil = [G.soil_inverse(m, h, p) for m, h, p in
            zip(case['geometry']['soil_total_water_kg_m2'], y[2:], params.soil, strict=True)]
    if not all(250 <= x.temperature_k <= 320 for x in [litter, *soil]):
        raise ValueError('independent reference thermal domain')
    return litter, soil


def initial(case, params):
    z = case['z0']
    return [z[0], z[1], *[G.soil_phase_from_mass_temperature(m, t, p).enthalpy_j_m2
            for m, t, p in zip(case['geometry']['soil_total_water_kg_m2'], z[2:], params.soil, strict=True)]]


def rates(y, case, params):
    state = project(y, case, params)
    f, receipt = physics.C.rates(state, case['forcing'], case['forcing'], params)
    flat = flatten(receipt)
    receipt = {k: v for k, v in flat.items() if k not in
               ('accepted_steps', 'ledger.melt', 'ledger.freeze') and
               not k.startswith(('soil_melt.', 'soil_freeze.'))}
    return f, receipt, state


def observe(observed, state, case, params):
    litter, soil = state
    def add(name, value):
        if not math.isfinite(value):
            raise ValueError('nonfinite independent event observation '+name)
        if name not in observed:
            observed[name] = {'min': value, 'max': value}
        else:
            observed[name]['min'] = min(observed[name]['min'], value)
            observed[name]['max'] = max(observed[name]['max'], value)
    add('litter_lower', litter.enthalpy_j_m2)
    add('litter_upper', litter.enthalpy_j_m2-G.LF_J_KG*litter.total_mass_kg_m2)
    for i,(s,p) in enumerate(zip(soil,params.soil)):
        add(f'soil_tf.{i}',s.temperature_k-G.TF_K)
        # Closed-form capped-water onset is equivalent to the printed log law.
        m = s.total_mass_kg_m2
        if m > 0.:
            x = (1000*p.depth_m*p.porosity/m)**p.clapp_hornberger_b
            onset = G.LF_J_KG*G.TF_K/(G.LF_J_KG+G.GRAVITY_M_S2*p.saturated_suction_m*x)
            add(f'soil_cap.{i}',s.temperature_k-onset)
    cap = params.litter_capacity_kg_m2
    for phase in ('liquid','ice'):
        theta = (litter.liquid_kg_m2/(cap-litter.ice_kg_m2)
                 if phase=='liquid' and cap>litter.ice_kg_m2 else
                 litter.ice_kg_m2/cap if phase=='ice' else 0.)
        qs = G.saturation_specific_humidity(litter.temperature_k,case['forcing']['pressure_pa'],phase)
        availability = .5*(1-math.cos(math.pi*theta))
        q = case['forcing']['specific_humidity_kg_kg']
        add(f'vapor_lower.{phase}',availability*qs-q)
        add(f'vapor_upper.{phase}',qs-q)


def reference(case, width, start_y=None):
    params = parameters(case)
    y = initial(case, params) if start_y is None else list(start_y)
    start = list(y)
    duration = case['target_s'] - case['start_s']
    n = math.ceil(duration / width)
    if n <= 0:
        raise ValueError('nonpositive support')
    h = duration / n
    total = None
    melt = [0.] * 4
    freeze = [0.] * 4
    old_state = project(y, case, params)
    observed = {}
    observe(observed, old_state, case, params)
    for _ in range(n):
        k1, a1, _ = rates(y, case, params)
        k2, a2, s2 = rates([v+h*f/2 for v, f in zip(y, k1)], case, params)
        k3, a3, s3 = rates([v+h*f/2 for v, f in zip(y, k2)], case, params)
        k4, a4, s4 = rates([v+h*f for v, f in zip(y, k3)], case, params)
        for stage in (s2,s3,s4):
            observe(observed,stage,case,params)
        y = [v+h*(f1+2*f2+2*f3+f4)/6 for v, f1, f2, f3, f4 in zip(y, k1, k2, k3, k4)]
        inc = {k: h*(a1[k]+2*a2[k]+2*a3[k]+a4[k])/6 for k in a1}
        if total is None:
            total = {k: 0. for k in inc}
        for k, value in inc.items():
            total[k] += value
        new_state = project(y, case, params)
        observe(observed, new_state, case, params)
        before = [old_state[0], *old_state[1]]
        after = [new_state[0], *new_state[1]]
        for i, (pre, post) in enumerate(zip(before, after)):
            conversion = post.liquid_kg_m2-pre.liquid_kg_m2
            if i == 0:
                conversion -= inc['ledger.liquid_in']-inc['ledger.liquid_out']
                if ((pre.ice_kg_m2 == 0. and post.ice_kg_m2 == 0.) or
                    (pre.liquid_kg_m2 == 0. and post.liquid_kg_m2 == 0.)):
                    conversion = 0.  # pure-branch mass roundoff remains closure residual
            melt[i] += max(conversion, 0.)
            freeze[i] += max(-conversion, 0.)
        old_state = new_state
    litter, soil = old_state
    result = {'case_id': case['case_id'], 'source_kind': 'independent_reference',
            'start_s':case['start_s'],'target_s':case['target_s'], 'width_s': width, 'actual_width_s': h,
            'steps': n, 'start_y': start, 'end_y': y, 'observed_margins': observed,
            'observation_scope': 'RK stage and substep endpoint samples; not a certified continuous path bound',
            'projected': {'litter': asdict(litter), 'soil': [asdict(s) for s in soil]},
            'receipts': total, 'melt': melt, 'freeze': freeze,
            'end_z': [y[0], y[1], *[s.temperature_k for s in soil]]}
    result['closure'] = closures(result, case)
    return result


def closures(row, case):
    a = row['receipts']
    y0, y1 = row['start_y'], row['end_y']
    p = parameters(case)
    pre = project(y0, case, p)
    post = project(y1, case, p)
    groups = {}
    def add(name, terms, mass=False):
        residual = math.fsum(terms)
        scale = (1e-9 if mass else 1e-6)+1e-8*math.fsum(abs(x) for x in terms)
        groups[name] = {'residual': residual, 'limit': scale, 'normalized': abs(residual)/scale}
    add('litter_mass', [y1[0],-y0[0],a['ledger.liquid_out'],a['ledger.ice_out'],
                       -a['ledger.liquid_in'],-a['ledger.ice_in']], True)
    add('litter_energy', [y1[1],-y0[1],-a['q_sw'],-a['q_lw'],a['sensible'],
                         a['top_litter_debit'],a['ledger.liquid_energy_out'],a['ledger.ice_energy_out'],
                         -a['ledger.liquid_energy_in'],-a['ledger.ice_energy_in']])
    for i in range(3):
        incoming = a['top_soil_credit'] if i==0 else a[f'internal_receiver_credits.{i-1}']
        outgoing = a[f'internal_owner_debits.{i}'] if i<2 else 0.
        add(f'soil_energy.{i}', [y1[2+i],-y0[2+i],incoming,outgoing])
    add('top_face', [a['top_litter_debit'],a['top_soil_credit']])
    for i in range(2):
        add(f'face.{i}', [a[f'internal_owner_debits.{i}'],a[f'internal_receiver_credits.{i}']])
    for i,(before,after) in enumerate(zip([pre[0],*pre[1]],[post[0],*post[1]])):
        ml,mi = row['melt'][i],row['freeze'][i]
        liquid = [after.liquid_kg_m2,-before.liquid_kg_m2,-ml,mi]
        ice = [after.ice_kg_m2,-before.ice_kg_m2,ml,-mi]
        if i==0:
            liquid += [-a['ledger.liquid_in'],a['ledger.liquid_out']]
            ice += [-a['ledger.ice_in'],a['ledger.ice_out']]
        add(f'phase_liquid.{i}',liquid,True)
        add(f'phase_ice.{i}',ice,True)
    add('system_energy',[v for pair in zip(y1[1:],[-x for x in y0[1:]]) for v in pair]+
        [-a['q_sw'],-a['q_lw'],a['sensible'],a['ledger.liquid_energy_out'],a['ledger.ice_energy_out'],
         -a['ledger.liquid_energy_in'],-a['ledger.ice_energy_in'],a['top_litter_debit'],a['top_soil_credit']]+
        [a[f'{name}.{i}'] for i in range(2) for name in ('internal_owner_debits','internal_receiver_credits')])
    return {'status': 'PASS' if all(x['normalized']<=1 for x in groups.values()) else 'FAIL',
            'checks': groups}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('inputs', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    if args.inputs.resolve() != (P/'inputs/cases.json').resolve():
        raise ValueError('reference requires frozen cases input')
    subprocess.run([sys.executable,str(P/'tools/reference_freeze.py'),'verify'],check=True)
    args.output.mkdir(parents=True, exist_ok=False)
    data = json.loads(args.inputs.read_text())
    completed = {}
    for template in data['cases']:
        for width in data['reference']['widths_s']:
            case = copy.deepcopy(template)
            start_y = None
            if 'start_from_case' in case:
                left = completed[(case['start_from_case'], width)]
                if left['closure']['status'] != 'PASS':
                    raise ValueError('reference forcing chain blocked by failed left closure')
                start_y = left['end_y']  # exact conserved carry, no re-projection
            result = reference(case, width, start_y)
            completed[(case['case_id'], width)] = result
            with (args.output / 'raw.jsonl').open('a') as stream:
                stream.write(json.dumps(result, allow_nan=False)+'\n')
            print(case['case_id'], width, result['steps'], flush=True)
    subprocess.run([sys.executable,str(P/'tools/reference_freeze.py'),'verify'],check=True)
    receipt = {'status': 'EXECUTED', 'argv':sys.argv,
               'raw_sha256': hashlib.sha256((args.output/'raw.jsonl').read_bytes()).hexdigest(),
               'reference_freeze_sha256': hashlib.sha256((P/'inputs/reference-freeze.json').read_bytes()).hexdigest(), 'inputs_sha256': hashlib.sha256(args.inputs.read_bytes()).hexdigest(),
               'reference_source_sha256': hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
               'physics_identities': physics.IDENTITIES,
               'scope': 'fixed RK4 support references; no rigorous global bound or production qualification'}
    (args.output / 'run.json').write_text(json.dumps(receipt, indent=2)+'\n')


if __name__ == '__main__':
    main()
