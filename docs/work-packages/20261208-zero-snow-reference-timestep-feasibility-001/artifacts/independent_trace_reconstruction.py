"""Independent arithmetic reconstruction of the frozen zero-snow failure trace."""
import json
import math
from pathlib import Path

ART = Path(__file__).resolve().parent
TRACE = ART / "trace"
TF, CS, CI, CW, LF = 273.15, 2100.0, 2106.0, 4218.0, 333_600.0
CD, SOIL_C, MA, HA, REL, K = 2600.1, 180_000.0, 1e-9, 1e-6, 1e-8, 0.1


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def fields(line):
    return {token.split("=", 1)[0]: token.split("=", 1)[1]
            for token in line.split() if "=" in token}


def value(row, key):
    result = float(row[key])
    require(math.isfinite(result), "non-finite " + key)
    return result


def close(a, b, absolute=1e-13, relative=2e-12):
    return abs(a - b) <= absolute + relative * max(abs(a), abs(b))


def snow_h(row, prefix):
    return CS * value(row, prefix + "_s") * (value(row, prefix + "_t") - TF)


def litter_h(row, prefix):
    t = value(row, prefix + "_t")
    return (CD * (t - TF)
            + CI * value(row, prefix + "_i") * (t - TF)
            + value(row, prefix + "_l") * (LF + CW * (t - TF)))


def normalized(a, b, absolute):
    return abs(a - b) / (absolute + REL * max(abs(a), abs(b)))


def main():
    stderr = (TRACE / "chronology.stderr").read_text().splitlines()
    trials = [fields(line) for line in stderr if line.startswith("trace_trial ")]
    errors = [fields(line) for line in stderr if line.startswith("error ")]
    summary = json.loads((TRACE / "summary.json").read_text())
    require(len(trials) == len(summary["rows"]) == 12, "bounded ring size")
    require(len(errors) == 1, "terminal typed error count")

    names = ["s", "i", "l", "snow_h", "litter_h", "soil_h", "ext_m", "ext_h",
             "source_m", "source_h", "f", "wmax"]
    absolutes = [MA, MA, MA, HA, HA, HA, MA, HA, MA, HA, K * MA, MA]
    decisions = []
    maximum_reconstruction_delta = 0.0
    for index, (trial, reported) in enumerate(zip(trials, summary["rows"])):
        require(int(trial["index"]) == reported["index"] == index, "trial order")
        operands = {
            "s": (value(trial, "full_s"), value(trial, "two_s")),
            "i": (value(trial, "full_i"), value(trial, "two_i")),
            "l": (value(trial, "full_l"), value(trial, "two_l")),
            "snow_h": (snow_h(trial, "full"), snow_h(trial, "two")),
            "litter_h": (litter_h(trial, "full"), litter_h(trial, "two")),
            "soil_h": (SOIL_C * (value(trial, "full_soil_t") - TF),
                       SOIL_C * (value(trial, "two_soil_t") - TF)),
            "ext_m": (value(trial, "full_ext_m"), value(trial, "two_ext_m")),
            "ext_h": (value(trial, "full_ext_h"), value(trial, "two_ext_h")),
            "source_m": (value(trial, "full_source_m"), value(trial, "two_source_m")),
            "source_h": (value(trial, "full_source_h"), value(trial, "two_source_h")),
            "f": (value(trial, "full_f"), value(trial, "two_f")),
            "wmax": (value(trial, "full_wmax"), value(trial, "two_wmax")),
        }
        reconstructed = {}
        for name, absolute in zip(names, absolutes):
            reconstructed[name] = normalized(*operands[name], absolute)
            raw = value(trial, "err_" + name)
            maximum_reconstruction_delta = max(maximum_reconstruction_delta,
                                               abs(reconstructed[name] - raw))
            require(close(reconstructed[name], raw), "normalized operand " + name)
            require(close(raw, reported["normalized_errors"]["err_" + name]),
                    "summary/raw error " + name)
        # snow_surface_h states are not printed, so only raw-to-summary custody is checkable.
        require(close(value(trial, "err_snow_surface_h"),
                      reported["normalized_errors"]["err_snow_surface_h"]),
                "snow-surface trace summary")
        rejected = {"err_" + name: reconstructed[name]
                    for name in names if reconstructed[name] > 1.0}
        require(set(rejected) == set(reported["rejected_operands"]), "rejection classification")
        decisions.append("REJECT" if rejected else "ACCEPT")

    for index in range(1, len(trials)):
        prior = trials[index - 1]
        current = trials[index]
        prior_t = value(prior, "t")
        expected_t = prior_t if decisions[index - 1] == "REJECT" else prior_t + value(prior, "dt")
        require(close(value(current, "t"), expected_t, 2e-11, 2e-15), "accepted/rejected time support")

    last = trials[-1]
    typed = errors[0]
    require(typed["day_index"] == "0", "failure day")
    require(typed["typed_error"].startswith("adaptive"), "typed MinStep text")
    require(value(last, "dt") / 2.0 < 1e-9, "minimum-step trigger")
    require(abs(float(typed["t"].rstrip(",")) - value(last, "t")) < 1e-9, "failure time")

    last_s_difference = abs(value(last, "full_s") - value(last, "two_s"))
    last_f_difference = abs(value(last, "full_f") - value(last, "two_f"))
    last_f_budget = K * MA + REL * max(abs(value(last, "full_f")), abs(value(last, "two_f")))
    last_wmax_difference = abs(value(last, "full_wmax") - value(last, "two_wmax"))
    last_wmax_budget = MA + REL * max(abs(value(last, "full_wmax")), abs(value(last, "two_wmax")))
    result = {
        "verdict": "PASS",
        "trial_count": len(trials),
        "decisions": decisions,
        "maximum_abs_normalized_error_reconstruction_delta": maximum_reconstruction_delta,
        "terminal": {
            "t_s": value(last, "t"),
            "attempted_dt_s": value(last, "dt"),
            "next_dt_s": value(last, "dt") / 2.0,
            "snow_kg_m2": value(last, "before_s"),
            "full_two_snow_difference_kg_m2": last_s_difference,
            "full_two_cover_difference": last_f_difference,
            "cover_budget": last_f_budget,
            "cover_normalized_error": last_f_difference / last_f_budget,
            "wmax_difference_kg_m2": last_wmax_difference,
            "wmax_budget_kg_m2": last_wmax_budget,
            "wmax_normalized_error": last_wmax_difference / last_wmax_budget,
            "rejected_operands": list(summary["rows"][-1]["rejected_operands"]),
        },
        "earlier_raw_wmax_rejection_ratios": [
            row["normalized_errors"]["err_wmax"] for row in summary["rows"][:-1]
            if row["normalized_errors"]["err_wmax"] > 1.0
        ],
        "limitation": "snow_surface_h normalized error cannot be independently reconstructed because trace prints only its already-computed ratio",
    }
    (ART / "independent_trace_reconstruction.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
