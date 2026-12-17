# B authority draft — secondary QA affected fix verification r5

**Static review only.** This rechecks only the two r5 corrections in
SC-NATIVEGROUND r36 and SC-NATIVEPARAM r16; the r4 bounded QA PASS is reused for
unchanged authority.

## Findings

No blocking finding in the affected r5 scope.

- V2 hourly residual continues to consume the ordered aggregate `C_h=c[2h]+c[2h+1]`
once, while its scale now retains `|c[2h]|+|c[2h+1]|`.  Daily combined scales
retain detailed absolute contacts before cancellation, and the required
opposite-sign regression proves the distinction.  This preserves public V1
grammar/arithmetic and V2 custody rather than hiding cancellation in a net scale.
- The raw fourth thermal channel is now canonically named `a_integral`, with
historical `independent_a` an alias, not a fifth channel.  The text supplies all
four exact equations and maintains the raw asset/channel custody and no-scenario-
selector rule.

**Evidence inspected (author-provided):** affected NativeGround and NativeParam
exposure/unit checks PASS, with diff check PASS.

## Verdict

**Affected-scope QA PASS.** This preserves the r4 bounded authority disposition;
it does not accept B implementation, a trajectory, independent numerical
qualification, security, or default adoption.
