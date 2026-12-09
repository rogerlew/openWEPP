# Independent numerical noninterference and accounting review

Reviewer: `/root/regime_correctness`

Scope: copied-source identity, default-off observational diagnostics, diagnostic
harness semantics, exact replay noninterference, and bounded interpretation of
the frozen accounting. The predecessor numerical authority and candidate method
were not re-reviewed, and this review does not qualify that method scientifically.

## Evidence class

Static: compared the copied prototype, locks, runner, and changed candidate files
against the frozen joint-method package; inspected the diagnostic feature,
counter/timer placement, harness, checker, freeze, receipts, terminal accounting,
and controller step-size transitions.

Ran: read-only diff, hash, JSON, and whitespace checks. I did not execute a
trajectory or timing campaign. Retained executor evidence reports both-feature
tests/lint/builds passing. Frozen control and instrumented correctness receipts
both carry the predecessor's exact uncompressed SHA-256
`f3032b7ebf0171eab336ab2afefc198a652d015fd48bf63534f4f1c8b61b3684`.

## Findings

1. **No numerical-noninterference blocker.** The prototype and registry locks are
   unchanged, the runner is unchanged, and the candidate diff adds only feature-
   gated timers/counters, diagnostic labels, and the separate harness mode. It
   introduces no additional physical/helper evaluation. The default-off control
   executable and diagnostics-enabled correctness executable produced byte-exact
   predecessor correctness output across all four cases, including states,
   receipts, traces, failures, rollback, and completion boundaries.

2. **The two prefreeze diagnostic defects are closed.** Recoverable own-phase
   support no longer writes the first hard-root field, while hard helper errors
   preserve subtype. Minimum attempted support is recorded at every `probe`, so
   localization probes are included. Frozen results retain
   `advance:nonadvancing_support` for dry and prove
   `dense_cubic_roots:root_ambiguity` for freeze--thaw.

3. **Dry failure is strongly attributable to interval-end completion, not
   repeatedly halved physical support.** Dry has 4,615 probes, exactly equal to
   3,136 internally accepted steps plus 1,479 rejection-class observations;
   therefore no uncounted localization probe exists. Its smallest actual probe
   is 2.144368026 s. A
   rejection halves a probed support, and an accepted-step update has a minimum
   factor of 0.2; either would have caused another recorded probe far above 1 ns.
   The accepted endpoint is also the fourth stage, whose CFL support was checked.
   Fixed-geometry conductivity bounds also keep the newly computed CFL many
   orders above 1 ns. By exclusion, these facts strongly identify the remaining
   loop-top operand, `duration - elapsed`, as a sub-nanosecond interval remainder
   after 48 accepted but rolled-back steps. The exact remainder was not retained,
   so this is a static inference rather than a direct observation.
   `last_rejection=lte` is a trajectory-last observation and must not be
   described as the terminal cause.
   Repair would require a new authoritative endpoint/remainder rule or different
   time accumulation and is outside this unchanged-method accounting package.

4. **The accounting supports a negative optimization decision, not an Amdahl
   speedup claim.** Wet performs 3,032.7 RHS and 22,469.1 soil-inverse calls per
   completed day; frozen performs 3,928.7 and 29,099.7 respectively. The largest
   non-enclosing inclusive category is proposal work at about 50.2% wet and 52.7%
   frozen; dense-domain, projection, RHS, and inverse categories overlap beneath
   it. No single observed category can explain the required 96.5--97.0% CPU
   removal, and inclusive instrumented wall time cannot be summed or treated as
   CPU, an attributable lower bound, or a speedup forecast. Zero wet inverse
   evaluations denotes direct caloric branches, not zero inverse calls.

## Residual risk and verdict

The predecessor remains scientifically NOT_QUALIFIED: dry and transition do not
complete, and the prior independent reconstruction stopped at the exact floating-
zero vapor predicate. Failed prefixes are excluded from per-day cost. The single
diagnostic replay is observational and overhead-contaminated; prior 9x32 CPU
measurements remain the only cost baseline.

**Verdict: PASS for unchanged-method noninterference and truthful diagnostic
accounting. Close as a negative cost-recovery decision: the evidence supplies no
credible bounded implementation-only path to the 29--30x required speedup. Do
not repair or further elaborate this prototype under this package. Any successor
method proposal should first demonstrate a count-and-cost design capable of the
250 us warm and 500 us frozen post-ET ground budgets while carrying forward the
endpoint-remainder, dense-root ambiguity, and scientific-validation obligations.**
