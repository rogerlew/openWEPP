# Raw-ground-daily refactor review

Static: compared
`artifacts/root-phase-lint/before-raw-daily-application.rs` at SHA-256
`6af1918c49ca2745b6160adcfdd2e0a85a848c400c084f4f390541671f9899cb`
with live `supplied_native_publication.rs` at SHA-256
`1b2502c583f073b7623fdfa660cd923cf5de92a6c03148359fc71881dcbd8d9b`.

Ran (by root; reviewer inspected retained output):

- `artifacts/root-raw-lint/focused-final.log` SHA-256
  `a7aa9ca3a135fa12252807bf1419b5094be0b759ac590721bc9615c0081f6e74`
  records 35 focused tests passed and 1,267 skipped.
- `artifacts/root-raw-lint/clippy-stages-r3.log` SHA-256
  `53749ee8c051a9107af4d5020b710c4458ea209e92b00ecd98a7d1dbcb719107`
  records two successful checking stages with no diagnostic. The log does not
  embed the exact argv; the strict workspace/all-target flags are the root's
  execution report, not independently recoverable from this log alone.
- Reviewer did not rerun Cargo because the shared target was owned.

## Findings

No blocking correctness finding in this bounded refactor.

- Hourly rejection and accumulation order is preserved: record shape,
  partition ordinal, paired-clock/state joins, ledger decoding, partition
  closure/scales, receipt joins, contact, phase totals, vapor identity,
  drainage, ordered edges, ingress join, then transport-state closure.
- The duplicate snow-contact comparison present in the original validator is
  retained; it was not silently consolidated into a weaker check.
- All mass/energy signs, per-axis term order, left-associated scale trees,
  state-total order (soil before litter), 24-hour drainage fold, fixed limits,
  and bitwise footer comparisons are unchanged.
- Edge validation retains tagged-edge validation before lineage and operand
  reads; plant posting, authority posting, bridge posting and renderer-scale
  updates preserve their former order and operands.
- All extracted failures retain
  `InvalidRequest("sink V3 raw ground daily closure")`; calls that already used
  the all-clock body decoder retain its existing all-clock typed message.
- No lint allowance was added. The two retained extraction scripts (SHA-256
  `949deea6795fafaa597ca21a8b665d5400e154410647e5d26a4099a0831dc0d4`
  and `52a96b5b6e76d18a7e19e09194d1d3503cb9aa35f717204f5eb36b1d2cfdbd62`)
  corroborate that numerical blocks were moved rather than rederived.

## Residual evidence

Terminal source identity and the package-required full regression still need
their final receipts. For durable strict-Clippy custody, retain exact argv (or
an execution manifest binding it) with the terminal run; the current clean log
alone does not prove its flags.

## NG43 HOLD wording

The existing final sentence is best read as a state-of-evidence statement, not
a blanket prohibition on later independently evidenced qualification. It is
scientifically legitimate to clarify it prospectively as:

> This revision alone establishes no trajectory, full-B, or default-activation
> qualification; each requires separately authorized independent evidence and
> disposition.

That wording does not let the SWE-cache amendment qualify another regime and
does not lift the existing full-B or default-activation holds. A bounded May
trajectory may be dispositioned on its separate evidence without contradicting
NG43. Because this is canonical authority text, the amendment still requires
the applicable authority review; package prose alone cannot rewrite it.
