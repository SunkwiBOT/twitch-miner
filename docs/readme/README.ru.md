<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Логотип Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Попробовать демо</a></h3>

<p align="center">
  <strong>Фармит Twitch Drops, значки и баллы канала на скольких угодно аккаунтах, без браузера и без открытой вкладки Twitch.</strong><br>
  Десктопное приложение для Linux, Windows и macOS или та же веб-панель в Docker, на NAS, Raspberry Pi или в Home Assistant, <strong>от примерно 50 МБ ОЗУ</strong> на сервере.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Последний релиз"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Загрузки"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Платформы: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Образ Docker для amd64 и arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Приложение для Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="Лицензия AGPL-3.0"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Просмотры">
</p>

<p align="center">
  <a href="#download"><strong>Скачать</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Попробовать демо</a> •
  <a href="../wiki/README.md">Документация</a> •
  <a href="#home-assistant">Home Assistant</a> •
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Видеообзор Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Что мне нужно?**

| Приложение | Интеграция |
|---|---|
| Запускает Twitch Miner на устройстве с Home Assistant. Требуется Home Assistant OS. | Показывает Twitch Miner в Home Assistant и управляет им, где бы он ни работал: в приложении, в Docker, на NAS или на другом компьютере. |
| [![Приложение Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Интеграция Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Они работают вместе: приложение запускает Twitch Miner, а интеграция добавляет его аккаунты в ваши панели и автоматизации.

## Возможности

<table>
<tr><th>Возможность</th><th width="346">В действии</th></tr>
<tr>
<td><strong>Много аккаунтов, одно приложение</strong><br>Каждый аккаунт фармит то, что оставляют включённым его переключатели: Drops, значки, баллы канала. Его Обзор показывает, что он смотрит сейчас, что будет дальше и почему. Главная показывает кампанию, которую фармит каждый аккаунт, её даты и полосу прогресса.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Три аккаунта фармят одновременно, на главной странице"></a></td>
</tr>
<tr>
<td><strong>Что фармить и в каком порядке</strong><br>Список фарма для каждого аккаунта: приоритетные категории, игры Steam, которые у вас есть, нужна подписка, значки и задания, игровые предметы, смайлики, привязанные и непривязанные категории. Перетаскивайте строки, отключайте любую, оставляйте только закреплённые кампании. Непривязанные категории можно ограничить вашими приоритетными. Полоса кампании разделена на отрезки по наградам: наведите на отрезок, чтобы увидеть его минуты и состояние.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="Порядок фарма: кампания перемещена, категория добавлена, затем кампания фармится первой"></a></td>
</tr>
<tr>
<td><strong>Сначала ваши игры из Steam</strong><br>Привяжите свои аккаунты Steam на ttv-alerts.com или укажите собственный ключ Steam Web API: кампании игр, которые у вас есть, получают свою строку в списке фарма, и вы узнаёте, когда одна из них уже не успевает завершиться. Единственный привязанный аккаунт Steam выбирается сам.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Аккаунт Steam и его игры, затем строка «Игры Steam, которые у вас есть»"></a></td>
</tr>
<tr>
<td><strong>Все кампании и значки</strong><br>Все текущие кампании Drops и все глобальные значки чата, в виде календаря или карточек, с поиском, фильтрами и подробностями каждой кампании. Каждая кампания показывает даты начала и конца и оставшееся время; награда показывает, сколько подписок она требует.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="Страница «Drops & значки» в виде календаря, карточки, затем подробности кампании"></a></td>
</tr>
<tr>
<td><strong>Значки и задания (бета)</strong><br>Drops со значками, задания Twitch, эволюции и значки Recap фармятся в вашем порядке; коллекция значков каждого аккаунта.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Все значки, коллекция значков аккаунта, затем его список фарма"></a></td>
</tr>
<tr>
<td><strong>Значки авторов (бета)</strong><br>Значки, которые каналы дают за просмотр во время события: фармятся на каналах из вашего списка и тех, которые вы отслеживаете, как только вы это включите. Каждый значок виден и доступен только на канале своего автора, а не на всём Twitch. Показаны и значки канала за подписку и Bits вместе с вашим прогрессом.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Значки авторов на каналах аккаунта, затем другие значки одного канала"></a></td>
</tr>
<tr>
<td><strong>Инвентарь и получение</strong><br>Награды к получению, ждущие привязки аккаунта издателя и полученные: «Получить все» или автоматическое получение.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Инвентарь Twitch и «Получить все»"></a></td>
</tr>
<tr>
<td><strong>Исключения по сторонам</strong><br>Игнорируйте кампанию, Drop или значок, исключайте категорию или слово отдельно для Drops, значков или баллов канала; отсеянная кампания показывает почему. Канал можно исключить отовсюду.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Исключённые категория и слово, затем отключённая сторона"></a></td>
</tr>
<tr>
<td><strong>Ваши каналы</strong><br>Добавляйте их через поиск Twitch, изменяйте несколько сразу, импортируйте список, список другого аккаунта или отслеживаемые каналы; порядок просмотра и цель для каждого канала. «Сменить» покидает просматриваемый канал, на время или навсегда.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Канал, добавленный через поиск Twitch"></a></td>
</tr>
<tr>
<td><strong>Баллы канала</strong><br>Бонусные сундуки, рейды, моменты, серии просмотров, присутствие в чате; 3 стрима одновременно, пока фармится Drop. Серия просмотров спасается после пропущенного эфира.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Канал из списка, который смотрят ради Drop и ради его баллов канала"></a></td>
</tr>
<tr>
<td><strong>Прогнозы</strong><br>Делайте ставки по стратегии или по своей таблице ставок, в заданное время или как только выполнены ваши условия, либо на исход с выбранным вами названием. Влияние вашей ставки на коэффициент учитывается, а лимит потерь останавливает ставки на канале. Виртуальные стратегии пробуют другие настройки, не тратя ваши баллы канала, а подробная история хранит каждый прогноз. По умолчанию выключено.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Стратегии ставок, новая из таблицы ставок, затем история ставок"></a></td>
</tr>
<tr>
<td><strong>Спам баллами канала</strong><br>Обменивайте пользовательскую награду канала до 25 раз подряд, каждая серия в Журнале.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="Награда, обменянная 10 раз, появляется в чате канала"></a></td>
</tr>
<tr>
<td><strong>Применить к другим аккаунтам</strong><br>Изменение, сделанное на одном аккаунте, повторяется на отмеченных аккаунтах, больше ничего не меняется. Скопируйте сразу все настройки другого аккаунта или экспортируйте в файл выбранные аккаунты и настройки.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Изменённый параметр, затем применённый к двум другим аккаунтам"></a></td>
</tr>
<tr>
<td><strong>Журнал</strong><br>Каждое событие, каждый запрос и, если хотите, каждый прогноз, с фильтрами по аккаунту, уровню и типу, экспорт в CSV или JSON. Сообщение об ошибке говорит, что происходит, и ведёт к подробностям.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Технические логи Журнала, отфильтрованные, затем скопированные"></a></td>
</tr>
<tr>
<td><strong>Статистика</strong><br>Баллы канала, Drops, время просмотра и прогнозы за 7, 30 или 90 дней и кривая баллов каждого канала.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="Статистика за 30 дней, затем кривая баллов канала"></a></td>
</tr>
<tr>
<td><strong>Ваша статистика на ttv-alerts.com</strong><br>По желанию: просмотренные минуты, заработанные баллы и полученные Drops по часам, доступные удалённо, и текущее состояние Twitch Miner на телефоне, ПК и в расширении. Twitch Miner отправляет, что делает каждый аккаунт (его состояние, что он смотрит, прогресс его кампаний и его проблемы), каждые 15 минут и раньше, когда аккаунт ставится на паузу или у него возникает проблема. Там он показывается под названием из «Имя, показываемое в Twitch Alerts», никогда не под именем компьютера.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="Аккаунт ttv-alerts.com в настройках приложения, затем «Синхронизация с Twitch Alerts» у аккаунта"></a></td>
</tr>
<tr>
<td><strong>Уведомления</strong><br>Discord, Telegram, ntfy и вебхуки: полные, компактные или ваши собственные сообщения с предпросмотром в реальном времени и упоминанием роли или участника Discord, для каждого аккаунта и на собственном языке. Итоги дня приходят картинкой или текстом.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Форматы сообщений: обычный, компактный или пользовательский"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Приложение с панелью в боковой панели Home Assistant и интеграция с датчиками, событиями и действиями каждого аккаунта. С интеграцией боковая панель показывает собственный значок Twitch Miner.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner в боковой панели Home Assistant"></a></td>
</tr>
<tr>
<td><strong>Локальный API и удалённый доступ</strong><br>Токены с собственными правами, подписанные вебхуки и поток событий в реальном времени; панель на вашем телефоне через Cloudflare Quick Tunnel или Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Удалённый доступ, открытый через Cloudflare Quick Tunnel, с адресом и QR-кодом"></a></td>
</tr>
<tr>
<td><strong>На компьютере или на сервере</strong><br>Linux, Windows и macOS или Docker, NAS, Raspberry Pi или systemd: одна и та же панель, около 80 МБ памяти с 5 аккаунтами. Компьютер не засыпает, пока аккаунт фармит; на сервере пароль вы выбираете в браузере.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="Десктопное приложение и панель Docker, каждое предлагает своё обновление"></a></td>
</tr>
<tr>
<td><strong>Безопасно по умолчанию</strong><br>Никакого пароля от Twitch, сессии зашифрованы на диске, необязательный пароль приложения, подписанные обновления устанавливаются, когда вы скажете.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Заданный пароль приложения, приложение заблокировано, затем разблокировано"></a></td>
</tr>
<tr>
<td><strong>29 языков</strong><br>Светлая и тёмная темы, значок в трее, уведомления на рабочем столе; каждая страница помнит, в каком виде вы её оставили. Размер интерфейса от 80 до 150 % в настольном приложении.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Языки, светлая и тёмная темы, уведомление на рабочем столе и запуск вместе с системой"></a></td>
</tr>
</table>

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
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, затем сразу откройте <http://localhost:8080>: пароль выбирает тот, кто откроет его первым.
Все переменные, HTTPS за обратным прокси, единый вход и руководства для NAS:
[Docker](../wiki/docker.md).

</details>

## Документация

| | |
|---|---|
| **Начало работы** | [Установка](../wiki/install.md) · [Добавление аккаунта](../wiki/add-an-account.md) · [На телефоне](../wiki/phone.md) · [Обновление](../wiki/update.md) |
| **Фарм** | [Drops & значки](../wiki/drops-and-badges.md) · [Баллы канала](../wiki/channel-points.md) · [Журнал & статистика](../wiki/journal-and-statistics.md) · [Уведомления](../wiki/notifications.md) · [Аккаунт Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Запуск на сервере** | [Docker](../wiki/docker.md) · [Обратный прокси & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux-сервер](../wiki/linux-server.md) |
| **Скрипты** | [Локальный API & удалённый доступ](../wiki/local-api-and-remote-access.md) · [Сборка из исходного кода](../wiki/build-from-source.md) |
| **Помощь** | [Частые вопросы](../wiki/faq.md) · [Как это работает](../wiki/how-it-works.md) · [Безопасность & конфиденциальность](../wiki/security-and-privacy.md) · [Сравнение](../wiki/comparison.md) |

> [!WARNING]
> Этот проект не связан с Twitch. Автоматизация аккаунта может нарушать правила Twitch
> или условия кампании.

От команды [**Twitch Alerts 🔔**](https://ttv-alerts.com) и
[**Kick Alerts 🔔**](https://kick-alerts.com), ботов Discord, которые сообщают о начале эфиров и
кампаниях Drops. [AGPL-3.0](../../LICENSE). Вдохновлено [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
и их форками.
