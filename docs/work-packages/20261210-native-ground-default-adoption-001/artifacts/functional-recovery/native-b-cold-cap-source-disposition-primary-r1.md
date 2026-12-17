# Native B frozen production source disposition — primary correctness review R1

**Static:** reconciled the frozen 19-file production patch against my accepted component, consumer, owner, solver and cap reviews and inspected the terminal production regression/quality evidence. I did not rerun commands or review the concurrently evolving Python reference correction.

Frozen source patch: `native-b-cold-cap-source-r1.patch`, SHA-256 `28edac5659ecacc7da71c3f0518e62bd52f29940503764e8599439bda30062fe`.

## Findings

No blocking finding for committing the exact frozen 19-file production patch as a recoverable implementation checkpoint.

The patch contains the previously reviewed cold raw optics/radiation, PC5 receipt verification, generic owner/solver, V2 admission/custody/audit/publication, authority bindings, and revision-38 cap implementation. The live cap-sensitive identities remain those accepted in R3: solver `a61ab3af4e19673ed4f1bd0175e2d94bee322832737b5893c5926c4832b5fedd`, NativeGround contract `b9299c9086f2bbb5f333dc9c1cac7e6f28a8d3cfee428f2870115eccb8e7cf19`, and registry `406294b4c5cd0be20d7312445a424d14108269cc07b7a025da59f98aae5b91b5`. The ordinary cap remains one shared `225/256 s` constant with unchanged CFL precedence, controller, physical equations, tolerances, closure and typed-failure behavior.

The exact patch passed the full workspace profile: 2936 tests passed and 40 were skipped. The associated execution record binds that run to the patch SHA and exit 0. Supplied formatting, strict workspace Clippy, doctest, auth11, A0, exposure, unit and anti-evasion evidence also passes. The corrected original release CLI completed and emitted immutable output `b984bfe3f74e14fe489f34354a20d4add22dd368817effc86d334450eb685422`. The deterministic full oracle and separate producer-versus-10-s and producer-versus-3-s comparisons pass their unchanged predicates.

## Mandatory qualification boundaries

The commit must remain a source/evidence checkpoint, not a qualification or activation commit:

- The carried 10-s/3-s pair still fails the frozen `1e-9 kg m^-2` history-refinement criterion at six clocks; the worst difference is `1.6298145e-9 kg m^-2`. That failure and exit 1 remain retained and block the qualified cold milestone.
- Full B transitions, melt/refreeze/drainage/disappearance and broader supported-domain qualification remain incomplete.
- Legacy remains the default. No default activation, deployable-performance, all-weather, or release claim follows.
- The package's broader security qualification remains HOLD even though the applicable auth11/authority/anti-evasion checks for this patch pass.
- The concurrently evolving Python reference correction is outside this source disposition and must not be folded into the exact 19-file production checkpoint without its separate freeze/review.

## Disposition

**PASS to commit the exact frozen 19-file production patch with the above HOLDs recorded.** This is a recoverability and reviewed-source disposition only. It does not authorize relabeling the failed reference criterion, qualifying B, changing the default, or claiming security/release completion.
