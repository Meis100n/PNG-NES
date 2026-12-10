# PNG-NES

[![Release](https://img.shields.io/github/v/release/Meis100n/PNG-NES?label=release)](https://github.com/Meis100n/PNG-NES/releases/latest)
[![CI](https://github.com/Meis100n/PNG-NES/actions/workflows/ci.yml/badge.svg)](https://github.com/Meis100n/PNG-NES/actions/workflows/ci.yml)

## Скачать

- [Последний релиз](https://github.com/Meis100n/PNG-NES/releases/latest)
- Linux: AppImage или `.deb`
- Windows: сборка через GitHub Actions, готовый `.exe` пока не приложен

PNGtuber-оверлей для Linux и Windows: PNG-персонаж меняет кадры по громкости микрофона, дышит и управляется из трея, горячими клавишами или CLI.

Сделано на **Tauri 2 + Rust** (аудио и состояние) и **React + TypeScript** (рендер и настройки).

Пак персонажа в комплект не входит — используется свой PNG-пак.

## Возможности

- Смена `idle` / `talk` по уровню микрофона: порог, гистерезис 3 дБ, удержание рта.
- Авто-калибровка порога под шум комнаты.
- Эмоции (`neutral`, `happy`, `surprised`, ...) вручную из трея, хоткеем или CLI.
- Реакция на крик: временно включает выбранную эмоцию (`surprised`).
- Несколько паков персонажей, профили настроек, экспорт/импорт JSON.
- Окно без рамки: прозрачность, хромакей или сплошной фон; масштаб, перетаскивание, запоминание позиции.
- Анимация дыхания, настраиваемый период.
- Системный трей и глобальные хоткеи.
- CLI-команды для niri/Wayland, где глобальные хоткеи недоступны.
- RU / EN интерфейс.

## Быстрый старт (Linux)

Зависимости (Arch/FurrOS):

```bash
sudo pacman -S --needed webkit2gtk-4.1 libayatana-appindicator librsvg openssl alsa-lib patchelf
```

Rust и Node:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
# Node 20+ и pnpm
pnpm install
```

Запуск в dev-режиме:

```bash
pnpm tauri dev
```

Сборка:

```bash
pnpm tauri build
# артефакты: src-tauri/target/release/bundle/{appimage,deb}
```

Если AppImage не запускается из-за FUSE:

```bash
./PNG-NES_*.AppImage --appimage-extract-and-run
```

## Интеграция с fuzzel / меню приложений

```bash
./tools/install-desktop.sh
```

Скрипт кладёт AppImage в `~/.local/opt/png-nes/`, создаёт `~/.local/bin/png-nes`,
.desktop-файл и иконки. После этого в fuzzel приложение ищется по `PNG-NES`.
Удалить: `./tools/uninstall-desktop.sh`.

## OBS

1. Запусти PNG-NES, в настройках выбери режим **Хромакей** (по умолчанию на Linux).
2. В OBS добавь источник **Захват окна** и выбери окно `PNG-NES`.
3. Добавь фильтр **Хромакей**, цвет `#00FF00`, similarity ~400.
4. Настрой порог микрофона во вкладке **Аудио**.

Подробнее: [docs/obs.md](docs/obs.md).

## Пак персонажа

Пак в репозиторий не входит — добавь свой. Папка пака кладётся в:

- Linux: `~/.local/share/dev.shorkey.pngnes/packs/`
- Windows: `%APPDATA%\dev.shorkey.pngnes\packs\`
- Dev: `packs/` рядом с репозиторием

После добавления нажми «Проверить паки» во вкладке «Персонаж».

```
packs/my-character/
  meta.json
  neutral_idle.png
  neutral_talk.png
  happy_idle.png
  happy_talk.png
  surprised_idle.png
  surprised_talk.png
```

`meta.json`:

```json
{
  "format": 1,
  "id": "my-character",
  "name": "My Character",
  "canvas": { "width": 512, "height": 512, "fit": "contain", "anchor": "bottom-center" },
  "defaultEmotion": "neutral",
  "emotions": {
    "neutral": {
      "name": { "ru": "Нейтральный", "en": "Neutral" },
      "idle": "neutral_idle.png",
      "talk": "neutral_talk.png"
    }
  },
  "shout": { "enabled": true, "emotion": "surprised", "holdMs": 300 }
}
```

Требования к PNG: альфа-канал, одинаковый размер и выравнивание для всех кадров. Полное описание — [docs/pack-format.md](docs/pack-format.md).

Нарезка исходного листа 3×2:

```bash
python3 tools/slice_sheet.py sheet.webp packs/my-character \
  --cols 3 --rows 2 --name "My Character" \
  --layout neutral_idle,neutral_talk,happy_idle,happy_talk,surprised_idle,surprised_talk
```

Скрипт выравнивает кадры по альфа-маске, чтобы персонаж не прыгал при смене `idle`/`talk`.

## Хоткеи по умолчанию

| Действие | Клавиши |
|---|---|
| Показать/скрыть окно | `Ctrl+Alt+H` |
| Микрофон вкл/выкл | `Ctrl+Alt+M` |
| Следующий персонаж | `Ctrl+Alt+C` |
| Хромакей вкл/выкл | `Ctrl+Alt+K` |
| Следующая эмоция | `Ctrl+Alt+E` |
| Перезагрузить пак | `Ctrl+Alt+R` |

На Wayland глобальные хоткеи могут не работать. Используй CLI (подробности — [docs/niri.md](docs/niri.md)):

```bash
png-nes toggle
png-nes show
png-nes hide
png-nes mic            # переключить
png-nes mic on|off
png-nes threshold -30  # порог в dBFS
png-nes calibrate      # 3 секунды тишины
png-nes chromakey
png-nes emotion happy
png-nes emotion next
png-nes character next
png-nes reload
png-nes settings
```

Пример для niri:

```kdl
binds {
    Mod+Alt+H { spawn "png-nes" "toggle"; }
    Mod+Alt+M { spawn "png-nes" "mic"; }
    Mod+Alt+E { spawn "png-nes" "emotion" "next"; }
}
```

## Графика интерфейса CSS / SVG

В шапке настроек есть переключатель **CSS / SVG**. SVG-режим рисует панели и кнопки
векторными SVG-ассетами; текст, поля и таблицы остаются HTML. Персонаж PNG-NES
остаётся PNG.

## Управление окном

- Перетаскивание — за любую точку окна.
- Правый клик или двойной клик по персонажу — открыть настройки.
- Скрыть/показать — трей, хоткей или `png-nes toggle`.
- На Linux always-on-top и click-through зависят от композитора.

## Где лежат настройки

- Linux: `~/.config/dev.shorkey.pngnes/config.json`
- Windows: `%APPDATA%\dev.shorkey.pngnes\config.json`
- Профили: `.../profiles/*.json`
- Пользовательские паки (Linux): `~/.local/share/dev.shorkey.pngnes/packs/`
- Пользовательские паки (Windows): `%APPDATA%\dev.shorkey.pngnes\packs\`

## Windows

Архитектура кросс-платформенная, но релизная сборка Windows пока не проверялась. CI-workflow `.github/workflows/release.yml` собирает NSIS-инсталлятор на `windows-latest`; неподписанный `.exe` будет ругаться SmartScreen. Для ручной сборки:

```powershell
pnpm install
pnpm tauri build --bundles nsis
```

## Структура

```
src/                  React: оверлей, настройки, i18n
src-tauri/src/
  audio.rs            cpal, RMS, устройства
  engine.rs           пороги, гистерезис, удержание, shout
  pack/               загрузка meta.json и спрайтов
  config.rs           настройки и профили
  tray.rs             трей и меню
  shortcuts.rs        глобальные хоткеи
  actions.rs          общие действия (трей, хоткей, CLI)
  commands.rs         tauri-команды
packs/                паки персонажей (добавь свой)
tools/slice_sheet.py  нарезка листа
docs/                 формат пака, OBS, niri
```
