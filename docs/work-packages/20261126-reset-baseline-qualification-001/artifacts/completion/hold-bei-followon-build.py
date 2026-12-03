"""Prepare reviewed existing-authority exposure diff; does not modify source."""
from pathlib import Path
import difflib
root=Path('docs/specifications/science-contracts/contracts')
wp=root/'SC-WATBAL-001.md'; sp=root/'SC-SOIL-001.md'
w0=wp.read_text(); s0=sp.read_text(); w=w0; s=s0
w=w.replace('contract_version: 179','contract_version: 180',1)
s=s.replace('contract_version: 23','contract_version: 24',1).replace('last_reviewed: 2026-06-02','last_reviewed: 2026-11-30',1)
s=s.replace('- aggregate closure `SoilWaterTotal = Total-Soil + frozwt`,','- liquid alias `SoilWaterTotal = Total-Soil`; frost-active total-storage\n     audits use `Total-Soil + frozwt` separately under\n     `SC-WATBAL-001#INV-WATBAL-095` and FDHP01,',1)
a=w.index('1. `ProfileFCStore` publication authority is',w.index('### HPHYS0207 FC/WP'))
b=w.index('\n### HPHYS0203',a)
w=w[:a]+'''1. As superseded by HPARITY02 and SC-SOIL-001 HPHYS0216/0216D,
   `ProfileFCStore = Σ(thetfc_i * dg_i) * 1000 + wb13_profile_fc_tail_mm`.
   `wb13_profile_fc_store_mm` is a diagnostic/reconciliation surface, not
   direct FC publication authority.
2. `ProfileWPStore` publication authority remains
   `wb13_profile_wp_store_mm` when present and valid.
3. FC layer aggregation uses baseline-authoritative emitted/corrected-parser
   layers plus the explicit normalized residual tail; WP uses the direct
   normalized-profile aggregate. Together they cover the authoritative profile
   depth/domain of `wb13_profile_depth_mm` and `wb13_profile_porosity_cap_mm`;
   this does not identify the emitted FC grid with the normalized seed grid.
4. Residual normalized-tail depth must be retained in the explicit FC tail
   and normalized-profile WP authority. Tail truncation is forbidden; no
   fallback may silently republish parser-domain aggregates as WB13 authority.
5. Required WB13 profile ordering remains:
   `ProfilePorosityCap >= ProfileFCStore >= ProfileWPStore`.

'''+w[b:]
w=w.replace('| Parsed frost controls |', '| Activation regime/provenance | Producer-owned standard `ksflag` regime selection, snow/frost/thermal trigger state, and parsed-versus-default control provenance under `SC-SNOWFREEZE-001#INV-SNOWFREEZE-009` |\n| Parsed frost controls |',1)
w=w.replace('''1. Active CLIM06 coupling is explicit when
   `frost.options.frost_file_present = 1` and `frost.options.wintRed = 1`.''','''1. For standard `ksflag` frost, activation follows
   `SC-SNOWFREEZE-001#INV-SNOWFREEZE-009`: `wintRed=1` with declared runtime
   frost/thermal triggers. Existing snowpack alone may trigger the winter
   routine, but does not establish active frozen-soil coupling. File presence is
   control provenance only; explicit missing-file parsed defaults remain valid
   controls. This supersedes the file-presence gate for that standard regime.
   Other mode-specific activation remains under its existing authority; this
   clause does not make `wintRed` alone a universal activation gate.''',1)
# HPHYS0254 resolves older H0208 shorthand without overwriting parser constitutive aliases.
for owner in ('w', 's'):
 text = w if owner == 'w' else s
 start = text.index('HPHYS0208', text.index('## IRRIG10') if owner == 'w' else text.index('## HPHYS0203'))
 # Locate actual heading (not references inside preceding narrative).
 start = text.index('### HPHYS0208' if owner == 'w' else '## HPHYS0208')
 end = text.index('\n### ' if owner == 'w' else '\n## ', start+4)
 block=text[start:end]
 block=block.replace('`por_####`','`wb19_por_####`').replace('`thetfc_####`','`wb19_thetfc_####`').replace('`thetdr_####`','`wb19_thetdr_####`').replace('`dg_####`','`wb19_dg_####`')
 block += '\nHPHYS0254/INV-WATBAL-041 and SC-SOIL-001#INV-SOIL-015 resolve these\nequation symbols on the normalized hydrology grid: `wb11_nsl`,\n`wb19_solthk_####` and the named hydrology aliases share cardinality, with\n`Σ(wb19_dg_####)*1000=wb13_profile_depth_mm` under existing tolerance.\nGeneric constitutive FC/WP symbols retain AUTH03/AUTH05 corrected-parser\nauthority; no overwrite, tail truncation or scalar tail compensation is allowed.\n'
 text=text[:start]+block+text[end:]
 if owner=='w': w=text
 else: s=text
start=w.index('## IRRIG10 Irrigation Storage-Coupling Addendum')
end=w.index('\n## WB16',start)
block=w[start:end]
block=block.replace('`irrigation.runtime_depth_m`, `Irr`','`irrigation.runtime_depth_m`, public `Irr` (mm)')
block=block.replace('`Irr = irrigation.runtime_depth_m`.','`irrigation.runtime_depth_m` in m (local equation notation `Irr_m`; no new\n   runtime surface). WB13/WAT `Irr` is mm, with\n   exactly one boundary conversion `Irr = 1000 * Irr_m`.')
block=block.replace('+ S + Irr - I', '+ S + Irr_m - I').replace('3. `Irr` must', '3. Runtime `Irr_m` must')
block=block.replace('2. Storage closure equation under irrigation is explicit:', '2. Storage closure equation under irrigation is explicit (all terms in m;\n   Irr_m is additive exactly once and is not included again in precip input):')
w=w[:start]+block+w[end:]
core='''## Explicit retained coupling and evidence obligations

The following obligations expose retained clauses, not implementation completion,
lifecycle promotion, new tolerances or a new scientific acceptance policy.
Their detailed addenda remain canonical. Evidence mode: `[DIRECT][Static]`.

- OBL-WATBAL-P-033 (HPHYS0208): WB11 seed arithmetic inputs are `sat`,
  `cpm_####`, `wb19_dg_####`, `wb19_thetfc_####`, `wb19_thetdr_####` and
  `wb19_por_####`. Separately, INV-WATBAL-041 and SC-SOIL-001#INV-SOIL-015
  require structural `wb11_nsl`/`wb19_solthk_####` grid closure and normalized
  cardinality continuity across `wb19_coca_####`, `ssc_####` and the WB18
  store/threshold family; these are not additional H0208 arithmetic inputs.
  All share normalized cardinality;
  `Σ(wb19_dg_####)*1000=wb13_profile_depth_mm` within existing numeric tolerance.
  The following equation symbols resolve to these hydrology aliases, not generic
  constitutive FC/WP symbols; AUTH03/AUTH05 corrected-parser symbols remain
  unchanged and may not be overwritten or truncated to satisfy seeding.
  Compute `FCi=dg_i*(thetfc_i-thetdr_i)`, `ULi=(por_i-thetdr_i)*dg_i`;
  sequentially apply producer initialization floor
  `sat=max(sat,thetdr_i/(por_i*cpm_i))` before
  `st(i)=(((sat*por_i)*cpm_i)-thetdr_i)*dg_i`, then
  `soilw(i)=st(i)+thetdr_i*dg_i`. Publish `wb18_perc_theta_####=st(i)`,
  `wb18_perc_fc_####=FCi`, `wb18_perc_ul_####=ULi`,
  `wb11_soil_water=Σsoilw(i)` and
  `wb11_drainable_storage=Σmax(st(i)-FCi,0)` in declared units.
  Missing/non-finite/domain-invalid required seed inputs hard-fail WB11 seeding;
  FC/WP surrogate reconstruction is prohibited. The floor is initialization
  only, never a per-step clamp. SC-PERC-001 OBL-PERC-P-009 owns the corresponding
  initialization consumer obligation; no competing producer is introduced.
- OBL-WATBAL-P-034 (ARCH22): Covered production boundary-state/flux interfaces
  use `HillslopeProductionStateSymbol` and `HillslopeProductionFluxSymbol`;
  covered guard/accessor signatures must not accept raw `&str` identifiers
  where typed symbols exist. Preserve WB11/WB12/WB14/WB15/WB16 missing,
  non-finite and domain failure classes and message IDs. Require all three
  evidence classes: static typed-accessor inspection, nominal deterministic
  state/flux execution, and invalid-input boundary/guard-continuity vectors.
  This does not expand coverage to unrelated APIs or declare migration complete.
- OBL-WATBAL-P-035 (IRRIG10): Required surfaces are
  `irrigation.runtime_schedule_source`, `irrigation.runtime_depth_m`, `Irr`,
  `Q`, `wb12_runoff_reconciled`, `wb12_runoff_closure_delta`,
  `wb12_storage_reconciled` and `wb12_storage_closure_delta`.
  Let `Irr_m` denote the existing `irrigation.runtime_depth_m` in the following
  equations only; it is not a new runtime surface. This depth is finite and
  non-negative in m. Public WB13/WAT `Irr` is mm, converted once at publication
  (`Irr=1000*Irr_m`). Irrigation storage identity (all terms in m) is
  `wb12_storage_reconciled=wb12_storage_initial+wb12_precip_input+S+Irr_m-I-Q-ET-D-Qd`.
  Irr_m enters this storage identity exactly once, not also inside precip input;
  forward-lane storage closure uses the same identity. This does not specify a
  new irrigation-to-runoff allocation. Missing/non-finite/domain-invalid active
  scheduling/storage symbols hard-fail without fallback under the retained
  `HKERNEL-WB14-RUNOFF-E-001..003` and `HKERNEL-WB12-STORAGE-E-001..003` families.
  Require positive fixed-date and depletion sprinkler cases plus missing-input
  and non-finite/domain-invalid scheduling/storage vectors (all four classes).
- OBL-WATBAL-P-036 (HPHYS0209): WP publication remains direct runtime projection
  of `wb13_profile_wp_store_mm`, with typed missing/non-finite/domain guards;
  no surrogate reconstruction or reprojection closes the residual lane.
  Isolated hillslope residuals with stable sign/magnitude may receive only the
  retained diagnostic classification when ProfileDepth/ProfilePorosityCap do
  not regress and no new profile-ordering violation occurs. Spread beyond the
  isolated lane, ordering regressions or depth/capacity regressions retain HOLD
  as unresolved lineage. Diagnostic classification is not independent process
  correctness, conformance, tolerance relaxation or lifecycle acceptance.
- OBL-WATBAL-P-037 (HPHYS0203): Robustness vectors cover profile
  (ProfileDepth/ProfilePorosityCap/ProfileFCStore/ProfileWPStore), soil-water
  (Total-Soil/SoilWaterTotal), and subsurface-loss (latqcc/Dp) families.
  Require liquid-alias equality `SoilWaterTotal=Total-Soil`, separate frost-active
  audit storage `Total-Soil+frozwt` under INV-WATBAL-095/FDHP01, ordering
  `ProfilePorosityCap>=ProfileFCStore>=ProfileWPStore`, nonnegative depth/flux
  domains and non-finite guards. Bounded deterministic input perturbations at
  WB13 assembly preserve ordering/closure and fail closed on invalid domains.
  At least one deterministic passing contract fixture per family is required;
  semantic parity remains diagnostic and cannot override correctness authority.
- OBL-WATBAL-P-038 (HPHYS0207): FC publication uses
  `Σ(thetfc_i*dg_i)*1000+wb13_profile_fc_tail_mm` under HPARITY02 and
  SC-SOIL-001 HPHYS0216/0216D; `wb13_profile_fc_store_mm` is diagnostic and
  reconciliation only. WP remains direct `wb13_profile_wp_store_mm`.
  Baseline-authoritative emitted/corrected-parser FC layers plus explicit
  normalized residual FC tail and the direct normalized WP aggregate cover the
  authoritative depth/domain of `wb13_profile_depth_mm` and
  `wb13_profile_porosity_cap_mm`; this does not conflate their layer grids. Tail truncation or silent parser-domain
  substitution is forbidden. Preserve
  `ProfilePorosityCap>=ProfileFCStore>=ProfileWPStore`; missing/non-finite/
  domain-invalid profile lineage hard-fails under WB13 guard continuity.
- OBL-WATBAL-P-039 (MOFE04 aggregate branch): Until the implementation gate and
  explicit publication-policy flip of INV-WATBAL-097 M-E0, preserve the retained
  aggregate-policy obligations; this binding asserts no flip or live per-OFE
  publication. That branch emits one daily WB13/H.wat row with canonical id
  `OFE=1`, not a contributor-count claim; `QOFE=Q` without synthesized per-OFE
  runoff. Provenance is `publication_ofe_policy=single-row-canonicalized-hillslope-aggregate`,
  `contributor_ofe_count=slope.ofe_count`, `area_policy=sum-ofe-geometry-area`,
  `publication_area_m2=Σ(fwidth_i*slplen_i)`. WB13 and H.wat Area equal that
  aggregate for both single- and multi-OFE cases. Missing/non-finite/nonpositive
  contributor geometry or invalid aggregate area hard-fails with
  `HKERNEL-WB13-HWAT-E-003`. Require deterministic multi-OFE aggregate/provenance,
  single-OFE identical-policy, and invalid-geometry/no-malformed-row vectors.
  Aggregate Area does not authorize static/area-weighted synthesis of
  Total-Soil/SoilWaterTotal or profile stores: INV-WATBAL-042/097 require
  simulation-owned runtime-state lineage. Any future transition remains gated
  by INV-WATBAL-097/098 and the explicit publication-policy flip.
- OBL-WATBAL-P-040 (CLIM06): Standard `ksflag` activation and explicit
  parsed/default-control provenance follow SC-SNOWFREEZE-001#INV-SNOWFREEZE-009;
  file absence alone is not inactivity. Snowpack alone can invoke winter
  processing but does not prove the frost/thermal trigger for frozen-soil
  coupling. Nonstandard modes retain their own
  activation authority. Required parsed controls: `wintRed`, `fineTop`,
  `fineBot`, `kfactor1`, `kfactor2`, `kfactor3`, `frost_file_present` in
  `frost.options`; runtime surfaces: `frost.runtime_dfrost`, `runtime_dthaw`,
  `runtime_nft`, `runtime_ws_frz`, `runtime_infcap_frz` (each frost-prefixed),
  and every `frost.runtime_frwatc_` soil/frozen before/after, freeze-debit,
  thaw-credit and net-liquid-delta surface in the retained table. Reconciliation
  requires `wb12_infiltration`, `Q`, `wb12_runoff_closure_delta`,
  `wb12_runoff_reconciled`, `wb12_storage_reconciled`. Active WB14 consumes
  `frost.runtime_infcap_frz`; require dfrost/dthaw in [0,profile_depth_m],
  nft/ws_frz nonnegative, infcap_frz in [0,ssc]. Require
  `freeze_debit=max(frozen_after-frozen_before,0)`,
  `thaw_credit=max(frozen_before-frozen_after,0)`,
  `net_liquid_delta=thaw_credit-freeze_debit`,
  `soil_after=soil_before+net_liquid_delta`, and post-exchange
  `wb11_soil_water=soil_after`. FDHP01/INV-WATBAL-095 govern frozen-store lineage.
  Missing/non-finite/domain-or-closure-invalid active symbols fail with
  `HKERNEL-WB14-RUNOFF-E-001/002/003`, respectively, without fallback.
  All five retained vector classes bind: active coupling; missing; non-finite;
  invalid domain; and both freeze-onset and warm-thaw exchange signs before
  WB13/WAT residual attribution. No new frozen-conductivity formula is introduced.

'''
w=w.replace('## Binding Exposure Index\n',core+'## Binding Exposure Index\n',1)
mapids={'HPHYS0208-FC-THRESHOLD-COUPLED-RESIDUAL-CLOSURE-ADDENDUM':33,'ARCH22-TYPED-PRODUCTION-SURFACE-ADDENDUM':34,'IRRIG10-IRRIGATION-STORAGE-COUPLING-ADDENDUM':35,'IRRIG10-REQUIRED-COUPLING-SURFACES':35,'HPHYS0209-PROFILEWP-NEAR-CLOSED-ADJUDICATION-ADDENDUM':36,'HPHYS0203-PHYSICS-ROBUSTNESS-VALIDATION-ADDENDUM':37,'HPHYS0207-FC-WP-DEPTH-AUTHORITY-AND-NORMALIZED-TAIL-CLOSURE':38,'MOFE04-MULTI-OFE-WB13-WAT-PUBLICATION-POLICY-ADDENDUM':39,'CLIM06-FROZEN-SOIL-INFILTRATION-COUPLING-ADDENDUM':40,'CLIM06-REQUIRED-COUPLING-SURFACES':40,'CLIM06-DETERMINISTIC-COUPLING-RULES':40}
seen=[]; lines=[]
for line in w.splitlines(keepends=True):
 if line.startswith('| `'):
  key=line.split('`')[1]
  if key in mapids:
   cells=line.rstrip('\n').split('|');cells[4]=' `unpromoted-binding` ';cells[5]=f' `OBL-WATBAL-P-{mapids[key]:03d}` ';cells[6]=' `flagged-binding-addition` ';cells[7]=' Complete retained clauses exposed by this obligation; scoped supersessions are explicit; no lifecycle or implementation promotion. '
   line='|'.join(cells)+'\n';seen.append(key)
 lines.append(line)
w=''.join(lines)
assert set(seen)==set(mapids),(set(mapids)-set(seen))
w=w.replace('The pre-index OBL-WATBAL-P-032 definition above is part of this inventory;', 'The pre-index OBL-WATBAL-P-032 through OBL-WATBAL-P-040 definitions above are part of this inventory;',1)
# Place actual history rows into the existing change-log table, not after it.
for text,version,desc in [(w,180,'Expose eleven retained coupling/evidence bindings; reconcile normalized hydrology seed aliases, emitted FC layers plus tail, standard frost activation, local metre irrigation notation versus public mm, liquid-storage aliases and MOFE no-static-storage-synthesis limits; no lifecycle or runtime change.'),(s,24,'Correct HPHYS0203 liquid alias under WATBAL095/FDHP01 and resolve H0208 normalized seed aliases under HPHYS0254; preserve parser constitutive aliases and separate frozen-store audits.')]:
 marker='| `2026-'
 pos=text.index(marker,text.index('## Revision History'))
 text=text[:pos]+f'| `2026-11-30` | `{version}` | `Codex` | {desc} |\n'+text[pos:]
 if version==180:w=text
 else:s=text
out=Path('docs/work-packages/20261126-reset-baseline-qualification-001/artifacts/completion/hold-bei-followon-v4.patch')
patch=''
for p,before,after in [(wp,w0,w),(sp,s0,s)]:
 patch+=''.join(difflib.unified_diff(before.splitlines(True),after.splitlines(True),fromfile='a/'+str(p),tofile='b/'+str(p)))
out.write_text(patch)
print(out)
