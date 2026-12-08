#!/usr/bin/env python3
import json, sys
v=json.load(open(sys.argv[1]))
close=lambda x,t: abs(x)<=t
assert v['start_ice']+v['refrozen']+v['deposition']-v['sublimation']-v['melt']-v['end_ice'] <= 1e-9
assert close(v['terminal_liquid']-(v['melt']-v['refrozen']+v['external']),1e-9)
assert close(v['complete_energy']-v['cold_change']-333600*v['melt']+333600*v['refrozen']-v['terminal_energy'],1e-6)
assert v['evaluated_s']>0 and v['unevaluated_s']>0 and v['accepted']>=1 and v['rejected']>=0
assert v['control_refrozen']>0
print('PASS')
