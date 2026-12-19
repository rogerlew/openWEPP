Ran: the terminal source passes all 26 focused tests, strict Clippy across all targets of the three affected crates, formatting, and diff whitespace checks. The source/Cargo lease is ready for coordinator release; package-wide qualification remains coordinator-owned.

| Evidence | Exit | Result |
| --- | ---: | --- |
| final-26-comment-corrected.log | 0 | 12 physical + 11 authentic R8 (including child helper) + 2 reader + 1 schema-precedence tests pass |
| final-clippy-three.log | 0 | Three affected crates, all targets, warnings denied |
| final-fmt-comment-corrected.log | 0 | Workspace formatting check |
| final-diff-check.log | 0 | Diff whitespace check |
| final-pre-prefix-red.log | 100 | Intended production certificate assertion fails on an admitted physical candidate |
| final-pre-rounding-non-red.log | 0 | Explicit NON-RED: the same physical rounding witnesses pass the historical certificate |
| final-controlled-current-green.log | 0 | All 12 physical tests pass with the current production certificate |
| r1-tie-expected-failure.log | 101 | Original coarse-tie prediction explicitly executed with ignored/exact flags; actual fine/localizer outcome falsifies it |
| physical-operands-and-remainder.log | 0 | Direct Rust numeric operands and same-trajectory remainder; 12 pass, one diagnostic ignored in this invocation |

Exact commands, working directories and observed exits are in `final-execution-records.json`. `terminal-source-identity.json` binds the four coordinator-requested source files and a recoverable HEAD-relative patch. `final-evidence-hashes.json` binds the logs and custody records. Earlier draft snapshots and failed compilation/lint runs remain unchanged and are not terminal evidence.

The controlled reverts execute the actual production `wet_thermal_candidate_certificate` in an isolated copy with an identical dependency tree and byte-identical test/helper module, not a copied predicate. Historical function provenance and the sole unused argument adapter for the pre-prefix variant are retained in `controlled-revert-custody.json`, with the recovered complete sources under sibling `sc46-source-custody`. These are controlled function reverts, not full historical builds. The final variant source, patch and identity files are named `final-controlled-*`. The common module SHA256 is `df3a36076d74ce67683e2eb69426cc1eb2ac07211f9429357a624e73872a0196`.

After those controls, QA requested correction of one stale draft comment immediately before the module. `final-comment-only.patch` and `final-comment-only-proof.json` verify the exact single-comment replacement and byte identity of every production function, physical test and helper. The 26 tests, formatting and Clippy were then rerun on the final source. No causal experiment is relabeled as a final full-source build.

The proposal's rounding-specific RED prediction was falsified and explicitly adjudicated by the coordinator with independent Sol review. The lower reconstructed enthalpy deficit is -2.16406753628106685e-16 J/m², but the canonical warm inverse rounds its -1.96733412313749547e-21 K offset to Tf. `rounding-feasibility.md/json` preserve the scoped arithmetic analysis and limits; the Rust operand log supplies actual execution. This is NON-RED, not a claimed rounding-runtime defect. The separate physical pre-prefix RED/current GREEN supplies the accepted causal witness. No forcing, tolerance or production predicate was changed to obtain it.

The fixed original R1 coarse tie separates under the actual refreshed halves; its executed diagnostic remains retained. Approved R2 uses the equation-defined fixture and demonstrates actual fine/localizer simultaneous events with canonical ordering. The litter-first test now actually replays its unchanged-forcing remainder: localized time 0.030204677079081355 s, remainder 0.06038585502721473 s, soil 273.15000000624934 K before and after remainder, and no later events. Fresh rates eliminate the old forecast crossing; the test requires positive progress, refreshed support, closure, material conservation and no false soil event. It does not force a later crossing.

This lease replaced copied-predicate/synthetic certificate coverage with production-call physical tests and integrated `authentic_r8_v4_two_id_component_reorder_is_directional_and_atomic`. That checkpoint test uses authentic A plus a distinctly labeled synthetic comparison B to establish ordered restore success and reversed-ID custody rejection with unchanged fresh frame. It is not evidence of an authentic two-event trajectory. Test-only lint fixes borrow checkpoint bytes and document the single atomic test length. No process physics was changed in this lease. The four-file HEAD patch also contains earlier authorized production work by this team and is not presented as this lease's isolated diff.

Preserved nonterminal failures include the initial boxed helper lint, the reorder draft's incorrect import, and helper/test lint findings; their corrected terminal checks pass. The initial and final historical rounding runs both remain PASS/NON-RED. Full workspace execution, whole-package acceptance, source staging and subsequent release work remain with the coordinator. Durable source/evidence custody is in this package artifact tree and Git; the isolated /tmp checkout is an execution convenience, not the sole retained source.
