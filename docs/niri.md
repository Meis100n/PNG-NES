# niri

PNG-NES работает на niri как обычное Wayland-приложение. Пара особенностей:

- always-on-top и click-through композитор не поддерживает — это ожидаемо;
- глобальные хоткеи могут не работать, используй CLI-команды;
- окно настроек по умолчанию тайлится; можно сделать его плавающим правилом.

## Правила окон

```kdl
// Настройки — плавающее окно 980×720
window-rule {
    match app-id="png-nes" title="PNG-NES — Настройки"
    open-floating true
    default-column-width { fixed 980; }
}

// Персонаж — плавающее окно 512×512
window-rule {
    match app-id="png-nes" title="^PNG-NES$"
    open-floating true
    default-column-width { fixed 512; }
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
    Mod+Alt+K { spawn "png-nes" "chromakey"; }
    Mod+Alt+E { spawn "png-nes" "emotion" "next"; }
    Mod+Alt+R { spawn "png-nes" "reload"; }
}
```

Если `png-nes` не в `PATH`, укажи полный путь к AppImage или бинарнику.

## OBS

niri поддерживает screencast через xdg-desktop-portal. Для OBS:

```bash
systemctl --user start xdg-desktop-portal xdg-desktop-portal-gnome
```

Затем в OBS добавь **Window Capture (PipeWire)** и выбери окно `PNG-NES`. Хромакей надёжнее прозрачности.

## Позиция окна

На Wayland приложение не может читать глобальные координаты окна, поэтому позиция не сохраняется. Композитор сам решает, где разместить окно. На Windows и X11 позиция сохраняется.
