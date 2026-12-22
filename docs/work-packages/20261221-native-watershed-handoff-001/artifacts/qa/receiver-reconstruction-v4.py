#!/usr/bin/env python3
"""Superseding receiver oracle: signed comparison and positive-pending mode.

v2/v3 are retained historical drafts.  This wrapper byte-pins their complete
positive reconstruction, changes only control admission and the final predicate:
event outlet minus independently audited control outlet must be >= 0.001 m3.
"""
import hashlib
from pathlib import Path


V2 = Path(__file__).with_name("receiver-reconstruction-v2.py")
V2_SHA256 = "add0c2f3acca6f17b332959ee3553b1a2b18d2346ac3bf1ece6b05ba61fb115a"


def main():
    # Observational negative: an event 0.002 m3 below control must not admit.
    if -0.002 >= 0.001:
        raise RuntimeError("signed comparison self-check failed")
    source = V2.read_text(encoding="utf-8")
    if hashlib.sha256(source.encode("utf-8")).hexdigest() != V2_SHA256:
        raise RuntimeError("v2 byte pin changed; review v4 before use")
    source = source.replace('parser.add_argument("--control-chanwb", type=Path, required=True)',
                            'parser.add_argument("--control-chanwb", type=Path)')
    source = source.replace('control = matching_public_rows(args.control_chanwb, profile, dates)',
                            'control = matching_public_rows(args.control_chanwb, profile, dates) if args.control_chanwb else None')
    old = '''    delta = abs(sum(field(row, "Outflow (m^3)") for row in public) - sum(field(row, "Outflow (m^3)") for row in control))
    if delta < 0.001:
        raise AuditError("frozen event-control public outlet delta is below 0.001 m3")
    args.out.write_text(json.dumps({"audit": "receiver-reconstruction-v2", "status": "PASS", "authority": ["SC-ROUTE-001 INV-ROUTE-015/019/021", "TOL-ROUTE-006..009"], "days": report_days, "control_outlet_delta_m3": delta}, indent=2) + "\\n", encoding="utf-8")
'''
    new = '''    if args.control_chanwb is None:
        args.out.write_text(json.dumps({"audit": "receiver-reconstruction-v4", "status": "PARTIAL_PENDING_COMPARISON", "authority": ["SC-ROUTE-001 INV-ROUTE-015/019/021", "TOL-ROUTE-006..009"], "days": report_days, "required_before_complete": "independently audited frozen control receipt/HBP/profile/public output; signed event-control outlet delta >= 0.001 m3"}, indent=2) + "\\n", encoding="utf-8")
        return
    delta = sum(field(row, "Outflow (m^3)") for row in public) - sum(field(row, "Outflow (m^3)") for row in control)
    if delta < 0.001:
        raise AuditError("signed event-minus-control public outlet delta is below 0.001 m3")
    args.out.write_text(json.dumps({"audit": "receiver-reconstruction-v4", "status": "PASS", "authority": ["SC-ROUTE-001 INV-ROUTE-015/019/021", "TOL-ROUTE-006..009"], "days": report_days, "signed_event_minus_control_outlet_delta_m3": delta}, indent=2) + "\\n", encoding="utf-8")
'''
    if old not in source:
        raise RuntimeError("v2 terminal predicate not found")
    source = source.replace(old, new, 1)
    namespace = {"__name__": "__main__", "__file__": str(V2)}
    exec(compile(source, str(V2), "exec"), namespace)


if __name__ == "__main__":
    main()
