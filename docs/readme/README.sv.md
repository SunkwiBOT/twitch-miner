<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Logotyp för Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Prova demot</a></h3>

<p align="center">
  <strong>Farma Twitch Drops, emblem och kanalpoäng på så många konton du vill, utan webbläsare och utan någon öppen Twitch-flik.</strong><br>
  En skrivbordsapp för Linux, Windows och macOS, eller samma webbaserade instrumentpanel på Docker, en NAS, en Raspberry Pi eller Home Assistant, <strong>från cirka 50 MB RAM</strong> på en server.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Senaste versionen"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Nedladdningar"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Plattformar: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Docker-avbild för amd64 och arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant-app"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="AGPL-3.0-licens"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Visningar">
</p>

<p align="center">
  <a href="#download"><strong>Ladda ner</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Prova demot</a> •
  <a href="../wiki/README.md">Dokumentation</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Rapportera en bugg</a>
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
  <a href="README.bg.md">Български</a> ·
  <a href="README.el.md">Ελληνικά</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <strong>Svenska</strong> ·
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Videopresentation av Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Vilken behöver jag?**

| App | Integration |
|---|---|
| Kör Twitch Miner på maskinen med Home Assistant. Kräver Home Assistant OS. | Visar och styr Twitch Miner i Home Assistant, var det än körs: i appen, i Docker, på en NAS eller på en annan dator. |
| [![App Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integration Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

De fungerar tillsammans: appen kör Twitch Miner och integrationen för in dess konton i dina instrumentpaneler och automatiseringar.

## Funktioner

<table>
<tr><th>Funktion</th><th width="346">I praktiken</th></tr>
<tr>
<td><strong>Många konton, en app</strong><br>Varje konto farmar det som dess reglage lämnar påslaget: Drops, emblem, kanalpoäng. Dess Översikt visar vad det tittar på nu, vad som kommer härnäst och varför. Sidan Hem visar kampanjen som varje konto farmar, dess datum och dess förloppsindikator.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Tre konton som farmar samtidigt, på sidan Hem"></a></td>
</tr>
<tr>
<td><strong>Vad som ska farmas, i ordning</strong><br>En farmlista per konto: prioriterade kategorier, ägda Steam-spel, prenumeration krävs, emblem och quests, föremål i spelet, emotes, länkade och olänkade kategorier. Dra raderna, stäng av en, behåll bara dina fästa kampanjer. Olänkade kategorier kan begränsas till dina prioriterade. En kampanjs stapel har en del per belöning: peka på en för att se dess minuter och läge.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="Farmordningen: en kampanj flyttad, en kategori tillagd, sedan en kampanj som farmas först"></a></td>
</tr>
<tr>
<td><strong>Dina Steam-spel först</strong><br>Länka dina Steam-konton på ttv-alerts.com, eller ange din egen Steam Web API-nyckel: kampanjerna för spelen du äger får en egen rad i farmlistan, och du får veta när en inte längre hinner bli klar i tid. Det enda länkade Steam-kontot väljs av sig självt.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Ett Steam-konto och dess ägda spel, sedan raden ”Ägda Steam-spel”"></a></td>
</tr>
<tr>
<td><strong>Varje kampanj och emblem</strong><br>Varje pågående Drops-kampanj och varje globalt chattemblem, som kalender eller som kort, med sökning, filter och varje kampanjs detaljer. Varje kampanj visar start- och slutdatum och återstående tid; en belöning, hur många prenumerationer den kräver.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="Sidan Drops och emblem som kalender, korten och sedan en kampanjs detaljer"></a></td>
</tr>
<tr>
<td><strong>Emblem och quests (beta)</strong><br>Emblem-Drops, Twitch-quests, utvecklingar och Recap-emblem, farmade i din ordning; varje kontos emblemsamling.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Alla emblem, ett kontos emblemsamling och sedan dess farmlista"></a></td>
</tr>
<tr>
<td><strong>Kreatörsemblem (beta)</strong><br>Emblemen som kanaler ger för att bli sedda under ett event, farmade på kanalerna i din lista och dem du följer så snart du slår på det. Varje emblem syns och kan användas bara på sin kreatörs kanal, inte på hela Twitch. En kanals prenumerant- och Bits-emblem visas också, med dina framsteg.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Kreatörsemblemen från ett kontos kanaler, sedan en kanals andra emblem"></a></td>
</tr>
<tr>
<td><strong>Inventarie och hämtningar</strong><br>Belöningar att hämta, som väntar på att utgivarkontot länkas, och hämtade: ”Hämta alla”, eller hämtade automatiskt.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Twitch-inventariet och ”Hämta alla”"></a></td>
</tr>
<tr>
<td><strong>Uteslutningar, sida för sida</strong><br>Ignorera en kampanj, en Drop eller ett emblem, uteslut en kategori eller ett ord, för Drops, emblem eller kanalpoäng var för sig; en kampanj som lämnas utanför anger varför. En kanal kan uteslutas överallt.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="En kategori och ett ord uteslutna, sedan en sida avstängd"></a></td>
</tr>
<tr>
<td><strong>Dina kanaler</strong><br>Lägg till dem via Twitch-sökningen, redigera flera samtidigt, importera en lista, ett annat kontos eller de följda kanalerna; en tittarordning och ett mål per kanal. ”Byt” lämnar kanalen som ses, för en stund eller för gott.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="En kanal som läggs till via Twitch-sökningen"></a></td>
</tr>
<tr>
<td><strong>Kanalpoäng</strong><br>Bonuskistor, raids, moments, tittarsviter, närvaro i chatten; 3 sändningar samtidigt medan en Drop farmas. En tittarsvit räddas efter en missad livesändning.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="En kanal från listan som tittas på för en Drop och för sina kanalpoäng"></a></td>
</tr>
<tr>
<td><strong>Förutsägelser</strong><br>Satsa med en strategi eller din egen insatstabell, vid en fast tidpunkt eller så snart dina villkor är uppfyllda, eller på utfallet med den titel du väljer. Effekten av din egen insats på oddsen räknas in, och en förlustgräns stoppar satsningarna på en kanal. Virtuella strategier provar andra inställningar utan att använda dina kanalpoäng, och en detaljerad historik sparar varje förutsägelse. Av som standard.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Satsningsstrategierna, en ny gjord från en insatstabell och sedan insatsernas historik"></a></td>
</tr>
<tr>
<td><strong>Kanalpoängspam</strong><br>Lös in en kanals anpassade belöning upp till 25 gånger i rad, varje serie i Journalen.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="En belöning inlöst 10 gånger, som dyker upp i kanalens chatt"></a></td>
</tr>
<tr>
<td><strong>Tillämpa på andra konton</strong><br>En ändring som görs på ett konto görs om på de konton du kryssar i, och inget annat rörs. Kopiera ett annat kontos inställningar på en gång, eller exportera kontona och inställningarna du väljer till en fil.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="En inställning som ändras och sedan tillämpas på två andra konton"></a></td>
</tr>
<tr>
<td><strong>Journal</strong><br>Varje händelse, varje förfrågan och, om du vill, varje förutsägelse, filtrerade på konto, nivå och typ, exporterade som CSV eller JSON. Ett felmeddelande säger vad som händer och leder till sina detaljer.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Journalens tekniska loggar, filtrerade och sedan kopierade"></a></td>
</tr>
<tr>
<td><strong>Statistik</strong><br>Kanalpoäng, Drops, tittartid och förutsägelser över 7, 30 eller 90 dagar, och varje kanals poängkurva.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="Statistiken över 30 dagar, sedan en kanals poängkurva"></a></td>
</tr>
<tr>
<td><strong>Din statistik på ttv-alerts.com</strong><br>Valfritt: tittade minuter, intjänade poäng och hämtade Drops timme för timme, som kan visas på distans, och Twitch Miners livestatus på din telefon, dator och tillägg. Twitch Miner skickar vad varje konto gör (dess tillstånd, vad det tittar på, kampanjernas framsteg och dess problem) var 15:e minut, och tidigare när ett konto pausas eller har ett problem. Där visas den med namnet från ”Namn som visas på Twitch Alerts”, aldrig datorns namn.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="ttv-alerts.com-kontot i appinställningarna, sedan ett kontos ”Synka med Twitch Alerts”"></a></td>
</tr>
<tr>
<td><strong>Aviseringar</strong><br>Discord, Telegram, ntfy och webhooks: normala, kompakta eller dina egna meddelanden med liveförhandsvisning och omnämnande av en Discord-roll eller -medlem, per konto och på ett eget språk. En sammanfattning av dagen kommer som bild eller som text.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Meddelandeformaten: normal, kompakt eller anpassad"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>En app med instrumentpanelen i Home Assistants sidofält, och en integration med varje kontos sensorer, händelser och åtgärder. Med integrationen visar sidofältet Twitch Miners egen ikon.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner i Home Assistants sidofält"></a></td>
</tr>
<tr>
<td><strong>Lokalt API och fjärråtkomst</strong><br>Tokens med egna behörigheter, signerade webhooks och en liveström av händelser; instrumentpanelen på din telefon via Cloudflare Quick Tunnel eller Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Fjärråtkomst öppnad via en Cloudflare Quick Tunnel, med dess adress och QR-kod"></a></td>
</tr>
<tr>
<td><strong>Skrivbord eller server</strong><br>Linux, Windows och macOS, eller Docker, en NAS, en Raspberry Pi eller systemd: samma instrumentpanel, cirka 80 MB minne med 5 konton. Datorn hålls vaken medan ett konto farmar; på en server väljer du lösenordet i din webbläsare.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="Skrivbordsappen och Docker-instrumentpanelen, som var och en erbjuder sin uppdatering"></a></td>
</tr>
<tr>
<td><strong>Säkert som standard</strong><br>Inget Twitch-lösenord, sessioner krypterade på disken, ett valfritt applösenord, signerade uppdateringar som installeras när du säger till.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Ett applösenord som ställs in, appen låst och sedan upplåst"></a></td>
</tr>
<tr>
<td><strong>29 språk</strong><br>Ljust och mörkt tema, en ikon i systemfältet, skrivbordsaviseringar; varje sida minns hur du lämnade den. En gränssnittsstorlek från 80 till 150 % i skrivbordsappen.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Språk, ljust och mörkt tema, en skrivbordsavisering och start med systemet"></a></td>
</tr>
</table>

> [!NOTE]
> Att logga in på ett [ttv-alerts.com](https://ttv-alerts.com)-konto, under
> **Appinställningar › Twitch Alerts › Twitch Alerts-konto**, är valfritt: det ger Drops-katalogen
> varannan minut och din statistik på ttv-alerts.com. Vad appen skickar, och när:
> [Säkerhet och integritet](../wiki/security-and-privacy.md).

## <a name="download"></a>Ladda ner

| Windows | macOS | Linux | Server |
|---|---|---|---|
| [Installationsprogram](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [portabel](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [installationsprogram](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [portabel](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Skivavbild](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 eller senare, Intel och Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux-server](../wiki/linux-server.md)<br><sub>amd64 och arm64</sub> |

<details>
<summary><strong>macOS</strong>: första starten</summary>

macOS-versionen är inte notariserad: första gången öppnar du appen och tillåter den sedan under
**Systeminställningar › Integritet och säkerhet** genom att klicka på **Öppna ändå**.
Terminalkommandon, datamappar och avinstallation: [Installera](../wiki/install.md).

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

`docker compose up -d`, öppna sedan <http://localhost:8080> direkt: den som öppnar det först väljer lösenordet.
Alla variabler, HTTPS bakom en omvänd proxy, enkel inloggning och guider för NAS:
[Docker](../wiki/docker.md).

</details>

## Dokumentation

| | |
|---|---|
| **Kom igång** | [Installera](../wiki/install.md) · [Lägg till ett konto](../wiki/add-an-account.md) · [På telefonen](../wiki/phone.md) · [Uppdatera](../wiki/update.md) |
| **Farma** | [Drops & emblem](../wiki/drops-and-badges.md) · [Kanalpoäng](../wiki/channel-points.md) · [Journal & statistik](../wiki/journal-and-statistics.md) · [Aviseringar](../wiki/notifications.md) · [Twitch Alerts-konto](../wiki/twitch-alerts-account.md) |
| **Kör på en server** | [Docker](../wiki/docker.md) · [Omvänd proxy & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux-server](../wiki/linux-server.md) |
| **Skript** | [Lokalt API & fjärråtkomst](../wiki/local-api-and-remote-access.md) · [Bygga från källkod](../wiki/build-from-source.md) |
| **Hjälp** | [Vanliga frågor](../wiki/faq.md) · [Så fungerar det](../wiki/how-it-works.md) · [Säkerhet & integritet](../wiki/security-and-privacy.md) · [Jämförelse](../wiki/comparison.md) |

> [!WARNING]
> Det här projektet är inte anknutet till Twitch. Att automatisera ett konto kan bryta mot
> Twitchs villkor eller en kampanjs regler.

Av teamet bakom [**Twitch Alerts 🔔**](https://ttv-alerts.com) och
[**Kick Alerts 🔔**](https://kick-alerts.com), Discord-botarna som meddelar livesändningar och
Drops-kampanjer. [AGPL-3.0](../../LICENSE). Inspirerat av [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
och deras forkar.
