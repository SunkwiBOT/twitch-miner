<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Лого на Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Изпробвайте демото</a></h3>

<p align="center">
  <strong>Събира Twitch Drops, значки и точки на канала с колкото акаунта искате, без браузър и без отворен раздел с Twitch.</strong><br>
  Настолно приложение за Linux, Windows и macOS или същото уеб табло в Docker, на NAS, на Raspberry Pi или в Home Assistant, <strong>от около 50 МБ RAM</strong> на сървър.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Последна версия"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Изтегляния"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Платформи: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Docker образ за amd64 и arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Приложение за Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="Лиценз AGPL-3.0"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Преглеждания">
</p>

<p align="center">
  <a href="#download"><strong>Изтегляне</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Изпробвайте демото</a> •
  <a href="../wiki/README.md">Документация</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Докладвайте грешка</a>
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
  <a href="README.uk.md">Українська</a> ·
  <a href="README.cs.md">Čeština</a> ·
  <a href="README.hu.md">Magyar</a> ·
  <a href="README.ro.md">Română</a> ·
  <strong>Български</strong> ·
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Видеопредставяне на Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Кое ми трябва?**

| Приложение | Интеграция |
|---|---|
| Изпълнява Twitch Miner на устройството с Home Assistant. Изисква Home Assistant OS. | Показва и управлява Twitch Miner в Home Assistant, където и да работи: в приложението, в Docker, на NAS или на друг компютър. |
| [![Приложение Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Интеграция Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Работят заедно: приложението изпълнява Twitch Miner, а интеграцията добавя акаунтите му към вашите табла и автоматизации.

## Функции

<table>
<tr><th>Функция</th><th width="346">В действие</th></tr>
<tr>
<td><strong>Много акаунти, едно приложение</strong><br>Всеки акаунт събира това, което превключвателите му оставят включено: Drops, значки, точки на канала. Неговият Преглед показва какво гледа сега, какво следва и защо. Страницата „Начало“ показва кампанията, която всеки акаунт фармва, датите ѝ и лентата ѝ на напредъка.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Три акаунта събират едновременно, на страницата „Начало“"></a></td>
</tr>
<tr>
<td><strong>Какво да се събира, по ред</strong><br>Списък за събиране за всеки акаунт: приоритетни категории, притежавани игри в Steam, изисква абонамент, значки и мисии, игрови предмети, емотикони, свързани и несвързани категории. Плъзнете редовете, изключете някой от тях, оставете само закачените си кампании. Несвързаните категории могат да се ограничат до приоритетните ви. Лентата на кампанията има отрязък за всяка награда: посочете го, за да видите минутите и състоянието ѝ.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="Редът на събиране: преместена кампания, добавена категория, после кампания, събирана първа"></a></td>
</tr>
<tr>
<td><strong>Първо вашите игри от Steam</strong><br>Свържете акаунтите си в Steam в ttv-alerts.com или въведете собствен Steam Web API ключ: кампаниите на игрите, които притежавате, получават свой ред в списъка за събиране и ви се съобщава, когато някоя вече не може да завърши навреме. Единственият свързан акаунт в Steam се избира сам.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Акаунт в Steam и притежаваните му игри, после редът „Притежавани игри в Steam“"></a></td>
</tr>
<tr>
<td><strong>Всяка кампания и значка</strong><br>Всяка текуща кампания за Drops и всяка глобална значка в чата, като календар или като карти, с търсене, филтри и подробностите за всяка кампания. Всяка кампания показва началната и крайната си дата и оставащото време; всяка награда показва колко абонамента изисква.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="Страницата „Drops & значки“ като календар, картите, после подробностите за кампания"></a></td>
</tr>
<tr>
<td><strong>Значки и мисии (бета)</strong><br>Drops за значки, мисии в Twitch, еволюции и значки Recap, събирани в избрания от вас ред; колекцията значки на всеки акаунт.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Всички значки, колекцията значки на един акаунт, после неговият списък за събиране"></a></td>
</tr>
<tr>
<td><strong>Значки на създатели (бета)</strong><br>Значките, които каналите дават за гледане по време на събитие: събират се в каналите от списъка ви и в тези, които следвате, щом го включите. Всяка значка се вижда и може да се използва само в канала на създателя си, не в целия Twitch. Показани са и значките на канала за абонати и за Bits, заедно с напредъка ви.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Значките на създатели от каналите на акаунт, после другите значки на един канал"></a></td>
</tr>
<tr>
<td><strong>Инвентар и вземане</strong><br>Награди за вземане, чакащи свързване на акаунта на издателя, и взети: „Вземи всички“ или автоматично вземане.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Инвентарът в Twitch и „Вземи всички“"></a></td>
</tr>
<tr>
<td><strong>Изключения, страна по страна</strong><br>Пренебрегнете кампания, Drop или значка, изключете категория или дума, поотделно за Drops, значки или точки на канала; пропусната кампания казва защо. Един канал може да се изключи навсякъде.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Изключени категория и дума, после изключена страна"></a></td>
</tr>
<tr>
<td><strong>Вашите канали</strong><br>Добавяйте ги чрез търсенето в Twitch, редактирайте няколко наведнъж, импортирайте списък, този на друг акаунт или следваните канали; ред на гледане и цел за всеки канал. „Смяна“ напуска гледания канал, временно или завинаги.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Канал, добавен чрез търсенето в Twitch"></a></td>
</tr>
<tr>
<td><strong>Точки на канала</strong><br>Бонус сандъци, рейдове, моменти, серии гледания, присъствие в чата; 3 стрийма едновременно, докато се събира Drop. Серията гледания се спасява след пропуснато излъчване.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Канал от списъка, гледан заради Drop и заради точките на канала си"></a></td>
</tr>
<tr>
<td><strong>Прогнози</strong><br>Залагайте по стратегия или по своя таблица за залози, в определен момент или щом условията ви са изпълнени, или на изхода с избраното от вас заглавие. Влиянието на собствения ви залог върху коефициента се отчита, а лимит на загубите спира залозите в канала. Виртуалните стратегии изпробват други настройки, без да харчат точките ви на канала, а подробна история пази всяка прогноза. По подразбиране е изключено.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Стратегиите за залагане, нова, създадена от таблица за залози, после историята на залозите"></a></td>
</tr>
<tr>
<td><strong>Спам с точки на канала</strong><br>Разменете персонализирана награда на канал до 25 пъти подред, като всяка серия е в Дневника.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="Награда, разменена 10 пъти, появяваща се в чата на канала"></a></td>
</tr>
<tr>
<td><strong>Приложи към други акаунти</strong><br>Промяна, направена в един акаунт, се прави отново в отметнатите акаунти, без да се променя нищо друго. Копирайте наведнъж настройките на друг акаунт или експортирайте във файл избраните от вас акаунти и настройки.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Променена настройка, после приложена към два други акаунта"></a></td>
</tr>
<tr>
<td><strong>Дневник</strong><br>Всяко събитие, всяка заявка и, ако искате, всяка прогноза, филтрирани по акаунт, ниво и тип, експортирани като CSV или JSON. Съобщението за грешка казва какво се случва и води до подробностите.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Техническите логове на Дневника, филтрирани, после копирани"></a></td>
</tr>
<tr>
<td><strong>Статистика</strong><br>Точки на канала, Drops, гледано време и прогнози за 7, 30 или 90 дни и кривата на точките на всеки канал.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="Статистиката за 30 дни, после кривата на точките на канал"></a></td>
</tr>
<tr>
<td><strong>Вашата статистика в ttv-alerts.com</strong><br>По желание: гледани минути, спечелени точки и взети Drops по час, достъпни отдалеч, и състоянието на Twitch Miner на живо на телефона, компютъра и в разширението. Twitch Miner изпраща какво прави всеки акаунт (състоянието му, какво гледа, напредъка на кампаниите му и проблемите му) на всеки 15 минути и по-рано, когато акаунт е поставен на пауза или има проблем. Там се показва с името от „Име, показвано в Twitch Alerts“, никога с името на компютъра.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="Акаунтът в ttv-alerts.com в настройките на приложението, после „Синхронизиране с Twitch Alerts“ на акаунт"></a></td>
</tr>
<tr>
<td><strong>Известия</strong><br>Discord, Telegram, ntfy и уебхукове: пълни, кратки или ваши собствени съобщения с преглед на живо и споменаване на роля или член в Discord, за всеки акаунт и на собствен език. Обобщение на деня идва като изображение или като текст.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Форматите на съобщенията: обикновен, компактен или персонализиран"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Приложение с таблото в страничната лента на Home Assistant и интеграция със сензорите, събитията и действията на всеки акаунт. С интеграцията страничната лента показва собствената икона на Twitch Miner.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner в страничната лента на Home Assistant"></a></td>
</tr>
<tr>
<td><strong>Локален API и отдалечен достъп</strong><br>Токени със собствени разрешения, подписани уебхукове и поток от събития на живо; таблото на телефона ви чрез Cloudflare Quick Tunnel или Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Отдалечен достъп, отворен чрез Cloudflare Quick Tunnel, с адреса и QR кода му"></a></td>
</tr>
<tr>
<td><strong>На компютъра или на сървър</strong><br>Linux, Windows и macOS или Docker, NAS, Raspberry Pi или systemd: едно и също табло, около 80 МБ памет с 5 акаунта. Компютърът остава буден, докато акаунт фарми; на сървър избирате паролата в браузъра си.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="Настолното приложение и таблото на Docker, всяко предлагащо своето обновление"></a></td>
</tr>
<tr>
<td><strong>Сигурно по подразбиране</strong><br>Без парола за Twitch, сесии, шифровани на диска, парола за приложението по избор, подписани обновления, инсталирани, когато вие решите.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Зададена парола за приложението, приложението заключено, после отключено"></a></td>
</tr>
<tr>
<td><strong>29 езика</strong><br>Светла и тъмна тема, икона в системната област, известия на работния плот; всяка страница помни как сте я оставили. Размер на интерфейса от 80 до 150 % в настолното приложение.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Езици, светла и тъмна тема, известие на работния плот и стартиране със системата"></a></td>
</tr>
</table>

> [!NOTE]
> Влизането в акаунт в [ttv-alerts.com](https://ttv-alerts.com), в **Настройки на приложението › Twitch Alerts › Акаунт в Twitch Alerts**,
> е по желание: то дава каталога с Drops на всеки 2 минути и статистиката ви в ttv-alerts.com.
> Какво изпраща приложението и кога: [Сигурност и поверителност](../wiki/security-and-privacy.md).

## <a name="download"></a>Изтегляне

| Windows | macOS | Linux | Сървър |
|---|---|---|---|
| [Инсталатор](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [преносим](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [инсталатор](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [преносим](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Образ на диск](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 или по-нова, Intel и Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux сървър](../wiki/linux-server.md)<br><sub>amd64 и arm64</sub> |

<details>
<summary><strong>macOS</strong>: първото стартиране</summary>

Версията за macOS не е нотаризирана: първия път отворете приложението, после отидете в
**System Settings › Privacy & Security** и щракнете върху **Open Anyway**. Команди в терминала,
папки с данни и деинсталиране: [Инсталиране](../wiki/install.md).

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

`docker compose up -d`, после отворете <http://localhost:8080> веднага: първият, който го отвори, избира паролата.
Всички променливи, HTTPS зад обратен прокси, единен вход и ръководства за NAS:
[Docker](../wiki/docker.md).

</details>

## Документация

| | |
|---|---|
| **Първи стъпки** | [Инсталиране](../wiki/install.md) · [Добавяне на акаунт](../wiki/add-an-account.md) · [На телефона](../wiki/phone.md) · [Обновяване](../wiki/update.md) |
| **Събиране** | [Drops & значки](../wiki/drops-and-badges.md) · [Точки на канала](../wiki/channel-points.md) · [Дневник и статистика](../wiki/journal-and-statistics.md) · [Известия](../wiki/notifications.md) · [Акаунт в Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **На сървър** | [Docker](../wiki/docker.md) · [Обратен прокси и SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux сървър](../wiki/linux-server.md) |
| **Скриптове** | [Локален API и отдалечен достъп](../wiki/local-api-and-remote-access.md) · [Компилиране от изходния код](../wiki/build-from-source.md) |
| **Помощ** | [Често задавани въпроси](../wiki/faq.md) · [Как работи](../wiki/how-it-works.md) · [Сигурност и поверителност](../wiki/security-and-privacy.md) · [Сравнение](../wiki/comparison.md) |

> [!WARNING]
> Този проект не е свързан с Twitch. Автоматизирането на акаунт може да наруши условията
> на Twitch или правилата на дадена кампания.

От екипа на [**Twitch Alerts 🔔**](https://ttv-alerts.com) и
[**Kick Alerts 🔔**](https://kick-alerts.com), ботовете за Discord, които обявяват излъчвания на живо и
кампании за Drops. [AGPL-3.0](../../LICENSE). Вдъхновен от [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
и техните разклонения.
