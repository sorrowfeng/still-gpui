#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -f "$HOME/.cargo/env" ]; then source "$HOME/.cargo/env"; fi

# The in-process driver is compiled only into debug builds and only runs when
# GPUI_KIT_DRIVER is set. It sends input to this app's own window without
# taking the pointer or foreground from another application.
cargo build --features driver --quiet
replies="$(mktemp)"
trap 'rm -f "$replies"' EXIT
GPUI_KIT_DRIVER=stdin GPUI_KIT_DRIVER_SIZE=1320x880 ./target/debug/still-gpui \
  < scripts/capture.driver > "$replies"

if grep -q '"ok":false' "$replies"; then
  echo "A driver command failed:" >&2
  cat "$replies" >&2
  exit 1
fi
echo "Saved ten screenshots to ./screenshots (click/Enter flow completed)."
