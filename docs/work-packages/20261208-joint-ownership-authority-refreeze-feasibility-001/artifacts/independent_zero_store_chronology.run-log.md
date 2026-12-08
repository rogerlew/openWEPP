# Independent zero-store chronology run log

- Evidence owner: `/root/joint_correctness`; independent correctness reviewer.
- Working directory: `/workdir/openWEPP-ecohydrology-reset`.
- Command: `python3 docs/work-packages/20261208-joint-ownership-authority-refreeze-feasibility-001/artifacts/independent_zero_store_chronology.py`
- Interpreter: `Python 3.14.4`.
- Script SHA-256: `35e81f020ae2165046eb4354a1e47b0b64e65cfb970e5cc2a53a3a27fca07bf7`.
- Exit status: `0`; stderr: empty.
- Stdout: retained byte-for-byte as `independent_zero_store_chronology.results.json` plus one terminal newline.
- Scope: poison calculations against the adviser proposal. Passing assertions
  confirm that the counterexamples are observed; they do not accept or implement
  the proposed model.

Observed blockers:

- a sealed 1 kg m^-2 snow packet at the producer's admitted `250 K` boundary
  has `H=-48753.9 J m^-2`; preserving it in the 2100 J kg^-1 K^-1 receiver
  yields `249.93385714285714 K`, outside the shared stated domain;
- endpoint mass and cumulative source/melt are exactly equal for the constructed
  full-step/two-half pair, while the full trial has one terminal event and the
  fine trial has two;
- under persistent snowfall below available melt, refinement from one to 1024
  source-first steps reduces peak snow mass from `1` to `0.0009765625 kg m^-2`
  while snow-present support remains exactly `5/6` of the interval and event
  count grows with step count; this is a zero-store complementarity defect, not
  something endpoint/event-root tolerance alone can cure;
- a continuous unload opportunity of `2 kg m^-2` against `1 kg m^-2` inventory
  has an exact exhaustion support of `0.5 s`; an unnamed `min` would hide that
  chronology;
- two simultaneous density-bearing packets demonstrate that mass and a single
  unspecified density do not determine geometry without a composition rule;
- the required `M=0,H<0` rejection and `M=0,H>0` unallocated-energy branch are
  independently distinguished.
