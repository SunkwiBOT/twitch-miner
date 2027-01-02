<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="A Twitch Miner logója">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Próbáld ki a demót</a></h3>

<p align="center">
  <strong>Twitch-Dropokat, jelvényeket és csatornapontokat gyűjt annyi fiókon, amennyit csak akarsz, böngésző és nyitott Twitch-lap nélkül.</strong><br>
  Asztali alkalmazás Linuxra, Windowsra és macOS-re, vagy ugyanaz a webes irányítópult Dockeren, NAS-on, Raspberry Pi-on vagy Home Assistantben. <strong>Kis erőforrásigény: 100 MB RAM alatt</strong>.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Legújabb kiadás"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Letöltések"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Platformok: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Docker-image amd64 és arm64 architektúrára"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant-alkalmazás"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="AGPL-3.0 licenc"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Megtekintések">
</p>

<p align="center">
  <a href="#download"><strong>Letöltés</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Próbáld ki a demót</a> •
  <a href="../wiki/README.md">Dokumentáció</a> •
  <a href="#home-assistant">Home Assistant</a> •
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="A Twitch Miner videós bemutatója"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Melyikre van szükségem?**

| Alkalmazás | Integráció |
|---|---|
| A Twitch Miner futtatása a Home Assistant gépén. Home Assistant OS szükséges hozzá. | A Twitch Miner megjelenítése és vezérlése a Home Assistantban, bárhol is fut: az alkalmazásban, Dockerben, NAS-on vagy egy másik számítógépen. |
| [![Alkalmazás Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integráció Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Együtt működnek: az alkalmazás futtatja a Twitch Miner programot, az integráció pedig elérhetővé teszi a fiókjait az irányítópultjaidon és az automatizálásaidban.

## Funkciók

<table>
<tr><th>Funkció</th><th width="346">Működés közben</th></tr>
<tr>
<td><strong>Sok fiók, egy alkalmazás</strong><br>Minden fiók azt gyűjti, amit a kapcsolói bekapcsolva hagynak: Dropok, jelvények, csatornapontok. Az Áttekintés oldala megmutatja, mit néz most, mi következik és miért. A Kezdőlap mutatja a kampányt, amelyet az egyes fiókok farmolnak, a dátumait és a folyamatjelzőjét.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Három fiók gyűjt egyszerre a kezdőlapon"></a></td>
</tr>
<tr>
<td><strong>Mit gyűjtsön, sorrendben</strong><br>Fiókonként egy gyűjtési lista: prioritási kategóriák, birtokolt Steam-játékok, előfizetés szükséges, jelvények és küldetések, játékbeli tárgyak, hangulatjelek, összekapcsolt és nem összekapcsolt kategóriák. Húzd a sorokat, kapcsolj ki egyet, vagy csak a kitűzött kampányaidat tartsd meg. A nem összekapcsolt kategóriák a prioritási kategóriáidra korlátozhatók. A kampány sávjában minden jutalomnak saját szakasza van: mutasson rá a perceiért és az állapotáért.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="A gyűjtési sorrend: egy áthelyezett kampány, egy hozzáadott kategória, majd egy elsőként gyűjtött kampány"></a></td>
</tr>
<tr>
<td><strong>Elsőként a Steam-játékaid</strong><br>Kapcsold össze a Steam-fiókjaidat a ttv-alerts.com oldalon, vagy add meg a saját Steam Web API-kulcsodat: a birtokolt játékaid kampányai saját sort kapnak a gyűjtési listán, és értesítést kapsz, ha valamelyik már nem fejezhető be időben. Az egyetlen összekapcsolt Steam-fiók magától kiválasztódik.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Egy Steam-fiók és a birtokolt játékai, majd a „Birtokolt Steam-játékok” sor"></a></td>
</tr>
<tr>
<td><strong>Minden kampány és jelvény</strong><br>Minden futó Dropkampány és minden globális chatjelvény, naptárként vagy kártyákként, kereséssel, szűrőkkel és az egyes kampányok adatlapjával. Minden kampány mutatja a kezdő és záró dátumát és a hátralévő időt; egy jutalom azt, hány előfizetést kér.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="A Dropok és jelvények oldal naptárnézetben, a kártyák, majd egy kampány adatlapja"></a></td>
</tr>
<tr>
<td><strong>Jelvények és küldetések (béta)</strong><br>Drop-jelvények, Twitch-küldetések, fejlődések és Recap-jelvények, a te sorrendedben gyűjtve; minden fiók jelvénygyűjteménye.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Az összes jelvény, egy fiók jelvénygyűjteménye, majd a gyűjtési listája"></a></td>
</tr>
<tr>
<td><strong>Alkotói jelvények (béta)</strong><br>Azok a jelvények, amelyeket a csatornák egy esemény alatt a nézésért adnak: a listád csatornáin és a követett csatornáidon gyűjti, amint bekapcsolod. Minden jelvény csak az alkotója csatornáján látszik és használható, nem az egész Twitchen. A csatorna feliratkozói és Bits-jelvényei is láthatók, a haladásoddal együtt.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Egy fiók csatornáinak alkotói jelvényei, majd egy csatorna többi jelvénye"></a></td>
</tr>
<tr>
<td><strong>Raktár és begyűjtés</strong><br>Begyűjthető jutalmak, a kiadói fiók összekapcsolására várók és a begyűjtöttek: „Összes begyűjtése”, vagy automatikus begyűjtés.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="A Twitch-Dropraktár és az „Összes begyűjtése”"></a></td>
</tr>
<tr>
<td><strong>Kizárások, oldalanként</strong><br>Hagyj figyelmen kívül egy kampányt, egy Dropot vagy egy jelvényt, zárj ki egy kategóriát vagy egy szót, külön a Dropokra, a jelvényekre vagy a csatornapontokra; a kihagyott kampány megmondja, miért. Egy csatorna mindenhonnan kihagyható.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Egy kizárt kategória és egy kizárt szó, majd egy kikapcsolt oldal"></a></td>
</tr>
<tr>
<td><strong>A csatornáid</strong><br>Add hozzá őket a Twitch-keresővel, szerkessz többet egyszerre, importálj egy listát, egy másik fiók listáját vagy a követett csatornákat; nézési sorrend és csatornánként egy cél. A „Váltás” elhagyja a nézett csatornát, egy időre vagy végleg.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="A Twitch-keresővel hozzáadott csatorna"></a></td>
</tr>
<tr>
<td><strong>Csatornapontok</strong><br>Bónuszládák, raidek, pillanatok, nézési sorozatok, jelenlét a chatben; 3 adás egyszerre, miközben egy Dropot gyűjt. A nézési sorozat egy kihagyott közvetítés után is megmenthető.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="A listán szereplő csatorna, amelyet egy Dropért és a csatornapontjaiért is néz"></a></td>
</tr>
<tr>
<td><strong>Előrejelzések</strong><br>Fogadj stratégiával vagy saját fogadási táblázattal, megadott időpontban vagy amint teljesülnek a feltételeid, illetve az általad választott című kimenetelre. A saját téted hatása a szorzóra beleszámít, a veszteségkorlát pedig leállítja a fogadást egy csatornán. A virtuális stratégiák más beállításokat próbálnak ki a csatornapontjaid elköltése nélkül, a részletes előzmények pedig minden előrejelzést megőriznek. Alapból ki van kapcsolva.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="A fogadási stratégiák, egy új fogadási táblázatból, majd a fogadások előzményei"></a></td>
</tr>
<tr>
<td><strong>Csatornapont-spam</strong><br>Válts be egy csatorna egyedi jutalmát legfeljebb 25-ször egymás után, minden sorozat a Naplóban.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="10-szer beváltott jutalom, amely megjelenik a csatorna chatjében"></a></td>
</tr>
<tr>
<td><strong>Alkalmazás más fiókokra</strong><br>Az egy fiókon végzett módosítás megtörténik a bejelölt fiókokon is, semmi más nem változik. Másold át egyszerre egy másik fiók beállításait, vagy exportáld fájlba a kiválasztott fiókokat és beállításokat.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Egy módosított beállítás, majd alkalmazása két másik fiókra"></a></td>
</tr>
<tr>
<td><strong>Napló</strong><br>Minden esemény, minden kérés és, ha szeretnéd, minden előrejelzés, fiók, szint és típus szerint szűrve, CSV-be vagy JSON-ba exportálva. A hibaüzenet megmondja, mi történik, és elvezet a részletekhez.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="A Napló Rendszernapló lapja, szűrve, majd kimásolva"></a></td>
</tr>
<tr>
<td><strong>Statisztika</strong><br>Csatornapontok, Dropok, nézési idő és előrejelzések 7, 30 vagy 90 napra, és minden csatorna pontgörbéje.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="A Statisztika 30 napra, majd egy csatorna pontgörbéje"></a></td>
</tr>
<tr>
<td><strong>A statisztikáid a ttv-alerts.com oldalon</strong><br>Nem kötelező: nézési percek, szerzett pontok és begyűjtött Dropok óráról órára, távolról megtekinthetően, és a Twitch Miner élő állapota a telefonodon, a számítógépeden és a bővítményben. A Twitch Miner 15 percenként elküldi, mit csinál minden fiók (az állapotát, mit néz, a kampányai haladását és a problémáit), és hamarabb, ha egy fiók szünetel vagy problémája van. Ott az „A(z) Twitch Alerts szolgáltatásban megjelenő név” beállításban megadott néven jelenik meg, soha nem a számítógép nevén.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="A ttv-alerts.com-fiók az alkalmazásbeállításokban, majd egy fiók „Szinkronizálás a Twitch Alerts szolgáltatással” kapcsolója"></a></td>
</tr>
<tr>
<td><strong>Értesítések</strong><br>Discord, Telegram, ntfy és webhookok: teljes, tömör vagy saját üzenetek élő előnézettel és egy Discord-rang vagy -tag megemlítésével, fiókonként és a saját nyelvükön. A nap összefoglalója képként vagy szövegként érkezik.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Az üzenetformátumok: normál, tömörített vagy egyéni"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Egy alkalmazás az irányítópulttal a Home Assistant oldalsávjában, és egy integráció minden fiók érzékelőivel, eseményeivel és műveleteivel. Az integrációval az oldalsáv a Twitch Miner saját ikonját mutatja.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="A Twitch Miner a Home Assistant oldalsávjában"></a></td>
</tr>
<tr>
<td><strong>Helyi API és távoli hozzáférés</strong><br>Saját jogosultságú tokenek, aláírt webhookok és élő eseményfolyam; az irányítópult a telefonodon a Cloudflare Quick Tunnelen vagy a Tailscale-en keresztül.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Cloudflare Quick Tunnelen keresztül megnyitott távoli hozzáférés a címével és QR-kódjával"></a></td>
</tr>
<tr>
<td><strong>Asztalon vagy szerveren</strong><br>Linux, Windows és macOS, vagy Docker, NAS, Raspberry Pi vagy systemd: ugyanaz az irányítópult. Kis erőforrásigény: 100 MB RAM alatt. A számítógép ébren marad, amíg egy fiók gyűjt; szerveren a jelszót a böngésződben választod ki.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="Az asztali alkalmazás és a Docker-irányítópult, mindkettő felajánlja a frissítését"></a></td>
</tr>
<tr>
<td><strong>Alapból biztonságos</strong><br>Nincs Twitch-jelszó, a munkamenetek titkosítva vannak a lemezen, opcionális alkalmazásjelszó, aláírt frissítések, amelyek akkor települnek, amikor te mondod.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Beállított alkalmazásjelszó, a zárolt alkalmazás, majd feloldása"></a></td>
</tr>
<tr>
<td><strong>29 nyelv</strong><br>Világos és sötét téma, tálcaikon, asztali értesítések; minden oldal megjegyzi, hogyan hagytad. 80 és 150 % közötti felületméret az asztali alkalmazásban.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Nyelvek, világos és sötét téma, egy asztali értesítés és indítás a rendszerrel"></a></td>
</tr>
</table>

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
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, majd azonnal nyisd meg a <http://localhost:8080> címet: a jelszót az választja ki, aki először megnyitja.
Az összes változó, HTTPS fordított proxy mögött, egyszeri bejelentkezés és NAS-útmutatók:
[Docker](../wiki/docker.md).

</details>

## Dokumentáció

| | |
|---|---|
| **Első lépések** | [Telepítés](../wiki/install.md) · [Fiók hozzáadása](../wiki/add-an-account.md) · [Telefonon](../wiki/phone.md) · [Frissítés](../wiki/update.md) |
| **Gyűjtés** | [Dropok & jelvények](../wiki/drops-and-badges.md) · [Csatornapontok](../wiki/channel-points.md) · [Napló & statisztika](../wiki/journal-and-statistics.md) · [Értesítések](../wiki/notifications.md) · [Twitch Alerts-fiók](../wiki/twitch-alerts-account.md) |
| **Futtatás szerveren** | [Docker](../wiki/docker.md) · [Fordított proxy & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux-szerver](../wiki/linux-server.md) |
| **Szkriptek** | [Helyi API & távoli hozzáférés](../wiki/local-api-and-remote-access.md) · [Fordítás forráskódból](../wiki/build-from-source.md) |
| **Súgó** | [Gyakori kérdések](../wiki/faq.md) · [Hogyan működik](../wiki/how-it-works.md) · [Biztonság & adatvédelem](../wiki/security-and-privacy.md) · [Összehasonlítás](../wiki/comparison.md) |

> [!WARNING]
> Ez a projekt nem áll kapcsolatban a Twitchcsel. Egy fiók automatizálása sértheti a Twitch
> felhasználási feltételeit vagy egy kampány szabályait.

A [**Twitch Alerts 🔔**](https://ttv-alerts.com) és a
[**Kick Alerts 🔔**](https://kick-alerts.com) csapatától, amelyek élő adásokat és
Dropkampányokat bejelentő Discord-botok. [AGPL-3.0](../../LICENSE). Ihlette: [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
és a forkjaik.
