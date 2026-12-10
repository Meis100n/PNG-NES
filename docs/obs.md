# OBS

## Linux (Wayland / niri)

1. Убедись, что запущен `xdg-desktop-portal` и бэкенд `xdg-desktop-portal-gnome`.
2. В PNG-NES выбери режим **Хромакей**, цвет `#00FF00`.
3. В OBS: **Источники → + → Захват окна (PipeWire)** → окно `PNG-NES`.
4. Фильтр **Хромакей**:
   - Key Color: `#00FF00`
   - Similarity: ~400
   - Smoothness: ~80
   - Spill Reduction: ~100
5. Если захват окна не появляется, проверь:

```bash
systemctl --user status xdg-desktop-portal
systemctl --user status xdg-desktop-portal-gnome
```

niri не поддерживает always-on-top и click-through; это ожидаемо. Окно персонажа живёт отдельно, а OBS композитит его в сцену.

## Windows

1. В PNG-NES выбери **Хромакей** или **Прозрачный**.
2. OBS: **Window Capture** → `PNG-NES`.
3. Для прозрачного окна включи **Allow Transparency** в свойствах источника.
4. Если используется хромакей — добавь фильтр **Chroma Key**.

## Виртуальная камера

PNG-NES не отдаёт виртуальную камеру напрямую. Используй OBS Virtual Camera: собери сцену с персонажем и запусти **Start Virtual Camera**.

## Частые проблемы

| Симптом | Решение |
|---|---|
| Окно чёрное вместо прозрачного | Композитор не поддерживает альфу; переключись на хромакей. |
| Хромакей выедает светлые участки | Уменьши Similarity, увеличь Spill Reduction. |
| Персонаж дёргается при смене кадров | Кадры не выровнены; пересобери пак через `tools/slice_sheet.py`. |
| Нет звука в индикаторе | Выбери другое устройство ввода; проверь `pactl list short sources`. |
| Хоткеи не работают | Wayland; используй CLI-команды и привязки niri. |
