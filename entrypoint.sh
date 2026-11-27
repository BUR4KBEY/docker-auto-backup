#!/bin/bash
set -euo pipefail
shopt -s nullglob

# cron jobs read the environment from here; it holds credentials, so only root may read it.
printenv > /etc/environment
chmod 600 /etc/environment

: "${CRON_SYNTAX:=0 4 * * *}"

# flock skips a run while the previous one is still going.
RUN_SCRIPT="cd /app && flock -n /app/backup.lock ./docker-auto-backup >> /app/cron.log 2>&1"

# Import GPG public keys from /gpg folder
for pubkey_file in /gpg/*.gpg; do
  gpg --import "$pubkey_file" || echo "failed to import \"$pubkey_file\""
done

# Ensure that the cron.log file exists
touch /app/cron.log

# Schedule the job
echo "$CRON_SYNTAX $RUN_SCRIPT" | crontab -

# Start cron daemon
cron

if [ "${RUN_AT_STARTUP:-}" = "true" ]; then
  eval "$RUN_SCRIPT" || true
fi

# Keep the container running
exec tail -f /app/cron.log
