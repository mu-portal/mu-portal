#!/usr/bin/env bash
# The commands of the native log spike. Run them from any directory.
#
#   run.sh build              build mu, the core, the binding and the app
#   run.sh journal <n>        write a journal of n lines, once for each n
#   run.sh core <n>           measure the core alone with a journal of n lines
#   run.sh app <n> <scenario> [key=value ...]
#                             run the app on a journal of n lines and write its result
#   run.sh rates              run the frame time scenarios at 10, 100 and 1000 lines a second
#                             (with NLOG_PROFILE=1, the default, `sample` records the stacks)
#   run.sh all                every measurement of the decision page
#   run.sh trace <template> [key=value ...]
#                             record an Instruments trace of the rate scenario, 1000 lines a
#                             second, for example with the template "Animation Hitches". It needs
#                             developer mode: run `sudo DevToolsSecurity -enable` one time first.
#                             With "Animation Hitches", it also writes the times of each frame.
#   run.sh look               the look check: the app and the terminal client side by side, at
#                             the end of the same journal. Run it in a terminal
#   run.sh gpu                the GPU utilization of the whole machine: idle, during the rate
#                             scenario at 10, 100 and 1000 lines a second, and under a known load
#
# Each server is a fresh `mu server` with the test environment of the project: its own socket,
# an empty configuration, the memory keychain, a copy of the journal, and one fake world. It stops
# when this script ends. No command reaches the server or the configuration of the developer.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
work="${NLOG_WORK:-$repo/spikes/target/native-log}"
results="$here/results"
world="spike/aria"
mu="$repo/target/release/mu"
nlog="$repo/spikes/target/release/nlog"
app="$work/NativeLog.app"
mkdir -p "$work/journals" "$results"

build() {
  (cd "$repo" && cargo build --release -p mu-cli --locked)
  (cd "$repo/spikes" && cargo build --release -p native-log)
  local gen="$work/gen"
  rm -rf "$gen" && mkdir -p "$gen"
  (cd "$repo/spikes" && cargo run --release -p native-log --bin uniffi-bindgen-swift -- \
    "$repo/spikes/target/release/libnative_log.a" "$gen" --swift-sources --headers --modulemap \
    --module-name native_logFFI --modulemap-filename module.modulemap)
  rm -rf "$app" && mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
  cp -f "$here/app/Info.plist" "$app/Contents/Info.plist"
  cp -f "$repo/docs/brand/src/fonts/JetBrainsMono-Regular.ttf" "$app/Contents/Resources/"
  swiftc -O -swift-version 5 -parse-as-library \
    -target arm64-apple-macos15.0 \
    -I "$gen" -Xcc -fmodule-map-file="$gen/module.modulemap" \
    -L "$repo/spikes/target/release" -lnative_log \
    -framework AppKit -framework CoreText -framework QuartzCore \
    "$gen/native_log.swift" "$here"/app/*.swift \
    -o "$app/Contents/MacOS/NativeLog"
  # An ad hoc signature: no identity enters the repository.
  # get-task-allow lets `sample` read the stacks of the app, as for a debug build.
  codesign --force --sign - --entitlements "$here/app/debug.entitlements" "$app"
}

journal() {
  local n="$1" file="$work/journals/j-$1.db"
  if [ ! -s "$file" ]; then
    rm -f "$file" "$file"-*
    "$nlog" fill "$file" "$world" "$n"
  fi
  echo "$file"
}

# Starts a server on a copy of the journal of $1 lines. Sets $socket and $server_pid.
serve() {
  local source dir
  source="$(journal "$1")"
  dir="$(mktemp -d "$work/run.XXXXXX")"
  chmod 700 "$dir"
  cp -f "$source" "$dir/j.db"
  mkdir -p "$dir/config"
  socket="$dir/s.sock"
  local unset_otel=()
  while IFS='=' read -r name _; do
    case "$name" in OTEL_*) unset_otel+=(-u "$name") ;; esac
  done < <(env)
  env -u MU_SOCKET -u MU_SERVER -u COLORTERM -u MU_JOURNAL_FILE -u MU_JOURNAL_KIND \
    ${unset_otel[@]+"${unset_otel[@]}"} \
    MU_DEVICE=spike-device MU_SCRIPT_WATCH=off MU_KEYCHAIN=memory MU_CONFIG="$dir/config" \
    MU_STOP_WITH_PID=$$ PW_0=s3cret-pw \
    "$mu" server --socket "$socket" --journal-file "$dir/j.db" \
    --fake-world "$world=env:PW_0" 2>"$dir/server.log" &
  server_pid=$!
  for _ in $(seq 1 600); do
    [ -S "$socket" ] && grep -q '^mu server: serving' "$dir/server.log" && return 0
    sleep 0.1
  done
  cat "$dir/server.log" >&2
  return 1
}

stop() {
  kill "$server_pid" 2>/dev/null || true
  wait "$server_pid" 2>/dev/null || true
  rm -rf "$(dirname "$socket")"
}

core() {
  serve "$1"
  /usr/bin/time -l "$nlog" core "$socket" "$world" 2000 2>"$work/core-time.txt"
  rg "peak memory footprint|maximum resident" "$work/core-time.txt" >&2
  stop
}

# Runs the app once. The app writes one JSON object to the file NLOG_OUT and quits.
app_run() {
  local n="$1" scenario="$2"
  shift 2
  serve "$n"
  local out="$work/out.json"
  rm -f "$out" "$out.ready"
  local feed=""
  "$nlog" render-cases >"$work/render-cases.json"
  local -a env_args=(NLOG_SOCKET="$socket" NLOG_WORLD="$world" NLOG_SCENARIO="$scenario"
    NLOG_OUT="$out" NLOG_SHOTS="$results/shots" NLOG_expect="$work/render-cases.json")
  for pair in "$@"; do
    case "$pair" in
      rate=*) feed="${pair#rate=}" ;;
    esac
    env_args+=("NLOG_${pair%%=*}=${pair#*=}")
  done
  mkdir -p "$results/shots"
  env "${env_args[@]}" "$app/Contents/MacOS/NativeLog" &
  local app_pid=$!
  local sampled="$work/sample.txt" sampler=""
  rm -f "$sampled"
  if [ -n "$feed" ]; then
    # The app writes `ready` to its output file when it waits for lines.
    for _ in $(seq 1 1200); do [ -s "$out.ready" ] && break; sleep 0.1; done
    if [ "${NLOG_PROFILE:-1}" = 1 ]; then
      # Where the main thread spends its time: 4 seconds of stacks, 1 sample each millisecond.
      (sleep 1; sample "$app_pid" 4 1 -mayDie -file "$sampled" >/dev/null 2>&1) &
      sampler=$!
    fi
    "$nlog" feed "$socket" "$world" "$feed" "${NLOG_SECONDS:-10}"
  fi
  wait "$app_pid"
  [ -n "$sampler" ] && wait "$sampler"
  stop
  if [ -s "$sampled" ]; then
    python3 -I - "$out" "$here/stacks.py" "$sampled" <<'PY'
import json, subprocess, sys
out, script, sampled = sys.argv[1:4]
result = json.load(open(out))
result["main_thread_split"] = json.loads(subprocess.check_output([sys.executable, "-I", script, sampled]))
json.dump(result, open(out, "w"), sort_keys=True)
PY
  fi
  cat "$out"
  echo
}

rates() {
  local n="${1:-100000}"
  for storage in window full; do
    for rate in 10 100 1000; do
      for at in bottom back; do
        # The frame times, with no profiler and no phase timer in the app.
        NLOG_PROFILE=0 app_run "$n" rate rate="$rate" at="$at" storage="$storage" noshot=1 phases=0 \
          >>"$results/rates.jsonl"
        # The split of the main thread, from `sample`, in a second run.
        NLOG_PROFILE=1 app_run "$n" rate rate="$rate" at="$at" storage="$storage" noshot=1 phases=0 \
          >>"$results/rates-split.jsonl"
      done
    done
  done
}

all() {
  : >"$results/core.jsonl"
  for n in 10000 100000 1000000; do
    core "$n" >>"$results/core.jsonl"
  done
  : >"$results/open.jsonl"
  for n in 10000 100000 1000000; do
    for storage in window full once; do
      # One storage of 1M lines takes about 5.7 GB and 49 s: see the decision page.
      [ "$n" = 1000000 ] && [ "$storage" = once ] && continue
      app_run "$n" open storage="$storage" noshot=1 >>"$results/open.jsonl"
    done
  done
  : >"$results/rates.jsonl"
  : >"$results/rates-split.jsonl"
  rates 100000
  for at in bottom back; do
    NLOG_PROFILE=0 app_run 1000000 rate rate=1000 at="$at" storage=window noshot=1 phases=0 \
      >>"$results/rates.jsonl"
  done
  # The time of each phase of a change: edit, layout, draw and commit. The timer forces each
  # phase at once, so these runs have more late frames than the runs above.
  NLOG_PROFILE=0 app_run 100000 rate rate=1000 at=bottom storage=window noshot=1 phases=1 \
    >"$results/phases.json"
  : >"$results/images.jsonl"
  for images in 1 0; do
    app_run 1000000 images storage=window images="$images" >>"$results/images.jsonl"
  done
  app_run 10000 render >"$results/render.json"
  for scenario in align wide sgr; do
    app_run 10000 "$scenario" >"$results/$scenario.json"
  done
  : >"$results/a11y.jsonl"
  for n in 10000 1000000; do
    app_run "$n" a11y storage=window noshot=1 >>"$results/a11y.jsonl"
  done
  app_run 100000 a11y storage=once noshot=1 >>"$results/a11y.jsonl"
}

trace() {
  local template="$1"
  shift
  local file="$work/trace-$(echo "$template" | tr ' ' '-').trace"
  rm -rf "$file" "$work/out.json.ready"
  (
    for _ in $(seq 1 1200); do
      [ -s "$work/out.json.ready" ] && break
      sleep 0.1
    done
    pid="$(pgrep -n NativeLog)"
    xcrun xctrace record --template "$template" --attach "$pid" --time-limit 5s --output "$file"
  ) &
  local tracer=$!
  NLOG_PROFILE=0 NLOG_SECONDS=10 app_run 100000 rate rate=1000 at=bottom storage=window noshot=1 "$@"
  wait "$tracer"
  echo "trace: $file"
  # The time of the app, of the render server and of the GPU for each frame.
  if [ "$template" = "Animation Hitches" ]; then
    python3 -I "$here/hitches.py" "$file" NativeLog | tee "$results/hitches.json"
  fi
}

# Prints one JSON line: the GPU utilization of the whole machine over $2 seconds, 5 samples a
# second, from the registry entry of the GPU driver. It needs no developer mode and no root.
gpu_probe() {
  local label="$1" end=$((SECONDS + $2))
  while [ "$SECONDS" -lt "$end" ]; do
    ioreg -r -d 1 -c IOAccelerator | rg -o '"(Device|Renderer|Tiler) Utilization %"=[0-9]+' | tr '\n' ' '
    echo
    sleep 0.2
  done | python3 -I -c '
import json, re, statistics, sys
rows = [dict((k, int(v)) for k, v in re.findall(r"\"(\w+) Utilization %\"=(\d+)", line)) for line in sys.stdin]
rows = [r for r in rows if r]
out = {"label": sys.argv[1], "samples": len(rows)}
for key in ("Device", "Renderer", "Tiler"):
    values = [r[key] for r in rows if key in r]
    out[key.lower() + "_mean"] = round(statistics.mean(values), 1)
    out[key.lower() + "_max"] = max(values)
print(json.dumps(out, sort_keys=True))' "$label"
}

# The GPU utilization is a figure of the whole machine, so an idle probe runs before and after
# each scenario. The difference is the share of the app and of the compositor work that it causes.
gpu() {
  local out="$results/gpu.jsonl"
  : >"$out"
  for rate in 10 100 1000; do
    gpu_probe "idle before $rate" 6 >>"$out"
    rm -f "$work/out.json.ready"
    (
      for _ in $(seq 1 1200); do
        [ -s "$work/out.json.ready" ] && break
        sleep 0.1
      done
      sleep 1
      gpu_probe "$rate lines a second" 6 >>"$out"
    ) &
    local prober=$!
    NLOG_PROFILE=0 NLOG_SECONDS=10 app_run 100000 rate rate="$rate" at=bottom storage=window noshot=1 \
      phases=0 >/dev/null
    wait "$prober"
  done
  gpu_probe "idle after" 6 >>"$out"
  # The control: a known GPU load, to show that the counter reacts to GPU work.
  xcrun swiftc -O -o "$work/gpu-control" "$here/gpu-control.swift"
  "$work/gpu-control" 9 >&2 &
  local control=$!
  sleep 1.5
  gpu_probe "control: a blur with Core Image on Metal" 6 >>"$out"
  wait "$control"
  cat "$out"
}

# The look check of the owner: the app and the terminal client side by side on one server, at the
# end of the same journal. The end holds the SGR rows, the table rows and the column rows. Run it
# in a terminal. It ends when the terminal client quits.
look() {
  serve "${1:-10000}"
  env NLOG_SOCKET="$socket" NLOG_WORLD="$world" NLOG_SCENARIO=hold NLOG_hold=3600 NLOG_noshot=1 \
    NLOG_OUT="$work/look.json" "$app/Contents/MacOS/NativeLog" &
  local app_pid=$!
  env -u MU_SOCKET -u MU_JOURNAL_FILE -u MU_JOURNAL_KIND MU_DEVICE=spike-device \
    "$mu" client --server "unix://$socket" || true
  kill "$app_pid" 2>/dev/null || true
  wait "$app_pid" 2>/dev/null || true
  stop
}

case "${1:-}" in
  build) build ;;
  journal) journal "$2" ;;
  core) core "$2" ;;
  app) shift; app_run "$@" ;;
  rates) shift; rates "$@" ;;
  all) all ;;
  trace) shift; trace "$@" ;;
  gpu) gpu ;;
  look) look "${2:-}" ;;
  *) sed -n '2,21p' "$0"; exit 2 ;;
esac
