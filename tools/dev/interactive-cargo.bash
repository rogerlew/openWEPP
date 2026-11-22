# Use the same storage policy in the Bash shell launched by tools/dev/develop.
openwepp_cargo_router="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)/default-cargo.py"
if [[ -n "${OPENWEPP_DEVELOP_CALLER_TARGET:-}" ]]; then
    export CARGO_TARGET_DIR="$OPENWEPP_DEVELOP_CALLER_TARGET"
fi
unset OPENWEPP_DEVELOP_CALLER_TARGET
if [[ -r ~/.bashrc ]]; then
    source ~/.bashrc
fi

cargo() {
    python3.12 "$openwepp_cargo_router" cargo "$@"
}
