"""Synthetic zero-envelope custody/continuation controls, not a trajectory."""
from copy import deepcopy
import math
import native_b_oracle as audit
from native_b_sink_wire_selfcheck import fixture
from native_b_oracle_geometry_selfcheck import generalized_elevation


def zero_receipt(wire, k):
    receipt = deepcopy(wire['days'][0]['cold_snow']['clocks'][9]['right_endpoint_dry_snow'])
    receipt.update(receipt_id=f'synthetic-zero-{k}', clock_ordinal=k, start_epoch_s=k*1800,
                   end_epoch_s=(k+1)*1800, mass_kg_m2=0., enthalpy_j_m2=0.,
                   temperature_k=None, solver_witness=None)
    return receipt


def setup(occupied=False):
    wire, sink = fixture()
    zero = zero_receipt(wire, 2 if occupied else 0)
    arrival = deepcopy(wire['days'][0]['cold_snow']['clocks'][9]['right_endpoint_dry_snow'])
    day = wire['days'][0]
    for c in day['cold_snow']['clocks']:
        c['right_endpoint_dry_snow'] = None
    if not occupied:
        return wire, sink, zero
    for request in day['requests']:
        for key in ('sw_direct_vis_w_m2','sw_diffuse_vis_w_m2','sw_direct_nir_w_m2','sw_diffuse_nir_w_m2'):
            request['forcing'][key] = 0.
    sink['requests'] = deepcopy(day['requests'])
    arrival.update(receipt_id='synthetic-arrival', clock_ordinal=0, start_epoch_s=0, end_epoch_s=1800)
    day['cold_snow']['clocks'][0]['right_endpoint_dry_snow'] = arrival
    clocks = sink['cold_snow']['clocks']
    clocks[0]['endpoint_receipt'] = deepcopy(arrival)
    mass, heat = arrival['mass_kg_m2'], arrival['enthalpy_j_m2']
    snow = dict(mass_kg_m2=mass, enthalpy_j_m2=heat,
                temperature_k=audit.TF+heat/(2100.*mass), thickness_m=mass/100., density_kg_m3=100., age_days=0.)
    material = audit.advance_cover({k:v for k,v in clocks[0]['pre_cover'].items() if k!='next_clock'}, 0., mass, mass, 0.)
    _, elevation = generalized_elevation()
    site = wire['cold_support']['site']
    geometry = []
    for h in range(24):
        values = [math.sin(math.radians(elevation(60.*(h+(i+.5)/(3600*16)), site['latitude_deg'],site['longitude_deg'],366.,121.))) for i in range(3600*16)]
        positive = [v for v in values if v>0.]
        geometry.append(([any(v>0 for v in values[:1800*16]),any(v>0 for v in values[1800*16:])],
                         math.fsum(v*v for v in positive)/math.fsum(positive) if positive else None))
    for k, c in enumerate(clocks):
        if k:
            c['pre_snow'] = deepcopy(snow)
            c['pre_cover'].update(material)
            snow['age_days'] += 1800./86400.
            mask, mu = geometry[k//2]
            c['radiation'] = dict(raw_basis_sha256=audit.EXPECTED_RAW_BASIS,
                latitude_deg=site['latitude_deg'], longitude_deg=site['longitude_deg'],
                utc_year=2024,utc_day_of_year=122,hour_start_epoch_s=(k//2)*3600,
                daylight_clock_mask=mask,effective_cosine=mu,hourly_sw_w_m2=[0.]*4,
                clock_sw_w_m2=[0.]*4,lw_down_w_m2=day['requests'][k//2]['forcing']['lw_down_w_m2'],
                carried_fraction=material['fraction'])
        c['post_snow'] = deepcopy(snow)
        c['post_cover'].update(material)
    sink['cold_snow']['final_snow'] = deepcopy(snow)
    sink['cold_snow']['final_cover'] = deepcopy(clocks[-1]['post_cover'])
    return wire, sink, zero


def joined(wire, sink):
    _, support, controls = audit.extract_v2_control(wire)
    clocks = audit.check_v2_cold_sink(sink)
    audit.require_sink_input_envelopes(sink, wire['days'][0])
    audit.validate_v2_join(controls, clocks, support)


def main():
    for occupied in (False, True):
        wire, sink, zero = setup(occupied)
        joined(wire, sink)
        baseline = deepcopy(sink)
        k = 2 if occupied else 0
        wire['days'][0]['cold_snow']['clocks'][k]['right_endpoint_dry_snow'] = deepcopy(zero)
        sink['cold_snow']['clocks'][k]['endpoint_receipt'] = deepcopy(zero)
        joined(wire, sink)
        for before, after in zip(baseline['cold_snow']['clocks'], sink['cold_snow']['clocks']):
            assert all(before[f] == after[f] for f in ('pre_snow','post_snow','pre_cover','post_cover','ground','snow'))
        print('PASS synthetic zero/null output join and identical physical operands', 'occupied' if occupied else 'bare')
        bad = deepcopy(sink)
        bad['cold_snow']['clocks'][k]['endpoint_receipt'] = None
        try:
            joined(wire, bad)
        except ValueError as e:
            assert 'omitted/foreign endpoint receipt' in str(e)
            print('REJECTED omitted zero envelope', occupied)
        else:
            raise AssertionError('omitted zero accepted')
        if not occupied:
            bad = deepcopy(sink)
            for c in bad['cold_snow']['clocks'][1:]:
                for side in ('pre_cover','post_cover'):
                    c[side].update(fraction=.001, history_kg_m2=.001)
            bad['cold_snow']['final_cover'] = deepcopy(bad['cold_snow']['clocks'][-1]['post_cover'])
            try:
                joined(wire, bad)
            except ValueError as e:
                assert 'cover post/pre discontinuity' in str(e)
                print('REJECTED cover carry skipped after zero envelope')
            else:
                raise AssertionError('zero envelope skipped carry check')


if __name__ == '__main__':
    main()
