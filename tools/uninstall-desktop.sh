#!/usr/bin/env bash
# Remove the user-level PNG-NES application entry.
set -euo pipefail

APPS_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
ICONS_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor"

rm -f "$APPS_DIR/png-nes.desktop"
rm -f "$HOME/.local/bin/png-nes"
rm -rf "$HOME/.local/opt/png-nes"
for size in 32 128 256 512; do
  rm -f "$ICONS_DIR/${size}x${size}/apps/png-nes.png"
done

update-desktop-database "$APPS_DIR" >/dev/null 2>&1 || true
gtk-update-icon-cache -f -t "$ICONS_DIR" >/dev/null 2>&1 || true
echo "Removed PNG-NES from the application menu."
