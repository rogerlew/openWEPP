"""Independent scalar ET reconstruction from printed runner numerical vectors.

Authority: pinned dac3c950 baseline evap.for PT and evappm.for PMET.
This isolates attenuation/demand; radpot is a supplied forcing operand, and
the selected single-layer wet vector does not qualify general drying physics.
"""
import json
import math
import re
import sys
from pathlib import Path


def numbers(text):
    return {key: float(value) for key, value in re.findall(
        r"([a-zA-Z_]+)=([-+0-9.eE]+)", text)}


def same(actual, expected):
    assert math.isfinite(actual) and math.isfinite(expected)
    assert abs(actual - expected) <= 1e-12, (actual, expected)


def saturation(temp):
    return 0.6108 * math.exp(17.27 * temp / (temp + 237.3))


def pmet(row):
    mean = (row['tmax_c'] + row['tmin_c']) / 2
    vapor = saturation(row['dewpoint_c'])
    maximum = saturation(row['tmax_c'])
    saturated = (maximum + saturation(row['tmin_c'])) / 2
    radiation = row['rad_ly'] / 23.9
    clear_sky = row['radpot_ly'] / 23.9
    outgoing = ((0.34 - 0.14 * math.sqrt(vapor)) * 4.9e-9
                * ((row['tmax_c'] + 273.2)**4 + (row['tmin_c'] + 273.2)**4) / 2
                * (1.35 * radiation / clear_sky - 0.35))
    net = radiation * (1 - 0.23) - outgoing
    wind = row['wind_m_s'] * 4.87 / math.log(67.8 * 10 - 5.42)
    slope = 4098 * saturation(mean) / (mean + 237.3)**2
    pressure = 101.3 * (1 - 0.0065 * row['elevation_m'] / 293)**5.26
    gamma = 0.000665 * pressure
    reference = ((0.408 * slope * net + gamma * 900 / (mean + 273)
                  * (saturated - vapor) * wind)
                 / (slope + gamma * (1 + 0.34 * wind)))
    height = (row['canhgt'] / 3)**0.3
    correction = (0.04 * (wind - 2) - 0.004 * (100 * vapor / maximum - 45)) * height
    coefficient = row['kcb'] + correction
    evaporation_coefficient = coefficient * math.exp(-0.45 * row['lai'])
    assert row['lai'] > 0 and row['rootdepth_m'] > 0 and coefficient > 0
    depth = row['layer_depth_m']
    assert depth >= 0.1
    # Pinned baseline storage expressions, not the runner's distinct legacy helper.
    tew = 1000 * (row['fc_fraction'] - 0.3 * row['residual_fraction']) * 0.1
    rew = 57.856 * (row['fc_fraction'] - row['residual_fraction']) + 0.280
    water = 1000 * (row['theta_m'] * 0.1 / depth + 0.7 * row['residual_fraction'] * 0.1)
    same(row['theta_m'], row['fc_fraction'] * depth)
    assert tew - water <= rew  # independently establish the wet branch
    reduction = 1.0
    uncovered = math.exp(-0.5 * (row['finalcv'] + 0.1))
    maximum_coefficient = 1.2 + correction
    assert uncovered * maximum_coefficient < evaporation_coefficient * reduction
    potential = reference * evaporation_coefficient / 1000
    assert potential > row['resint'] and evaporation_coefficient > 0
    residue_coefficient = min(evaporation_coefficient * reduction,
                              uncovered * maximum_coefficient)
    soil = residue_coefficient * (potential - row['resint']) / evaporation_coefficient + row['resint']
    for name, expected in [('etorc', reference), ('etke', evaporation_coefficient),
                           ('etkr', reduction), ('kcmax', maximum_coefficient),
                           ('kecon', residue_coefficient), ('eaj', uncovered),
                           ('actual_es', soil)]:
        same(row[name], expected)
    return {'reference_mm': reference, 'eaj': uncovered, 'kecon': residue_coefficient,
            'soil_evaporation_m': soil, 'actual_soil_evaporation_m': row['actual_es'],
            'baseline_tew_mm': tew, 'baseline_rew_mm': rew, 'baseline_water_mm': water}


def main():
    path = Path(sys.argv[1])
    lines = path.read_text().splitlines()
    pmet_rows = [numbers(line) for line in lines if line.startswith('PMET ')]
    assert len(pmet_rows) == 2
    varying = {'cv', 'finalcv', 'eaj', 'kecon', 'expected_es', 'actual_es'}
    for key in pmet_rows[0].keys() - varying:
        same(pmet_rows[0][key], pmet_rows[1][key])
    pmet_results = [pmet(row) for row in pmet_rows]
    line, = [line for line in lines if line.startswith('PT fixed ')]
    fixed, low, high = line.split('; ')
    controls = numbers(fixed)
    pt_results = []
    for part in (low, high):
        row = numbers(part)
        kelvin = (controls['tmax_c'] + controls['tmin_c']) / 2 + 273
        slope = math.exp(21.255 - 5304 / kelvin) * 5304 / kelvin**2
        uncovered = math.exp(-0.5 * (row['finalcv'] + 0.1))
        assert controls['lai'] > 0 and controls['salb'] != 0.23
        albedo = 0.23 * (1 - uncovered) + controls['salb'] * uncovered
        demand = 0.00128 * controls['rad_ly'] * (1 - albedo) / 58.3 * slope / (slope + 0.68)
        assert demand > 0
        same(row['eaj'], uncovered)
        same(row['albedo'], albedo)
        same(row['actual_demand'], demand)
        pt_results.append({'eaj': uncovered, 'albedo': albedo, 'demand_m': demand,
                           'actual_demand_m': row['actual_demand']})
    pt_difference = abs(pt_results[0]['demand_m'] - pt_results[1]['demand_m'])
    pmet_difference = abs(pmet_results[0]['soil_evaporation_m'] - pmet_results[1]['soil_evaporation_m'])
    assert pt_difference > 1e-9 and pmet_difference > 1e-9
    print(json.dumps({'source_log': str(path), 'baseline_commit': 'dac3c950d8b16cc73774bf5ce2e7e11f80baac70',
                      'pt': pt_results, 'pmet': pmet_results,
                      'pt_sensitivity_m': pt_difference, 'pmet_sensitivity_m': pmet_difference,
                      'result': 'PASS', 'scope': 'PT demand and wet PMET residue attenuation only'}, indent=2))


if __name__ == '__main__':
    main()
