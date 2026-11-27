#!/bin/bash
set -euo pipefail

: "${BACKUP_FOLDER_PATH:=./backup}"

if ! [[ "${ZSTD_COMPRESSION_LEVEL:-}" =~ ^[0-9]+$ ]] || ((ZSTD_COMPRESSION_LEVEL < 1 || ZSTD_COMPRESSION_LEVEL > 22)); then
    ZSTD_COMPRESSION_LEVEL=19
fi

check_var() {
  local var_name="$1"

  if [ -z "${!var_name:-}" ]; then
    echo "\$$var_name is either unset or empty."
    exit 1
  fi
}

check_var "GPG_RECIPIENT"
check_var "DATE"

out="./$DATE.tar.zst.gpg"
trap 'rm -f "$out.part"' EXIT

# Stream tar -> zstd -> gpg so no unencrypted copy of the data touches the disk.
# Members are stored under "backup/" whatever the folder is called (S: leave symlink targets alone).
tar -cf - -C "$BACKUP_FOLDER_PATH" --transform 's,^\.,backup,S' . |
  zstd -q "-$ZSTD_COMPRESSION_LEVEL" -c |
  gpg --batch --yes --always-trust --encrypt --recipient "$GPG_RECIPIENT" --output "$out.part"

mv "$out.part" "$out"
