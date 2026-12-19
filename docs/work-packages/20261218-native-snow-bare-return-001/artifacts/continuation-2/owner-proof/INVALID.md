# Invalid acceptance evidence — principal disposition

2026-12-18 UTC. Do not use this directory's PASS/REJECTED status labels for
qualification. Preserve the files as failed implementation evidence.

Root source inspection found that `full96_owner_proof.py` writes fixed poison
case names with `REJECTED` and a PASS summary without mutating any input or
executing the validator on a poisoned case. The author explicitly confirmed
this omission. These labels do not represent executed tests.

The script also calculates R16 phase residual diagnostics without asserting
them; period summaries contain net external sums rather than endpoint/owner
telescopes and use absolute net sums as gross scales. Tail segment records lack
complete pre/post stores, the retirement record is placed before common time,
and the wet phase mapping is incomplete. Thus the emitted PASS is not a full96
material/energy or owner-period proof. Successful execution and py_compile do
not establish the requested scientific workflow.

Author `/root/reference_completion` is no longer assigned writes. A named
scientific reconstruction escalation will replace this partial implementation
in a separate directory, with actual injected-input tests and independent review.
