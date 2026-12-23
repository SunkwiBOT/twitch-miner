<p align="center">
  <img src="../../ui/public/app-mark.svg" width="112" height="112" alt="A Twitch Miner logója">
</p>

<h1 align="center">Twitch Miner</h1>

<p align="center">
  <strong>Twitch-Dropokat, jelvényeket és csatornapontokat gyűjt annyi fiókon, amennyit csak akarsz, böngésző és nyitott Twitch-lap nélkül.</strong><br>
  Asztali alkalmazás Linuxra, Windowsra és macOS-re, vagy ugyanaz a webes irányítópult Dockeren, NAS-on, Raspberry Pi-on vagy Home Assistantben.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Legújabb kiadás"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Letöltések"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Platformok: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Docker-image amd64 és arm64 architektúrára"></a>
  <a href="https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant-alkalmazás"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-9146FF" alt="MIT licenc"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Megtekintések">
</p>

<p align="center">
  <a href="https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps"><img src="https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg" alt="Add hozzá a tárolót a Home Assistant példányodhoz"></a>
</p>

<p align="center">
  <a href="#download"><strong>Letöltés</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Próbáld ki a demót</a> •
  <a href="../wiki/README.md">Dokumentáció</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Hiba jelentése</a>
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
  <strong>Magyar</strong> ·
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
  <img src="../media/en/presentation.avif" alt="A Twitch Miner videós bemutatója">
</p>

## Funkciók

| Funkció | Működés közben |
|---|---|
| **Sok fiók, egy alkalmazás**<br>Minden fiók azt gyűjti, amit a kapcsolói bekapcsolva hagynak: Dropok, jelvények, csatornapontok. Az Áttekintés oldala megmutatja, mit néz most, mi következik és miért. A Kezdőlap mutatja a kampányt, amelyet az egyes fiókok farmolnak, a dátumait és a folyamatjelzőjét. | <img src="../media/en/accounts-mining.avif" width="320" alt="Három fiók gyűjt egyszerre a kezdőlapon"> |
| **Mit gyűjtsön, sorrendben**<br>Fiókonként egy gyűjtési lista: prioritási kategóriák, birtokolt Steam-játékok, előfizetés szükséges, jelvények és küldetések, játékbeli tárgyak, hangulatjelek, összekapcsolt és nem összekapcsolt kategóriák. Húzd a sorokat, kapcsolj ki egyet, vagy csak a kitűzött kampányaidat tartsd meg. A kampány sávjában minden jutalomnak saját szakasza van: mutasson rá a perceiért és az állapotáért. | <img src="../media/en/drops-order.avif" width="320" alt="A gyűjtési sorrend: egy áthelyezett kampány, egy hozzáadott kategória, majd egy elsőként gyűjtött kampány"> |
| **Elsőként a Steam-játékaid**<br>Kapcsold össze a Steam-fiókjaidat a ttv-alerts.com oldalon, vagy add meg a saját Steam Web API-kulcsodat: a birtokolt játékaid kampányai saját sort kapnak a gyűjtési listán, és értesítést kapsz, ha valamelyik már nem fejezhető be időben. Az egyetlen összekapcsolt Steam-fiók magától kiválasztódik. | <img src="../media/en/steam-games.avif" width="320" alt="Egy Steam-fiók és a birtokolt játékai, majd a „Birtokolt Steam-játékok” sor"> |
| **Minden kampány és jelvény**<br>Minden futó Dropkampány és minden globális chatjelvény, naptárként vagy kártyákként, kereséssel, szűrőkkel és az egyes kampányok adatlapjával. Minden kampány mutatja a kezdő és záró dátumát és a hátralévő időt; egy jutalom azt, hány előfizetést kér. | <img src="../media/en/drops-catalogue.avif" width="320" alt="A Dropok és jelvények oldal naptárnézetben, a kártyák, majd egy kampány adatlapja"> |
| **Jelvények és küldetések (béta)**<br>Drop-jelvények, Twitch-küldetések, fejlődések és Recap-jelvények, a te sorrendedben gyűjtve; minden fiók jelvénygyűjteménye. | <img src="../media/en/badges.avif" width="320" alt="Az összes jelvény, egy fiók jelvénygyűjteménye, majd a gyűjtési listája"> |
| **Raktár és begyűjtés**<br>Begyűjthető jutalmak, a kiadói fiók összekapcsolására várók és a begyűjtöttek: „Összes begyűjtése”, vagy automatikus begyűjtés. | <img src="../media/en/drops-inventory.avif" width="320" alt="A Twitch-Dropraktár és az „Összes begyűjtése”"> |
| **Kizárások, oldalanként**<br>Hagyj figyelmen kívül egy kampányt, egy Dropot vagy egy jelvényt, zárj ki egy kategóriát vagy egy szót, külön a Dropokra, a jelvényekre vagy a csatornapontokra; a kihagyott kampány megmondja, miért. | <img src="../media/en/exclusions.avif" width="320" alt="Egy kizárt kategória és egy kizárt szó, majd egy kikapcsolt oldal"> |
| **A csatornáid**<br>Add hozzá őket a Twitch-keresővel, szerkessz többet egyszerre, importálj egy listát, egy másik fiók listáját vagy a követett csatornákat; nézési sorrend és csatornánként egy cél. | <img src="../media/en/streamer-add.avif" width="320" alt="A Twitch-keresővel hozzáadott csatorna"> |
| **Csatornapontok**<br>Bónuszládák, raidek, pillanatok, nézési sorozatok, előrejelzések, jelenlét a chatben; 3 adás egyszerre, miközben egy Dropot gyűjt. | <img src="../media/en/drops-streamers-first.avif" width="320" alt="A listán szereplő csatorna, amelyet egy Dropért és a csatornapontjaiért is néz"> |
| **Csatornapont-spam**<br>Válts be egy csatorna egyedi jutalmát legfeljebb 25-ször egymás után, minden sorozat a Naplóban. | <img src="../media/en/spam-points.avif" width="320" alt="10-szer beváltott jutalom, amely megjelenik a csatorna chatjében"> |
| **Alkalmazás más fiókokra**<br>Az egy fiókon végzett módosítás megtörténik a bejelölt fiókokon is, semmi más nem változik. | <img src="../media/en/apply-to-accounts.avif" width="320" alt="Egy módosított beállítás, majd alkalmazása két másik fiókra"> |
| **Napló**<br>Minden esemény és minden kérés, fiók, szint és típus szerint szűrve, CSV-be vagy JSON-ba exportálva. | <img src="../media/en/journal-requests.avif" width="320" alt="A Napló Rendszernapló lapja, szűrve, majd kimásolva"> |
| **Statisztika**<br>Csatornapontok, Dropok, nézési idő és előrejelzések 7, 30 vagy 90 napra, és minden csatorna pontgörbéje. | <img src="../media/en/stats.avif" width="320" alt="A Statisztika 30 napra, majd egy csatorna pontgörbéje"> |
| **A statisztikáid a ttv-alerts.com oldalon**<br>Nem kötelező: nézési percek, szerzett pontok és begyűjtött Dropok óráról órára, távolról megtekinthetően, és a Twitch Miner élő állapota a telefonodon, a számítógépeden és a bővítményben. A Twitch Miner 15 percenként elküldi, mit csinál minden fiók (az állapotát, mit néz, a kampányai haladását és a problémáit), és hamarabb, ha egy fiók szünetel vagy problémája van. Ott az „A(z) Twitch Alerts szolgáltatásban megjelenő név” beállításban megadott néven jelenik meg, soha nem a számítógép nevén. | <img src="../media/en/site-stats.avif" width="320" alt="A ttv-alerts.com-fiók az alkalmazásbeállításokban, majd egy fiók „Szinkronizálás a Twitch Alerts szolgáltatással” kapcsolója"> |
| **Értesítések**<br>Discord, Telegram és webhookok: teljes, tömör vagy saját üzenetek élő előnézettel, fiókonként és a saját nyelvükön. | <img src="../media/en/notifications.avif" width="320" alt="Az üzenetformátumok: normál, tömörített vagy egyéni"> |
| **Home Assistant**<br>Egy alkalmazás az irányítópulttal a Home Assistant oldalsávjában, és egy integráció minden fiók érzékelőivel, eseményeivel és műveleteivel. Az integrációval az oldalsáv a Twitch Miner saját ikonját mutatja. | <img src="../media/en/home-assistant.avif" width="320" alt="A Twitch Miner a Home Assistant oldalsávjában"> |
| **Helyi API és távoli hozzáférés**<br>Saját jogosultságú tokenek, aláírt webhookok és élő eseményfolyam; az irányítópult a telefonodon a Cloudflare Quick Tunnelen vagy a Tailscale-en keresztül. | <img src="../media/en/remote-access.avif" width="320" alt="Cloudflare Quick Tunnelen keresztül megnyitott távoli hozzáférés a címével és QR-kódjával"> |
| **Asztalon vagy szerveren**<br>Linux, Windows és macOS, vagy Docker, NAS, Raspberry Pi vagy systemd: ugyanaz az irányítópult, fiókonként nagyjából 3 MB memória. | <img src="../media/en/updates.avif" width="320" alt="Az asztali alkalmazás és a Docker-irányítópult, mindkettő felajánlja a frissítését"> |
| **Alapból biztonságos**<br>Nincs Twitch-jelszó, a munkamenetek titkosítva vannak a lemezen, opcionális alkalmazásjelszó, aláírt frissítések, amelyek akkor települnek, amikor te mondod. | <img src="../media/en/security-lock.avif" width="320" alt="Beállított alkalmazásjelszó, a zárolt alkalmazás, majd feloldása"> |
| **29 nyelv**<br>Világos és sötét téma, tálcaikon, asztali értesítések; minden oldal megjegyzi, hogyan hagytad. 80 és 150 % közötti felületméret az asztali alkalmazásban. | <img src="../media/en/basics.avif" width="320" alt="Nyelvek, világos és sötét téma, egy asztali értesítés és indítás a rendszerrel"> |

> [!NOTE]
> A bejelentkezés egy [ttv-alerts.com](https://ttv-alerts.com)-fiókba, az
> **Alkalmazásbeállítások › Twitch Alerts › Twitch Alerts-fiók** helyen, nem kötelező: 2 percenként
> frissülő Dropkatalógust és a statisztikáidat hozza a ttv-alerts.com oldalon. Mit küld az alkalmazás,
> és mikor: [Biztonság és adatvédelem](../wiki/security-and-privacy.md).

## <a name="download"></a>Letöltés

| Windows | macOS | Linux | Szerver |
|---|---|---|---|
| [Telepítő](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [hordozható](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [telepítő](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [hordozható](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Lemezkép](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 vagy újabb, Intel és Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux-szerver](../wiki/linux-server.md)<br><sub>amd64 és arm64</sub> |

<details>
<summary><strong>macOS</strong>: az első indítás</summary>

A macOS-es build nincs hitelesítve (notarization). Első alkalommal nyisd meg az
alkalmazást: a macOS letiltja. Ezután menj a **Rendszerbeállítások › Adatvédelem és
biztonság** részhez, és kattints a **Megnyitás mindenképp** gombra. Terminálparancsok, adatmappák és
eltávolítás: [Telepítés](../wiki/install.md).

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
      MINER_PASSWORD: "change-me"   # kötelező: a saját jelszavad, legalább 12 karakter
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, majd nyisd meg a <http://localhost:8080> címet, és írd be a jelszót. Az összes
változó, HTTPS fordított proxy mögött, egyszeri bejelentkezés és NAS-útmutatók:
[Docker](../wiki/docker.md).

</details>

## Dokumentáció

| | |
|---|---|
| **Első lépések** | [Telepítés](../wiki/install.md) · [Fiók hozzáadása](../wiki/add-an-account.md) · [Frissítés](../wiki/update.md) |
| **Gyűjtés** | [Dropok & jelvények](../wiki/drops-and-badges.md) · [Csatornapontok](../wiki/channel-points.md) · [Napló & statisztika](../wiki/journal-and-statistics.md) · [Értesítések](../wiki/notifications.md) · [Twitch Alerts-fiók](../wiki/twitch-alerts-account.md) |
| **Futtatás szerveren** | [Docker](../wiki/docker.md) · [Fordított proxy & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux-szerver](../wiki/linux-server.md) |
| **Szkriptek** | [Helyi API & távoli hozzáférés](../wiki/local-api-and-remote-access.md) · [Fordítás forráskódból](../wiki/build-from-source.md) |
| **Súgó** | [Gyakori kérdések](../wiki/faq.md) · [Hogyan működik](../wiki/how-it-works.md) · [Biztonság & adatvédelem](../wiki/security-and-privacy.md) · [Összehasonlítás](../wiki/comparison.md) |

> [!WARNING]
> Ez a projekt nem áll kapcsolatban a Twitchcsel. Egy fiók automatizálása sértheti a Twitch
> felhasználási feltételeit vagy egy kampány szabályait.

A [**Twitch Alerts 🔔**](https://ttv-alerts.com) és a
[**Kick Alerts 🔔**](https://kick-alerts.com) csapatától, amelyek élő adásokat és
Dropkampányokat bejelentő Discord-botok. [MIT](../../LICENSE). Ihlette: [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
és a forkjaik.
