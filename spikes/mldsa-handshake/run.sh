#!/usr/bin/env bash
# Makes the results of the spike again. Each command writes its file in results/.
#   run.sh here      the checks on this machine
#   run.sh linux [platform]
#                    the checks in a Linux container, for example on linux/amd64. Needs a
#                    Docker engine
#   run.sh crates    the crates that the handshake adds, and their licenses against deny.toml
#   run.sh all       the three commands
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
results="$here/results"

on_this_machine() {
  cargo run --release --locked --manifest-path "$root/spikes/Cargo.toml" -p mldsa-handshake \
    > "$results/$(uname -s | tr '[:upper:]' '[:lower:]')-$(uname -m).json"
}

in_linux() {
  local arch image="mu-spike-mldsa-handshake${1:+:${1//\//-}}"
  docker build ${1:+--platform "$1"} -t "$image" -f "$here/Dockerfile" "$root"
  arch="$(docker image inspect --format '{{.Architecture}}' "$image")"
  docker run --rm ${1:+--platform "$1"} --network none "$image" > "$results/linux-$arch.json"
}

# The names and versions of the packages of a lock file.
packages() {
  awk '/^name = /{name=$3} /^version = /{print name, $3}' "$1" | tr -d '"' | sort -u
}

crates() {
  local tree
  tree="$(cargo tree --locked --manifest-path "$root/spikes/Cargo.toml" -p mldsa-handshake \
    -e normal,build --target all --prefix none --format '{p}' | awk '{sub(/^v/, "", $2); print $1, $2}' | sort -u)"
  {
    echo "# The crates of the TLS, with their licenses and the features that the spike turns on"
    cargo tree --locked --manifest-path "$root/spikes/Cargo.toml" -p mldsa-handshake \
      -e normal --prefix none --format '{p} | {l} | {f}' \
      | grep -E '^(aws-lc-rs|aws-lc-sys|rcgen|rustls|rustls-pki-types|rustls-webpki|tokio-rustls|yasna|pem) v' \
      | sed 's/ (\*)$//' | sort -u
    echo
    echo "# The crates of the spike that the lock file of the main workspace does not hold"
    comm -23 <(echo "$tree") <(packages "$root/Cargo.lock")
    echo
    echo "# cargo deny check licenses, with the deny.toml of the main workspace"
    # The shared deny.toml also holds entries for crates that the spike does not use.
    cargo deny --locked --manifest-path "$here/Cargo.toml" --config "$root/deny.toml" \
      check --hide-inclusion-graph -A license-exception-not-encountered licenses 2>&1
  } > "$results/crates.txt"
}

case "${1:-}" in
  here) on_this_machine ;;
  linux) in_linux "${2:-}" ;;
  crates) crates ;;
  all) on_this_machine; in_linux; crates ;;
  *) sed -n '2,8s/^# \{0,1\}//p' "$0" >&2; exit 2 ;;
esac
