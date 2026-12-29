# Spinfetch

Системная сводка для Linux, BSD и Windows на Rust. Значок отрисовывается на CPU методом
трассировки лучей по полю расстояний. Цветной режим использует True Color
и символы Unicode. Частота анимации до 25 кадров в секунду, статистика
обновляется раз в секунду. Загрузка CPU появляется после первого замера
за секундный интервал.

## Установка из исходников

Распакуйте архив или клонируйте репозиторий. Откройте каталог проекта.
Нужны Rust и Cargo версии 1.70 или новее, системный компоновщик и доступ к
crates.io при первой сборке. Установщики сохраняют существующий конфиг.

### Linux и BSD

```sh
sh install.sh
~/.local/bin/spinfetch --model gentoo --theme auto
```

Скрипт рассчитан на Linux, FreeBSD, OpenBSD, NetBSD и DragonFly BSD.
По умолчанию используется `~/.local/bin`. Добавьте каталог в PATH или
выберите другой префикс через `PREFIX=/путь sh install.sh`. Для установки
в домашний каталог права администратора не нужны.

В архиве лежит `Cargo.lock` формата v3. Если файла нет или он устарел,
`install.sh` разрешает Cargo создать или обновить его. Для этого нужна
запись в каталог проекта. Для строгой проверки зависимостей используйте
`cargo build --release --locked`.

### Windows 10 и 11

Понадобятся Visual Studio Build Tools с компонентами C++ и Windows SDK.
В PowerShell из каталога проекта выполните

```powershell
.\install.ps1
spinfetch --model windows7 --theme auto
```

Скрипт добавляет `%LOCALAPPDATA%\Spinfetch\bin` в пользовательский PATH.
Параметр `-NoPath` отключает это действие. Для анимации рекомендуется
Windows Terminal. Без поддержки управляющих последовательностей выводится один кадр.

Логотипы `windows7`, `windows8`, `windows8.1`, `windows10` и `windows11`
работают на всех платформах. Для четырёхцветного флага Windows 7 выберите
`--theme auto`. Поддержка запуска на Windows 7 и 8.x не заявлена.


## Запуск

```sh
spinfetch
spinfetch --color --live
spinfetch --model ring --theme sunset --seconds 12
spinfetch --static
spinfetch --help
```

## Настройки

В Windows конфиг лежит в `%APPDATA%\spinfetch\config.toml`. В Linux и BSD Spinfetch читает `~/.config/spinfetch/config.toml` при запуске. Если задан абсолютный XDG_CONFIG_HOME, файл ищется в его подпапке spinfetch. Образец лежит в корне проекта.

```toml
# Длительность в секундах. 0 = бесконечно, 10 = десять секунд.
time = 0

# auto выбирает логотип системы. Список моделей — spinfetch --list-models.
model = "auto"

# Для своей картинки выбери img и укажи путь в image.
typelogo = "model"
# image = "~/Pictures/photo.jpg"

# orbit, spin, flip, swing
animation = "orbit"

# Скорость вращения от 0.25 до 5.0
speed = 1.0

# auto подбирает цвета к модели. Другие варианты — ice, sunset, mint, violet.
theme = "auto"

# true включает цвет в терминале, false выключает.
# Закомментируй строку, чтобы учитывать переменную NO_COLOR.
color = true
```

После правок перезапусти spinfetch. Аргументы командной строки действуют на один запуск и имеют приоритет над файлом. При перенаправлении вывода программа печатает один кадр. Для выхода нажми Q, Й, Esc или Enter.

## Сборка и проверка

```sh
cargo build --release --locked
cargo test --locked
./target/release/spinfetch --live
```

В Linux данные берутся из /proc, /sys, /etc/os-release и переменных окружения.
Если название GPU недоступно, может отображаться код устройства PCI.

## Логотипы

Для вращающегося значка с котом запусти `spinfetch --model serost --animation flip --color`.
Чтобы сохранить выбор, укажи `model = "serost"` в конфиге. Фотография встроена
в программу как текстура 48 × 50 RGB. Автоопределение её не выбирает.

По умолчанию `model = "auto"` выбирает логотип при запуске. Команда
`spinfetch --show-model` показывает результат. Чтобы проверить автоопределение
при заданной вручную модели, запустите `spinfetch --model auto --show-model`.

На Bedrock Linux Spinfetch сначала проверяет `/bedrock/strata/bedrock/etc/os-release`,
чтобы выбрать логотип Bedrock даже при запуске из другого слоя системы.
Если файл отсутствует или пуст, Spinfetch читает `/etc/os-release` или `/usr/lib/os-release`.
Сначала проверяет `ID`, `NAME` и `PRETTY_NAME`. Если точного совпадения нет,
ищет самый длинный общий фрагмент названия без учёта регистра, разделителей
и слова Linux. При равенстве учитывает число совпадающих символов по порядку.
Если совпало меньше трёх символов подряд, предпочтение получает знакомая
система из `ID_LIKE`. Если совпадений совсем нет, используется `snow`.
В BSD и Windows выбор зависит от названия системы.

Чтобы включить автоопределение после обновления, замените в старом конфиге
строку `model = "..."` на `model = "auto"`. Флаг `--model` имеет приоритет.

Для Bedrock Linux запустите `spinfetch --model bedrock --theme auto`.
Также доступны `adelie`, `chimera`, `dahliaos`, `venom`, `biglinux`, `crystal`,
`locos`, `lxle` и `xerolinux`.

Запуск с логотипом Arch Linux — `spinfetch --color --model arch`.
Палитра auto подбирает цвета к модели. Все контуры стилизованы для
терминала и вычисляются локально, подключение к сети не требуется.

Команда `spinfetch --list-models` выводит все имена для `--model` и поля
`model` в конфиге. Чтобы увидеть цвета выбранной системы, укажи `--theme auto`.

```sh
spinfetch --model cachyos --theme auto
spinfetch --model gentoo --theme auto
spinfetch --model freebsd --theme auto
spinfetch --model openbsd --theme auto
spinfetch --model netbsd --theme auto
```

Выбор модели не влияет на сбор статистики. BSD использует sysctl, vmstat и df. В Windows используются Win32 и PowerShell с CIM. Недоступные показатели могут быть пропущены.

### Редкие дистрибутивы

```sh
spinfetch --model peppermint --theme auto
spinfetch --model tinfoilhat --theme auto
spinfetch --model sourcemage --theme auto
spinfetch --model lfs --theme auto
```

Также можно выбрать `absolute`, `academix`, `antix`, `archbang`, `archman`,
`aryalinux`, `backbox`, `blackarch`, `bodhi`, `bunsenlabs`, `calculate`,
`condres`, `kaos`, `korora`, `linuxlite`, `netrunner`, `pisilinux`, `pureos`,
`rosa` и `salentos`.

### Обновление контуров

Все 77 полей расстояний собраны в `assets/icons.pack`. Spinfetch распаковывает
выбранный контур при первом обращении. Для обычной установки достаточно
готового файла из репозитория.

Для повторной генерации нужны JetBrainsMono Nerd Font 3.5.0 с символами
[Font Logos](https://github.com/Lukas-W/font-logos), FreeType с заголовками,
pkg-config, Fontconfig, Python 3, rsvg-convert и ImageMagick 7. Выполни
из корня проекта

```sh
mkdir -p target/fields
cc -O3 tools/icons.c $(pkg-config --cflags --libs freetype2) -lm -o target/icons
grep -oE 'linux-[a-z_]+' src/logos.rs | target/icons "$(fc-match -f '%{file}' 'JetBrainsMono Nerd Font')"
python3 tools/rare.py
python3 tools/pack.py
```

### Своя картинка

Для загрузки файлов нужен ImageMagick 7 (`magick`) или ImageMagick 6
(`convert` в Linux и BSD). Встроенный `--model serost` работает и без него.

```sh
spinfetch --typelogo img --image "~/Pictures/photo.jpg" --animation flip --color
spinfetch --image "./my logo.png" --animation orbit
```

В конфиге поменяй `typelogo` и укажи `image` по одному разу.

```toml
typelogo = "img"
image = "~/Pictures/photo.jpg"
```

Путь с `~/` отсчитывается от домашнего каталога. Относительные пути в конфиге
считаются от каталога конфига, в командной строке — от текущего каталога.
Для Windows можно использовать `image = 'C:\Pictures\photo.jpg'`.
При старте Spinfetch читает первый кадр и вписывает его в 50×50 пикселей
с сохранением пропорций. Прозрачные области получают тёмный фон.
Чтобы вернуться к штатным логотипам, выбери `typelogo = "model"`.
Команда `spinfetch --model auto` переключит режим на один запуск.
