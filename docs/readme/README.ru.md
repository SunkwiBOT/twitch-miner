<p align="center">
  <img src="../../ui/public/app-mark.svg" width="112" height="112" alt="Логотип Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<p align="center">
  <strong>Фармит Twitch Drops, значки и баллы канала на скольких угодно аккаунтах, без браузера и без открытой вкладки Twitch.</strong><br>
  Десктопное приложение для Linux, Windows и macOS или та же веб-панель в Docker, на NAS, Raspberry Pi или в Home Assistant.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Последний релиз"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Загрузки"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Платформы: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Образ Docker для amd64 и arm64"></a>
  <a href="https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Приложение для Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-9146FF" alt="Лицензия MIT"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Просмотры">
</p>

<p align="center">
  <a href="https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps"><img src="https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg" alt="Добавить репозиторий в ваш Home Assistant"></a>
</p>

<p align="center">
  <a href="#download"><strong>Скачать</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Попробовать демо</a> •
  <a href="../wiki/README.md">Документация</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Сообщить об ошибке</a>
</p>

<p align="center"><sub>
  <a href="../../README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es-ES.md">Español&nbsp;(España)</a> ·
  <a href="README.es-419.md">Español&nbsp;(Latinoamérica)</a> ·
  <a href="README.pt-PT.md">Português&nbsp;(Portugal)</a> ·
  <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.nl.md">Nederlands</a> ·
  <a href="README.pl.md">Polski</a> ·
  <strong>Русский</strong> ·
  <a href="README.uk.md">Українська</a> ·
  <a href="README.cs.md">Čeština</a> ·
  <a href="README.hu.md">Magyar</a> ·
  <a href="README.ro.md">Română</a> ·
  <a href="README.bg.md">Български</a> ·
  <a href="README.el.md">Ελληνικά</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.sv.md">Svenska</a> ·
  <a href="README.da.md">Dansk</a> ·
  <a href="README.nb.md">Norsk&nbsp;bokmål</a> ·
  <a href="README.fi.md">Suomi</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.vi.md">Tiếng&nbsp;Việt</a> ·
  <a href="README.id.md">Bahasa&nbsp;Indonesia</a>
</sub></p>

<p align="center">
  <img src="../media/en/presentation.avif" alt="Видеообзор Twitch Miner">
</p>

## Возможности

| Возможность | В действии |
|---|---|
| **Много аккаунтов, одно приложение**<br>Каждый аккаунт фармит то, что оставляют включённым его переключатели: Drops, значки, баллы канала. Его Обзор показывает, что он смотрит сейчас, что будет дальше и почему. Главная показывает кампанию, которую фармит каждый аккаунт, её даты и полосу прогресса. | <img src="../media/en/accounts-mining.avif" width="320" alt="Три аккаунта фармят одновременно, на главной странице"> |
| **Что фармить и в каком порядке**<br>Список фарма для каждого аккаунта: приоритетные категории, игры Steam, которые у вас есть, нужна подписка, значки и задания, игровые предметы, смайлики, привязанные и непривязанные категории. Перетаскивайте строки, отключайте любую, оставляйте только закреплённые кампании. Полоса кампании разделена на отрезки по наградам: наведите на отрезок, чтобы увидеть его минуты и состояние. | <img src="../media/en/drops-order.avif" width="320" alt="Порядок фарма: кампания перемещена, категория добавлена, затем кампания фармится первой"> |
| **Сначала ваши игры из Steam**<br>Привяжите свои аккаунты Steam на ttv-alerts.com или укажите собственный ключ Steam Web API: кампании игр, которые у вас есть, получают свою строку в списке фарма, и вы узнаёте, когда одна из них уже не успевает завершиться. Единственный привязанный аккаунт Steam выбирается сам. | <img src="../media/en/steam-games.avif" width="320" alt="Аккаунт Steam и его игры, затем строка «Игры Steam, которые у вас есть»"> |
| **Все кампании и значки**<br>Все текущие кампании Drops и все глобальные значки чата, в виде календаря или карточек, с поиском, фильтрами и подробностями каждой кампании. Каждая кампания показывает даты начала и конца и оставшееся время; награда показывает, сколько подписок она требует. | <img src="../media/en/drops-catalogue.avif" width="320" alt="Страница «Drops & значки» в виде календаря, карточки, затем подробности кампании"> |
| **Значки и задания (бета)**<br>Drops со значками, задания Twitch, эволюции и значки Recap фармятся в вашем порядке; коллекция значков каждого аккаунта. | <img src="../media/en/badges.avif" width="320" alt="Все значки, коллекция значков аккаунта, затем его список фарма"> |
| **Инвентарь и получение**<br>Награды к получению, ждущие привязки аккаунта издателя и полученные: «Получить все» или автоматическое получение. | <img src="../media/en/drops-inventory.avif" width="320" alt="Инвентарь Twitch и «Получить все»"> |
| **Исключения по сторонам**<br>Игнорируйте кампанию, Drop или значок, исключайте категорию или слово отдельно для Drops, значков или баллов канала; отсеянная кампания показывает почему. | <img src="../media/en/exclusions.avif" width="320" alt="Исключённые категория и слово, затем отключённая сторона"> |
| **Ваши каналы**<br>Добавляйте их через поиск Twitch, изменяйте несколько сразу, импортируйте список, список другого аккаунта или отслеживаемые каналы; порядок просмотра и цель для каждого канала. | <img src="../media/en/streamer-add.avif" width="320" alt="Канал, добавленный через поиск Twitch"> |
| **Баллы канала**<br>Бонусные сундуки, рейды, моменты, серии просмотров, прогнозы, присутствие в чате; 3 стрима одновременно, пока фармится Drop. | <img src="../media/en/drops-streamers-first.avif" width="320" alt="Канал из списка, который смотрят ради Drop и ради его баллов канала"> |
| **Спам баллами канала**<br>Обменивайте пользовательскую награду канала до 25 раз подряд, каждая серия в Журнале. | <img src="../media/en/spam-points.avif" width="320" alt="Награда, обменянная 10 раз, появляется в чате канала"> |
| **Применить к другим аккаунтам**<br>Изменение, сделанное на одном аккаунте, повторяется на отмеченных аккаунтах, больше ничего не меняется. | <img src="../media/en/apply-to-accounts.avif" width="320" alt="Изменённый параметр, затем применённый к двум другим аккаунтам"> |
| **Журнал**<br>Каждое событие и каждый запрос, с фильтрами по аккаунту, уровню и типу, экспорт в CSV или JSON. | <img src="../media/en/journal-requests.avif" width="320" alt="Технические логи Журнала, отфильтрованные, затем скопированные"> |
| **Статистика**<br>Баллы канала, Drops, время просмотра и прогнозы за 7, 30 или 90 дней и кривая баллов каждого канала. | <img src="../media/en/stats.avif" width="320" alt="Статистика за 30 дней, затем кривая баллов канала"> |
| **Ваша статистика на ttv-alerts.com**<br>По желанию: просмотренные минуты, заработанные баллы и полученные Drops по часам, доступные удалённо, и текущее состояние Twitch Miner на телефоне, ПК и в расширении. Twitch Miner отправляет, что делает каждый аккаунт (его состояние, что он смотрит, прогресс его кампаний и его проблемы), каждые 15 минут и раньше, когда аккаунт ставится на паузу или у него возникает проблема. Там он показывается под названием из «Имя, показываемое в Twitch Alerts», никогда не под именем компьютера. | <img src="../media/en/site-stats.avif" width="320" alt="Аккаунт ttv-alerts.com в настройках приложения, затем «Синхронизация с Twitch Alerts» у аккаунта"> |
| **Уведомления**<br>Discord, Telegram и вебхуки: полные, компактные или ваши собственные сообщения с предпросмотром в реальном времени, для каждого аккаунта и на собственном языке. | <img src="../media/en/notifications.avif" width="320" alt="Форматы сообщений: обычный, компактный или пользовательский"> |
| **Home Assistant**<br>Приложение с панелью в боковой панели Home Assistant и интеграция с датчиками, событиями и действиями каждого аккаунта. С интеграцией боковая панель показывает собственный значок Twitch Miner. | <img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner в боковой панели Home Assistant"> |
| **Локальный API и удалённый доступ**<br>Токены с собственными правами, подписанные вебхуки и поток событий в реальном времени; панель на вашем телефоне через Cloudflare Quick Tunnel или Tailscale. | <img src="../media/en/remote-access.avif" width="320" alt="Удалённый доступ, открытый через Cloudflare Quick Tunnel, с адресом и QR-кодом"> |
| **На компьютере или на сервере**<br>Linux, Windows и macOS или Docker, NAS, Raspberry Pi или systemd: одна и та же панель, около 3 МБ памяти на аккаунт. | <img src="../media/en/updates.avif" width="320" alt="Десктопное приложение и панель Docker, каждое предлагает своё обновление"> |
| **Безопасно по умолчанию**<br>Никакого пароля от Twitch, сессии зашифрованы на диске, необязательный пароль приложения, подписанные обновления устанавливаются, когда вы скажете. | <img src="../media/en/security-lock.avif" width="320" alt="Заданный пароль приложения, приложение заблокировано, затем разблокировано"> |
| **29 языков**<br>Светлая и тёмная темы, значок в трее, уведомления на рабочем столе; каждая страница помнит, в каком виде вы её оставили. Размер интерфейса от 80 до 150 % в настольном приложении. | <img src="../media/en/basics.avif" width="320" alt="Языки, светлая и тёмная темы, уведомление на рабочем столе и запуск вместе с системой"> |

> [!NOTE]
> Вход в аккаунт [ttv-alerts.com](https://ttv-alerts.com) в разделе
> **Настройки приложения › Twitch Alerts › Аккаунт Twitch Alerts** необязателен: он даёт
> каталог Drops каждые 2 минуты и вашу статистику на ttv-alerts.com. Что приложение отправляет
> и когда: [Безопасность и конфиденциальность](../wiki/security-and-privacy.md).

## <a name="download"></a>Скачать

| Windows | macOS | Linux | Сервер |
|---|---|---|---|
| [Установщик](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [портативная версия](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [установщик](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [портативная версия](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Образ диска](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 или новее, Intel и Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux-сервер](../wiki/linux-server.md)<br><sub>amd64 и arm64</sub> |

<details>
<summary><strong>macOS</strong>: первый запуск</summary>

Сборка для macOS не нотаризована: в первый раз откройте приложение, затем перейдите в
**Системные настройки › Конфиденциальность и безопасность** и нажмите **Подтвердить вход**.
Команды для терминала, папки данных и удаление: [Установка](../wiki/install.md).

</details>

<details>
<summary><a name="docker"></a><strong>Docker</strong>: <code>compose.yaml</code></summary>

```yaml
services:
  miner:
    image: ghcr.io/sunkwibot/twitch-miner:latest
    pull_policy: always
    restart: unless-stopped
    ports: ["8080:8080"]
    environment:
      MINER_PASSWORD: "change-me"   # обязательно: ваш собственный, 12 символов или больше
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, затем откройте <http://localhost:8080> и введите пароль. Все
переменные, HTTPS за обратным прокси, единый вход и руководства для NAS:
[Docker](../wiki/docker.md).

</details>

## Документация

| | |
|---|---|
| **Начало работы** | [Установка](../wiki/install.md) · [Добавление аккаунта](../wiki/add-an-account.md) · [Обновление](../wiki/update.md) |
| **Фарм** | [Drops & значки](../wiki/drops-and-badges.md) · [Баллы канала](../wiki/channel-points.md) · [Журнал & статистика](../wiki/journal-and-statistics.md) · [Уведомления](../wiki/notifications.md) · [Аккаунт Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Запуск на сервере** | [Docker](../wiki/docker.md) · [Обратный прокси & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux-сервер](../wiki/linux-server.md) |
| **Скрипты** | [Локальный API & удалённый доступ](../wiki/local-api-and-remote-access.md) · [Сборка из исходного кода](../wiki/build-from-source.md) |
| **Помощь** | [Частые вопросы](../wiki/faq.md) · [Как это работает](../wiki/how-it-works.md) · [Безопасность & конфиденциальность](../wiki/security-and-privacy.md) · [Сравнение](../wiki/comparison.md) |

> [!WARNING]
> Этот проект не связан с Twitch. Автоматизация аккаунта может нарушать правила Twitch
> или условия кампании.

От команды [**Twitch Alerts 🔔**](https://ttv-alerts.com) и
[**Kick Alerts 🔔**](https://kick-alerts.com), ботов Discord, которые сообщают о начале эфиров и
кампаниях Drops. [MIT](../../LICENSE). Вдохновлено [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
и их форками.
