set pagination off
set confirm off
set debuginfod enabled off
python
import gdb,json

def scalar(value):
    fields=value.type.strip_typedefs().fields()
    return float(value[fields[0].name])

class BarePrefix(gdb.Breakpoint):
    def stop(self):
        ordinal=int(gdb.parse_and_eval('identity.clock.ordinal'))
        state=gdb.parse_and_eval('self.state')
        litter=state['litter']
        soil=state['soil']
        ptr=soil['buf']['inner']['ptr']['pointer']['pointer'].cast(gdb.lookup_type('openwepp_hillslope_orchestrator::native_ground::NativeGroundSoilLayer').pointer())
        rows=[]
        for i in range(int(soil['len'])):
            layer=(ptr+i).dereference()
            rows.append({name:scalar(layer[name]) for name in ('total_water','enthalpy','temperature')})
        record={'next_clock_ordinal':ordinal,'litter':{name:scalar(litter[name]) for name in ('total_water','liquid','ice','enthalpy','temperature')},'soil':rows}
        gdb.write('BARE_TRACE '+json.dumps(record,sort_keys=True)+'\n')
        return ordinal>=10
BarePrefix('openwepp_hillslope_orchestrator::native_ground::NativeGroundConsumer::generic_cold_clock')
end
run
quit
