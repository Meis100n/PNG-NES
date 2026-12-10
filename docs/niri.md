# niri

PNG-NES работает на niri как обычное Wayland-приложение. Пара особенностей:

- глобальные хоткеи могут не работать — используй CLI-команды;
- окно панели по умолчанию тайлится; можно сделать его плавающим правилом;
- отдельного окна персонажа больше нет — персонаж рендерится в OBS Browser Source.

## Правило окна

```kdl
// Панель управления — плавающее окно 1280×860
window-rule {
    match app-id="png-nes" title="PNG-NES — Overlay"
    open-floating true
    default-column-width { fixed 1280; }
}
```

Проверить конфиг:

```bash
niri validate
```

## Хоткеи через CLI

```kdl
binds {
    Mod+Alt+H { spawn "png-nes" "toggle"; }
    Mod+Alt+M { spawn "png-nes" "mic"; }
    Mod+Alt+C { spawn "png-nes" "character" "next"; }
    Mod+Alt+E { spawn "png-nes" "emotion" "next"; }
    Mod+Alt+R { spawn "png-nes" "reload"; }
}
```

Если `png-nes` не в `PATH`, укажи полный путь к AppImage или бинарнику.

## OBS

OBS подключает оверлей как **Browser Source**:

1. Запусти PNG-NES.
2. Открой вкладку **OBS** и скопируй URL сцены.
3. В OBS добавь источник **Браузер**, ширина `1920`, высота `1080`, прозрачный фон.

Если источник пустой на Wayland/AMD, выключи `BrowserHWAccel` в `~/.config/obs-studio/global.ini`. Подробнее: [obs.md](obs.md).

## Позиция окна

Панель — обычное окно приложения. Композитор сам решает, где её разместить; отдельная позиция персонажа больше не сохраняется, потому что персонаж живёт в оверлее.
