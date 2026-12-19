Actual command transcript record — executed from `/workdir/openWEPP-ecohydrology-reset` under source lease.

The exact invocation captured in this implementer's tool transcript was:

```bash
OPENWEPP_TASK_ID=bare-return-build-r2 tools/dev/develop tools/dev/heavy cargo nextest run --no-fail-fast -p openwepp-hillslope-orchestrator -p openwepp-runner -E 'test(native_hydraulic_export_is_carried_into_the_next_native_hour) | test(native_direct_run_commit_then_seed_preserves_column_cursor_and_sealed_ws) | test(native_midnight_checkpoint_restores_two_day_cursor_and_retries_after_preflight_rejection) | test(native_two_layer_day_carries_positive_internal_percolation_into_receipt_and_commit) | test(supplied_anchor_is_rejected_at_the_rme_checkpoint_and_daily_audit_boundaries) | test(prescribed_two_layer_day_active_vapor_is_atomic_rollback) | test(v2_late_failed_daily_audit_is_atomic_and_retry_matches_control) | test(localizer_replays_fine_chain_for_equilibrium_and_raw_phase_boundaries) | test(snow_contact_distinguishes_litter_water_from_snow_melt) | test(snow_contact_uses_direct_cache_direction_and_preserves_actual_deficit) | test(snow_exhaustion_reconciles_terminal_and_remaining_time) | test(snow_exhaustion_rolls_back_every_owner) | test(june_melt_prefix_retains_event_condensation_soil_and_energy_benchmarks) | test(snow_melt_june_event_and_rollback) | test(executes_two_supplied_packets_through_the_native_owner)'
```

Toolchain wrapper: `tools/dev/develop` reported target `/workdir/.cache/openwepp/targets/bare-return-build-r2` and scratch `/tmp/openwepp-roger-bare-return-build-r2`.

Attributable execution evidence is `focused-final.log`, produced by the command above in the same source-lease turn. It records Nextest run ID `9c66a2e1-7c20-42d5-a886-f6d8bd4694df`, 15 tests started, and `15 passed, 1352 skipped`.
