# Native watershed contract review disposition

Static authority findings from agent A (`/root/correctness`) and agent B
(initial `/root/qa`, continuing `/root/qa_refusal`).
Sources include [initial A](correctness/contract-review-01.txt),
[initial B](qa/contract-review-01.txt), [profile A](correctness/hbp-profile-design-review-01.txt),
[wire B](qa/bridge-stable-hbp-contract-review-01.md) and the resumed
review recorded in [package.md](../package.md). Contract references identify
the named canonical SC files. Acceptance of a finding records the required
correction. Verification and runtime disposition remain in the package.

| finding_id | source | severity | decision | action_taken | artifact_ref | rationale |
|---|---|---|---|---|---|---|
| A01 | agent_a | high | accepted | Same-hour coefficients and fractions | SED 65 | A daily blend changes downstream deposition. |
| A02 | agent_a | high | accepted | Require daily roughness and rainfall carry | NATIVEPARAM 28 | Static initial roughness cannot represent later rain. |
| A03 | agent_a | high | accepted | Specify atomic composite, prefix and terminal transaction | NATIVEPARAM 28, HBP §11 | The complete two-owner checkpoint and output set must recover together. |
| A04 | agent_a | high | accepted | Separate surface and lateral volumes | HBP §3c | Internal transfer cannot be counted at the outlet. |
| A05 | agent_a | high | accepted | Allocate INV-SED-019 | SED 65 | INV-SED-018 belongs to canopy response. |
| A06 | agent_a | medium | accepted | Require individual L, W, area equalities | SED 65 | A ratio alone admits scaled geometry. |
| B01 | agent_b | blocker | accepted | Specify composite schema and marker order | NATIVEPARAM 28 | Opaque hydraulics alone cannot restore erosion. |
| B02 | agent_b | blocker | accepted | Specify full HBP field and receiver map | HBP §3c | A consumer needs unambiguous timing, units and composition. |
| B03 | agent_b | blocker | accepted | Bind actual daily roughness | NATIVEPARAM 28 | Preserve the rainfall-dependent state. |
| B04 | agent_b | high | accepted | Require five classes and final coefficient custody each hour | SED 65 | Receiver must use the sending quantum. |
| B05 | agent_b | high | accepted | Consume and verify descriptor in opt-in path | receiver-stable-08/reproduction-01 | A parsed descriptor alone cannot establish actual transfer. |
| B06 | agent_b | high | accepted | Keep missing early red/green logs explicitly unproven | ../package.md | Subsequent runs cannot establish historical sequencing. |
| AH01 | agent_a | high | accepted | Specify canonical context | HBP §3c | Ordered source fields must be reproducible. |
| AH02 | agent_a | high | accepted | Specify minor-2 header and metadata | HBP §3c | Prevent ambiguous profile dispatch. |
| AH03 | agent_a | high | accepted | Bind lower-only terminal surface and lateral | HBP §3c | Exclude upper transfers. |
| AH04 | agent_a | high | accepted | Retain dry-carrier sediment and zero concentrations | HBP §3c | Concentration cannot recover mass at zero volume. |
| AH05 | agent_a | high | accepted | Specify scaled class and sediment checks | HBP §3c | Mass and concentration have different units. |
| AH06 | agent_a | high | accepted | Preserve typed disabled groundwater | HBP §11 | No synthetic baseflow. |
| AH07 | agent_a | high | accepted | Specify numeric registry tags and dimensions | HBP §3c | Each layer must be identifiable. |
| AH08 | agent_a | medium | accepted | Allocate parser and run-level errors | HBP §11 | Reject at the owning boundary. |
| BH01 | agent_b | blocker | accepted | Specify Binding, DayIdentity and management bytes | qa/hbp-authority-fix-verification-02.md | Avoid alternative hash inputs. |
| BH02 | agent_b | blocker | accepted | Specify independent receiver runfile key and resolver | qa/hbp-authority-fix-verification-02.md | Make receiver digest independently checkable. |
| BH03 | agent_b | high | accepted | Allocate E016 through E022 | HBP §11 | Cover native semantic failures. |
| BH04 | agent_b | high | accepted | Retain typed disabled groundwater through consumer | HBP §11 | No hidden water source. |
| BH05 | agent_b | high | accepted | Require actual received fraction and coefficient evidence | ../package.md | Scalar closure cannot verify class or coefficient propagation. Execution review remains open. |
| BL01 | agent_b | high | accepted | Add native exposure index | HBP BEI | Binding lint required. |
| BL02 | agent_b | high | accepted | Add unit and alias tables | HBP §12 | Unit lint required. |
| BT01 | agent_b | high | accepted | Join terminal custody with INV-NATIVEPARAM-026 | HBP G-HBP-019 | A single checkpoint schema must govern repair. |
| BP01 | agent_b | high | accepted | Allocate leading prefix guard and BEI | HBP G-HBP-020 | Private prefixes require separate validation. |
| AR01 | agent_a | high | accepted | Separate width-scaled kg from internal kg/m closure | HBP §3c, SED 65 | Exactly one width conversion. |
| AR02 | agent_a | high | accepted | Restore normative INV-ROUTE-023 and equations | ROUTE 58 | Constrain zero transmission to the explicit impermeable case. |
| AR03 | agent_a | high | accepted | Add missing guards, dual review bindings, vectors and history | ROUTE 58, SED 65, HBP §11 | Expose all new native obligations. |
| AR04 | agent_a | high | accepted | Remove lateral-as-WB14 wording | NATIVEPARAM 28, SED 65 | Separate hydraulic receipts prevent double counting. |
| AR05 | agent_a | medium | accepted | Distinguish valid shortened prefix from invalid chronology | HBP E022, G-HBP-020 | Both APIs require ordered identities. Only public admission requires full length. |
| AR06 | agent_a | high | accepted | Prescribe parsed routing, material and channel controls independently of digests | ROUTE 58 | A changed profile cannot expand the physical domain. |
| AR07 | agent_a | high | accepted | Bind average divisor to ordered simulation-year identities | ROUTE 58 | Calendar groups alone cannot determine N. |
| AR08 | agent_a | medium | accepted | Define per-lane clock and reject a stop with only the final day left | NATIVEPARAM 28 | A terminal day has no successor checkpoint. |
| AR09 | agent_a | medium | accepted | Enumerate the six real controls receiving conversion tolerance and specify positive-domain xsm | ROUTE 58 | Preserve exact controls and remove ordinal ambiguity. |
