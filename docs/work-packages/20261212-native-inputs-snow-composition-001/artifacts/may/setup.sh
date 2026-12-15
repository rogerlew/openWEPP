set -euo pipefail
here=$(dirname "$0")
root=$1
mkdir -p "$root/extrema"
cp "$here/../../inputs/initial/column.grib2" "$here/management.txt" "$root"
cp "$here/../snow-input/point.txt" "$root/forcing.txt"
cp "$here"/*-*.grib2 "$root/extrema/"
printf 'schema = "openwepp-rme-may-arrival-v1"\n' >"$root/case.rme-plant-free"
