# Changelog

## 0.1.2 — 2026-12-06

Изменения относительно среза 0.1.1: подсказки, лента, действия Аме, звук концовок и обучающий день 1.

### Сохранения
- `EventManager.Load` больше не вызывает `FetchDayEvent`/ночное событие и заставку дня: загрузка дня 2 не переигрывает обучающий JINE, дня 3 — `Scenario_Yachin`.
- `Moved` не восстанавливается из сейва (в `SlotData` его нет): сохранение, сделанное во время JINE, не оставляет кнопки заблокированными.

### Загрузка и память
- Чёрный рабочий стол после boot/загрузки: LRU успевал выгрузить `FHDbg` и иконки ярлыков, а список сцены строился один раз — теперь текстуры списка догружаются перед отрисовкой.
- Текстуры: LRU + used set, лимит 192 шт/192 МБ; кеш MyPicture 623 МБ → 26 МБ.
- PCM-звук: старые BGM/SE выгружаются, TTL 35 с; audio 492 МБ → 31–42 МБ.
- Шрифты грузятся только для текущего языка, остальные — лениво.
- RSS 686 МБ → 275–337 МБ, пик 702 → 369 МБ.

### Окна и интерфейс
- «Завести новую учетку» (`tensei`): `Boot.press_new_account()` — новая игра поверх сохранения.
- `ActionStatus`/`ActionBlock`: `Yada`/`Invisible` гасят кнопки и показывают причину вместо молчания.
- Подсказка действия: хит по подписи/иконке `ActionButton`; `StatusTooltip2D` — префабная панель.
- Новое окно/`TimePassDialog` открывается поверх кликнутого; панель задач приоритетнее окон.
- Sleep: `SleepToTwilight`/`SleepToNight` скрыты по `DayPart`, `SleepToTomorrow` идёт через `TimePassDialog`.
- Курсор: «часики» только пока выполняется команда/эффекты, не весь ход.
- Таблетки: `badge` у подсказанных действий; служебный `Badge` списка скрыт.
- Вебкамера: непрерывный Cover при ресайзе (без скачка), drag не меняет масштаб.
- Перетаскивание окон ограничено видимой областью 1920×1080: вебкамеру (и любое окно) больше нельзя утащить за холст — чёрной полосы/потерянного окна нет.
- Настройки: громкость меняется сразу при перетаскивании ползунка (`ChangeVolume`/`ChangeSeVolume`), на SE играет `SE_per`; «Отмена»/крестик возвращают прежнюю громкость.
- `TaskManager`: у подписчиков работает `NewValue` — число считается (`DOText` 0.6 с), показывается балун `+N`; полосы графика у Follower по-прежнему не двигаются.
- `TaskManager`: русские темы (`Status_Stress40` и т.п.) ужимаются под ширину балуна, балун прижат к `Nakami`; окно нельзя сжать ниже 400×357, иначе подписи/балун режутся.
- `GoOut`: анимация `OdekakeAnimation` — земля/город/горы/столбы прокручиваются, поезд въезжает с 1.17 с, стоит и уезжает, кадры `000/001` меняются каждые 1/6 с; для `Train_Ginga` — `ge`-кадры и Y-кривые.
- Dinder: лайк вызывает `InternetDeai` (`Action_InternetDeai2`), поэтому подсказка `!` у «Интернет» гаснет; колода пересоздаётся после закрытия окна.
- `SetShortcutState(false)`: ярлыки стола гаснут до 0.2 и не кликаются, `LoginShortCut` остаётся активным — подписи `Войти`/`Стрим` больше не налезают друг на друга.
- `maximizeWindow2D`: 2D-окна (Poketter/JINE/…) разворачиваются из центра 1440×1030, заголовок и текст не уезжают за верхний край.

### Подсказки и туториал
- `Tooltip2D`/`PienTorial2D`: 9-slice `tooltip_balloon`, иконка Аме/ОС, шапка, перенос по префабной ширине, позиция `SetHomingPos` с прижатием к краям; обычные и туториальные подсказки.
- `NadeNade`: `Tooltip_nadenade` через `Constants.FAST`, на первом поглаживании `Tooltip_more`, на третьем `Hide()`; пузырь не перехватывает клик по голове.
- Обучение: `tutorial_first`, `tooltip_firstJine`, `tooltip_firstStamp`, `tooltip_day2`, `tutorial_night` показываются в моменты из сценариев.
- Один активный пузырь `TooltipManager`: `Show`/`ShowTutorial` заменяют друг друга, `StatusTooltip2D` не дублирует `Tooltip2D`.
- Открытие/поднятие окна (`NewWindow`/`Touched`) скрывает туториальную подсказку, как `TooltipManager.Hide`; подсказка, показанная в том же кадре, что и автоокна логина, не гаснет.
- День 1: `Scenario_loop1_day0_night`/`_AfterLogin`/`_AfterHaisin`/`Scenario_loop1_day1_day` держат `Moved` и ярлыки, как в источнике; выбор `Day1_JINE008_Option*` снимает блок и включает `RandomizeAmeAnimation`; событие ждёт стикер (`StartStamp`).

### Лента Poketter
- `PoketterCell2D.Show`: `scaleY 0→1` за `scrollMillisecond`, затем `alpha 0→1` за 1 с; `FavRtMove` считает Fav/RT за 1 с.
- `SpawnTweetAll`: очередь по одному с `Constants.FAST`, клик ускоряет, `SE_tweet_load`, спиннер `loading`; новые твиты сверху.
- `KusoRepView2D.Show`: рост 0.6 с и fade 0.3 с, ответы идут по очереди.

### Действия Аме
- `WatchSp` перед `Action_*` без `skipWatchSp` (Darkness, таблетки, Ichatuku), `CleanOnCommand` закрывает рабочие окна, `Result`/твиты/`TimePass` — после тела действия.
- 18+: `stream_ame_out_e`, `Yusayusa` (heart + 8×`SE_piyo`), `MadeLoveCounter`, твиты `Yaru_*` `times0..5`, `Ending_Lust` на 7-й раз.
- Поглаживание не сбивает действие: `nade` поверх `_currentAnim`, `fx_queue`/JINE/таймеры не трогаются.
- `NadeNade` (`PlayIchatuku*`): три поглаживания, `SE_nadenade_2`, статы/твит/время после третьего.

### Звук
- `EndingManager`: `StopAll()` → `SE_bluescreen` (не глушится в том же кадре), клик по синему экрану снова `StopAll`.
- Громкости групп из `Sound.mixer` (`Master`, `BGM_*`, `SE_*`, `BANK`), а не выдуманные 1.0/0.7/0.4.
- `PlayBgmByType(type)` без флага = без цикла (`Ending_Ginga/Ntr/Ideon_haishin`); looped SE не выгружаются по TTL; `StopByType` в концовках.
- `SE_endHaishin` только там, где `TenchanView.ShowEndView` реально показывается.
- Праздничный стрим: `startCast` после клика по рекламе банка больше не возвращает `BGM_mainloop_*` поверх уже включённого трека сценария; в логе один `stop bgm` и один трек (`BGM_event_emo`/`BGM_event_happy`/`BGM_InternetOverdose8bit`).

### Сборка
- Linux: `dist/needy` (15 МБ) и `dist/needy-one` (1.1 ГБ, один файл).
- Windows: `cargo-xwin` + `x86_64-pc-windows-msvc`, `needy.exe` + `assets` в zip (1.1 ГБ) и `needy-win64-one.exe` (1.2 ГБ, один файл).
- Тесты: 540 lib + 54 bin; one-file Linux и Windows проверены запуском (Windows — через wine).

## 0.1.1 — 2026-12-06

Изменения относительно предыдущего среза 0.1.0.

### Сохранения
- Автосейв создаёт `saves/`; раньше первый файл молча не писался.
- Загрузка слота не перезаписывает текущий день; следующий пишется отдельно.
- `Resume` и `LoadData` вызывают `CleanOnLoad`, открывают `Webcam`/`TaskManager` и ставят `ame_clip`, поэтому Аме появляется после загрузки.
- `last_saved_day` сбрасывается при новой игре, загрузке, reboot и LastEnd.

### Интерфейс
- Result: удалена кнопка «Все»; очередь публикуется кодом событий.
- GoOut: значки `Hint` скрываются без подсказки.
- Эгоса: аватары фанатов из `SuteakaIconId`, не `icon_ame`.
- NetaChoose: 12 слотов из префаба, 6×2, масштаб 1.2; `Pager`/`Guide`/`TextNeta_*` скрыты, как в оригинале.
- `StatusTooltip2D`: префабная панель со статусами, стрелками, бонусами и временем; позиция `±406` от центра.
- ZIP-галерея: арты с `preserveAspect`, подписи под картинками, курсор, просмотр.
- MyPicture: клики `pic:*` работают в основной игре, не только в boot.
- LoadData: список дней листается колесом, клик по дню после прокрутки выбирает его.

### Звук
- BGM играет на `Settings.BgmVolume = 0.6` без множителя 0.4.
- На 10K-стриме `BGM_event_emo` стартует с 0.6; старый BGM останавливается.

### Сборка
- Linux: `dist/needy` (15 МБ) и `dist/needy-one` (775 МБ, самораспаковка).
- Windows: `cargo-xwin` + `x86_64-pc-windows-msvc`, `needy.exe` и `assets` в zip.
- Тесты: 501 lib + 37 bin.

## 0.1.0 — 2026-12-06

Первый релизный срез Rust-порта NEEDY GIRL OVERDOSE. Логика сверена с `decomp/ngov3`, данные выгружены из `assets_export`.

### Игра
- Загрузка: BIOS, HDD, `Booting Windose20...`, заставка, вход, выбор слота, локаль системы.
- Рабочий стол: ярлыки, «Пуск», панель задач, перетаскивание, ресайз, свёрнутость, закрытие, границы окон.
- Окна: JINE, Poketter, Result, Egosa, Keijiban, Internet, Pills, TaskManager, MyPicture, LoadData, ManualHaishin, Login, Bank, Darkness, ControlPanel, GoOut, Dinder, письма, дневники, подсказки.
- Локализация: 11 языков, `zpix` для кириллицы, тексты из `systemtext`/`act`/`ending`/`line`, переключение без перезапуска.
- Стрим: темп сценария, печать субтитров, комментарии, суперчаты, реакции, удаление, панель «よむコメント», SKIP, EndCard, серия, ночной запуск, один стрим в день.
- События: `event_ops`, `event_branches`, `scenarios`, `effects`, `event_meta`, `cond`, твиты, окна, звуки, анимации, статы, время, концовки.
- JINE: пузыри, стикеры, варианты, свободный ввод, «既読», разделители, автопечать по длине, авто-ответы Аме на стикеры, наказание за серию.
- Концовки: условия `chooseMaturo`, 24 концовки, `EndingDialog`, экран `EndingManager` с достижениями, `Ending_Needy`, `Ending_Meta` с репликами и кнопками, `Ending_Sukisuki`, Uratter, Poem, NetShut.
- Галерея после концовки: 30 ZIP-папок, фан-арты, полноэкранный просмотр, `unlocked_zip`.
- Эффекты: 20 профилей Volume, GLSL-генерация, `shader_ops`, `cond: Darkness`, Darkness/Invert/Noisy/Bleeding/NetShut.
- Видео: Psyche и INTERNETOVERDOSE через `ffmpeg`, Esc/клик.

### Сохранения
- Автосейв на смене дня в `saves/Data{slot}_Day{day}.json`.
- `save_to` создаёт папку `saves/`; раньше первый автосейв молча падал.
- После загрузки текущий день не перезаписывается; следующий день пишется отдельным файлом.
- Загрузка из boot `Resume` и из `LoadData` делает `CleanOnLoad`, открывает `Webcam`/`TaskManager` и ставит `ame_clip`/`ame_t0`, поэтому Аме появляется.
- `last_saved_day` сбрасывается при новой игре, загрузке, reboot, LastEnd.
- F5/F9: быстрое сохранение и загрузка `save.json`.

### Исправления
- Звук на первом стриме: BGM после банка берётся из `startCast`, не из `Event_CheckBGM`.
- Громкость BGM: `Settings.BgmVolume = 0.6`, без лишнего множителя 0.4. `BGM_event_emo` на 10K-стриме играет на 0.6.
- Удаление комментария меняет `diffStatusType` на `delta`, кроме `Tension`.
- Цветные суперчаты: `_superchats[8]`, заливка слотов, летящая плашка, `SE_haisin_superchat`.
- Значки «!» только у действий с подсказкой; GoOut использует узел `Hint`, а не `Badge`.
- Аватар ответа без `IconId` берётся из `SuteakaIconId`; в эгосе тоже.
- JINE: клик по кнопке входа не съедает первую реплику; звук на каждое сообщение.
- Подсказка действия: `+N/-N`, подписчики, бонусы, строки статусов.
- Диспетчер задач: балун графика двигается по `localPosition`, текст не режется.
- Darkness: без лишних ветвей `Action_HaishinStart`, банк 15 с, `ResetShaderCalmly` 16 с.
- Веб-камера: `baseAnim`, возврат позы после события, `handspinner1 → handspinner2`.
- Праздничные стримы: `Haishin_Happyend`, Uraura-уведомление, клик открывает Uratter; `osimai` не вылезает посреди стрима.
- Смены дня: сброс `daypass`, `last_part`, `timeline`, JINE и `fx_queue` при смене сессии.
- День 27: клик `Die` запускает `AfterSine`, время и стрим доходят до утра 28-го.
- Stress 120: терминальная проверка обгоняет поднятие максимума, играется `Ending_Stressful`.
- Хоррор-календарь: `DayBaketter`.
- LastEnd: `sayonalastDialog`, `liveend` после `Ending_Sucide`.
- Компактные и неинтерактивные окна, кэш окон, `ChipGetCover`, `DieOut`.
- Result: кнопка «Все» удалена, очередь публикуется кодом, как `shootTweetAll`.
- NetaChoose: 12 слотов из префаба, `localScale 1.2`, 6×2; `Pager`/`Guide`/`TextNeta_*` скрыты, как в оригинале.
- StatusTooltip2D: префабная панель со строками статусов, стрелками, бонусами и временем.
- ZIP-галерея: арты с `preserveAspect`, подписи под картинками, курсор, просмотр.
- MyPicture: клики `pic:*` работают и в основной игре, не только в boot.

### Совместимость
- `tools/compat.py` и `data/compat_map.json`: 900 классов, **739/739 = 100.0%** в границах, `todo=0`.
- Исключены сторонние плагины, Steam/PlayStation/Switch, тесты, демо и `ShaderAudioFader` (нет AudioMixer в macroquad). Причины записаны в карте.

### Сборка
- `cargo build --bins`: 0 warnings.
- `cargo test`: **484 lib + 28 bin**, 0 failed.
- `tools/release.sh`: `dist/needy`, 15 МБ, portable с `assets`.
- `tools/bundle.sh`: `dist/needy-one`, 775 МБ, самораспаковка в `~/.local/share/needy-bundle/<hash>`.
- `tools/bundle-win.sh`: `needy.exe` для x86_64-pc-windows-msvc + `assets` в zip.
- `tools/strip_comments.py`: релизный исходник без комментариев.

### Ограничения
- Тела `PostEffect_*.shader` вырезаны из выгрузки; эффекты собраны по профилям Volume.
- `ShaderAudioFader` не воспроизводится без микшера.
- `VaporWaveAnimator_netshut` и часть хоррор-окон дня 3 приближены.
- Нет `EventTextMaster` и `MusicTitleMaster`: часть текстов и треков отсутствует в выгрузке.
