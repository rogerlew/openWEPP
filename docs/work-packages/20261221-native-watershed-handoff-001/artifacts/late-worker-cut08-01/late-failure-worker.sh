#!/bin/sh
printf 'entered\n' >> /workdir/openWEPP-native-watershed-20261221/docs/work-packages/20261221-native-watershed-handoff-001/artifacts/late-worker-cut08-01/child-invocations.txt
if /workdir/.cache/openwepp/native-watershed-20261221-baseline-binaries/receiver-stable-08/openwepp-cli-hill "$@"; then
  printf 'completed\n' >> /workdir/openWEPP-native-watershed-20261221/docs/work-packages/20261221-native-watershed-handoff-001/artifacts/late-worker-cut08-01/child-invocations.txt
  printf 'NATIVE_TEST_LATE_FAILURE_AFTER_SUCCESS\n' >&2
  exit 97
else
  exit $?
fi
