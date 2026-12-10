#!/usr/bin/env bash
# Install PNG-NES into the user's XDG application menu (fuzzel, rofi, etc.).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APPIMAGE="$(find "$ROOT/src-tauri/target/release/bundle/appimage" -maxdepth 1 -name '*.AppImage' -printf '%T@ %p\n' | sort -nr | head -1 | cut -d' ' -f2-)"
if [[ -z "${APPIMAGE}" || ! -f "${APPIMAGE}" ]]; then
  echo "AppImage not found. Run: pnpm tauri build" >&2
  exit 1
fi

BIN_DIR="${HOME}/.local/bin"
APP_DIR="${HOME}/.local/opt/png-nes"
APPS_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
ICONS_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor"
LAUNCHER="${BIN_DIR}/png-nes"

mkdir -p "$BIN_DIR" "$APP_DIR" "$APPS_DIR" "$ICONS_DIR"

install -m 0755 "$APPIMAGE" "$APP_DIR/PNG-NES.AppImage"
ln -sfn "$APP_DIR/PNG-NES.AppImage" "$LAUNCHER"

for size in 32 128 256 512; do
  src="$ROOT/src-tauri/icons/${size}x${size}.png"
  [[ -f "$src" ]] || continue
  install -Dm644 "$src" "$ICONS_DIR/${size}x${size}/apps/png-nes.png"
done

cat > "$APPS_DIR/png-nes.desktop" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=PNG-NES
Name[ru]=PNG-NES
GenericName=PNGtuber overlay
GenericName[ru]=PNGtuber-оверлей
Comment=PNGtuber and stream overlay for OBS: character, chat, scenes
Comment[ru]=PNGtuber и стрим-оверлей для OBS: персонаж, чат, сцены
Exec=${LAUNCHER}
TryExec=${LAUNCHER}
Icon=png-nes
Terminal=false
Categories=AudioVideo;Audio;
Keywords=pngtuber;vtuber;avatar;obs;stream;overlay;twitch;микрофон;
StartupNotify=false
StartupWMClass=png-nes
Actions=Settings;Toggle;

[Desktop Action Settings]
Name=Настройки
Name[ru]=Настройки
Exec=${LAUNCHER} settings

[Desktop Action Toggle]
Name=Show/Hide panel
Name[ru]=Показать/скрыть панель
Exec=${LAUNCHER} toggle
EOF
chmod 0644 "$APPS_DIR/png-nes.desktop"

desktop-file-validate "$APPS_DIR/png-nes.desktop" || true
update-desktop-database "$APPS_DIR" >/dev/null 2>&1 || true
gtk-update-icon-cache -f -t "$ICONS_DIR" >/dev/null 2>&1 || true

echo "Installed:"
echo "  launcher: $LAUNCHER -> $APP_DIR/PNG-NES.AppImage"
echo "  desktop:  $APPS_DIR/png-nes.desktop"
echo "  icon:     $ICONS_DIR/256x256/apps/png-nes.png"
