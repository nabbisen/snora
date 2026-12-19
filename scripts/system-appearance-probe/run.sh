#!/usr/bin/env bash
set -euo pipefail

# The choreography of the system-appearance probe (RFC-144 step 3, Unit 1): on one platform, for each of two settings (the color
# scheme, the contrast), set the system's value, start the probe, read its first value, change the system's value while the probe
# runs, and read whether the probe heard it. One row per setting, printed as a Markdown table and, on a runner, appended to the
# job's summary.
#
# It sets nothing it cannot say how it set: a setting that cannot be set on this runner is a row that says NOT-SETTABLE and
# prints the command's own error, and that cell is **not promised** by the book. Only a row that says RUN is.
#
#   RUN           set, the first value was the one set, and the change was heard
#   FIRST-ONLY    set, the first value was the one set, the change was NOT heard while the probe ran
#   NOT-SEEN      set (the command succeeded), but the probe did not report what was set
#   NOT-SETTABLE  the command that sets it failed, or this platform has none (its output is printed)
#
# Usage: PROBE_BIN=<path of the probe binary> [PROBE_OUT=<directory for logs>] scripts/system-appearance-probe/run.sh <linux|macos|windows>
#        ... run.sh <linux|macos|windows> first-frame <case> [rep]     (RFC-156 Unit 0: what the first presented frame showed; below)
#
# Linux only: it re-runs itself under `dbus-run-session`, so that the portal and every `gsettings` call are on a session bus made
# for this run and thrown away with it, with XDG_CONFIG_HOME, XDG_DATA_HOME, XDG_CACHE_HOME and XDG_RUNTIME_DIR in a directory
# of its own and GLib's `keyfile` settings backend, so that nothing is written to the account's own settings (see below). It needs a display for the
# portal's GTK backend and for the probe's window: the workflow wraps it in `xvfb-run`; a person runs it with `DISPLAY` set.
#
# The probe never sets anything and the script never reads what the probe is for: the probe's lines are all it consults.

platform="${1:?usage: run.sh <linux|macos|windows>}"
here="$(cd "$(dirname "$0")" && pwd)"
bin="${PROBE_BIN:?PROBE_BIN: the path of the built probe binary}"
out="${PROBE_OUT:-$PWD/probe-out}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"

# ---- Linux: a bus and a settings directory of its own, before anything else ----------------------------------------------------
# Everything that a bus can start (the settings daemon, GVFS, the portal) inherits the **bus daemon's** environment, not the
# environment of the script that calls `gsettings`. So the directories below are made and exported *before* `dbus-run-session`
# starts the daemon, and the settings backend is GLib's own `keyfile` (a file under them, read by the processes this script
# starts), not `dconf` (a service the bus starts, which writes the account's own `~/.config/dconf/user` when it has not been told
# otherwise: a first version of this script did exactly that on 2026-12-12).
if [ "$platform" = linux ] && [ -z "${SNORA_PROBE_PRIVATE_BUS:-}" ]; then
  command -v dbus-run-session >/dev/null || { echo "REFUSED: dbus-run-session is not installed (package: dbus-daemon, dbus-x11)" >&2; exit 1; }
  xdg="$out/xdg"
  mkdir -p "$xdg/config" "$xdg/data" "$xdg/cache" "$xdg/run"
  chmod 700 "$xdg/run"
  exec dbus-run-session -- env \
    SNORA_PROBE_PRIVATE_BUS=1 SNORA_PROBE_OUTER_BUS="${DBUS_SESSION_BUS_ADDRESS:-}" \
    XDG_CONFIG_HOME="$xdg/config" XDG_DATA_HOME="$xdg/data" XDG_CACHE_HOME="$xdg/cache" XDG_RUNTIME_DIR="$xdg/run" \
    GSETTINGS_BACKEND=keyfile GIO_USE_VFS=local XDG_CURRENT_DESKTOP=GNOME \
    bash "$0" "$@"
fi
if [ "$platform" = linux ]; then
  if [ "${DBUS_SESSION_BUS_ADDRESS:-}" = "${SNORA_PROBE_OUTER_BUS:-}" ]; then
    echo "REFUSED: the session bus is the one this script was started on, not one made for it" >&2
    exit 1
  fi
  case "${XDG_CONFIG_HOME:-}:${GSETTINGS_BACKEND:-}" in
    "$out"/xdg/config:keyfile) ;;
    *) echo "REFUSED: the settings are not confined to this run's directory (XDG_CONFIG_HOME=${XDG_CONFIG_HOME:-} GSETTINGS_BACKEND=${GSETTINGS_BACKEND:-})" >&2; exit 1 ;;
  esac
fi

pids=()
gtk_bin=""
portal_bin=""
cleanup() {
  # Only what this script started, by pid. (File descriptor 8 holds the stand-in portal's standard input open: closing it ends it.)
  exec 8>&- 2>/dev/null || true
  for p in ${pids[@]+"${pids[@]}"}; do kill "$p" 2>/dev/null || true; done
}
trap cleanup EXIT

native_path() { if [ "$platform" = windows ]; then cygpath -m "$1"; else printf '%s' "$1"; fi; }

# ---- Setting the system's values, per platform ---------------------------------------------------------------------------
# set_value <scheme|contrast> <a|b>: `a` is where a run starts (scheme: dark, contrast: no preference), `b` is the change made while
# the probe runs (scheme: light, contrast: more). Prints what it ran and what it said; the exit status is the command's.

linux_set() {
  case "$1:$2" in
    scheme:a) gsettings set org.gnome.desktop.interface color-scheme prefer-dark ;;
    scheme:b) gsettings set org.gnome.desktop.interface color-scheme prefer-light ;;
    contrast:a) gsettings set org.gnome.desktop.a11y.interface high-contrast false ;;
    contrast:b) gsettings set org.gnome.desktop.a11y.interface high-contrast true ;;
  esac
}

macos_set() {
  case "$1:$2" in
    scheme:a) osascript -e 'tell application "System Events" to tell appearance preferences to set dark mode to true' ;;
    scheme:b) osascript -e 'tell application "System Events" to tell appearance preferences to set dark mode to false' ;;
    contrast:a) defaults write com.apple.universalaccess increaseContrast -bool false ;;
    contrast:b) defaults write com.apple.universalaccess increaseContrast -bool true ;;
  esac
}

windows_set() {
  local ps1
  ps1="$(cygpath -w "$here/windows-set.ps1")"
  powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$ps1" "$1" "$2"
}

# shellcheck disable=SC2016  # the backticks are Markdown, not command substitution
set_by() {
  case "$platform:$1" in
    linux:scheme) echo '`gsettings` `org.gnome.desktop.interface color-scheme`, through the GTK portal backend' ;;
    linux:contrast) echo '`gsettings` `org.gnome.desktop.a11y.interface high-contrast`, through the GTK portal backend' ;;
    macos:scheme) echo '`osascript` (System Events, dark mode)' ;;
    macos:contrast) echo '`defaults write com.apple.universalaccess increaseContrast`' ;;
    windows:scheme) echo 'registry `AppsUseLightTheme`, then a `WM_SETTINGCHANGE` broadcast' ;;
    windows:contrast) echo '`SystemParametersInfo(SPI_SETHIGHCONTRAST)`' ;;
  esac
}

# ---- Linux: a real portal, with a backend that serves org.freedesktop.appearance ------------------------------------------------
# The Ubuntu runner has no portal running. Started here by hand: its D-Bus service file names `/bin/false` and a systemd unit, and
# there is no systemd user manager under `dbus-run-session`. `xdg-desktop-portal-gtk` serves the settings by reading GSettings
# (`color-scheme`, `high-contrast`), so `gsettings set` is a real user's setting changing, and `xdg-desktop-portal` forwards it as
# `SettingChanged`, which is what mundy listens to.
portal_says() {
  local key
  for key in color-scheme contrast; do
    printf '  portal %s: ' "$key"
    gdbus call --session --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop \
      --method org.freedesktop.portal.Settings.ReadOne org.freedesktop.appearance "$key" 2>&1 || true
  done
}

linux_up() {
  [ -n "${DISPLAY:-}" ] || { echo "REFUSED: DISPLAY is not set (run under xvfb-run); the portal's GTK backend and the probe's window need one" >&2; exit 1; }
  unset WAYLAND_DISPLAY
  echo "== linux: a private bus, a real portal =="
  echo "  bus: $DBUS_SESSION_BUS_ADDRESS"
  echo "  display: $DISPLAY; config: $XDG_CONFIG_HOME"
  local gtk="" portal="" d
  for d in /usr/libexec /usr/lib /usr/lib/x86_64-linux-gnu; do
    [ -x "$d/xdg-desktop-portal-gtk" ] && gtk="$d/xdg-desktop-portal-gtk"
    [ -x "$d/xdg-desktop-portal" ] && portal="$d/xdg-desktop-portal"
  done
  if [ -z "$gtk" ] || [ -z "$portal" ]; then
    echo "REFUSED: xdg-desktop-portal / xdg-desktop-portal-gtk not found (apt: xdg-desktop-portal xdg-desktop-portal-gtk)" >&2
    exit 1
  fi
  echo "  portal: $portal; backend: $gtk"
  gtk_bin="$gtk"; portal_bin="$portal"
  # Read back what was written, and where: the value must come back, and the keyfile must be under this run's directory.
  gsettings set org.gnome.desktop.interface color-scheme default
  [ "$(gsettings get org.gnome.desktop.interface color-scheme)" = "'default'" ] || { echo "REFUSED: gsettings does not read back what it wrote" >&2; exit 1; }
  [ -f "$XDG_CONFIG_HOME/glib-2.0/settings/keyfile" ] || { echo "REFUSED: gsettings wrote no keyfile under $XDG_CONFIG_HOME" >&2; exit 1; }
  portal_start
}

# The portal and its GTK backend, started by hand and waited for.
portal_start() {
  "$gtk_bin" >>"$out/linux-portal-gtk.log" 2>&1 &
  pids+=("$!")
  "$portal_bin" >>"$out/linux-portal.log" 2>&1 &
  pids+=("$!")
  local i
  for i in $(seq 1 60); do
    if gdbus call --session --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop \
      --method org.freedesktop.portal.Settings.ReadOne org.freedesktop.appearance color-scheme >/dev/null 2>&1; then
      echo "  the portal answered after about $((i / 2)) s"
      portal_says
      return 0
    fi
    sleep 0.5
  done
  echo "REFUSED: the portal never answered Settings.ReadOne (30 s); its log:" >&2
  tail -20 "$out/linux-portal.log" "$out/linux-portal-gtk.log" >&2 || true
  exit 1
}

# ---- one setting -----------------------------------------------------------------------------------------------------------
rows="$out/rows.md"
: >"$rows"

# field_of <log> <setting> <n>: the value of `scheme` or `contrast` in the n-th item line, or nothing.
item_value() {
  local log="$1" setting="$2" n="$3"
  sed -n "s/^PROBE item n=$n ms=\([0-9]*\) .*$setting=\([A-Za-z]*\).*/\2 \1/p" "$log" | head -1
}

# find_value <log> <setting> <value> <timeout s>: the first item whose `setting` is `value`: prints "ms".
find_value() {
  local log="$1" setting="$2" want="$3" limit="$4" i line
  for i in $(seq 1 $((limit * 2))); do
    line=$(grep -E "^PROBE item n=[0-9]+ ms=[0-9]+ .*$setting=$want( |$)" "$log" 2>/dev/null | head -1 || true)
    if [ -n "$line" ]; then
      printf '%s' "$line" | sed 's/.* ms=\([0-9]*\) .*/\1/'
      return 0
    fi
    sleep 0.5
  done
  return 1
}

# run_setting <scheme|contrast> <value a, as the probe prints it> <value b>
run_setting() {
  local setting="$1" want_a="$2" want_b="$3" label="${4:-$1}"
  local name="${label//[^A-Za-z0-9]/-}"
  local log="$out/$platform-$name.log" stop="$out/$platform-$name.stop" setlog="$out/$platform-$name-set.log"
  local how first first_ms change status
  how="$(set_by "$setting")"
  rm -f "$stop" "$log"
  echo
  echo "== $platform: $label (a=$want_a, then b=$want_b) =="
  if ! "${platform}_set" "$setting" a >"$setlog" 2>&1; then
    echo "  NOT-SETTABLE: setting a failed:"; sed 's/^/    /' "$setlog"
    printf '| %s | %s | %s | - | - | NOT-SETTABLE |\n' "$platform" "$label" "$how" >>"$rows"
    return 0
  fi
  [ "$platform" = linux ] && portal_says
  # The log is made here, before the probe is started in the background: `cmd >file &` creates the file in the new process, so a
  # read of it in the next line can come first, find no file, and (with `set -e`) end the script (the first macOS run of the
  # second probe run, 2026-12-12).
  : >"$log"
  "$bin" --stop-file "$(native_path "$stop")" --max-seconds 150 >"$log" 2>&1 &
  local pid=$!
  pids+=("$pid")
  # The first value: the first item, whatever it is.
  local i got=""
  for i in $(seq 1 120); do
    got=$(item_value "$log" "$setting" 1)
    [ -n "$got" ] && break
    kill -0 "$pid" 2>/dev/null || break
    sleep 0.5
  done
  if [ -z "$got" ]; then
    first="none in 60 s"; first_ms=""
    echo "  the probe gave no item in 60 s; its output:"; sed 's/^/    /' "$log"
  else
    first="${got% *}"; first_ms="${got#* }"
    echo "  first value: $first (at $first_ms ms)"
  fi
  # The change, made while the probe runs.
  local set_b_ok=1
  if ! "${platform}_set" "$setting" b >"$setlog" 2>&1; then
    set_b_ok=0
    echo "  setting b failed:"; sed 's/^/    /' "$setlog"
  else
    [ "$platform" = linux ] && portal_says
  fi
  if [ "$set_b_ok" = 1 ]; then
    if change_ms=$(find_value "$log" "$setting" "$want_b" 30); then
      change="yes ($want_b at $change_ms ms)"
    else
      change="no (no $want_b in 30 s)"
    fi
  else
    change="not set"
  fi
  touch "$stop"
  for i in $(seq 1 40); do kill -0 "$pid" 2>/dev/null || break; sleep 0.5; done
  kill -0 "$pid" 2>/dev/null && { echo "  the probe did not leave on its stop file: stopping it (pid $pid)"; kill "$pid" 2>/dev/null || true; }
  echo "  the probe's output:"; sed 's/^/    /' "$log"
  # Leave the system as this phase found it (value a), so that the next phase does not start from b. Found by running the second
  # scheme phase on Windows: High Contrast was still on from the contrast phase, which reports the scheme as Dark whatever the registry
  # says, so that phase's change to Light was not heard for a reason that was not the scheme's.
  "${platform}_set" "$setting" a >"$setlog" 2>&1 || echo "  (setting a again failed: $(tr '\n' ' ' <"$setlog"))"
  if [ "$setting" = contrast ]; then settle contrast 0 || true; fi
  # macOS and Windows have no read to wait on (and the Linux scheme is not waited on either): a pause, so that the next phase does not
  # start while the system is still taking this change in. Without it the next Windows read began with a stale value (found by run 5).
  if [ "$platform" != linux ] || [ "$setting" = scheme ]; then sleep 3; fi

  if [ "$set_b_ok" = 0 ]; then
    if [ "$first" = "$want_a" ]; then status="FIRST-ONLY"; else status="NOT-SEEN"; fi
  elif [ "$first" = "$want_a" ] && [ "${change%% *}" = yes ]; then
    status="RUN"
  elif [ "$first" = "$want_a" ]; then
    status="FIRST-ONLY"
  else
    status="NOT-SEEN"
  fi
  printf '| %s | %s | %s | %s | %s | %s |\n' "$platform" "$label" "$how" "$first${first_ms:+ ($first_ms ms)}" "$change" "$status" >>"$rows"
}

# settle <setting> <0|1>: waits until the system itself reports 0 (value a) or 1 (value b), so that the probe is started after the
# change and not during it. `<setting>` is the portal's key (`contrast`).
# Linux: the GTK portal backend takes about half a second to pass a `gsettings` change on (the first version of this phase started the
# probe at once, and read the old value); the script reads the portal until it says the wanted value, up to 20 s. macOS and Windows
# have no read the script can make, so it waits 3 s: a NOT-SEEN there does not say whether the system or the wait was at fault.
settle() {
  local setting="$1" want="$2" i out
  if [ "$platform" = linux ]; then
    echo "  gsettings says high-contrast: $(gsettings get org.gnome.desktop.a11y.interface high-contrast 2>&1)"
    for i in $(seq 1 40); do
      out=$(gdbus call --session --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop \
        --method org.freedesktop.portal.Settings.ReadOne org.freedesktop.appearance "$setting" 2>&1 || true)
      case "$out" in
        *"uint32 $want>"*) echo "  the portal says $setting=$want after about $((i / 2)) s"; return 0 ;;
      esac
      sleep 0.5
    done
    echo "  the portal still says: $out (20 s; it was waited on for $want)"
    return 1
  fi
  sleep 3
}

# run_start_on <setting> <value b, as the probe prints it> <label>: the case a person lives in: the preference is ALREADY on when the
# application starts. Sets value b, starts the probe, reads its first value, changes nothing, and sets value a again afterwards.
# RUN = the first value was b.
run_start_on() {
  local setting="$1" want_b="$2" label="$3"
  local name="${label//[^A-Za-z0-9]/-}"
  local log="$out/$platform-$name.log" stop="$out/$platform-$name.stop" setlog="$out/$platform-$name-set.log"
  local how first first_ms status got="" i
  how="$(set_by "$setting")"
  rm -f "$stop" "$log"
  echo
  echo "== $platform: $label (b=$want_b is set BEFORE the probe starts) =="
  # From a, then to b, each waited on: the system must be seen to change to b, not found at b by chance (the earlier phase leaves b set,
  # and setting b again changes nothing, so no change would be announced).
  "${platform}_set" "$setting" a >"$setlog" 2>&1 || true
  settle "$setting" 0 || true
  if ! "${platform}_set" "$setting" b >"$setlog" 2>&1; then
    echo "  NOT-SETTABLE: setting b failed:"; sed 's/^/    /' "$setlog"
    printf '| %s | %s | %s | - | - | NOT-SETTABLE |\n' "$platform" "$label" "$how" >>"$rows"
    return 0
  fi
  if ! settle "$setting" 1; then
    # Found by running this phase locally (xdg-desktop-portal-gtk 1.15.3): the backend passes a change on as a signal, but a read of
    # the portal says 0 whatever gsettings holds, also after the portal and the backend are restarted with the setting already on. A
    # program started now would be told 0 by the portal itself, so this cell would measure the backend and not the feature.
    echo "  NOT-SETTABLE: the portal's own read never said $setting=1 with the setting on (gsettings says true)"
    printf '| %s | %s | %s | - | - | NOT-SETTABLE (the portal itself read 0) |\n' "$platform" "$label" "$how" >>"$rows"
    "${platform}_set" "$setting" a >"$setlog" 2>&1 || true
    return 0
  fi
  : >"$log"
  "$bin" --stop-file "$(native_path "$stop")" --max-seconds 150 >"$log" 2>&1 &
  local pid=$!
  pids+=("$pid")
  for i in $(seq 1 120); do
    got=$(item_value "$log" "$setting" 1)
    [ -n "$got" ] && break
    kill -0 "$pid" 2>/dev/null || break
    sleep 0.5
  done
  if [ -z "$got" ]; then
    first="none in 60 s"; first_ms=""
    echo "  the probe gave no item in 60 s; its output:"; sed 's/^/    /' "$log"
  else
    first="${got% *}"; first_ms="${got#* }"
    echo "  first value: $first (at $first_ms ms)"
  fi
  touch "$stop"
  for i in $(seq 1 40); do kill -0 "$pid" 2>/dev/null || break; sleep 0.5; done
  kill -0 "$pid" 2>/dev/null && { echo "  the probe did not leave on its stop file: stopping it (pid $pid)"; kill "$pid" 2>/dev/null || true; }
  echo "  the probe's output:"; sed 's/^/    /' "$log"
  # Put the system back, so that the next phase starts from a.
  "${platform}_set" "$setting" a >"$setlog" 2>&1 || echo "  (setting a again failed: $(tr '\n' ' ' <"$setlog"))"
  if [ "$first" = "$want_b" ]; then status="RUN"; else status="NOT-SEEN"; fi
  printf '| %s | %s | %s | %s | - | %s |\n' "$platform" "$label" "$how" "$first${first_ms:+ ($first_ms ms)}" "$status" >>"$rows"
}

# ---- RFC-156 Unit 0: which appearance did the first presented frame show? ----------------------------------------------------------
# `run.sh <platform> first-frame <case> [rep]`: one case, as the FIRST program on this machine and then as a LATER one, in the same
# job; the workflow runs each case in fresh jobs (a fresh runner each), at least three. For each program: a sampler
# (`first_frame.py sample`) takes captures of the screen with the platform's own tool from before the probe starts until after it
# has finished, the probe runs, and `first_frame.py analyze` puts the samples on the probe's clock and writes one row
# (`<program>-first-frame-row.json`). The table of all rows is `first_frame.py table`.
#
# The cases (the handoff's table):
#   scheme-at-once     the system's scheme is set to the opposite of the probe's default before the probe starts, and answers at once
#   contrast-at-once   the same for "more contrast"                      (a row that says NOT-SETTABLE where the runner cannot)
#   slow-300, slow-1000, slow-3000   a stand-in portal that answers after that many ms     (Linux, the private bus)
#   never              a stand-in portal that never answers                                 (Linux)
#   no-portal          nothing owns the portal's name on the private bus                    (Linux)
#   control-1000       the positive control: the system answers at once (the scheme), and the probe draws from it 1000 ms late
#
# Nothing here changes the account's own settings: on Linux every setting and the bus are the private ones the top of this script
# insists on; on macOS and Windows the runner is a throw-away machine. This script is never run on a person's machine.
py=python3
[ "$platform" = windows ] && py=python
ff_py="$(native_path "$here/first_frame.py")"

# wait_for_line <file> <extended regex> <seconds>
wait_for_line() {
  local f="$1" re="$2" limit="$3" i
  for i in $(seq 1 $((limit * 10))); do
    if grep -qE "$re" "$f" 2>/dev/null; then return 0; fi
    sleep 0.1
  done
  return 1
}

# ff_no_row <case> <program> <rep> <verdict> <why>: a row that says why there is nothing to read (never a silent gap)
ff_no_row() {
  printf '{"platform": "%s", "case": "%s", "program": "%s", "rep": "%s", "method": "-", "samples": 0, "verdict": "%s", "notes": ["%s"]}\n' \
    "$platform" "$1" "$2" "$3" "$4" "$5" >"$out/$2-first-frame-row.json"
  echo "FIRSTFRAME-ROW $(cat "$out/$2-first-frame-row.json")"
}

# ff_wait_gone <pid> <seconds>: until the process this script started has left
ff_wait_gone() {
  local i
  for i in $(seq 1 $(($2 * 10))); do
    kill -0 "$1" 2>/dev/null || return 0
    sleep 0.1
  done
  return 1
}

# ff_program <case> <first|later> <rep> <hold ms> <yes|no: an item is expected>
ff_program() {
  local name="$1" program="$2" rep="$3" hold="$4" expect_item="$5"
  local tag="ff-$name-$program"
  local log="$out/$tag.probe.log" samples="$out/$tag.samples" sstop="$out/$tag.sampler-stop" pstop="$out/$tag.probe-stop"
  local spid probe_pid
  rm -f "$log" "$samples" "$sstop" "$pstop"
  : >"$log"
  echo
  echo "== $platform: first-frame case $name, the $program program (rep $rep) =="
  "$py" "$ff_py" sample --platform "$platform" --region 640x480 --out "$(native_path "$samples")" --stop-file "$(native_path "$sstop")" \
    >"$out/$tag.sampler.log" 2>&1 8>&- &
  spid=$!
  pids+=("$spid")
  if ! wait_for_line "$samples" '^S ' 30; then
    echo "  the sampler took no sample in 30 s; its output:"; sed 's/^/    /' "$out/$tag.sampler.log"; sed 's/^/    /' "$samples" 2>/dev/null || true
    kill "$spid" 2>/dev/null || true
    ff_no_row "$name" "$program" "$rep" NO-SAMPLER "the sampler took no sample in 30 s"
    return 0
  fi
  sleep 1 # samples of a screen with no window: what the first sample that shows one is read against
  local args=(--stop-file "$(native_path "$pstop")" --max-seconds 90)
  if [ "$hold" -gt 0 ]; then args+=(--hold-first-item-ms "$hold"); fi
  "$bin" "${args[@]}" >"$log" 2>&1 8>&- &
  probe_pid=$!
  pids+=("$probe_pid")
  if [ "$expect_item" = yes ]; then
    wait_for_line "$log" '^PROBE item n=1 ' 30 || echo "  no first item in 30 s"
  else
    sleep 6 # no item is expected: long enough for the window, and for iced's own 200 ms read of a silent portal
  fi
  sleep 3 # the frames after the item (the held item of the control is drawn 1 s after it arrives)
  touch "$pstop"
  ff_wait_gone "$probe_pid" 20 || { echo "  the probe did not leave on its stop file: stopping it (pid $probe_pid)"; kill "$probe_pid" 2>/dev/null || true; }
  touch "$sstop"
  ff_wait_gone "$spid" 20 || { echo "  the sampler did not leave on its stop file: stopping it (pid $spid)"; kill "$spid" 2>/dev/null || true; }
  echo "  the probe's output:"; sed 's/^/    /' "$log"
  echo "  the sampler: $(grep -c '^S ' "$samples" || true) samples, $(grep -c '^E ' "$samples" || true) failed captures"
  grep '^E ' "$samples" | head -3 | sed 's/^/    /' || true
  "$py" "$ff_py" analyze --platform "$platform" --case "$name" --program "$program" --rep "$rep" \
    --probe-log "$(native_path "$log")" --samples "$(native_path "$samples")" --out "$(native_path "$out/$program-first-frame-row.json")" || true
}

# The stand-in portal (Linux): started on the private bus, its standard input held open on file descriptor 8 (a closed one ends it).
ff_stand_in() {
  local mode="$1" fifo="$out/ff-stand-in.in" so="$out/ff-stand-in.out"
  rm -f "$fifo"; mkfifo "$fifo"; : >"$so"
  "$bin" stand-in --mode "$mode" --set color-scheme=1,contrast=0 <"$fifo" >"$so" 2>"$out/ff-stand-in.err" &
  local sp=$!
  pids+=("$sp")
  exec 8>"$fifo"
  wait_for_line "$so" '^READY' 20 || { echo "REFUSED: the stand-in portal did not say READY in 20 s:" >&2; cat "$out/ff-stand-in.err" >&2 || true; exit 1; }
  echo "  stand-in portal ($mode) on the private bus: ready (pid $sp)"
  portal_says
}

first_frame_case() {
  local name="$1" rep="$2" hold=0 expect=yes setlog="$out/ff-$1-set.log" setting=""
  echo "== first-frame case $name on $platform (rep $rep) =="
  "$py" "$ff_py" selftest | tail -3
  if [ "$platform" = linux ]; then
    command -v xwd >/dev/null || { echo "REFUSED: xwd is not installed (apt: x11-apps); the window's pixels cannot be read" >&2; exit 1; }
  fi
  case "$name" in
    control-1000) hold=1000; setting=scheme ;;
    scheme-at-once) setting=scheme ;;
    contrast-at-once) setting=contrast ;;
    slow-300|slow-1000|slow-3000) ;; # an item is expected, late
    never|no-portal) expect=no ;;    # no item is expected from a portal that never answers; and none from one that is not there is not waited for
    *) echo "REFUSED: unknown case $name" >&2; exit 1 ;;
  esac
  if [ "$platform" != linux ]; then
    case "$name" in
      slow-*|never|no-portal) echo "NOT-APPLICABLE: $name is a Linux case (a portal on a private bus)"; exit 0 ;;
    esac
  fi
  # ---- the system's state before the probe starts ----
  case "$platform:$name" in
    linux:scheme-at-once|linux:control-1000)
      linux_up
      linux_set scheme a >"$setlog" 2>&1 || { echo "  NOT-SETTABLE:"; cat "$setlog"; ff_no_row "$name" first "$rep" NOT-SETTABLE "gsettings failed"; exit 0; }
      settle color-scheme 1 || { ff_no_row "$name" first "$rep" NOT-SETTABLE "the portal itself did not read the scheme as dark"; exit 0; }
      ;;
    linux:contrast-at-once)
      linux_up
      linux_set contrast b >"$setlog" 2>&1 || { echo "  NOT-SETTABLE:"; cat "$setlog"; ff_no_row "$name" first "$rep" NOT-SETTABLE "gsettings failed"; exit 0; }
      settle contrast 1 || { ff_no_row "$name" first "$rep" NOT-SETTABLE "the portal itself did not read contrast as more"; exit 0; }
      ;;
    linux:slow-300) ff_stand_in slow:300 ;;
    linux:slow-1000) ff_stand_in slow:1000 ;;
    linux:slow-3000) ff_stand_in slow:3000 ;;
    linux:never) ff_stand_in silent ;;
    linux:no-portal) echo "  no portal: nothing owns org.freedesktop.portal.Desktop on the private bus $DBUS_SESSION_BUS_ADDRESS" ;;
    *)
      # macOS, Windows: the throw-away runner's own setting, set by the same commands as the table's, then given time to settle.
      if "${platform}_set" "$setting" "$([ "$setting" = scheme ] && echo a || echo b)" >"$setlog" 2>&1; then
        sleep 3
      else
        echo "  NOT-SETTABLE:"; sed 's/^/    /' "$setlog"
        ff_no_row "$name" first "$rep" NOT-SETTABLE "the command that sets it failed"
        exit 0
      fi
      ;;
  esac
  ff_program "$name" first "$rep" "$hold" "$expect"
  ff_program "$name" later "$rep" "$hold" "$expect"
  if [ "$platform" != linux ]; then "${platform}_set" "$setting" a >"$setlog" 2>&1 || true; fi
  table="$out/first-frame-table.md"
  "$py" "$ff_py" table "$(native_path "$out")" >"$table" || true
  cat "$table"
  if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
    { echo "### First frame: $platform, $name, rep $rep"; echo; cat "$table"; } >>"$GITHUB_STEP_SUMMARY"
  fi
}

if [ "${2:-table}" = first-frame ]; then
  first_frame_case "${3:?usage: run.sh <platform> first-frame <case> [rep]}" "${4:-0}"
  exit 0
fi

echo "== system-appearance probe on $platform =="
echo "  probe: $bin"
[ "$platform" = linux ] && linux_up
run_setting scheme Dark Light
run_setting contrast NoPreference More
# The color scheme a second time, in a process that is not the first this script starts (the first read of the scheme was 1.8 to 2.7 s
# on a Windows runner while the contrast read, right after it, was 0.1 s): if this one is fast, the slow one was the machine starting up.
run_setting scheme Dark Light "scheme (second run, after contrast)"
# "More contrast" already on when the program starts: the case that matters most.
run_start_on contrast More "contrast (already on at the start)"

table="$out/table.md"
{
  echo "### System appearance probe: $platform"
  echo
  echo "| platform | setting | set by | first value | change heard while running | status |"
  echo "|---|---|---|---|---|---|"
  cat "$rows"
  echo
  echo "Only a RUN cell is promised. The probe: $(basename "$bin") (\`snora::system::appearance_changes()\`, in an iced window), on $(uname -sr)."
} >"$table"
echo
cat "$table"
if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
  cat "$table" >>"$GITHUB_STEP_SUMMARY"
fi
