"""Synthetic operand-audit controls, not an executed physical trajectory."""
from copy import deepcopy
import native_b_oracle as audit


def fixture():
    soil = {"total_water_kg_m2": 10., "liquid_kg_m2": 9., "ice_kg_m2": 1.,
            "enthalpy_j_m2": 333600. * 9., "temperature_k": 273.15}
    state = {"litter": {"total_water_kg_m2": 0., "liquid_kg_m2": 0.,
                        "ice_kg_m2": 0., "enthalpy_j_m2": 0., "temperature_k": 273.15},
             "soil": [deepcopy(soil) for _ in range(10)]}
    clocks, hours = [], []
    for hour in range(24):
        before = deepcopy(state)
        pair = []
        for _ in range(2):
            pre = deepcopy(state)
            melt = .001
            heat = 333600. * melt
            state["soil"][0]["liquid_kg_m2"] += melt
            state["soil"][0]["ice_kg_m2"] -= melt
            state["soil"][0]["enthalpy_j_m2"] += heat
            ledger = {k: 0. for k in audit.LEDGER_KEYS}
            ledger["q_lw_j_m2"] = heat
            ground = {"pre_state": pre, "post_state": deepcopy(state), "ledger": ledger,
                      "top_litter_debit_j_m2": heat, "top_soil_credit_j_m2": -heat,
                      "internal_owner_debits_j_m2": [0.] * 9,
                      "internal_receiver_credits_j_m2": [0.] * 9,
                      "soil_melt_kg_m2": [melt] + [0.] * 9,
                      "soil_freeze_kg_m2": [0.] * 10, "snow_contact_out_j_m2": 0.}
            pair.append({"ground": ground, "snow": {k: 0. for k in audit.SNOW_FLUX_KEYS}})
        # An internal transfer cancels in the whole-column budget. Its timing
        # and two individual receivers still have to be independently checked.
        edge = {"kind": "internal", "donor_layer": 1, "receiver_layer": 2,
                "mass_kg_m2": .001, "enthalpy_j_m2": 333.6}
        for layer, sign in ((1, -1), (2, 1)):
            for field in ("total_water_kg_m2", "liquid_kg_m2"):
                state["soil"][layer][field] += sign * edge["mass_kg_m2"]
            state["soil"][layer]["enthalpy_j_m2"] += sign * edge["enthalpy_j_m2"]
        transport_melt, transport_freeze = .002, .0005
        state["soil"][3]["liquid_kg_m2"] += transport_melt - transport_freeze
        state["soil"][3]["ice_kg_m2"] += transport_freeze - transport_melt
        first, second = (c["ground"] for c in pair)
        record = {"pre_state": before, "post_state": deepcopy(state),
                  "ledger": {k: first["ledger"][k] + second["ledger"][k] for k in audit.LEDGER_KEYS},
                  "edges": [edge], "transport_soil_melt_kg_m2": [0.] * 3 + [transport_melt] + [0.] * 6,
                  "transport_soil_freeze_kg_m2": [0.] * 3 + [transport_freeze] + [0.] * 6}
        for key in ("top_litter_debit_j_m2", "top_soil_credit_j_m2", "snow_contact_out_j_m2"):
            record[key] = first[key] + second[key]
        for key in ("internal_owner_debits_j_m2", "internal_receiver_credits_j_m2",
                    "soil_melt_kg_m2", "soil_freeze_kg_m2"):
            record[key] = [a + b for a, b in zip(first[key], second[key])]
        clocks.extend(pair)
        hours.append(record)
    return {"diagnostics": {"hourly": hours}, "final_state": deepcopy(state)}, clocks


def rejected(name, mutate, expected):
    sink, clocks = fixture()
    mutate(sink, clocks)
    try:
        audit.v2_ground_fold(sink, clocks)
    except ValueError as error:
        assert expected in str(error), (name, str(error))
        print("REJECTED", name, str(error))
        return
    raise AssertionError("accepted corruption: " + name)


def main():
    audit.v2_ground_fold(*fixture())
    print("PASS synthetic nonzero hydraulic bridge and thermal phase positive")
    rejected("duplicate transfer", lambda s, c: s["diagnostics"]["hourly"][0]["edges"].append(
        deepcopy(s["diagnostics"]["hourly"][0]["edges"][0])), "once-only hydraulic")
    rejected("reversed transfer energy", lambda s, c: s["diagnostics"]["hourly"][0]["edges"][0].update(enthalpy_j_m2=-333.6), "once-only hydraulic")
    rejected("omitted transport melt", lambda s, c: s["diagnostics"]["hourly"][0]["transport_soil_melt_kg_m2"].__setitem__(3, 0.), "once-only hydraulic")
    rejected("omitted transport freeze", lambda s, c: s["diagnostics"]["hourly"][0]["transport_soil_freeze_kg_m2"].__setitem__(3, 0.), "once-only hydraulic")
    rejected("omitted transfer", lambda s, c: s["diagnostics"]["hourly"][0]["edges"].clear(), "once-only hydraulic")

    def displaced(s, c):
        hours = s["diagnostics"]["hourly"]
        hours[1]["edges"].extend(hours[0]["edges"])
        hours[0]["edges"] = []
    rejected("displaced transfer", displaced, "once-only hydraulic")

    def cancelling_energy(s, c):
        ledger = s["diagnostics"]["hourly"][0]["ledger"]
        ledger["q_lw_j_m2"] += 7.
        ledger["sensible_j_m2"] += 7.
    rejected("cancelling energy gross", cancelling_energy, "ordered thermal ledger")

    def cancelling_mass(s, c):
        ledger = s["diagnostics"]["hourly"][0]["ledger"]
        ledger["liquid_in_kg_m2"] += .125
        ledger["liquid_out_kg_m2"] += .125
    rejected("cancelling mass gross", cancelling_mass, "ordered thermal ledger")

    def thermal_phase(s, c):
        c[0]["ground"]["soil_melt_kg_m2"][0] += .01
        s["diagnostics"]["hourly"][0]["soil_melt_kg_m2"][0] += .01
    rejected("unposted detailed soil phase", thermal_phase, "thermal mass/phase")

    def litter_mass(s, c):
        c[0]["ground"]["ledger"]["liquid_in_kg_m2"] += .01
        s["diagnostics"]["hourly"][0]["ledger"]["liquid_in_kg_m2"] += .01
    rejected("unposted detailed litter mass", litter_mass, "litter mass/phase")
    print("PASS synthetic operand controls; no producer trajectory")


if __name__ == "__main__":
    main()
