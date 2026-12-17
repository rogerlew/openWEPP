"""Synthetic daily predicate controls; no physical trajectory or prefix waiver."""
from copy import deepcopy
import native_b_oracle as audit


def main():
    clocks = [{"ground": {"snow_contact_out_j_m2": 0.}} for _ in range(48)]
    hour = {"snow_contact_out_j_m2": 0.,
            "ledger": {"drain_mass_out_kg_m2": 0., "drain_energy_out_j_m2": 0.},
            "partition": {f"{k}_{u}": 0. for k in ("ingress", "infiltration", "retention", "runoff")
                          for u in ("kg_m2", "j_m2")}}
    hours = [deepcopy(hour) for _ in range(24)]
    zero = {f"{axis}{scale}_{unit}": 0.
            for axis, unit in (("mass", "kg_m2"), ("liquid", "kg_m2"),
                               ("ice", "kg_m2"), ("energy", "j_m2"))
            for scale in ("", "_scale")}
    for axis, unit, absolute in (("mass", "kg_m2", 1e-9), ("liquid", "kg_m2", 1e-9),
                                 ("ice", "kg_m2", 1e-9), ("energy", "j_m2", 1e-6)):
        ground = deepcopy(zero)
        ground[f"{axis}_scale_{unit}"] = 1e6
        ground[f"{axis}_{unit}"] = 2 * absolute
        audit.fold_v2_day(clocks, hours, zero, ground, deepcopy(ground))
        print("PASS authorized scale-dependent daily predicate", axis)
        ground[f"{axis}_{unit}"] = 2 * (absolute + 1e-8 * 1e6)
        try:
            audit.fold_v2_day(clocks, hours, zero, ground, deepcopy(ground))
        except ValueError as error:
            assert "relative closure" in str(error)
            print("REJECTED above daily limit", axis)
        else:
            raise AssertionError("accepted failed daily predicate")


if __name__ == "__main__":
    main()
