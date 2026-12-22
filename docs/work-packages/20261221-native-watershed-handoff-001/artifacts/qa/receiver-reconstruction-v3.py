#!/usr/bin/env python3
"""Byte-pinned v2 receiver oracle with a control-pending positive mode.

This wrapper executes v2's complete positive source/HBP/Manning/grid/class/
water/public reconstruction unchanged.  It only removes the unavailable control
row from the terminal comparison and labels that result PARTIAL_PENDING_COMPARISON.
It never supplies a substitute control.  Normal mode is byte-equivalent v2.
"""
import hashlib
from pathlib import Path


V2 = Path(__file__).with_name("receiver-reconstruction-v2.py")
V2_SHA256 = "add0c2f3acca6f17b332959ee3553b1a2b18d2346ac3bf1ece6b05ba61fb115a"
PARTIAL = '''    if args.control_chanwb is None:
        args.out.write_text(json.dumps({"audit": "receiver-reconstruction-v3", "status": "PARTIAL_PENDING_COMPARISON", "authority": ["SC-ROUTE-001 INV-ROUTE-015/019/021", "TOL-ROUTE-006..009"], "days": report_days, "required_before_complete": "frozen-control chanwb and outlet delta >= 0.001 m3"}, indent=2) + "\\n", encoding="utf-8")
        return
    delta = abs(sum(field(row, "Outflow (m^3)") for row in public) - sum(field(row, "Outflow (m^3)") for row in control))
'''


def main():
    source = V2.read_text(encoding="utf-8")
    if hashlib.sha256(source.encode("utf-8")).hexdigest() != V2_SHA256:
        raise RuntimeError("v2 byte pin changed; do not run v3 until reviewed")
    source = source.replace('parser.add_argument("--control-chanwb", type=Path, required=True)',
                            'parser.add_argument("--control-chanwb", type=Path)')
    source = source.replace('control = matching_public_rows(args.control_chanwb, profile, dates)',
                            'control = matching_public_rows(args.control_chanwb, profile, dates) if args.control_chanwb else None')
    needle = '    delta = abs(sum(field(row, "Outflow (m^3)") for row in public) - sum(field(row, "Outflow (m^3)") for row in control))\n'
    if needle not in source:
        raise RuntimeError("v2 terminal control predicate not found")
    source = source.replace(needle, PARTIAL, 1)
    namespace = {"__name__": "__main__", "__file__": str(V2)}
    exec(compile(source, str(V2), "exec"), namespace)


if __name__ == "__main__":
    main()
