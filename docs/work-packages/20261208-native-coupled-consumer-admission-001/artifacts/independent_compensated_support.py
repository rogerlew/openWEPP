#!/usr/bin/env python3
"""Full-list support summation patch for the independent reconstructor.

This reviewer-only module changes no threshold and no physical calculation.  It
replaces only the evidence accumulator's running-duration decision with
``math.fsum`` over the complete represented ``dt`` list for the interval.  The
original reconstructor remains retained byte-for-byte as evidence.
"""

from __future__ import annotations

import math
from typing import Any

import independent_ground_reconstruction as core


class FullListFsumCellAccumulator(core.CellAccumulator):
    """Original cell reconstruction with full-list duration summation."""

    def start_interval(self, value: Any) -> None:
        super().start_interval(value)
        core._require(self.current is not None, f"{self.label}: interval did not start")
        self.current["support_terms"] = []

    def observe_step(self, value: Any) -> None:
        core._require(self.current is not None, f"{self.label}: step outside interval")
        step_index = self.current["step_count"]
        step_pre, step_post, step_receipt, dt = core._reconstruct_step(
            value,
            self.current["forcing"],
            core._mapping(self.protocol.get("boundary"), "protocol.boundary"),
            self.parameters,
            self.stats,
            f"{self.label}.intervals[{len(self.intervals)}].trace[{step_index}]",
        )
        core._compare_states(
            step_pre,
            self.previous,
            self.stats,
            f"{self.label}.intervals[{len(self.intervals)}].trace[{step_index}].chain_pre",
        )
        support_terms = self.current["support_terms"]
        core._require(isinstance(support_terms, list), f"{self.label}: support terms missing")
        support_terms.append(dt)
        step = core._mapping(value, f"{self.label}.step")
        events = core._sequence(step.get("event_keys"), f"{self.label}.event_keys")
        if events:
            event_time = core._number(step.get("event_time_s"), f"{self.label}.event_time_s")
            event_support = math.fsum(support_terms)
            core._require(
                abs(event_time - event_support) <= 1e-6,
                f"{self.label}: event time is not the accepted endpoint",
            )
            self.current["trace"].append(
                {"event_keys": events, "event_time_s": event_time}
            )
        core._add_receipt_in_place(self.current["receipt_sum"], step_receipt)
        self.current["step_count"] += 1
        self.previous = step_post

    def end_interval(self, value: Any) -> None:
        core._require(self.current is not None, f"{self.label}: interval end without start")
        support_terms = self.current.get("support_terms")
        core._require(isinstance(support_terms, list), f"{self.label}: support terms missing")
        core._require(
            len(support_terms) == self.current["step_count"],
            f"{self.label}: support-term count mismatch",
        )
        self.current["support"] = math.fsum(support_terms)
        super().end_interval(value)


def install() -> None:
    """Install the evidence-only accumulator into the retained core module."""

    core.CellAccumulator = FullListFsumCellAccumulator

