# Current work locator

Status authority for new or resumed work is the named package record. This
reset-era locator overrides older queue text in the historical catalog; it does
not rewrite historical outcomes.

| Package | Current entrypoint | Authorization boundary |
| --- | --- | --- |
| Ecohydrology reset and incremental restart | [record](20261122-ecohydrology-restart-001/package.md) | `active`: R0 source/reset qualification only. Preserve baseline Rust/manifests/fixtures; no new ecology solver, physics, runtime activation, or replay of the carried diagnostic. |
| R1 domain and feasibility specification | [incremental delivery](../specifications/ecohydrology-incremental-delivery.md) | `held`: requires owner-adopted package after R0. It chooses the physical domain, real inputs, state/ownership boundary and applicable authority. |
| R2--R6 | [incremental delivery](../specifications/ecohydrology-incremental-delivery.md) | `held`: staged direction only; each successor requires separate authorization. |

The old C3 woody/coupled ecohydrology queue is retired prospectively. Its
packages and late-main work remain historical evidence at
[archived main `dfd0926b`](https://github.com/rogerlew/openWEPP/tree/dfd0926b53a5479cbd4a4def42b41d53f3b14b5a/docs/work-packages),
not a pickup queue. Local dirty evidence can be more recent than that commit;
do not infer that the archived tree contains uncommitted material.
