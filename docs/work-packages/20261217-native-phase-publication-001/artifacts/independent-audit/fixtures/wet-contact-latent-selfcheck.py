#!/usr/bin/env python3
"""Discriminators for NG40 wet contact and latent soil inverse."""
import sys
from pathlib import Path
import numpy as np
ROOT=Path(__file__).resolve().parents[1]; sys.path.insert(0,str(ROOT))
import native_b_phase_reference as r

dry=r.wet_snow_litter_contact(.02,275.,273.15,.2,0.,8.,.3)
expected=2*.02*(275.-273.15)/(.2+8./100./.3)
assert dry == expected
wet=r.wet_snow_litter_contact(.02,275.,273.15,.2,3.,8.,.3)
assert wet != dry and wet > dry
previous={"litter":{},"soil":[{"total_water_kg_m2":2.} for _ in range(10)]}
cold=np.zeros(r.BASE); cold[2]=0.; cold[3]=r.LF*2.+1000.
p={"litter_depth_m":.03,"litter_dry_density_kg_m3":45.,"litter_specific_heat_j_kg_k":1926.,"soil_depth_m":[1.]*10,"soil_porosity":[.5]*10,"soil_solid_heat_capacity_j_m3_k":[1000.]*10}
out=r._column_from_cold(previous,cold,0.,p)
assert abs(out["soil"][0]["temperature_k"]-(r.TF+1000./(500.+4218.*2.))) < 1e-12
print("wet-contact-latent-selfcheck: PASS")
