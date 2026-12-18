set pagination off
set confirm off
set debuginfod enabled off
python
import gdb,json
class Inputs(gdb.Breakpoint):
    def stop(self):
        for expr in ['self.profile','request.forcing','request.boundary']:
            gdb.write('INPUT '+expr+' '+str(gdb.parse_and_eval(expr))+'\n')
        self.enabled=False
        return False
class Rates(gdb.Breakpoint):
    def stop(self):
        r=gdb.parse_and_eval('rates'); v=r['faces']
        ptr=v['buf']['inner']['ptr']['pointer']['pointer'].cast(gdb.lookup_type('f64').pointer())
        data={k:float(r[k]) for k in ['lt','w','ice','m','cap','qsw','qlw','sensible','el','ei','hdot']}
        data['faces']=[float((ptr+i).dereference()) for i in range(int(v['len']))]
        data['h']=float(gdb.parse_and_eval('h'))
        gdb.write('INITIAL_RATES '+json.dumps(data,sort_keys=True)+'\n')
        return True
Inputs('openwepp_hillslope_orchestrator::native_ground::NativeGroundConsumer::consume_staged')
Rates('openwepp_hillslope_orchestrator::native_ground::elementary_with_rates_capacity')
end
run
quit
