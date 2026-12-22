# Receiver reconstruction requirements

Static, pre-run requirement record; no receiver execution is represented here.
`receiver-reconstruction.py` is the retired v1 scaffold and is not an
acceptance oracle. The fail-closed consumer is `receiver-reconstruction-v2.py`.

Public `chanwb` alone is insufficient because `Inflow (m^3)` includes carried
initial storage. The receipt must bind HBP and receiver-profile file digests,
the receiver/run identity, and the two ordered profile dates. It must expose
separate physical surface/lateral input, initial/final storage, outlet/loss/
baseflow, primitive excluded-flux zeros, and exactly 144 `dt_s=600` interval
records per day. Each record needs an explicit `hbp_hour_index`, rates,
diagnostic `storage_change_m3` (not a claimed physical stored volume), and
five-class ingress/detachment/deposition/egress arrays.

For independent storage reconstruction it also needs the first projected
`qin`/`qlat` pair and a storage-closure discriminator. The KW branch supplies
all terminal Manning cross-sectional areas; the zero-peak branch explicitly
declares retained storage. The oracle independently solves rectangular Manning
depth and checks first-day boundary-mean S0, then profile-source hashes, HBP
hourly-to-interval class projection, per-interval/day class closure,
two-day `I_surface + I_lateral + S0 = O + loss + S2`, and public Parquet rows.
It requires a matching frozen-control public Parquet result with outlet delta
at least `0.001 m3`. The comparison is signed: total event outlet minus total
control outlet must be at least `0.001 m3`; an event lower than control never
qualifies by magnitude. Before this final comparison, control must itself be
audited with its own authenticated profile, HBP, receipt, source bytes and
public Parquet reconstruction. A control Parquet file alone is not provenance
or conservation evidence. `receiver-reconstruction-v4.py` is the active
oracle; v1/v2/v3 are retained superseded drafts.
