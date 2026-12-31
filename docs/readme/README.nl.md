<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Logo van Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">De demo proberen</a></h3>

<p align="center">
  <strong>Farm Twitch Drops, badges en kanaalpunten met zoveel accounts als je wilt, zonder browser en zonder open Twitch-tabblad.</strong><br>
  Een desktop-app voor Linux, Windows en macOS, of hetzelfde webdashboard op Docker, een NAS, een Raspberry Pi of Home Assistant, <strong>vanaf ongeveer 50 MB RAM</strong> op een server.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Nieuwste release"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Downloads"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Platforms: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Docker-image voor amd64 en arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant-app"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="AGPL-3.0-licentie"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Weergaven">
</p>

<p align="center">
  <a href="#download"><strong>Downloaden</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">De demo proberen</a> •
  <a href="../wiki/README.md">Documentatie</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Bug melden</a>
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
  <strong>Nederlands</strong> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.ru.md">Русский</a> ·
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Video-overzicht van Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Welke heb ik nodig?**

| App | Integratie |
|---|---|
| Draait Twitch Miner op de machine van Home Assistant. Vereist Home Assistant OS. | Toont en bedient Twitch Miner in Home Assistant, waar het ook draait: in de app, in Docker, op een NAS of op een andere computer. |
| [![App Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integratie Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Ze werken samen: de app draait Twitch Miner en de integratie brengt de accounts ervan naar je dashboards en automatiseringen.

## Functies

<table>
<tr><th>Functie</th><th width="346">In actie</th></tr>
<tr>
<td><strong>Veel accounts, één app</strong><br>Elk account farmt wat zijn schakelaars aan laten: Drops, badges, kanaalpunten. Zijn Overzicht toont wat het nu bekijkt, wat er daarna komt en waarom. De Home-pagina toont de campagne die elk account farmt, de data en de voortgangsbalk.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Drie accounts die tegelijk farmen, op de pagina Home"></a></td>
</tr>
<tr>
<td><strong>Wat te farmen, op volgorde</strong><br>Een farmlijst per account: prioriteitscategorieën, Steam-games in bezit, abonnement vereist, badges en quests, in-game-items, emotes, gekoppelde en niet-gekoppelde categorieën. Sleep de rijen, zet er een uit, houd alleen je vastgezette campagnes. Niet-gekoppelde categorieën kun je beperken tot je prioriteitscategorieën. De balk van een campagne heeft een stuk per beloning: wijs er een aan voor de minuten en de status.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="De farmvolgorde: een campagne verplaatst, een categorie toegevoegd, daarna een campagne die eerst wordt gefarmd"></a></td>
</tr>
<tr>
<td><strong>Eerst je Steam-games</strong><br>Koppel je Steam-accounts op ttv-alerts.com, of vul je eigen Steam Web API-sleutel in: de campagnes van de games die je bezit krijgen een eigen rij in de farmlijst, en je hoort het wanneer er een niet meer op tijd kan worden voltooid. Het enige gekoppelde Steam-account wordt vanzelf gekozen.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Een Steam-account en zijn games in bezit, daarna de rij „Steam-games in bezit”"></a></td>
</tr>
<tr>
<td><strong>Elke campagne en badge</strong><br>Elke lopende Drops-campagne en elke globale chatbadge, als kalender of als kaarten, met zoekfunctie, filters en de details van elke campagne. Elke campagne toont de begin- en einddatum en de resterende tijd; een beloning, hoeveel abonnementen ze vraagt.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="De pagina Drops & badges als kalender, de kaarten, daarna de details van een campagne"></a></td>
</tr>
<tr>
<td><strong>Badges en quests (bèta)</strong><br>Badge-Drops, Twitch-quests, evoluties en Recap-badges, gefarmd in jouw volgorde; de badgecollectie van elk account.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Alle badges, de badgecollectie van een account, daarna de farmlijst ervan"></a></td>
</tr>
<tr>
<td><strong>Creatorbadges (bèta)</strong><br>De badges die kanalen tijdens een evenement geven om naar ze te kijken, gefarmd op de kanalen van je lijst en die je volgt zodra je het aanzet. Elke badge is alleen te zien en te gebruiken op het kanaal van de creator, niet op heel Twitch. Ook de abonnee- en Bits-badges van een kanaal staan er, met je voortgang.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="De creatorbadges van de kanalen van een account, daarna de andere badges van een kanaal"></a></td>
</tr>
<tr>
<td><strong>Inventaris en claimen</strong><br>Beloningen om te claimen, wachtend op koppeling van het uitgeversaccount, en geclaimd: „Alles claimen”, of automatisch geclaimd.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="De Twitch-inventaris en „Alles claimen”"></a></td>
</tr>
<tr>
<td><strong>Uitsluitingen, naast elkaar</strong><br>Negeer een campagne, een Drop of een badge, sluit een categorie of een woord uit, apart voor Drops, badges of kanaalpunten; een weggelaten campagne zegt waarom. Een kanaal kan overal worden weggelaten.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Een categorie en een woord uitgesloten, daarna een kant uitgezet"></a></td>
</tr>
<tr>
<td><strong>Je kanalen</strong><br>Voeg ze toe via de Twitch-zoekfunctie, bewerk er meerdere tegelijk, importeer een lijst, die van een ander account of de gevolgde kanalen; een kijkvolgorde en een doel per kanaal. "Wisselen" verlaat het bekeken kanaal, voor even of voorgoed.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Een kanaal toegevoegd via de Twitch-zoekfunctie"></a></td>
</tr>
<tr>
<td><strong>Kanaalpunten</strong><br>Bonuskisten, raids, momenten, kijkreeksen, aanwezigheid in de chat; 3 streams tegelijk terwijl een Drop wordt gefarmd. Een kijkreeks wordt gered na een gemiste stream.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Een kanaal uit de lijst, bekeken voor een Drop en voor zijn kanaalpunten"></a></td>
</tr>
<tr>
<td><strong>Voorspellingen</strong><br>Zet in met een strategie of je eigen inzettabel, op een vast moment of zodra aan je voorwaarden is voldaan, of op de uitkomst met de titel die je kiest. Het effect van je eigen inzet op de odds telt mee, en een verlieslimiet stopt het inzetten op een kanaal. Virtuele strategieën proberen andere instellingen zonder je kanaalpunten uit te geven, en een gedetailleerde geschiedenis bewaart elke voorspelling. Standaard uit.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="De inzetstrategieën, een nieuwe op basis van een inzettabel, daarna de geschiedenis van de inzetten"></a></td>
</tr>
<tr>
<td><strong>Kanaalpuntenspam</strong><br>Wissel een aangepaste beloning van een kanaal tot 25 keer achter elkaar in, elke reeks in het Journaal.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="Een beloning 10 keer ingewisseld, die in de chat van het kanaal verschijnt"></a></td>
</tr>
<tr>
<td><strong>Toepassen op andere accounts</strong><br>Een wijziging op één account, herhaald op de accounts die je aanvinkt, zonder iets anders aan te raken. Kopieer in één keer de instellingen van een ander account, of exporteer de accounts en instellingen die je kiest naar een bestand.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Een instelling gewijzigd, daarna toegepast op twee andere accounts"></a></td>
</tr>
<tr>
<td><strong>Journaal</strong><br>Elke gebeurtenis, elk verzoek en als je wilt elke voorspelling, gefilterd op account, niveau en type, geëxporteerd als CSV of JSON. Een foutmelding zegt wat er aan de hand is en leidt naar de details.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Het technisch logboek van het Journaal, gefilterd, daarna gekopieerd"></a></td>
</tr>
<tr>
<td><strong>Statistieken</strong><br>Kanaalpunten, Drops, kijktijd en voorspellingen over 7, 30 of 90 dagen, en de puntencurve van elk kanaal.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="De Statistieken over 30 dagen, daarna de puntencurve van een kanaal"></a></td>
</tr>
<tr>
<td><strong>Je statistieken op ttv-alerts.com</strong><br>Optioneel: kijkminuten, verdiende punten en geclaimde Drops per uur, op afstand te bekijken, en de livestatus van Twitch Miner op je telefoon, pc en extensie. Twitch Miner stuurt elke 15 minuten wat elk account doet (zijn status, wat het kijkt, de voortgang van zijn campagnes en zijn problemen), en eerder wanneer een account wordt gepauzeerd of een probleem heeft. Daar verschijnt het onder de naam uit „Naam op Twitch Alerts”, nooit onder de naam van de computer.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="Het ttv-alerts.com-account in de app-instellingen, daarna „Synchroniseren met Twitch Alerts” van een account"></a></td>
</tr>
<tr>
<td><strong>Meldingen</strong><br>Discord, Telegram, ntfy en webhooks: normale, compacte of je eigen berichten met een livevoorbeeld en een vermelding van een Discord-rol of -lid, per account en in een eigen taal. Een samenvatting van de dag komt als afbeelding of als tekst.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="De berichtformaten: normaal, compact of aangepast"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Een app met het dashboard in de zijbalk van Home Assistant, en een integratie met de sensoren, gebeurtenissen en acties van elk account. Met de integratie toont de zijbalk het eigen pictogram van Twitch Miner.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner in de zijbalk van Home Assistant"></a></td>
</tr>
<tr>
<td><strong>Lokale API en externe toegang</strong><br>Tokens met eigen rechten, ondertekende webhooks en een live gebeurtenissenstream; het dashboard op je telefoon via Cloudflare Quick Tunnel of Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Externe toegang geopend via een Cloudflare Quick Tunnel, met het adres en de QR-code"></a></td>
</tr>
<tr>
<td><strong>Desktop of server</strong><br>Linux, Windows en macOS, of Docker, een NAS, een Raspberry Pi of systemd: hetzelfde dashboard, ongeveer 80 MB geheugen met 5 accounts. De computer blijft wakker zolang een account farmt; op een server kies je het wachtwoord in je browser.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="De desktop-app en het Docker-dashboard, die elk hun update aanbieden"></a></td>
</tr>
<tr>
<td><strong>Standaard veilig</strong><br>Geen Twitch-wachtwoord, sessies versleuteld op schijf, een optioneel app-wachtwoord, ondertekende updates die worden geïnstalleerd wanneer jij dat zegt.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Een app-wachtwoord ingesteld, de app vergrendeld, daarna ontgrendeld"></a></td>
</tr>
<tr>
<td><strong>29 talen</strong><br>Licht en donker thema, een pictogram in het systeemvak, bureaubladmeldingen; elke pagina onthoudt hoe je haar hebt achtergelaten. Een interfacegrootte van 80 tot 150 % in de desktop-app.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Talen, licht en donker thema, een bureaubladmelding en starten met het systeem"></a></td>
</tr>
</table>

> [!NOTE]
> Inloggen op een [ttv-alerts.com](https://ttv-alerts.com)-account, via
> **App-instellingen › Twitch Alerts › Twitch Alerts-account**, is optioneel: het levert de
> Drops-catalogus elke 2 minuten en je statistieken op ttv-alerts.com. Wat de app verstuurt,
> en wanneer: [Beveiliging & privacy](../wiki/security-and-privacy.md).

## <a name="download"></a>Downloaden

| Windows | macOS | Linux | Server |
|---|---|---|---|
| [Installatieprogramma](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [portable](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [installatieprogramma](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [portable](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Schijfkopie](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 of nieuwer, Intel en Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux-server](../wiki/linux-server.md)<br><sub>amd64 en arm64</sub> |

<details>
<summary><strong>macOS</strong>: de eerste keer starten</summary>

De macOS-build is niet genotariseerd: open de app de eerste keer en sta hem daarna toe via
**Systeeminstellingen › Privacy en beveiliging** door op **Open toch** te klikken.
Terminalcommando's, gegevensmappen en verwijderen: [Installeren](../wiki/install.md).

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

`docker compose up -d`, open daarna meteen <http://localhost:8080>: wie het als eerste opent, kiest het wachtwoord.
Alle variabelen, HTTPS achter een reverse proxy, single sign-on en handleidingen voor NAS:
[Docker](../wiki/docker.md).

</details>

## Documentatie

| | |
|---|---|
| **Aan de slag** | [Installeren](../wiki/install.md) · [Een account toevoegen](../wiki/add-an-account.md) · [Op je telefoon](../wiki/phone.md) · [Bijwerken](../wiki/update.md) |
| **Farmen** | [Drops & badges](../wiki/drops-and-badges.md) · [Kanaalpunten](../wiki/channel-points.md) · [Journaal & statistieken](../wiki/journal-and-statistics.md) · [Meldingen](../wiki/notifications.md) · [Twitch Alerts-account](../wiki/twitch-alerts-account.md) |
| **Op een server draaien** | [Docker](../wiki/docker.md) · [Reverse proxy & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux-server](../wiki/linux-server.md) |
| **Scripts** | [Lokale API & externe toegang](../wiki/local-api-and-remote-access.md) · [Bouwen vanuit de broncode](../wiki/build-from-source.md) |
| **Hulp** | [Veelgestelde vragen](../wiki/faq.md) · [Hoe het werkt](../wiki/how-it-works.md) · [Beveiliging & privacy](../wiki/security-and-privacy.md) · [Vergelijking](../wiki/comparison.md) |

> [!WARNING]
> Dit project is niet gelieerd aan Twitch. Een account automatiseren kan in strijd zijn
> met de voorwaarden van Twitch of de regels van een campagne.

Van het team achter [**Twitch Alerts 🔔**](https://ttv-alerts.com) en
[**Kick Alerts 🔔**](https://kick-alerts.com), de Discord-bots die livestreams en
Drops-campagnes aankondigen. [AGPL-3.0](../../LICENSE). Geïnspireerd door [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
en hun forks.
