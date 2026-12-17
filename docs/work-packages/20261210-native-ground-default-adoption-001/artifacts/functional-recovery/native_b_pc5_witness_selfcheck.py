"""PC5/NP18 receipt-witness admission controls; no solver execution or trajectory."""
from copy import deepcopy
from pathlib import Path
import native_b_oracle as audit

HERE = Path(__file__).resolve().parent


def rejects(wire, label):
    try:
        audit.extract_v2_control(wire)
    except ValueError:
        print("REJECTED", label)
        return
    raise AssertionError(f"accepted {label}")


def main():
    source = audit.load_json(HERE / "native-b-cold-control-v2-hydraulic-r3.json")
    audit.extract_v2_control(source)
    print("PASS actual 20 positive sealed witnesses")
    # Exact PC5 lower endpoint: choose e_a algebraically so the retained scalar
    # residual at 250 K is bitwise zero, then retain endpoint metadata.
    endpoint = deepcopy(source)
    receipt = endpoint["days"][0]["cold_snow"]["clocks"][9]["right_endpoint_dry_snow"]
    witness = receipt["solver_witness"]
    air, temperature = 250.0, 250.0
    tc = temperature - audit.TF
    d = 2.06e-5 * (air / audit.TF) ** 1.75
    k = .000063 * air + .00673
    latent = 1000. * (2834.1 - .29 * tc - .004 * tc**2)
    saturation = 611.15 * __import__("math").exp(22.452 * tc / (272.55 + tc))
    density_target = .01801528 * saturation / (8.31441 * temperature) + (k / d) * (temperature - air) / latent
    vapor = saturation
    receipt.update(temperature_k=temperature, enthalpy_j_m2=receipt["mass_kg_m2"] * (2106. * (temperature-audit.TF)))
    witness.update(air_temperature_k=air, actual_vapor_pressure_pa=vapor, evaluations=2, midpoint_evaluations=0,
                   half_width_k=(audit.TF-250.)/2., absolute_residual_kg_m3=0.)
    audit.extract_v2_control(endpoint)
    print("PASS exact endpoint witness")
    mutations = {
        "impossible-one-midpoint": lambda r: r["solver_witness"].update(evaluations=3, midpoint_evaluations=1, half_width_k=1e-12, absolute_residual_kg_m3=0.),
        "count": lambda r: r["solver_witness"].update(evaluations=4),
        "width": lambda r: r["solver_witness"].update(half_width_k=1e-12),
        "residual": lambda r: r["solver_witness"].update(absolute_residual_kg_m3=0.),
        "temperature": lambda r: r.update(temperature_k=r["temperature_k"] + 1e-6),
        "air-domain": lambda r: r["solver_witness"].update(air_temperature_k=249.),
        "vapor-domain": lambda r: r["solver_witness"].update(actual_vapor_pressure_pa=-1.),
        "air-valid-domain": lambda r: r["solver_witness"].update(air_temperature_k=r["solver_witness"]["air_temperature_k"] + .1),
        "vapor-valid-domain": lambda r: r["solver_witness"].update(actual_vapor_pressure_pa=r["solver_witness"]["actual_vapor_pressure_pa"] + .1),
        "enthalpy": lambda r: r.update(enthalpy_j_m2=r["enthalpy_j_m2"] + 1.),
        "earlier-stop": lambda r: r.update(temperature_k=261.575),
    }
    for label, mutate in mutations.items():
        bad = deepcopy(source); item = bad["days"][0]["cold_snow"]["clocks"][9]["right_endpoint_dry_snow"]
        mutate(item); rejects(bad, label)
    # This exact later midpoint was accepted by the Rust adapter in retained
    # native-b-pc5-late-stop-red.log. It passes its terminal width/residual but
    # follows an already-successful 33rd midpoint, so only earliest-stop custody
    # justifies rejecting this otherwise coherent 34th-midpoint envelope.
    late = deepcopy(source)
    item = late["days"][0]["cold_snow"]["clocks"][9]["right_endpoint_dry_snow"]
    item.update(temperature_k=270.8364237970177, enthalpy_j_m2=-17.54060934053053)
    item["solver_witness"].update(evaluations=36, midpoint_evaluations=34,
        half_width_k=6.737508329024422e-10, absolute_residual_kg_m3=6.586133548258655e-13)
    try:
        audit.extract_v2_control(late)
    except ValueError as error:
        assert "earlier termination" in str(error), error
        print("REJECTED coherent late witness after earlier joint success")
    else:
        raise AssertionError("coherent late witness accepted")
    zero = deepcopy(source); item = zero["days"][0]["cold_snow"]["clocks"][9]["right_endpoint_dry_snow"]
    item.update(mass_kg_m2=0., enthalpy_j_m2=0., temperature_k=None, solver_witness=None)
    audit.extract_v2_control(zero); print("PASS present zero envelope")
    item["mass_kg_m2"] = -0.0
    audit.extract_v2_control(zero)
    print("PASS canonical negative-zero mass retained")
    bad_zero = deepcopy(zero)
    bad_zero["days"][0]["cold_snow"]["clocks"][9]["right_endpoint_dry_snow"]["enthalpy_j_m2"] = -0.0
    rejects(bad_zero, "noncanonical negative-zero enthalpy")
    null = deepcopy(source); null["days"][0]["cold_snow"]["clocks"][9]["right_endpoint_dry_snow"] = None
    audit.extract_v2_control(null); print("PASS null envelope distinction")


if __name__ == "__main__":
    main()
