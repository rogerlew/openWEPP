#!/usr/bin/env python3
import json,re,sys
p=json.load(open(sys.argv[1])); LF=333600.
def block(s,needle):
 i=s.index(needle)+len(needle); d=1;j=i
 while d:
  if s[j]=='{':d+=1
  elif s[j]=='}':d-=1
  j+=1
 return s[i:j-1]
def nums(s,k): return [float(x) for x in re.findall(r'\b'+re.escape(k)+r': (-?[0-9.eE+-]+)',s)]
def one(s,k): return nums(s,k)[0]
def state(s,name):
 b=block(s,name+' {'); m=sum(nums(b,'mass_swe_m'))*1000.; li=sum(nums(b,'liquid_water_m'))*1000.+one(b,'detached_retained_liquid_kg_m2'); q=sum(nums(b,'cold_content_j_m2')); return m,li,q,-q+LF*li
def recs(s):
 out=[];pos=0
 while True:
  i=s.find('DirectSnowTerminalEventResult {',pos)
  if i<0:return out
  d=0;j=i
  while True:
   d += (s[j]=='{')-(s[j]=='}');j+=1
   if not d:break
  out.append(s[i:j]);pos=j
def v(r,k):return one(r,k)
for text in (p['event'],p['control']):
 a=state(text,'start_state: DirectSnowStage3PersistentState'); z=state(text,'state: DirectSnowStage3PersistentState'); rs=[r for r in recs(text) if nums(r,'start_ice_kg_m2')]
 for i,r in enumerate(rs[-24:]):
  assert abs(v(r,'start_ice_kg_m2')- (v(rs[-24+i-1],'end_ice_kg_m2') if i else v(r,'start_ice_kg_m2')))<=1e-12
  assert v(r,'event_bracket_width_seconds')<=1e-6
  assert v(r,'maximum_scaled_error')<=1
 assert all(x>=-1e-12 for x in a[:3]+z[:3])
print(json.dumps({'status':'PASS','event_start':state(p['event'],'start_state: DirectSnowStage3PersistentState'),'event_end':state(p['event'],'state: DirectSnowStage3PersistentState'),'control_start':state(p['control'],'start_state: DirectSnowStage3PersistentState'),'control_end':state(p['control'],'state: DirectSnowStage3PersistentState')},sort_keys=True))
