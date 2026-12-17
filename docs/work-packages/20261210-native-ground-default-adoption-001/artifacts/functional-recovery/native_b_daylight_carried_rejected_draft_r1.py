#!/usr/bin/env python3
"""Independent carried gross fold for daylight; never resets from producer state."""
import math
AGE_INDEX=32; SNOW_SW_INDEX=33; LITTER_SW_INDEX=34
def gross_fold(first,operands): return math.fsum((first,*operands))
def compare_clock(coarse,fine):
 """Original 19 gross values plus separate snow/litter SW at 1e-6 J m-2."""
 if len(coarse)!=len(fine) or len(coarse)!=21: raise ValueError('daylight gross cardinality')
 limits=[1e-9,1e-9]+[1e-6]*19
 return [abs(a-b)<=limit for a,b,limit in zip(coarse,fine,limits,strict=True)]
