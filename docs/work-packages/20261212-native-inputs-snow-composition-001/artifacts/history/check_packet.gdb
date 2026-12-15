set pagination off
set print elements 300
break 03_executor.rs:2264
commands
silent
printf "witness "
output packet.root_demand
printf "\nwb14 "
output packet.wb14
printf "\nplot "
output day_frame.subsurface_compute_inputs.avg_slope
printf " "
output day_frame.subsurface_compute_inputs.slope_length_m
printf "\n"
continue
end
