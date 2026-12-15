"""GDB Python, read the local inventory before the existing publication guard."""
import gdb
import json
import os


def number(value):
    if value.type.code == gdb.TYPE_CODE_STRUCT:
        return float(value['__0'])
    return float(value)


def vec(value, size, convert=number):
    if int(value['len']) != size:
        raise ValueError(str(value.type))
    raw = value['buf']['inner']['ptr']['pointer']['pointer']
    data = raw.cast(value.type.template_argument(0).pointer())
    return [convert(data[i]) for i in range(size)]


def values(record, keys):
    return {k: number(record[k]) for k in keys}


def state(v):
    keys = ['total_water', 'enthalpy', 'temperature']
    return [values(v['litter'], keys+['liquid','ice'])] + vec(
        v['soil'], 10, lambda x: values(x, keys))


def hour(r):
    c = r['completed']
    t, h = c['thermal'], c['transport']
    receipt = t['receipt']
    request = r['request']
    result = values(c, ['day_start_s','day_end_s','hour_index','lane_index'])
    result.update(values(request, ['start_time_s','duration_s']))
    result.update(interval=int(request['interval']['interval_id']),
                  pre=state(r['thermal_prestate']), thermal=state(t['poststate']),
                  post=state(h['poststate']), edges=int(r['gross_edges']['len']),
                  transport_edges=int(h['edge_receipts']['len']),
                  steps=int(receipt['accepted_steps']),
                  rain=values(c['rain'], ['mass','enthalpy','temperature']),
                  wb=values(r, [f.name for f in r.type.fields()
                                if f.name.startswith(('wb14_', 'recorder_'))]),
                  forcing=values(request['forcing'], [f.name for f in request['forcing'].type.fields()
                                                     if f.name != 'terminal_packet']),
                  boundary=values(request['boundary'], ['vis_albedo','nir_albedo','pai',
                                                        'pressure_pa','wind_m_s','emissivity']))
    result.update(values(receipt, ['q_sw','q_lw','sensible','top_litter_debit','top_soil_credit']))
    ledger = receipt['ledger']
    result['ledger'] = values(ledger, [f.name for f in ledger.type.fields()])
    for key in ['internal_owner_debits','internal_receiver_credits']:
        result[key] = vec(receipt[key], 9)
    for key in ['soil_melt','soil_freeze']:
        result[key] = vec(receipt[key], 10)
        result['transport_'+key] = vec(h[key], 10)
    return result


d = gdb.parse_and_eval('native_daily_inventory')
box = d['receipts']
if int(box['length']) != 24:
    raise ValueError('hour count')
closure = d['closure'].dereference()
payload = dict(initial=state(d['initial']), final=state(d['final_state']),
               hours=[hour(box['data_ptr'][i]) for i in range(24)],
               ep=number(d['final_ep_m']), ws=number(d['final_ws']),
               daily=values(closure, [f.name for f in closure.type.fields()
                                      if f.name != 'plant_external_credits']),
               plant_edges=int(closure['plant_external_credits']['length']))
with open(os.environ['RME_INVENTORY'], 'x') as out:
    json.dump(payload, out, allow_nan=False, sort_keys=True, indent=1)
    out.write('\n')
