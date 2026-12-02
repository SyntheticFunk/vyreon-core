#!/usr/bin/env bash
# Install the droplet's disk and capture alert (core C-194, fix list X54), run as root from a copy of this directory. The
# owner's step: it adds a timer to the droplet. Its notices are not muted (no VYREON_NOTIFY_DRY drop-in, unlike the
# capture's and the archive's since 2026-11-17): it is the alert C-182 asked for. Settings: /etc/vyreon.env, and an
# optional /etc/vyreon-health-alert.env (health-alert.sh's header).
set -euo pipefail
D=$(cd "$(dirname "$0")" && pwd)
install -m 755 "$D/health-alert.sh" /opt/vyreon/bin/
install -m 644 "$D"/systemd/vyreon-health-alert.{service,timer} /etc/systemd/system/
systemctl daemon-reload
systemctl enable --now vyreon-health-alert.timer
