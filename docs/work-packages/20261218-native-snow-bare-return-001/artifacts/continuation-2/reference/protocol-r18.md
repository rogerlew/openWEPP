# R18 execution protocol

Authority: SC-NATIVEGROUND-001 revision 46, transcription-reviewed SHA
`c83b2cd0a4bc9d953e1983998fee6e0b2ba352539496a9f7891139bbf76879d9`.

R18 is a new independent source, created from restored executed R17 lineage
only.  It preserves R17 canonical LTE and changes only revision-46 fixed-mass
wet-litter support.  First run is `--self-test`; thereafter each cap-900 arm
starts from supplied R16 contact inputs and runs 52--95.  No production state,
checkpoint or output seed is read.  Every execution retains command, streams,
exit status and source/input hashes.  Corrections require a new source version.

Strict comparisons remain `1e-9 kg m^-2`, `1e-6 J m^-2`, and `1e-6 s`; LTE is
mass `1e-3`, energy `1`, relative `1e-2`.  The follow-on full96 proof derives
gross operands and epoch folds independently; cached nets and R3/R4 production
comparisons are diagnostic only.

R18's first synthetic assertion used `H=5 J m^-2` for a warm crossing although
the warm coordinate is `H-Lf*M`; it failed before any trajectory.  R18 remains
immutable.  R19 is the corrected synthetic-vector source and retains R18 as an
explicit dependency.

R19's soil vector expected one second for a 274 K to 273.15 K crossing with a
1 K/s cooling tendency; the exact certificate time is 0.85 s.  It too remains
immutable after its failed assertion.  R20 corrects only that expected value.
