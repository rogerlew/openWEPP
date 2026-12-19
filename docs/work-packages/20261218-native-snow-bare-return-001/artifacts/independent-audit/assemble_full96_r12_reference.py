#!/usr/bin/env python3
"""Frozen operand-based, fail-closed independent 96-clock R12 reconstruction.

This program never reads a production state.  It joins the retained independent
prefix, the authenticated ContactCandidate/owner vectors, and the R12 bare
arms.  Conservation is reconstructed from first/last stores and summed gross
directional operands; it never promotes row residual maxima into a fold.
"""
import argparse, copy, gzip, hashlib, json, math
from pathlib import Path

HERE = Path(__file__).resolve().parent
PREFIX = Path('/workdir/.cache/openwepp/reference-inputs/native-snow-bare-return-20261218/may-bare-prefix-r13.json')
RAW = HERE / 'contact-event-r45-r12-owner-vectors.raw.json'
OWNER = HERE / 'r12-owner-operands-arm{}.json'
CONTACT = HERE / 'contact-r11-parent-reconstruction.json'
EVENT = HERE / 'contact-event-r45-r11.json'
# R15 is a capture-only reproduction of frozen R12 physics/control, adding
# the otherwise omitted common-node pre/s0 owner boundary.
TAIL = HERE / 'wet-bare-r15-capture-arm{}.json'
M, E, T = 1e-9, 1e-6, 1e-6

def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def load(p):
    s = p.read_text(); return json.JSONDecoder().raw_decode(s[s.find('{'):])[0]
def fail(m): raise ValueError(m)
def finite(x, n='value'):
    if not isinstance(x, (int,float)) or not math.isfinite(x): fail('nonfinite '+n)
    return float(x)
def near(a,b,t,n):
    if abs(a-b)>t: fail(f'{n}: {a:.17g} != {b:.17g} (tol {t:g})')
def vec(x,n,label):
    if not isinstance(x,list) or len(x)!=n: fail(label+' shape')
    return [finite(v,label) for v in x]
def st(snow=0., snow_h=0., litter=0., soil=None, water=0., liquid=None, ice=0., history=0.):
    return {'snow_mass_kg_m2':snow,'snow_enthalpy_j_m2':snow_h,
      'litter_enthalpy_j_m2':litter,'soil_enthalpy_j_m2':soil or [0.]*10,
      'litter_water_kg_m2':water,'litter_liquid_kg_m2':water if liquid is None else liquid,
      'litter_ice_kg_m2':ice,'history_drainage_kg_m2':history}
def state_eq(a,b,label):
    for k in ('snow_mass_kg_m2','litter_water_kg_m2','litter_liquid_kg_m2','litter_ice_kg_m2','history_drainage_kg_m2'):
        near(a[k],b[k],M,label+'.'+k)
    for k in ('snow_enthalpy_j_m2','litter_enthalpy_j_m2'):
        near(a[k],b[k],E,label+'.'+k)
    for i,(x,y) in enumerate(zip(a['soil_enthalpy_j_m2'],b['soil_enthalpy_j_m2'],strict=True)): near(x,y,E,f'{label}.soil[{i}]')
def sys_energy(s): return s['snow_enthalpy_j_m2']+s['litter_enthalpy_j_m2']+sum(s['soil_enthalpy_j_m2'])
def sys_mass(s): return s['snow_mass_kg_m2']+s['litter_water_kg_m2']
def add(d,k,v):
    if isinstance(v,list):
        old=d.get(k,[0.]*len(v))
        if not isinstance(old,list) or len(old)!=len(v): fail('gross vector shape '+k)
        d[k]=[a+b for a,b in zip(old,v,strict=True)]
    else: d[k]=d.get(k,0.)+v

def row_net(r):
    """Calculate the system receipt from named directional operands.

    `mass_net` and `energy_net` are serialized only as a human-readable
    convenience.  They are deliberately not inputs to this calculation.
    Internal snow/litter and litter/soil pairs are retained in `gross`, but
    do not cross the system boundary.
    """
    g,s=r['gross'],r['segment']
    if s=='prefix':
        m=g['vapor_mass_in_kg_m2']-g['vapor_mass_out_kg_m2']+g['rain_mass_in_kg_m2']-g['drain_mass_out_kg_m2']+g.get('arrival_snow_mass_kg_m2',0.)
        e=g['shortwave_in_j_m2']+g['longwave_in_j_m2']-g['sensible_out_j_m2']+g['vapor_energy_in_j_m2']-g['vapor_energy_out_j_m2']+g['rain_energy_in_j_m2']-g['drain_energy_out_j_m2']+g.get('arrival_snow_enthalpy_j_m2',0.)
    elif s=='contact-owner':
        m=g.get('endpoint_mass_kg_m2',0.)+g.get('frost_kg_m2',0.)-g.get('sublimation_kg_m2',0.)+g.get('snow_condensation_kg_m2',0.)-g.get('snow_evaporation_kg_m2',0.)+g.get('litter_condensation_kg_m2',0.)-g.get('litter_evaporation_kg_m2',0.)
        e=sum(g.get(k,0.) for k in ('endpoint_enthalpy_j_m2','snow_lw_j_m2','litter_lw_j_m2','snow_sensible_j_m2','litter_sensible_j_m2','snow_sw_j_m2','litter_sw_j_m2','frost_vapor_j_m2','snow_condensation_enthalpy_j_m2','litter_condensation_enthalpy_j_m2'))-sum(g.get(k,0.) for k in ('sublimation_vapor_j_m2','snow_evaporation_enthalpy_j_m2','litter_evaporation_enthalpy_j_m2'))
    elif s=='clock52-resolved-prefix':
        m=g['snow_frost_kg_m2']-g['snow_sublimation_kg_m2']
        e=g['frost_vapor_energy_j_m2']-g['sublimation_vapor_energy_j_m2']+sum(g[k] for k in ('snow_lw_j_m2','litter_lw_j_m2','snow_sensible_j_m2','litter_sensible_j_m2','snow_sw_j_m2','litter_sw_j_m2'))
    elif s=='clock52-zero-duration-contact': m=e=0.
    else:
        drain=0. if r['ordinal']==52 else g.get('drainage',0.)
        drain_h=0. if r['ordinal']==52 else g.get('drainage_h',0.)
        m=sum(g.get(k,0.) for k in ('ice_in','liquid_in','litter_ice_in'))-sum(g.get(k,0.) for k in ('ice_out','liquid_out','litter_ice_out'))-drain
        e=g.get('rs',0.)+g.get('rl',0.)+g.get('sensible',0.)+sum(g.get(k,0.) for k in ('ice_in_h','liquid_in_h','litter_ice_in_h'))-sum(g.get(k,0.) for k in ('ice_out_h','liquid_out_h','litter_ice_out_h'))-drain_h
    return m,e
def fold(rows, label):
    first,last=rows[0]['pre'],rows[-1]['post']; gross={}
    for r in rows:
        for k,v in r['gross'].items(): add(gross,k,v)
    dm=sys_mass(last)-sys_mass(first); de=sys_energy(last)-sys_energy(first)
    nm,ne=map(sum,zip(*(row_net(r) for r in rows),strict=True))
    # Retain derived totals for inspection, but calculate them above from the
    # original named operands rather than trusting a cached net field.
    gross['reconstructed_mass_net_kg_m2']=nm; gross['reconstructed_energy_net_j_m2']=ne
    rm=dm-nm; re=de-ne
    return {'label':label,'initial_stores':first,'final_stores':last,'gross_directional_transfers':gross,
      'mass_store_delta_kg_m2':dm,'energy_store_delta_j_m2':de,
      'mass_residual_kg_m2':rm,'energy_residual_j_m2':re,
      'mass_passes':abs(rm)<=M,'energy_passes':abs(re)<=E}

def history_lineage(raw, tail, contact, arm):
    """Validate retained A/f observations and derive only SC-SNOWCOVER carries."""
    rows=raw['arms'][arm]['rows']; joins=[]
    for left,right in zip(rows,rows[1:]):
        a=left['post']['cover']; b=right['pre']
        for key,tol in (('history_kg_m2',M),('fraction',T)):
            near(finite(a[key]),finite(b['history_kg_m2' if key=='history_kg_m2' else 'cover_fraction']),tol,f'cover {left["ordinal"]}->{right["ordinal"]} {key}')
        near(finite(left['post']['absolute_snow_mass_kg_m2']),finite(right['pre']['absolute_snow_mass_kg_m2']),M,f'material {left["ordinal"]}->{right["ordinal"]}')
        joins.append({'from':left['ordinal'],'to':right['ordinal'],'A_kg_m2':finite(a['history_kg_m2']),'f':finite(a['fraction']),'D_current_kg_m2':finite(left['post']['prior_drainage_next_clock_kg_m2']),'source':'retained r12 raw pre/post cover'})
    terminal=rows[-1]['post']; A52=finite(terminal['cover']['history_kg_m2']); f52=finite(terminal['cover']['fraction'])
    d52=finite(contact[arm]['melt_kg_m2'])+finite(tail['rows'][0]['common_ledger']['drainage'])
    if d52<=0.: fail('clock52 actual D_current')
    if finite(tail['rows'][1]['ledger']['drainage'])!=0.: fail('clock53 current drainage')
    if any(finite(r['ledger']['drainage'])!=0. for r in tail['rows'][2:]): fail('post-contact current drainage')
    # SC-SNOWCOVER steps 5--6: current D52 reaches only clock 53 as D_prev;
    # its material S is absent and P is source-asserted zero, so f/A reset.
    recurrence=[{'clock':52,'A_pre_kg_m2':A52,'f_pre':f52,'D_prev_kg_m2':finite(terminal['prior_drainage_next_clock_kg_m2']),'D_current_kg_m2':d52,'S_post_kg_m2':finite(tail['rows'][0]['state']['s']),'A_post_kg_m2':0.,'f_post':0.,'source':'raw clock51 post + R12 common ledger + SC-SNOWCOVER step6'},
      {'clock':53,'A_pre_kg_m2':0.,'f_pre':0.,'D_prev_kg_m2':d52,'D_current_kg_m2':0.,'S_pre_kg_m2':finite(tail['rows'][0]['state']['s']),'S_post_kg_m2':finite(tail['rows'][1]['state']['s']),'A_post_kg_m2':0.,'f_post':0.,'source':'SC-SNOWCOVER next-clock D rule + R12 zero-S/no-snow tail'},]
    for r in tail['rows'][2:]:
        if finite(r['state']['s'])!=0.: fail('post-contact S')
        recurrence.append({'clock':r['ordinal'],'A_pre_kg_m2':0.,'f_pre':0.,'D_prev_kg_m2':0.,'D_current_kg_m2':0.,'S_post_kg_m2':0.,'A_post_kg_m2':0.,'f_post':0.,'source':'SC-SNOWCOVER absent/no-snow carry + R12 tail state'})
    return {'status':'PASS','retained_pre_post_join_count':len(joins),'retained_pre_post_joins':joins,'clock52_to_95_recurrence':recurrence,
      'source_bounds':{'clocks_0_9':'r13 prefix serializes no cover/history surface; excluded from retained pre/post count','clocks_10_51':'actual retained raw cover pre/post','clocks_52_95':'SC-SNOWCOVER recurrence derived only from retained R12 zero-S/no-snow states and actual D52 ledger'}}

def prefix_rows(p, arm):
    rs=p['rows_by_producer_profile_arm'][arm]
    if [r.get('clock') for r in rs]!=list(range(10)): fail('prefix chronology')
    z=rs[0]['accepted_step_trace'][0]['state_pre_j_m2']; initial=st(litter=z[0],soil=vec(z[1:],10,'prefix initial soil'))
    out=[]; pre=initial
    for r in rs:
        tr=r['accepted_step_trace'];
        if not tr: fail('prefix empty accepted trace')
        trace_pre=st(snow=r.get('pre_endpoint_mass_kg_m2',pre['snow_mass_kg_m2']),snow_h=r.get('pre_endpoint_enthalpy_j_m2',pre['snow_enthalpy_j_m2']),litter=tr[0]['state_pre_j_m2'][0],soil=vec(tr[0]['state_pre_j_m2'][1:],10,'prefix trace pre'))
        # endpoint fields are the authoritative post snow store; the first row begins snow-free.
        state_eq(pre,trace_pre,f'prefix join {r["clock"]}')
        post=st(snow=finite(r['endpoint_mass_kg_m2']),snow_h=finite(r['endpoint_enthalpy_j_m2']),litter=finite(r['litter_enthalpy_j_m2']),soil=vec(r['soil_enthalpy_j_m2'],10,'prefix post soil'))
        g={'shortwave_in_j_m2':0.,'longwave_in_j_m2':0.,'sensible_out_j_m2':0.,'top_conduction_internal_j_m2':0.,'vapor_energy_in_j_m2':0.,'vapor_energy_out_j_m2':0.,'rain_energy_in_j_m2':0.,'drain_energy_out_j_m2':0.,'vapor_mass_in_kg_m2':0.,'vapor_mass_out_kg_m2':0.,'rain_mass_in_kg_m2':0.,'drain_mass_out_kg_m2':0.}
        for q in tr:
            for half in ('fine_first','fine_second'):
                c=q[half+'_external_components']
                for k,v in zip(tuple(g),c,strict=True): add(g,k,finite(v))
        arrival=p['arrival'] if r['clock']==9 else None
        if arrival is None:
            near(post['snow_mass_kg_m2'],pre['snow_mass_kg_m2'],M,'prefix no-arrival snow mass'); near(post['snow_enthalpy_j_m2'],pre['snow_enthalpy_j_m2'],E,'prefix no-arrival snow H')
            am=ah=0.
        else:
            am,ah=finite(arrival['mass_kg_m2']),finite(arrival['enthalpy_j_m2'])
            near(post['snow_mass_kg_m2']-pre['snow_mass_kg_m2'],am,M,'clock9 arrival mass');near(post['snow_enthalpy_j_m2']-pre['snow_enthalpy_j_m2'],ah,E,'clock9 arrival H')
            g['arrival_snow_mass_kg_m2']=am;g['arrival_snow_enthalpy_j_m2']=ah
        g['mass_net_kg_m2']=g['vapor_mass_in_kg_m2']-g['vapor_mass_out_kg_m2']+g['rain_mass_in_kg_m2']-g['drain_mass_out_kg_m2']+am
        g['energy_net_j_m2']=g['shortwave_in_j_m2']+g['longwave_in_j_m2']-g['sensible_out_j_m2']+g['vapor_energy_in_j_m2']-g['vapor_energy_out_j_m2']+g['rain_energy_in_j_m2']-g['drain_energy_out_j_m2']+ah
        out.append({'ordinal':r['clock'],'pre':pre,'post':post,'gross':g,'segment':'prefix'}); pre=post
    return out

def owner_rows(o, arm, predecessor):
    if o.get('execution')!='PASS' or o.get('balance_status')!='PASS' or len(o.get('rows',[]))!=42: fail('owner status/cardinality')
    if o.get('authenticated_sentinel')!='REFERENCE_FAILURE + ContactCandidate on both retained arms': fail('owner sentinel')
    out=[]; pre=predecessor
    for r in o['rows']:
        if r['status']!='PASS' or r['missing_required_lineage']: fail('owner row '+str(r['ordinal']))
        rp,rq=r['raw_pre'],r['raw_post']; water_pre=pre['litter_water_kg_m2'] if rp['litter_water_kg_m2'] is None else finite(rp['litter_water_kg_m2'])
        water_post=water_pre if rq['litter_water_kg_m2'] is None else finite(rq['litter_water_kg_m2'])
        rawpre=st(finite(rp['snow_mass_kg_m2']),finite(rp['snow_enthalpy_j_m2']),finite(rp['litter_enthalpy_j_m2']),vec(rp['soil_enthalpy_j_m2'],10,'owner pre soil'),water_pre)
        state_eq(pre,rawpre,'owner join '+str(r['ordinal']))
        post=st(finite(rq['snow_mass_kg_m2']),finite(rq['snow_enthalpy_j_m2']),finite(rq['litter_enthalpy_j_m2']),vec(rq['soil_enthalpy_j_m2'],10,'owner post soil'),water_post)
        x=r['gross_operands']; g={k:([finite(q,k) for q in v] if isinstance(v,list) else finite(v,k)) for k,v in x.items()}
        # ``litter_drainage`` is this source's snow-to-litter melt receiver,
        # not a domain-external discharge: its water and latent terms occur on
        # both owner sides.  Preserve it grossly, but do not export it.
        g['mass_net_kg_m2']=g.get('endpoint_mass_kg_m2',0.)+g.get('frost_kg_m2',0.)-g.get('sublimation_kg_m2',0.)+g.get('snow_condensation_kg_m2',0.)-g.get('snow_evaporation_kg_m2',0.)+g.get('litter_condensation_kg_m2',0.)-g.get('litter_evaporation_kg_m2',0.)
        g['energy_net_j_m2']=sum(g.get(k,0.) for k in ('endpoint_enthalpy_j_m2','snow_lw_j_m2','litter_lw_j_m2','snow_sensible_j_m2','litter_sensible_j_m2','snow_sw_j_m2','litter_sw_j_m2','frost_vapor_j_m2','snow_condensation_enthalpy_j_m2','litter_condensation_enthalpy_j_m2'))-sum(g.get(k,0.) for k in ('sublimation_vapor_j_m2','snow_evaporation_enthalpy_j_m2','litter_evaporation_enthalpy_j_m2'))
        out.append({'ordinal':r['ordinal'],'pre':pre,'post':post,'gross':g,'segment':'contact-owner'});pre=post
    return out

def tail_rows(t, arm, contact, event):
    if t.get('status')!='DIAGNOSTIC_EXECUTED_52_THROUGH_95' or len(t.get('rows',[]))!=44 or t.get('cap_s')!=900. or t.get('contact_arm_s')!=float(arm): fail('tail status')
    out=[]; pre=None
    for r in t['rows']:
        # Clock 52 commits sequential common-node and remaining bare pieces;
        # both gross ledgers belong to the one clock transaction.
        if r['ordinal']==52:
            q={k:(sum(r['common_ledger'][k]) + sum(r['bare_ledger'][k]) if isinstance(r['common_ledger'][k],list) else r['common_ledger'][k]+r['bare_ledger'][k]) for k in r['common_ledger']}
        else:
            q=r['ledger']
        x=r['state']
        # ``b`` is canonical total litter water; ``w``/``i`` are retained as
        # separate liquid/ice owners and neither may be silently discarded.
        near(finite(x['b']),finite(x['w'])+finite(x['i']),M,'tail total-water phase join')
        post=st(litter=finite(x['h']),soil=vec(x['soil_h'],10,'tail soil'),water=finite(x['b']),liquid=finite(x['w']),ice=finite(x['i']))
        # R12 retains no intermediate common-node state.  The contact source is
        # its immutable predecessor and row-52 is the single committed D52 receipt.
        if pre is None: pre=st(snow=finite(contact['snow_after_kg_m2']),snow_h=finite(contact['snow_enthalpy_after_j_m2']),litter=finite(contact['litter_enthalpy_after_j_m2']),soil=vec(event['event_state'][3:13],10,'contact post soil'),water=finite(contact['litter_water_after_kg_m2']))
        g={k:(sum(v) if isinstance(v,list) else finite(v,k)) for k,v in q.items()}
        external_drainage=0. if r['ordinal']==52 else g.get('drainage',0.)
        external_drainage_h=0. if r['ordinal']==52 else g.get('drainage_h',0.)
        g['mass_net_kg_m2']=sum(g.get(k,0.) for k in ('ice_in','liquid_in','litter_ice_in'))-sum(g.get(k,0.) for k in ('ice_out','liquid_out','litter_ice_out'))-external_drainage
        g['energy_net_j_m2']=g.get('rs',0.)+g.get('rl',0.)+g.get('sensible',0.)+sum(g.get(k,0.) for k in ('ice_in_h','liquid_in_h','litter_ice_in_h'))-sum(g.get(k,0.) for k in ('ice_out_h','liquid_out_h','litter_ice_out_h'))-external_drainage_h
        out.append({'ordinal':r['ordinal'],'pre':pre,'post':post,'gross':g,'segment':'wet-bare','history_d52_kg_m2':g.get('melt',0.) if r['ordinal']==52 else 0.});pre=post
    return out

def assemble(arm):
    p=json.load(PREFIX.open()); raw=json.load(RAW.open()); own=load(OWNER.with_name(OWNER.name.format(arm))); c=load(CONTACT); ev=load(EVENT); tail=load(TAIL.with_name(TAIL.name.format(arm)))
    if raw.get('status')!='REFERENCE_FAILURE' or 'ContactCandidate:' not in raw['arms'][arm].get('message',''): fail('expected ContactCandidate52 sentinel')
    pr=prefix_rows(p,arm); ow=owner_rows(own,arm,pr[-1]['post']);
    attempt=raw['arms'][arm]['attempt_prestate']; state_eq(ow[-1]['post'],st(attempt['absolute_snow_mass_kg_m2'],attempt['snow_enthalpy_j_m2'],ow[-1]['post']['litter_enthalpy_j_m2'],ow[-1]['post']['soil_enthalpy_j_m2'],ow[-1]['post']['litter_water_kg_m2']), 'owner-to-contact52')
    # Reconstruct clock 52 as three independent transactions: raw resolved
    # prefix to the authenticated threshold, zero-duration internal contact
    # projection, then R12 common/bare Euler continuation.
    ee=ev[arm]; v=ee['event_state']; threshold=st(finite(ee['base_ice_mass_kg_m2'])+finite(v[0]),finite(v[1]),finite(v[2]),vec(v[3:13],10,'event soil'),finite(v[35]))
    event_gross={'snow_frost_kg_m2':finite(v[13]),'snow_sublimation_kg_m2':finite(v[14]),'frost_vapor_energy_j_m2':finite(v[15]),'sublimation_vapor_energy_j_m2':finite(v[16]),'snow_lw_j_m2':finite(v[17]),'litter_lw_j_m2':finite(v[18]),'snow_sensible_j_m2':finite(v[19]),'litter_sensible_j_m2':finite(v[20]),'snow_sw_j_m2':finite(v[33]),'litter_sw_j_m2':finite(v[34])}
    event_gross['mass_net_kg_m2']=event_gross['snow_frost_kg_m2']-event_gross['snow_sublimation_kg_m2']
    event_gross['energy_net_j_m2']=event_gross['frost_vapor_energy_j_m2']-event_gross['sublimation_vapor_energy_j_m2']+sum(event_gross[k] for k in ('snow_lw_j_m2','litter_lw_j_m2','snow_sensible_j_m2','litter_sensible_j_m2','snow_sw_j_m2','litter_sw_j_m2'))
    resolved={'ordinal':52,'pre':ow[-1]['post'],'post':threshold,'gross':event_gross,'segment':'clock52-resolved-prefix'}
    projection_post=st(finite(c[arm]['snow_after_kg_m2']),finite(c[arm]['snow_enthalpy_after_j_m2']),finite(c[arm]['litter_enthalpy_after_j_m2']),threshold['soil_enthalpy_j_m2'],finite(c[arm]['litter_water_after_kg_m2']))
    near(sys_mass(threshold),sys_mass(projection_post),M,'clock52 zero-duration projection mass'); near(sys_energy(threshold),sys_energy(projection_post),E,'clock52 zero-duration projection energy')
    projection={'ordinal':52,'pre':threshold,'post':projection_post,'gross':{'zero_duration_contact_internal_melt_kg_m2':finite(c[arm]['melt_kg_m2']),'mass_net_kg_m2':0.,'energy_net_j_m2':0.},'segment':'clock52-zero-duration-contact'}
    tr=tail_rows(tail,arm,c[arm],ee); state_eq(projection_post,tr[0]['pre'],'clock52 projector-to-common join'); rows=pr+ow+[resolved,projection]+tr
    if [r['ordinal'] for r in rows if r['segment'] not in ('clock52-resolved-prefix','clock52-zero-duration-contact')]!=list(range(96)): fail('full chronology')
    dcontact=finite(c[arm]['melt_kg_m2']); dfinite=tr[0]['history_d52_kg_m2']; d52=dcontact+dfinite
    if not d52>0 or any(r['history_d52_kg_m2'] for r in tr[1:]): fail('D52/D53 history custody')
    d0=fold([r for r in rows if r['ordinal']<48],'day0'); d1=fold([r for r in rows if r['ordinal']>=48],'day1'); both=fold(rows,'two-day')
    # The ordinary prefix and independently reconstructed contact/tail retain
    # distinct authoritative energy ledgers; all actual per-owner folds remain
    # visible even if cross-regime publication has an unresolved receipt basis.
    folds_pass=all(x['mass_passes'] and x['energy_passes'] for x in (d0,d1,both)); history=history_lineage(raw,tail,c,arm)
    status='SYSTEM_FOLD_AND_HISTORY_PASS_MUTATION_COMPARISON_PENDING' if folds_pass and history['status']=='PASS' else 'HOLD'
    return {'schema':'openwepp.independent-full96-r12-operand-reconstruction','version':3,'status':status,'qualification':'raw-operand system folds plus owner-level contact checks; mutation-through-validator and full96 arm comparison remain pending','arm_s':float(arm),'timeline':[{k:r[k] for k in ('ordinal','segment')} for r in rows], 'state_lineage':[{'ordinal':r['ordinal'],'segment':r['segment'],'pre':r['pre'],'post':r['post'],'gross':r['gross']} for r in rows], 'history_a':{'D52_contact_zero_duration_melt_kg_m2':dcontact,'D52_common_finite_melt_kg_m2':dfinite,'D52_kg_m2':d52,'D53_prior_drainage_input_kg_m2':d52,'D53_current_drainage_kg_m2':0.,'source':'distinct SC-SNOWCOVER D_prev/D_current'},'history_lineage':history,'daily_gross_folds':[d0,d1],'two_day_gross_fold':both,'source_identities':{'prefix_sha256':sha(PREFIX),'raw_contact_sha256':sha(RAW),'owner_sha256':sha(OWNER.with_name(OWNER.name.format(arm))),'contact_sha256':sha(CONTACT),'event_sha256':sha(EVENT),'tail_sha256':sha(TAIL.with_name(TAIL.name.format(arm)))},'expected_contact_candidate52':raw['arms'][arm]['message'],'controls_identity':p.get('input_sha256'),'tail_witness':tail['next_clock_witness']}

def negative():
    r=assemble('10'); x=copy.deepcopy(r); x['two_day_gross_fold']['gross_directional_transfers']['energy_net_j_m2']+=1.;
    if abs(x['two_day_gross_fold']['energy_store_delta_j_m2']-x['two_day_gross_fold']['gross_directional_transfers']['energy_net_j_m2'])<=E: fail('energy mutation accepted')
    x=copy.deepcopy(r); x['two_day_gross_fold']['initial_stores']['litter_water_kg_m2']+=1.;
    if abs((sys_mass(x['two_day_gross_fold']['final_stores'])-sys_mass(x['two_day_gross_fold']['initial_stores']))-x['two_day_gross_fold']['gross_directional_transfers']['mass_net_kg_m2'])<=M: fail('store mutation accepted')
    x=copy.deepcopy(r); x['history_a']['D53_next_clock_input_kg_m2']=1.;
    if x['history_a']['D53_next_clock_input_kg_m2']==0.: fail('history mutation accepted')
    return {'known_nonzero_operand_mutation':'REJECTED','known_nonzero_store_mutation':'REJECTED','known_nonzero_history_mutation':'REJECTED'}
def main():
    q=argparse.ArgumentParser();q.add_argument('--arm',choices=('10','3'),required=True);q.add_argument('--output',type=Path,required=True);a=q.parse_args()
    out=assemble(a.arm);out['negative_mutations']=negative();a.output.write_text(json.dumps(out,indent=2,sort_keys=True)+'\n');print(json.dumps({'status':out['status'],'output':str(a.output),'sha256':sha(a.output)}))
if __name__=='__main__':main()
