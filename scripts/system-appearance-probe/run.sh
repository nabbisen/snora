#!/usr/bin/env bash
set -euo pipefail

# The choreography of the system-appearance probe (RFC-144 step 3, Unit 1): on one platform, for each of two settings (the colour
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
cleanup() {
  # Only what this script started, by pid.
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
  # Read back what was written, and where: the value must come back, and the keyfile must be under this run's directory.
  gsettings set org.gnome.desktop.interface color-scheme default
  [ "$(gsettings get org.gnome.desktop.interface color-scheme)" = "'default'" ] || { echo "REFUSED: gsettings does not read back what it wrote" >&2; exit 1; }
  [ -f "$XDG_CONFIG_HOME/glib-2.0/settings/keyfile" ] || { echo "REFUSED: gsettings wrote no keyfile under $XDG_CONFIG_HOME" >&2; exit 1; }
  "$gtk" >"$out/linux-portal-gtk.log" 2>&1 &
  pids+=("$!")
  "$portal" >"$out/linux-portal.log" 2>&1 &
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
  local setting="$1" want_a="$2" want_b="$3"
  local log="$out/$platform-$setting.log" stop="$out/$platform-$setting.stop" setlog="$out/$platform-$setting-set.log"
  local how first first_ms change status
  how="$(set_by "$setting")"
  rm -f "$stop" "$log"
  echo
  echo "== $platform: $setting (a=$want_a, then b=$want_b) =="
  if ! "${platform}_set" "$setting" a >"$setlog" 2>&1; then
    echo "  NOT-SETTABLE: setting a failed:"; sed 's/^/    /' "$setlog"
    printf '| %s | %s | %s | - | - | NOT-SETTABLE |\n' "$platform" "$setting" "$how" >>"$rows"
    return 0
  fi
  [ "$platform" = linux ] && portal_says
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

  if [ "$set_b_ok" = 0 ]; then
    if [ "$first" = "$want_a" ]; then status="FIRST-ONLY"; else status="NOT-SEEN"; fi
  elif [ "$first" = "$want_a" ] && [ "${change%% *}" = yes ]; then
    status="RUN"
  elif [ "$first" = "$want_a" ]; then
    status="FIRST-ONLY"
  else
    status="NOT-SEEN"
  fi
  printf '| %s | %s | %s | %s | %s | %s |\n' "$platform" "$setting" "$how" "$first${first_ms:+ ($first_ms ms)}" "$change" "$status" >>"$rows"
}

echo "== system-appearance probe on $platform =="
echo "  probe: $bin"
[ "$platform" = linux ] && linux_up
run_setting scheme Dark Light
run_setting contrast NoPreference More

table="$out/table.md"
{
  echo "### System appearance probe: $platform"
  echo
  echo "| platform | setting | set by | first value | change heard while running | status |"
  echo "|---|---|---|---|---|---|"
  cat "$rows"
  echo
  echo "Only a RUN cell is promised. The probe: $(basename "$bin") (mundy's \`stream\`, in an iced window), on $(uname -sr)."
} >"$table"
echo
cat "$table"
if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
  cat "$table" >>"$GITHUB_STEP_SUMMARY"
fi
