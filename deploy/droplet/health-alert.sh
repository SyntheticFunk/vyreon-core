#!/usr/bin/env bash
# The droplet's disk and capture alert (fix list X54, core C-194; C-182: on 2026-12-02 at 01:12 UTC the root disk filled from
# the fix-pass builds and the 02:00 UTC continuity capture failed every daily re-capture `transport:Capacity`; only the
# coordinator, looking, saw it). Every run, on change only:
#   - a filesystem of the capture (the root disk, VYREON_HOME's, the volume) above VYREON_HEALTH_DISK_PCT used (80: the
#     engine's transport refuses a write unless the disk keeps max(5 GiB, a fifth) free, `transport.rs` `disk_admit`, so
#     at 80% the next capture fails) is said once, and said again once when it is back under;
#   - a capture log line `transport:Capacity` not said before is said, counted, with the first of them.
# Problems go to the alert channel (`vyreon-notify send --alert`), the recovery to the info channel. It reads; it never
# deletes, frees or restarts anything (what to free is the owner's call: builds live under /root/build).
#
# Settings: /etc/vyreon.env (VYREON_HOME, the notify settings) and, optional, /etc/vyreon-health-alert.env:
#   VYREON_HEALTH_DISK_PCT (80), VYREON_HEALTH_PATHS (space separated; default "/ $VYREON_HOME /mnt/vyreon_engine_v1"),
#   VYREON_CAPTURE_LOGS (/mnt/vyreon_engine_v1/logs/capture), VYREON_HEALTH_STATE (/var/lib/vyreon-health-alert),
#   VYREON_NOTIFY (/opt/vyreon/bin/vyreon-notify). VYREON_NOTIFY_DRY=FILE writes the notices to FILE instead (the
#   notifier's own setting), as the check on a real day does.
set -uo pipefail
for f in /etc/vyreon.env /etc/vyreon-health-alert.env; do
  if [ -r "$f" ]; then set -a; . "$f"; set +a; fi
done
PCT=${VYREON_HEALTH_DISK_PCT:-80}
PATHS=${VYREON_HEALTH_PATHS:-"/ ${VYREON_HOME:-} /mnt/vyreon_engine_v1"}
LOGS=${VYREON_CAPTURE_LOGS:-/mnt/vyreon_engine_v1/logs/capture}
STATE=${VYREON_HEALTH_STATE:-/var/lib/vyreon-health-alert}
NOTIFY=${VYREON_NOTIFY:-/opt/vyreon/bin/vyreon-notify}
mkdir -p "$STATE"

say() { # say --alert|--info TEXT
  printf '%s\n' "$2" | "$NOTIFY" send "$1" - || echo "health-alert: the notice was not sent: $2" >&2
}

# Disks: one state file per filesystem (named by its mount point), holding "above" while it is.
declare -A seen=()
for p in $PATHS; do
  [ -e "$p" ] || continue
  read -r used mount < <(df -P "$p" | awk 'NR == 2 { sub("%", "", $5); print $5, $6 }')
  [ -n "${mount:-}" ] && [ -z "${seen[$mount]:-}" ] || continue
  seen[$mount]=1
  flag="$STATE/disk$(printf '%s' "$mount" | tr '/' '_')"
  free=$(df -hP "$mount" | awk 'NR == 2 { print $4 }')
  if [ "$used" -gt "$PCT" ]; then
    if [ ! -f "$flag" ]; then
      say --alert "Droplet disk $mount is ${used}% full (${free} free), above ${PCT}%: the daily capture refuses to write once less than a fifth is free, so its next run fails. Free space on the droplet (builds are under /root/build)."
      echo above > "$flag"
    fi
  elif [ -f "$flag" ]; then
    say --info "Droplet disk $mount is back to ${used}% (${free} free), under ${PCT}%."
    rm -f "$flag"
  fi
done

# Capture `Capacity` failures: each log file's lines already read are kept by count (a log is appended, one per UTC day).
for log in "$LOGS/$(date -u -d yesterday +%F).log" "$LOGS/$(date -u +%F).log"; do
  [ -f "$log" ] || continue
  mark="$STATE/lines-$(basename "$log")"
  done_n=$(cat "$mark" 2>/dev/null || echo 0)
  total=$(wc -l < "$log")
  [ "$total" -lt "$done_n" ] && done_n=0
  new=$(tail -n +"$((done_n + 1))" "$log" | head -n "$((total - done_n))" | grep -F 'transport:Capacity' || true)
  if [ -n "$new" ]; then
    n=$(printf '%s\n' "$new" | wc -l)
    first=$(printf '%s\n' "$new" | head -n 1 | sed -E 's/^ +//' | cut -c1-160)
    used=$(df -P / | awk 'NR == 2 { print $5 }')
    say --alert "Droplet daily capture: ${n} capture(s) failed for lack of disk space (transport:Capacity) in $(basename "$log"), root disk now ${used} used. First: ${first}. The next capture run retries them once space is freed."
  fi
  echo "$total" > "$mark"
done
# the counts of logs older than yesterday are not needed again
find "$STATE" -maxdepth 1 -name 'lines-*.log' -mtime +3 -delete
exit 0
