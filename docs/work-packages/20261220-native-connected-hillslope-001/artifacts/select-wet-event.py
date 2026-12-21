#!/usr/bin/env python3
"""Prospective source/input arithmetic only; consumes no simulation results."""
import datetime
import hashlib
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
PKG = Path(__file__).resolve().parents[1]
SOURCE = ROOT / 'docs/work-packages/20260707-laned-router-d16-rowcrop-canhgt-active-runtime-publication-001/artifacts/selected-cohort-runs/mn_corn_h4/p4.cli'
rain_producer_path = PKG / 'artifacts/rain-producer-results.json'
rain_producer = json.loads(rain_producer_path.read_text())
assert rain_producer['status'] == 'Ran canonical external input preparation; no hillslope result'
assert rain_producer['harness_sha256'] == hashlib.sha256((PKG/'artifacts/rain-producer.rs').read_bytes()).hexdigest()
assert rain_producer['producer_source_sha256'] == hashlib.sha256((ROOT/'crates/openwepp-meteorology/src/precipitation_caloric.rs').read_bytes()).hexdigest()
rain_results = {}
for item in rain_producer['receipts']:
    assert item['exit'] == 0 and not item['stderr']
    receipt = item['receipt']
    assert json.loads(item['stdout']) == receipt
    assert item['support'] not in rain_results
    assert receipt['phase'] == 'Rain'
    assert receipt['caloric_model'] == 'NativeGroundLiquidV1'
    assert receipt['producer_profile'] == 'ExternalHpCaloricV1'
    assert receipt['vapor_pressure_provenance']['support'] == item['support']
    assert receipt['vapor_pressure_provenance']['units'] == 'Pa'
    assert receipt['external_dry_witness'] is None
    assert all(math.isfinite(receipt[k]) for k in ('mass_kg_m2','temperature_k','enthalpy_j_m2'))
    rain_results[item['support']] = receipt
expected_supports = set()
raw = SOURCE.read_bytes()
assert hashlib.sha256(raw).hexdigest() == 'd8383269904154c75e1e2fb1180522ae33c2cbb11c0659112c5653d2343d5a49'
rows = []
for line_number, line in enumerate(raw.decode().splitlines(), 1):
    cells = line.split()
    if len(cells) != 13 or cells[0] not in ('9', '10') or cells[1:3] != ['5', '1990']:
        continue
    day, month, year = map(int, cells[:3])
    rain, duration, tp, ip, tmax, tmin, rad, wind, direction, dew = map(float, cells[3:])
    date = datetime.date(year, month, day)
    doy = date.timetuple().tm_yday
    temp = (tmax + tmin) / 2 + 273.15
    pressure = 101300 * (1 - .0065 * 286 / 293) ** 5.26
    vapor_kpa = .6108 * math.exp(17.27 * dew / (dew + 237.3))
    vapor_pa = vapor_kpa * 1000
    humidity = .622 * vapor_pa / (pressure - .378 * vapor_pa)
    latitude = math.radians(43.67)
    declination = .00698 - .4067 * math.cos((doy + 10) * .0172)
    distance = 1 - .0167 * math.cos((doy - 3) * .0172)
    sunset = math.acos(-math.tan(latitude) * math.tan(declination))
    radpot = 60 * 1.94 / distance ** 2 * (math.sin(declination) * math.sin(latitude) * 2 * sunset * 12 / math.pi + math.cos(declination) * math.cos(latitude) * 2 * math.sin(sunset) * 12 / math.pi)
    rbo = (.34 - .14 * math.sqrt(vapor_kpa)) * 4.9e-9 * (((tmax + 273.2) ** 4 + (tmin + 273.2) ** 4) / 2) * (1.35 * rad / radpot - .35)
    sigma = 5.6703744191844294e-8
    lw_sky = sigma * ((tmax + 273.15) ** 4 + (tmin + 273.15) ** 4) / 2 - rbo * 1e6 / 86400
    lw = .8 * lw_sky + .2 * sigma * temp ** 4
    sw_half = .8 * rad * .04184 * 1e6 / 86400 / 2
    assert lw > 0 and sw_half > 0 and 0 < humidity < 1
    # Declared rectangular event begins at UTC midnight. Integrate its support
    # against each hour, then prescribe the interval-mean external rain rate.
    masses = [rain / duration * max(0.0, min(h + 1.0, duration) - h) for h in range(24)]
    assert math.isclose(sum(masses), rain, rel_tol=0, abs_tol=1e-12)
    for hour, mass in enumerate(masses):
        if mass > 0:
            support = f'{date.isoformat()}/ofe-1/hour-{hour}'
            expected_supports.add(support)
            assert rain_results[support]['mass_kg_m2'] == mass
    rows.append(dict(utc_date=date.isoformat(), day_of_year=doy, source_line_number=line_number, raw_line=line,
        precip_mm=rain, source_duration_h=duration, source_tp=tp, source_ip=ip,
        tmax_c=tmax, tmin_c=tmin, radiation_langleys_per_day=rad, wind_m_s=wind,
        dewpoint_c=dew, boundary_temperature_k=temp, pressure_pa=pressure,
        specific_humidity_kg_kg=humidity, sw_diffuse_vis_w_m2=sw_half,
        sw_diffuse_nir_w_m2=sw_half, lw_down_w_m2=lw,
        hourly_rain_mass_kg_m2=masses, hourly_rain_rate_kg_m2_s=[m / 3600 for m in masses],
        hourly_rain_temperature_k=[rain_results[f'{date.isoformat()}/ofe-1/hour-{h}']['temperature_k'] if m > 0 else 280.0 for h,m in enumerate(masses)],
        hourly_rain_enthalpy_j_m2=[rain_results[f'{date.isoformat()}/ofe-1/hour-{h}']['enthalpy_j_m2'] if m > 0 else 0.0 for h,m in enumerate(masses)]))
assert len(rows) == 2
assert set(rain_results) == expected_supports
record = dict(status='FROZEN_BEFORE_CONNECTED_RESULTS; input arithmetic only',
    source_path=str(SOURCE.relative_to(ROOT)), source_sha256=hashlib.sha256(raw).hexdigest(),
    rain_producer_record_sha256=hashlib.sha256(rain_producer_path.read_bytes()).hexdigest(),
    evidence_class='CLIGEN modeled weather; ASSUMED_FOR_EXECUTION; no empirical calibration or hourly storm reconstruction',
    event_assumption='Uniform rectangular source-total/source-duration event at midnight, integrated into 24 hourly interval means. Source tp/ip retained for provenance but not used to claim original CLIGEN storm shape. Ground rain prescribed equal to source precipitation; canopy interception is not inferred.',
    boundary_basis='Same explicit external canopy scenario and source PMET/sunmap arithmetic as qualified vegetation inputs: opaque fraction .2; PAI1; constant daily mean; half VIS/NIR diffuse; LW external reservoir; original source air/dew/wind. See prior artifacts/validation/qa-source-reference.py. Rain temperature and enthalpy are external canonical SC-PRECIPCALORIC-001 HP producer results, retained unchanged from rain-producer-results.json; zero-mass receipts retain inert T280K. Native receiver does not infer rain heat from air temperature.',
    topology=dict(edges=[dict(from_lane=0,to_lane=1)], routing_active=False, common_width_m=10),
    lanes=[dict(lane_id=0,area_m2=100,slope_length_m=10,slope=0.1,initial_soil_liquid_theta=0.25,local_rain='source event'),
           dict(lane_id=1,area_m2=250,slope_length_m=25,slope=0.1,initial_soil_liquid_theta=0.06,local_rain='zero: declared controlled rain exclusion; not observed spatial precipitation')],
    initial_basis='Existing sufficient/limited generic four-cell mineral soil, .05m each; distinct owner copies, zero ice, first source mean T281.2K. Geometry/wetness are declared execution assumptions, not calibrated site parameters.',
    response_predicate='Positive actual donor hydraulic export; lower connected-minus-isolated storage/loss/outlet response exceeds 1e-6 kg/m2 on at least one daily support, with unchanged contract closure tolerances. Isolated lower inputs otherwise identical. No upstream output prescribed.',
    rows=rows)
out=PKG/'artifacts/wet-event-selection.json'
out.write_text(json.dumps(record,indent=2,allow_nan=False)+'\n')
print(out)
