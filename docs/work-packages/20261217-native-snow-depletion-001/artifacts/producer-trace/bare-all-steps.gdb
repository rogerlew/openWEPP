set pagination off
set confirm off
set debuginfod enabled off
python
import gdb,json
ordinal=-1
prefix='openwepp_hillslope_orchestrator::native_ground::'
def scalar(v):
    fields=v.type.strip_typedefs().fields()
    return float(v[fields[0].name])
def vec(v,typename):
    ptr=v['buf']['inner']['ptr']['pointer']['pointer'].cast(gdb.lookup_type(typename).pointer())
    return [(ptr+i).dereference() for i in range(int(v['len']))]
def state(v):
    return {'litter':{n:scalar(v['litter'][n]) for n in ('total_water','liquid','ice','enthalpy','temperature')},'soil':[{n:scalar(layer[n]) for n in ('total_water','enthalpy','temperature')} for layer in vec(v['soil'],prefix+'NativeGroundSoilLayer')]}
def receipt(v):
    result={n:float(v[n]) for n in ('q_sw','q_lw','sensible','top_conduction','top_litter_debit','top_soil_credit')}
    for n in ('internal_conduction','internal_owner_debits','internal_receiver_credits'):
        result[n]=[float(x) for x in vec(v[n],'f64')]
    return result
class Clock(gdb.Breakpoint):
    def stop(self):
        global ordinal
        ordinal=int(gdb.parse_and_eval('identity.clock.ordinal'))
        return ordinal>=8
class Accepted(gdb.Breakpoint):
    def stop(self):
        if ordinal < 0 or ordinal >= 8:return False
        fine=gdb.parse_and_eval('fine')
        row={'ordinal':ordinal,'elapsed':float(gdb.parse_and_eval('elapsed')),'h':float(gdb.parse_and_eval('h')),'remaining':float(gdb.parse_and_eval('remaining')),'rejections':int(gdb.parse_and_eval('rejections')),'pre':state(gdb.parse_and_eval('pre')),'half':state(fine['half']['state']),'post':state(fine['end']['state']),'coarse':state(gdb.parse_and_eval('coarse')),'half_receipt':receipt(fine['half']['receipt']),'end_receipt':receipt(fine['end']['receipt']),'coarse_receipt':receipt(gdb.parse_and_eval('coarse_receipt'))}
        gdb.write('ACCEPTED_STEP '+json.dumps(row,sort_keys=True)+'\n')
        return False
Clock(prefix+'NativeGroundConsumer::generic_cold_clock')
Accepted('crates/openwepp-hillslope-orchestrator/src/native_ground.rs:5780')
end
run
quit
