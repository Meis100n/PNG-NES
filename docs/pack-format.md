# Формат пака

Пак — папка с `meta.json` и PNG-файлами. В репозиторий пак не входит; добавь свой. Паки ищутся в:

1. `app_data/packs` (пользовательские),
2. `resources/packs` (встроенные в сборку),
3. `packs/` рядом с репозиторием (dev),
4. `packs/` в текущем каталоге.

## meta.json

```json
{
  "format": 1,
  "id": "my-character",
  "name": "My Character",
  "canvas": {
    "width": 512,
    "height": 512,
    "fit": "contain",
    "anchor": "bottom-center"
  },
  "defaultEmotion": "neutral",
  "emotions": {
    "neutral": {
      "name": { "ru": "Нейтральный", "en": "Neutral" },
      "idle": "neutral_idle.png",
      "talk": "neutral_talk.png"
    },
    "happy": {
      "name": { "ru": "Радостный", "en": "Happy" },
      "idle": "happy_idle.png",
      "talk": "happy_talk.png"
    }
  },
  "shout": {
    "enabled": true,
    "emotion": "surprised",
    "holdMs": 300
  }
}
```

| Поле | Обязательно | Описание |
|---|---|---|
| `format` | нет | Версия формата, сейчас `1`. |
| `id` | нет | Идентификатор пака. По умолчанию — имя папки. |
| `name` | да | Отображаемое имя. |
| `canvas` | нет | Размер холста и правило вписывания. |
| `defaultEmotion` | нет | Стартовая эмоция; иначе `neutral` или первая. |
| `emotions` | да | Словарь эмоций. Ключ — идентификатор. |
| `shout` | нет | Эмоция, которая включается на крик. |

### canvas

- `width` / `height` — логический холст (не влияет на размер зоны, но полезен редакторам).
- `fit` — `contain` (вписать целиком) или `cover`.
- `anchor` — `bottom-center`, `center`, `top-center`.

### emotions

У каждой эмоции обязательны `idle` и `talk`. `name` — строка или объект `{ "ru": "...", "en": "..." }`. Путь к файлу — относительно папки пака; выход за пределы папки запрещён.

Опционально можно добавить `blink` (массив кадров) — схема зарезервирована, но в v1 моргание не используется.

### shout

```json
"shout": { "enabled": true, "emotion": "surprised", "holdMs": 300 }
```

Если уровень выше `threshold + shoutOffset`, приложение временно показывает `emotion.talk` указанной эмоции, затем возвращается к выбранной вручную.

## Требования к PNG

- Настоящий альфа-канал (не запечённая шахматка).
- Все кадры одного размера и с одинаковым выравниванием.
- Без подписей и рамок.
- Рекомендуется экспортировать в исходном разрешении, без апскейла.

## Нарезка листа

```bash
python3 tools/slice_sheet.py <sheet.png> <out_dir> \
  --cols 3 --rows 2 --name "My Character" \
  --layout neutral_idle,neutral_talk,happy_idle,happy_talk,surprised_idle,surprised_talk
```

Скрипт:

1. режет лист по сетке;
2. обрезает каждый кадр по альфа-границам;
3. выравнивает кадры по первой эмоции (поиск сдвига по IoU альфа-масок);
4. сохраняет все кадры в одном размере;
5. пишет `meta.json`.

Если кадры уже отдельные — просто положи их в папку и опиши в `meta.json`.
