<p align="center">
  <img src="../../ui/public/app-mark.svg" width="112" height="112" alt="Logotyp för Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<p align="center">
  <strong>Farma Twitch Drops, emblem och kanalpoäng på så många konton du vill, utan webbläsare och utan någon öppen Twitch-flik.</strong><br>
  En skrivbordsapp för Linux, Windows och macOS, eller samma webbaserade instrumentpanel på Docker, en NAS, en Raspberry Pi eller Home Assistant.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Senaste versionen"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Nedladdningar"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Plattformar: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Docker-avbild för amd64 och arm64"></a>
  <a href="https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant-app"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-9146FF" alt="MIT-licens"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Visningar">
</p>

<p align="center">
  <a href="https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps"><img src="https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg" alt="Lägg till repot i din Home Assistant-instans"></a>
</p>

<p align="center">
  <a href="#download"><strong>Ladda ner</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Prova demot</a> •
  <a href="../wiki/README.md">Dokumentation</a> •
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
  <img src="../media/en/presentation.avif" alt="Videopresentation av Twitch Miner">
</p>

## Funktioner

| Funktion | I praktiken |
|---|---|
| **Många konton, en app**<br>Varje konto farmar det som dess reglage lämnar påslaget: Drops, emblem, kanalpoäng. Dess Översikt visar vad det tittar på nu, vad som kommer härnäst och varför. Sidan Hem visar kampanjen som varje konto farmar, dess datum och dess förloppsindikator. | <img src="../media/en/accounts-mining.avif" width="320" alt="Tre konton som farmar samtidigt, på sidan Hem"> |
| **Vad som ska farmas, i ordning**<br>En farmlista per konto: prioriterade kategorier, ägda Steam-spel, prenumeration krävs, emblem och quests, föremål i spelet, emotes, länkade och olänkade kategorier. Dra raderna, stäng av en, behåll bara dina fästa kampanjer. En kampanjs stapel har en del per belöning: peka på en för att se dess minuter och läge. | <img src="../media/en/drops-order.avif" width="320" alt="Farmordningen: en kampanj flyttad, en kategori tillagd, sedan en kampanj som farmas först"> |
| **Dina Steam-spel först**<br>Länka dina Steam-konton på ttv-alerts.com, eller ange din egen Steam Web API-nyckel: kampanjerna för spelen du äger får en egen rad i farmlistan, och du får veta när en inte längre hinner bli klar i tid. Det enda länkade Steam-kontot väljs av sig självt. | <img src="../media/en/steam-games.avif" width="320" alt="Ett Steam-konto och dess ägda spel, sedan raden ”Ägda Steam-spel”"> |
| **Varje kampanj och emblem**<br>Varje pågående Drops-kampanj och varje globalt chattemblem, som kalender eller som kort, med sökning, filter och varje kampanjs detaljer. Varje kampanj visar start- och slutdatum och återstående tid; en belöning, hur många prenumerationer den kräver. | <img src="../media/en/drops-catalogue.avif" width="320" alt="Sidan Drops och emblem som kalender, korten och sedan en kampanjs detaljer"> |
| **Emblem och quests (beta)**<br>Emblem-Drops, Twitch-quests, utvecklingar och Recap-emblem, farmade i din ordning; varje kontos emblemsamling. | <img src="../media/en/badges.avif" width="320" alt="Alla emblem, ett kontos emblemsamling och sedan dess farmlista"> |
| **Inventarie och hämtningar**<br>Belöningar att hämta, som väntar på att utgivarkontot länkas, och hämtade: ”Hämta alla”, eller hämtade automatiskt. | <img src="../media/en/drops-inventory.avif" width="320" alt="Twitch-inventariet och ”Hämta alla”"> |
| **Uteslutningar, sida för sida**<br>Ignorera en kampanj, en Drop eller ett emblem, uteslut en kategori eller ett ord, för Drops, emblem eller kanalpoäng var för sig; en kampanj som lämnas utanför anger varför. | <img src="../media/en/exclusions.avif" width="320" alt="En kategori och ett ord uteslutna, sedan en sida avstängd"> |
| **Dina kanaler**<br>Lägg till dem via Twitch-sökningen, redigera flera samtidigt, importera en lista, ett annat kontos eller de följda kanalerna; en tittarordning och ett mål per kanal. | <img src="../media/en/streamer-add.avif" width="320" alt="En kanal som läggs till via Twitch-sökningen"> |
| **Kanalpoäng**<br>Bonuskistor, raids, moments, tittarsviter, förutsägelser, närvaro i chatten; 3 sändningar samtidigt medan en Drop farmas. | <img src="../media/en/drops-streamers-first.avif" width="320" alt="En kanal från listan som tittas på för en Drop och för sina kanalpoäng"> |
| **Kanalpoängspam**<br>Lös in en kanals anpassade belöning upp till 25 gånger i rad, varje serie i Journalen. | <img src="../media/en/spam-points.avif" width="320" alt="En belöning inlöst 10 gånger, som dyker upp i kanalens chatt"> |
| **Tillämpa på andra konton**<br>En ändring som görs på ett konto görs om på de konton du kryssar i, och inget annat rörs. | <img src="../media/en/apply-to-accounts.avif" width="320" alt="En inställning som ändras och sedan tillämpas på två andra konton"> |
| **Journal**<br>Varje händelse och varje förfrågan, filtrerade på konto, nivå och typ, exporterade som CSV eller JSON. | <img src="../media/en/journal-requests.avif" width="320" alt="Journalens tekniska loggar, filtrerade och sedan kopierade"> |
| **Statistik**<br>Kanalpoäng, Drops, tittartid och förutsägelser över 7, 30 eller 90 dagar, och varje kanals poängkurva. | <img src="../media/en/stats.avif" width="320" alt="Statistiken över 30 dagar, sedan en kanals poängkurva"> |
| **Din statistik på ttv-alerts.com**<br>Valfritt: tittade minuter, intjänade poäng och hämtade Drops timme för timme, som kan visas på distans, och Twitch Miners livestatus på din telefon, dator och tillägg. Twitch Miner skickar vad varje konto gör (dess tillstånd, vad det tittar på, kampanjernas framsteg och dess problem) var 15:e minut, och tidigare när ett konto pausas eller har ett problem. Där visas den med namnet från ”Namn som visas på Twitch Alerts”, aldrig datorns namn. | <img src="../media/en/site-stats.avif" width="320" alt="ttv-alerts.com-kontot i appinställningarna, sedan ett kontos ”Synka med Twitch Alerts”"> |
| **Aviseringar**<br>Discord, Telegram och webhooks: normala, kompakta eller dina egna meddelanden med liveförhandsvisning, per konto och på ett eget språk. | <img src="../media/en/notifications.avif" width="320" alt="Meddelandeformaten: normal, kompakt eller anpassad"> |
| **Home Assistant**<br>En app med instrumentpanelen i Home Assistants sidofält, och en integration med varje kontos sensorer, händelser och åtgärder. Med integrationen visar sidofältet Twitch Miners egen ikon. | <img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner i Home Assistants sidofält"> |
| **Lokalt API och fjärråtkomst**<br>Tokens med egna behörigheter, signerade webhooks och en liveström av händelser; instrumentpanelen på din telefon via Cloudflare Quick Tunnel eller Tailscale. | <img src="../media/en/remote-access.avif" width="320" alt="Fjärråtkomst öppnad via en Cloudflare Quick Tunnel, med dess adress och QR-kod"> |
| **Skrivbord eller server**<br>Linux, Windows och macOS, eller Docker, en NAS, en Raspberry Pi eller systemd: samma instrumentpanel, cirka 3 MB minne per konto. | <img src="../media/en/updates.avif" width="320" alt="Skrivbordsappen och Docker-instrumentpanelen, som var och en erbjuder sin uppdatering"> |
| **Säkert som standard**<br>Inget Twitch-lösenord, sessioner krypterade på disken, ett valfritt applösenord, signerade uppdateringar som installeras när du säger till. | <img src="../media/en/security-lock.avif" width="320" alt="Ett applösenord som ställs in, appen låst och sedan upplåst"> |
| **29 språk**<br>Ljust och mörkt tema, en ikon i systemfältet, skrivbordsaviseringar; varje sida minns hur du lämnade den. En gränssnittsstorlek från 80 till 150 % i skrivbordsappen. | <img src="../media/en/basics.avif" width="320" alt="Språk, ljust och mörkt tema, en skrivbordsavisering och start med systemet"> |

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
    environment:
      MINER_PASSWORD: "change-me"   # obligatoriskt: ditt eget, 12 tecken eller fler
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, öppna sedan <http://localhost:8080> och skriv in lösenordet. Alla
variabler, HTTPS bakom en omvänd proxy, enkel inloggning och guider för NAS:
[Docker](../wiki/docker.md).

</details>

## Dokumentation

| | |
|---|---|
| **Kom igång** | [Installera](../wiki/install.md) · [Lägg till ett konto](../wiki/add-an-account.md) · [Uppdatera](../wiki/update.md) |
| **Farma** | [Drops & emblem](../wiki/drops-and-badges.md) · [Kanalpoäng](../wiki/channel-points.md) · [Journal & statistik](../wiki/journal-and-statistics.md) · [Aviseringar](../wiki/notifications.md) · [Twitch Alerts-konto](../wiki/twitch-alerts-account.md) |
| **Kör på en server** | [Docker](../wiki/docker.md) · [Omvänd proxy & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux-server](../wiki/linux-server.md) |
| **Skript** | [Lokalt API & fjärråtkomst](../wiki/local-api-and-remote-access.md) · [Bygga från källkod](../wiki/build-from-source.md) |
| **Hjälp** | [Vanliga frågor](../wiki/faq.md) · [Så fungerar det](../wiki/how-it-works.md) · [Säkerhet & integritet](../wiki/security-and-privacy.md) · [Jämförelse](../wiki/comparison.md) |

> [!WARNING]
> Det här projektet är inte anknutet till Twitch. Att automatisera ett konto kan bryta mot
> Twitchs villkor eller en kampanjs regler.

Av teamet bakom [**Twitch Alerts 🔔**](https://ttv-alerts.com) och
[**Kick Alerts 🔔**](https://kick-alerts.com), Discord-botarna som meddelar livesändningar och
Drops-kampanjer. [MIT](../../LICENSE). Inspirerat av [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
och deras forkar.
