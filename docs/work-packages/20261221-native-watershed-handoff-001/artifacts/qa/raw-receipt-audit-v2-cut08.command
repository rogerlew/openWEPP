set -euo pipefail
PY=/workdir/openWEPP-native-watershed-20261221/.venv/bin/python
$PY -m py_compile artifacts/qa/raw-receipt-audit-v2.py
$PY artifacts/qa/raw-receipt-audit-v2.py --native-days artifacts/receiver-stable-08/reproduction-01/event/output/hillslope-jobs/H1/native-days/2026122101 --slope artifacts/receiver-stable-08/reproduction-01/event/inputs/erosion-sources/lane-0.slp --out artifacts/qa/raw-receipt-audit-v2-event-cut08.json > artifacts/qa/raw-receipt-audit-v2-event-cut08.log
$PY artifacts/qa/raw-receipt-audit-v2.py --native-days artifacts/receiver-stable-08/reproduction-01/control/output/hillslope-jobs/H1/native-days/2026122001 --slope artifacts/receiver-stable-08/reproduction-01/control/inputs/erosion-sources/lane-0.slp --out artifacts/qa/raw-receipt-audit-v2-control-cut08.json > artifacts/qa/raw-receipt-audit-v2-control-cut08.log
