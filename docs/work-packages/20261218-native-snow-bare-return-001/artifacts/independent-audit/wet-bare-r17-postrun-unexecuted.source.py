#!/usr/bin/env python3
"""R17 independent continuation: SC-NATIVEGROUND canonical LTE projection.

R16 incorrectly used the full gross closure vector as adaptive LTE state.  R17
keeps every fine-half gross/face closure unchanged, but compares only the
canonical owner state and external receipt components when accepting a mesh.
"""
from __future__ import annotations
import importlib.util
import inspect
import sys
from pathlib import Path

import numpy as np

HERE=Path(__file__).resolve().parent
R15=HERE/"wet-bare-r15-capture.source.py"

def load():
    spec=importlib.util.spec_from_file_location("wet_bare_r17_base",R15)
    module=importlib.util.module_from_spec(spec)
    if spec.loader is None: raise RuntimeError("R17 retained source loader")
    sys.modules[spec.name]=module; spec.loader.exec_module(module); return module

base=load()
base.CONTACT=HERE/"contact-r16-independent-seeds.json"
base.EVENT=HERE/"contact-event-r45-r16-owner-vectors.json"

def canonical_lte_state(x, provider):
    """SC-NATIVEGROUND owner W/I/H plus every soil caloric owner.

    Soil total water and its liquid/ice partition are explicit no-flow owners
    on this frozen wire.  Their coarse/fine deltas are identically zero, but
    they remain in the LTE vector rather than being silently omitted.
    Snow/B and derived melt/freeze are not LTE components in this regime.
    """
    cells=dict(zip(provider.__code__.co_freevars,provider.__closure__ or (),strict=True))
    forcing=cells.get("forcing")
    if forcing is None or len(forcing.cell_contents.soil_water_kg_m2)!=len(x.soil_h):
        raise RuntimeError("R17 canonical soil-owner LTE context")
    values=[x.w,x.i,x.h]
    for water,h in zip(forcing.cell_contents.soil_water_kg_m2,x.soil_h,strict=True):
        # provider_for rejects subfreezing soil support before this controller.
        values.extend((water,water,0.,h))
    return np.asarray(values,float)

def canonical_lte_receipts(rate, step, dt):
    """External mass/energy plus top conduction; no internal faces/conversion."""
    all_receipts=base.receipt_vector(rate,step,dt)
    # Ledger layout is owned by common_node_reference._ledger_vector:
    # external mass: ice/liquid/litter-ice directional vapor edges and drain;
    # external energy: drain H, SW/LW/sensible, top conduction, vapor H edges.
    mass=(0,1,2,3,4,5,8)
    energy=(9,10,11,12,13,15,16,17,18,19,20)
    values=np.r_[all_receipts[list(mass)],all_receipts[list(energy)]]
    tolerances=np.r_[np.full(len(mass),base.LTE_MASS),np.full(len(energy),base.LTE_ENERGY)]
    return values,tolerances

def install():
    source=inspect.getsource(base.interval)
    old='''    def lte_ok(coarse, rc, first, r1, fine, r2, h):
        a, b = cn.vec(coarse[0]), cn.vec(fine[0])
        owner_tol = np.asarray((LTE_MASS, LTE_MASS, LTE_MASS, LTE_MASS, LTE_ENERGY,
                                *([LTE_ENERGY] * len(current.soil_h)))) + REL * np.maximum(np.abs(a), np.abs(b))
        coarse_receipts = receipt_vector(rc, coarse, h)
        fine_receipts = receipt_vector(r1, first, h / 2.) + receipt_vector(r2, fine, h / 2.)
        receipt_scaled = np.abs(coarse_receipts - fine_receipts) / (receipt_tolerances(coarse_receipts) + REL * np.maximum(np.abs(coarse_receipts), np.abs(fine_receipts)))
        return not (np.any(np.abs(a - b) / owner_tol > 1.) or np.any(receipt_scaled > 1.)), float(np.max(np.abs(a - b) / owner_tol))
'''
    new='''    def lte_ok(coarse, rc, first, r1, fine, r2, h):
        a, b = canonical_lte_state(coarse[0], provider), canonical_lte_state(fine[0], provider)
        owner_abs = np.asarray((LTE_MASS, LTE_MASS, LTE_ENERGY, *sum(((LTE_MASS, LTE_MASS, LTE_MASS, LTE_ENERGY) for _ in current.soil_h), ()))
        owner_scaled = np.abs(a - b) / (owner_abs + REL * np.maximum(np.abs(a), np.abs(b)))
        coarse_receipts, receipt_abs = canonical_lte_receipts(rc, coarse, h)
        fine_receipts_1, _ = canonical_lte_receipts(r1, first, h / 2.)
        fine_receipts_2, _ = canonical_lte_receipts(r2, fine, h / 2.)
        fine_receipts = fine_receipts_1 + fine_receipts_2
        receipt_scaled = np.abs(coarse_receipts - fine_receipts) / (receipt_abs + REL * np.maximum(np.abs(coarse_receipts), np.abs(fine_receipts)))
        worst = max(float(np.max(owner_scaled)), float(np.max(receipt_scaled)))
        return not (np.any(owner_scaled > 1.) or np.any(receipt_scaled > 1.)), worst
'''
    if source.count(old)!=1: raise RuntimeError("R17 canonical LTE seam")
    namespace=dict(base.__dict__)
    namespace.update({"canonical_lte_state":canonical_lte_state,"canonical_lte_receipts":canonical_lte_receipts})
    exec(source.replace(old,new),namespace)
    base.interval=namespace["interval"]

install()
if __name__ == "__main__": base.main()
