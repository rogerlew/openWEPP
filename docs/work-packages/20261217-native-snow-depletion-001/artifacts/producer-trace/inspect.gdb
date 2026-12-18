set pagination off
set confirm off
set debuginfod enabled off
set print elements 20
break openwepp_hillslope_orchestrator::native_ground::NativeGroundConsumer::generic_cold_clock
run
print identity.clock.ordinal
print self.state
quit
