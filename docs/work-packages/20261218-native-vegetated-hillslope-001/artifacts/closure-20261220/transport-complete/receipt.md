# V6 transport completion receipt

Source identity: `823d7442ced6ee59328038b9a86593a600109a6f` with the shared
dirty package cut. Relevant source SHA-256:

- `hourly_transport.rs` `dc69cbab563c241aed04bda0fc597480b568d44a28810ed7caa2ae3019874797`
- `native_ground.rs` `77a50be8bb052644ed6fddd0c91b15675530456e661c78b50958e313cc05e609`
- `lib.rs` `cb57e5e3539aeed10bf5198400058faf6863ceb36eb43a20262986572433b240`
- `native_daily_sink.rs` `8e4f79408366231cebd6e5af2ea34d009a0df7de9e53db35c63c4cf78c2b4e93`
- `supplied_native_publication.rs` `8bab84dcddec925336f6afdd9cb17530baa7bf4589dae5fe167f3b9ae5370fea`
- `supplied_native.rs` `33f660cd3ea347beaebf9579ed99e2533619d1df231bd9a260778383aa271234`

Ran (all exit 0):

- `tools/dev/develop cargo fmt --check`
- `tools/dev/develop env CARGO_TARGET_DIR=/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-vegetated-delivery TMPDIR=/workdir/tmp-c1 tools/dev/heavy cargo nextest run -p openwepp-hillslope-orchestrator public_transport --no-fail-fast` — 2/2.
- `tools/dev/develop env CARGO_TARGET_DIR=/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-vegetated-delivery TMPDIR=/workdir/tmp-c1 tools/dev/heavy cargo nextest run -p openwepp-runner v3_first_midnight_checkpoint_restores_fresh_owner_and_preserves_day_two_sink --no-fail-fast` — 1/1, both frozen arms and D0/D1 predecessor-forgery path.
- `tools/dev/develop env CARGO_TARGET_DIR=/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-vegetated-delivery TMPDIR=/workdir/tmp-c1 tools/dev/heavy cargo nextest run -p openwepp-runner executes_two_supplied_packets_through_the_native_owner --no-fail-fast` — included in a 2/2 focused run; retains nonzero ingress/infiltration/runoff control.
- `tools/dev/develop env CARGO_TARGET_DIR=/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-vegetated-delivery TMPDIR=/workdir/tmp-c1 tools/dev/heavy cargo test -p openwepp-runner v3_first_midnight_checkpoint_restores_fresh_owner_and_preserves_day_two_sink -- --nocapture` — 1/1. Both arms measured 0/4 demand-vs-preSWU differences, 0/4 original preSWU-total-vs-V5-total bit mismatches, 0/4 recovered-preSWU-vs-original bit mismatches, and 0/4 direct kg/m2-to-m roundtrip mismatches. The canonical anchor is independently rebuilt from captured hour-24 thermal liquid and immutable source R0; no representation-loss claim follows.

First corrected focused failure: V6 readback initially used the inherited post-transport phase cache to reconstruct the hydraulic plan and rejected genuine D0 as `sink V6 hydraulic edge`. The plan correctly uses the exact thermal phase cache; the reader separately validates thermal-to-transport closure. A deliberately added assertion showed the frozen V6 arms have zero WB14 ingress, so it was removed rather than mislabeled as nonzero coverage; the existing positive-ingress owner fixture supplies that control.

Scoped strict lint was run and failed before a clean disposition on pre-existing/current large-reader lint debt: `validate_v6_vegetated_sink` too-many-lines/items-after-statements and four existing `u64`-to-`f64` precision casts in the forward reader. No lint waiver is claimed.
