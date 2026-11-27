#!/bin/bash
set -euo pipefail

if [[ "${1:-}" != *.tar.zst.gpg ]]; then
    echo "Invalid file format. Expected .tar.zst.gpg extension."
    exit 1
fi

# Stream gpg -> zstd -> tar so no decrypted intermediate files are left behind.
gpg --decrypt "$1" | zstd -dc | tar -xf -
