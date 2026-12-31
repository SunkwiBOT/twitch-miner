<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Логотип Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Спробувати демо</a></h3>

<p align="center">
  <strong>Фармить Twitch Drops, бейджі й бали каналу на стількох акаунтах, скільки захочете, без браузера й без відкритої вкладки Twitch.</strong><br>
  Десктопний застосунок для Linux, Windows і macOS або та сама вебпанель у Docker, на NAS, Raspberry Pi чи в Home Assistant, <strong>від приблизно 50 МБ ОЗП</strong> на сервері.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Останній реліз"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Завантаження"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Платформи: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Образ Docker для amd64 і arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Застосунок для Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="Ліцензія AGPL-3.0"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Перегляди">
</p>

<p align="center">
  <a href="#download"><strong>Завантажити</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Спробувати демо</a> •
  <a href="../wiki/README.md">Документація</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Повідомити про помилку</a>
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
  <a href="README.ru.md">Русский</a> ·
  <strong>Українська</strong> ·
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Відеоогляд Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Що мені потрібно?**

| Застосунок | Інтеграція |
|---|---|
| Запускає Twitch Miner на пристрої з Home Assistant. Потрібна Home Assistant OS. | Показує Twitch Miner у Home Assistant і керує ним, хоч би де він працював: у застосунку, у Docker, на NAS чи на іншому комп’ютері. |
| [![Застосунок Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Інтеграція Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Вони працюють разом: застосунок запускає Twitch Miner, а інтеграція додає його акаунти до ваших панелей і автоматизацій.

## Можливості

<table>
<tr><th>Можливість</th><th width="346">У дії</th></tr>
<tr>
<td><strong>Багато акаунтів, один застосунок</strong><br>Кожен акаунт фармить те, що залишають увімкненим його перемикачі: Drops, бейджі, бали каналу. Його Огляд показує, що він дивиться зараз, що буде далі і чому. Головна показує кампанію, яку фармить кожен акаунт, її дати та смугу прогресу.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Три акаунти фармлять одночасно, на сторінці «Головна»"></a></td>
</tr>
<tr>
<td><strong>Що фармити і в якому порядку</strong><br>Список фарму для кожного акаунта: пріоритетні категорії, ігри Steam, що у вас є, потрібна підписка, бейджі та завдання, ігрові предмети, смайлики, прив’язані й неприв’язані категорії. Перетягуйте рядки, вимкніть будь-який, залиште лише свої закріплені кампанії. Неприв’язані категорії можна обмежити вашими пріоритетними. Смуга кампанії поділена на відрізки за нагородами: наведіть на відрізок, щоб побачити його хвилини та стан.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="Порядок фарму: кампанію переміщено, категорію додано, потім кампанія фармиться першою"></a></td>
</tr>
<tr>
<td><strong>Спершу ваші ігри Steam</strong><br>Прив’яжіть свої акаунти Steam на ttv-alerts.com або введіть власний ключ Steam Web API: кампанії ігор, що у вас є, отримують власний рядок у списку фарму, і ви дізнаєтеся, коли якась із них уже не встигне завершитися вчасно. Єдиний прив’язаний акаунт Steam вибирається сам.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Акаунт Steam та ігри, що в нього є, потім рядок «Ігри Steam, що у вас є»"></a></td>
</tr>
<tr>
<td><strong>Усі кампанії та бейджі</strong><br>Усі поточні кампанії Drops і всі глобальні бейджі чату, у вигляді календаря або карток, з пошуком, фільтрами й подробицями кожної кампанії. Кожна кампанія показує дати початку й кінця та час, що лишився; нагорода показує, скільки підписок вона потребує.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="Сторінка «Drops & бейджі» у вигляді календаря, картки, потім подробиці кампанії"></a></td>
</tr>
<tr>
<td><strong>Бейджі та завдання (бета)</strong><br>Drops із бейджами, завдання Twitch, еволюції та бейджі Recap фармляться у вашому порядку; колекція бейджів кожного акаунта.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Усі бейджі, колекція бейджів одного акаунта, потім його список фарму"></a></td>
</tr>
<tr>
<td><strong>Бейджі авторів (бета)</strong><br>Бейджі, які канали дають за перегляд під час події: фармляться на каналах із вашого списку й тих, за якими ви стежите, щойно ви це ввімкнете. Кожен бейдж видно й можна використовувати лише на каналі його автора, а не на всьому Twitch. Показано й бейджі каналу за підписку та Bits разом із вашим прогресом.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Бейджі авторів на каналах акаунта, потім інші бейджі одного каналу"></a></td>
</tr>
<tr>
<td><strong>Інвентар і отримання</strong><br>Нагороди до отримання, що чекають на прив’язку акаунта видавця, і отримані: «Отримати все» або автоматичне отримання.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Інвентар Twitch і «Отримати все»"></a></td>
</tr>
<tr>
<td><strong>Виключення, пліч-о-пліч</strong><br>Ігноруйте кампанію, Drop чи бейдж, виключайте категорію або слово окремо для Drops, бейджів чи балів каналу; відкинута кампанія пояснює чому. Канал можна виключити звідусіль.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Виключені категорія і слово, потім вимкнений бік"></a></td>
</tr>
<tr>
<td><strong>Ваші канали</strong><br>Додавайте їх через пошук Twitch, редагуйте кілька одразу, імпортуйте список, канали іншого акаунта або ті, за якими стежить акаунт; порядок перегляду і ціль для кожного каналу. «Змінити» залишає канал, який переглядається, на час або назавжди.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Канал, доданий через пошук Twitch"></a></td>
</tr>
<tr>
<td><strong>Бали каналу</strong><br>Бонусні скрині, рейди, моменти, серії переглядів, присутність у чаті; 3 стрими одночасно, поки фармиться Drop. Серію переглядів рятують після пропущеного стриму.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Канал зі списку, який дивляться заради Drop і заради його балів каналу"></a></td>
</tr>
<tr>
<td><strong>Прогнози</strong><br>Робіть ставки за стратегією або за власною таблицею ставок, у заданий час чи щойно виконано ваші умови, або на результат із вибраною вами назвою. Вплив вашої ставки на коефіцієнт ураховується, а ліміт втрат зупиняє ставки на каналі. Віртуальні стратегії пробують інші налаштування, не витрачаючи ваших балів каналу, а детальна історія зберігає кожен прогноз. Типово вимкнено.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Стратегії ставок, нова з таблиці ставок, потім історія ставок"></a></td>
</tr>
<tr>
<td><strong>Спам балами каналу</strong><br>Обмінюйте користувацьку нагороду каналу до 25 разів поспіль, кожна серія в Журналі.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="Нагороду обміняно 10 разів, обміни з’являються в чаті каналу"></a></td>
</tr>
<tr>
<td><strong>Застосувати до інших акаунтів</strong><br>Зміна, внесена в одному акаунті, повторюється в позначених акаунтах, а решта не змінюється. Скопіюйте одразу всі налаштування іншого акаунта або експортуйте у файл вибрані акаунти й налаштування.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Змінений параметр, потім застосований до двох інших акаунтів"></a></td>
</tr>
<tr>
<td><strong>Журнал</strong><br>Кожна подія, кожен запит і, якщо хочете, кожен прогноз, з фільтрами за акаунтом, рівнем і типом, експорт у CSV або JSON. Повідомлення про помилку каже, що відбувається, і веде до подробиць.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Технічні логи Журналу, відфільтровані, потім скопійовані"></a></td>
</tr>
<tr>
<td><strong>Статистика</strong><br>Бали каналу, Drops, час перегляду й прогнози за 7, 30 або 90 днів і крива балів кожного каналу.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="Статистика за 30 днів, потім крива балів каналу"></a></td>
</tr>
<tr>
<td><strong>Ваша статистика на ttv-alerts.com</strong><br>За бажанням: хвилини перегляду, зароблені бали й отримані Drops за годинами, доступні віддалено, і стан Twitch Miner у реальному часі на телефоні, ПК і в розширенні. Twitch Miner надсилає, що робить кожен акаунт (його стан, що він дивиться, поступ його кампаній і його проблеми), кожні 15 хвилин і раніше, коли акаунт призупинено або в нього виникла проблема. Там він показується під назвою з «Назва, що показується в Twitch Alerts», ніколи не під назвою комп’ютера.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="Акаунт ttv-alerts.com у налаштуваннях застосунку, потім «Синхронізація з Twitch Alerts» акаунта"></a></td>
</tr>
<tr>
<td><strong>Сповіщення</strong><br>Discord, Telegram, ntfy і вебхуки: звичайні, компактні або власні повідомлення з попереднім переглядом наживо та згадкою ролі чи учасника Discord, для кожного акаунта й власною мовою. Підсумок дня надходить зображенням або текстом.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Формати повідомлень: звичайний, компактний або власний"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Застосунок із панеллю в бічній панелі Home Assistant та інтеграція з сенсорами, подіями й діями кожного акаунта. З інтеграцією бічна панель показує власний значок Twitch Miner.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner у бічній панелі Home Assistant"></a></td>
</tr>
<tr>
<td><strong>Локальний API та віддалений доступ</strong><br>Токени з власними дозволами, підписані вебхуки й потік подій наживо; панель на вашому телефоні через Cloudflare Quick Tunnel або Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Віддалений доступ, відкритий через Cloudflare Quick Tunnel, з адресою та QR-кодом"></a></td>
</tr>
<tr>
<td><strong>Комп’ютер чи сервер</strong><br>Linux, Windows і macOS або Docker, NAS, Raspberry Pi чи systemd: та сама панель, близько 80 МБ пам’яті з 5 акаунтами. Комп’ютер не засинає, поки акаунт фармить; на сервері пароль ви обираєте в браузері.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="Десктопний застосунок і панель Docker, кожен пропонує своє оновлення"></a></td>
</tr>
<tr>
<td><strong>Безпечний за замовчуванням</strong><br>Жодного пароля від Twitch, сесії зашифровані на диску, необов’язковий пароль застосунку, підписані оновлення встановлюються, коли ви скажете.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Задано пароль застосунку, застосунок заблоковано, потім розблоковано"></a></td>
</tr>
<tr>
<td><strong>29 мов</strong><br>Світла й темна теми, значок у треї, сповіщення на робочому столі; кожна сторінка пам’ятає, якою ви її залишили. Розмір інтерфейсу від 80 до 150 % у застосунку для комп’ютера.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Мови, світла й темна теми, сповіщення на робочому столі та запуск разом із системою"></a></td>
</tr>
</table>

> [!NOTE]
> Вхід в акаунт [ttv-alerts.com](https://ttv-alerts.com), у **Налаштування застосунку › Twitch Alerts › Акаунт Twitch Alerts**,
> необов’язковий: він дає каталог Drops кожні 2 хвилини й вашу статистику на ttv-alerts.com.
> Що надсилає застосунок і коли: [Безпека й приватність](../wiki/security-and-privacy.md).

## <a name="download"></a>Завантаження

| Windows | macOS | Linux | Сервер |
|---|---|---|---|
| [Інсталятор](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [портативна версія](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [інсталятор](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [портативна версія](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Образ диска](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 або новіша, Intel і Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux-сервер](../wiki/linux-server.md)<br><sub>amd64 і arm64</sub> |

<details>
<summary><strong>macOS</strong>: перший запуск</summary>

Збірка для macOS не нотаризована: першого разу відкрийте застосунок, потім перейдіть у
**Системні параметри › Приватність і безпека** й натисніть **Все одно відкрити**. Команди термінала,
теки даних і видалення: [Встановлення](../wiki/install.md).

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

`docker compose up -d`, потім одразу відкрийте <http://localhost:8080>: пароль вибирає той, хто відкриє його першим.
Усі змінні, HTTPS за зворотним проксі, єдиний вхід і посібники для NAS:
[Docker](../wiki/docker.md).

</details>

## Документація

| | |
|---|---|
| **Початок роботи** | [Встановлення](../wiki/install.md) · [Додати акаунт](../wiki/add-an-account.md) · [На телефоні](../wiki/phone.md) · [Оновлення](../wiki/update.md) |
| **Фарм** | [Drops & бейджі](../wiki/drops-and-badges.md) · [Бали каналу](../wiki/channel-points.md) · [Журнал і статистика](../wiki/journal-and-statistics.md) · [Сповіщення](../wiki/notifications.md) · [Акаунт Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Запуск на сервері** | [Docker](../wiki/docker.md) · [Зворотний проксі й SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux-сервер](../wiki/linux-server.md) |
| **Скрипти** | [Локальний API та віддалений доступ](../wiki/local-api-and-remote-access.md) · [Збирання з вихідного коду](../wiki/build-from-source.md) |
| **Допомога** | [Часті запитання](../wiki/faq.md) · [Як це працює](../wiki/how-it-works.md) · [Безпека й приватність](../wiki/security-and-privacy.md) · [Порівняння](../wiki/comparison.md) |

> [!WARNING]
> Цей проєкт не пов’язаний із Twitch. Автоматизація акаунта може порушувати
> правила Twitch або умови кампанії.

Від команди [**Twitch Alerts 🔔**](https://ttv-alerts.com) і
[**Kick Alerts 🔔**](https://kick-alerts.com), ботів Discord, які сповіщають про стрими в ефірі та
кампанії Drops. [AGPL-3.0](../../LICENSE). Натхненно [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
та їхніми форками.
