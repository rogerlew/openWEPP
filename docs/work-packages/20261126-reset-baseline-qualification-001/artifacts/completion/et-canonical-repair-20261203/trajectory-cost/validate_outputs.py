"""Independent fixed-protocol raw closure and publication audit; no model calls."""
import json
import math
from pathlib import Path
import pyarrow.parquet as pq

DAYS = 2191
TOL_MM = 1e-11  # SC-WATBAL-001 TOL-WATBAL-007; no tolerance relaxation.
FILES = ('trajectory.wat.parquet', 'trajectory.pass.parquet', 'trajectory.water-balance.jsonl')

def raw_residual(row):
    frost = (row['frost_net_liquid_delta_mm'] + row['storage_post_frozen_layers_mm']
             - row['storage_pre_frozen_mm'] + row['watpdg_mm'])
    exports = sum(row[k] for k in ('interception_mm', 'ep_mm', 'es_mm', 'er_mm',
        'dp_mm', 'tile_mm', 'watpdg_mm', 'outlet_surface_export_mm', 'outlet_lateral_export_mm'))
    delta = (row['storage_post_layers_mm'] + row['storage_post_frozen_layers_mm']
             - row['storage_pre_liquid_mm'] - row['storage_pre_frozen_mm'])
    return row['local_liquid_gross_mm'] + frost + row['evapotranspiration_storage_return_mm'] - exports - delta

ACTIVE_TERMS = ('active_clamp_m3', 'active_mesh_storage_delta_m3',
    'active_soil_release_m3', 'active_solver_inflow_m3',
    'active_solver_injected_m3', 'active_solver_outflow_m3')
ROUTING_ARRAYS = ('incoming_lateral_hourly_m_upstream_basis',
    'incoming_surface_hourly_m_upstream_basis', 'outgoing_lateral_hourly_m_sender_basis',
    'outgoing_surface_hourly_m_sender_basis')

def inactive_v2(row):
    return (row['schema'] == 'openwepp-hillslope-water-balance-provenance-v2'
        and row['active_router_owned'] is False
        and all(row[key] == 0.0 for key in ACTIVE_TERMS)
        and all(len(row[key]) == 24 and all(value == 0.0 for value in row[key])
                for key in ROUTING_ARRAYS)
        and row['recipient_area_m2'] is None
        and row['incoming_upstream_area_ratio'] == 1.0)

def validate(directory):
    directory = Path(directory)
    result = {'protocol': 'selected-p313-2191-raw-output-v1', 'pass': False,
              'storage_operand': 'storage_post_layers_mm', 'tolerance_mm': TOL_MM}
    try:
        rows = [json.loads(line) for line in (directory / FILES[2]).read_text().splitlines()]
        finite = all(math.isfinite(v) for row in rows for v in row.values()
                     if isinstance(v, (int, float)) and not isinstance(v, bool))
        inactive = all(inactive_v2(row) for row in rows)
        chronology = [row['sim_day_index'] for row in rows] == list(range(1, DAYS+1))
        ofes = sorted({row['ofe_id'] for row in rows})
        parquet_rows = {name: pq.read_metadata(directory / name).num_rows for name in FILES[:2]}
        residual = max((abs(raw_residual(row)) for row in rows), default=float('inf'))
        carry = max((abs(a['storage_post_layers_mm']-b['storage_pre_liquid_mm'])
                     for a,b in zip(rows, rows[1:])), default=float('inf'))
        frozen_carry = max((abs(a['storage_post_frozen_layers_mm']-b['storage_pre_frozen_mm'])
                     for a,b in zip(rows, rows[1:])), default=float('inf'))
        result.update(jsonl_rows=len(rows), chronology_exact=chronology, ofe_ids=ofes,
            numeric_values_finite=finite, inactive_single_ofe_v2=inactive, parquet_rows=parquet_rows,
            max_abs_raw_closure_mm=residual, max_abs_physical_liquid_carry_mm=carry,
            max_abs_physical_frozen_carry_mm=frozen_carry)
        result['pass'] = (finite and inactive and len(rows)==DAYS and chronology and ofes==[1]
            and all(n==DAYS for n in parquet_rows.values()) and residual<=TOL_MM
            and carry<=TOL_MM and frozen_carry<=TOL_MM)
    except (OSError, ValueError, KeyError, TypeError) as error:
        result['error'] = str(error)
    return result
