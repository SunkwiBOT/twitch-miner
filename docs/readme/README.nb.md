<p align="center">
  <img src="../../ui/public/app-mark.svg" width="112" height="112" alt="Logo for Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<p align="center">
  <strong>Samle Twitch Drops, merker og kanalpoeng på så mange kontoer du vil, uten nettleser og uten noen Twitch-fane åpen.</strong><br>
  En skrivebordsapp for Linux, Windows og macOS, eller det samme webdashbordet på Docker, en NAS, en Raspberry Pi eller Home Assistant.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Siste versjon"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Nedlastinger"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Plattformer: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Docker-image for amd64 og arm64"></a>
  <a href="https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant-app"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-9146FF" alt="MIT-lisens"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Visninger">
</p>

<p align="center">
  <a href="https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps"><img src="https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg" alt="Legg til repositoriet i din Home Assistant-instans"></a>
</p>

<p align="center">
  <a href="#download"><strong>Last ned</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Prøv demoen</a> •
  <a href="../wiki/README.md">Dokumentasjon</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Rapporter en feil</a>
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
  <a href="README.sv.md">Svenska</a> ·
  <a href="README.da.md">Dansk</a> ·
  <strong>Norsk&nbsp;bokmål</strong> ·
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
  <img src="../media/en/presentation.avif" alt="Videopresentasjon av Twitch Miner">
</p>

## Funksjoner

| Funksjon | I bruk |
|---|---|
| **Mange kontoer, én app**<br>Hver konto samler det bryterne lar være på: Drops, merker, kanalpoeng. Oversikten viser hva den ser nå, hva som kommer etterpå og hvorfor. Siden Hjem viser kampanjen hver konto farmer, datoene og fremdriftslinjen. | <img src="../media/en/accounts-mining.avif" width="320" alt="Tre kontoer som samler samtidig, på Hjem-siden"> |
| **Hva som skal samles, i rekkefølge**<br>En samleliste per konto: prioriterte kategorier, eide Steam-spill, krever abonnement, merker og quests, gjenstander i spillet, emotes, koblede og ukoblede kategorier. Dra radene, slå av en av dem, behold bare de festede kampanjene dine. Linjen til en kampanje har en del per belønning: pek på en for å se minuttene og tilstanden. | <img src="../media/en/drops-order.avif" width="320" alt="Samlerekkefølgen: en kampanje flyttet, en kategori lagt til, deretter en kampanje samlet først"> |
| **Steam-spillene dine først**<br>Koble Steam-kontoene dine på ttv-alerts.com, eller skriv inn din egen Steam Web API-nøkkel: kampanjene for spillene du eier, får sin egen rad i samlelisten, og du får beskjed når en ikke lenger rekker å bli ferdig. Den eneste koblede Steam-kontoen velges av seg selv. | <img src="../media/en/steam-games.avif" width="320" alt="En Steam-konto og spillene den eier, deretter raden «Eide Steam-spill»"> |
| **Alle kampanjer og merker**<br>Alle pågående Drops-kampanjer og alle globale chattemerker, som kalender eller som kort, med søk, filtre og detaljene til hver kampanje. Hver kampanje viser start- og sluttdato og gjenstående tid; en belønning, hvor mange abonnementer den krever. | <img src="../media/en/drops-catalogue.avif" width="320" alt="Siden Drops & merker som kalender, kortene, deretter detaljene til en kampanje"> |
| **Merker og quests (beta)**<br>Merke-Drops, Twitch-quests, utviklinger og Recap-merker, samlet i din rekkefølge; merkesamlingen til hver konto. | <img src="../media/en/badges.avif" width="320" alt="Alle merker, merkesamlingen til en konto, deretter samlelisten dens"> |
| **Inventar og henting**<br>Belønninger klare til henting, som venter på kobling av utgiverkontoen, og hentede: «Hent alle», eller hentet automatisk. | <img src="../media/en/drops-inventory.avif" width="320" alt="Twitch-inventaret og «Hent alle»"> |
| **Ekskluderinger, side for side**<br>Ignorer en kampanje, en Drop eller et merke, ekskluder en kategori eller et ord, for Drops, merker eller kanalpoeng hver for seg; en kampanje som er utelatt, sier hvorfor. | <img src="../media/en/exclusions.avif" width="320" alt="En kategori og et ord ekskludert, deretter en side slått av"> |
| **Kanalene dine**<br>Legg dem til via Twitch-søket, rediger flere samtidig, importer en liste, listen til en annen konto eller de fulgte kanalene; en rekkefølge for seing og et mål per kanal. | <img src="../media/en/streamer-add.avif" width="320" alt="En kanal lagt til via Twitch-søket"> |
| **Kanalpoeng**<br>Bonuskister, raids, øyeblikk, seerrekker, spådommer, tilstedeværelse i chatten; 3 sendinger samtidig mens en Drop samles. | <img src="../media/en/drops-streamers-first.avif" width="320" alt="En kanal fra listen, sett på for en Drop og for kanalpoengene sine"> |
| **Kanalpoengspam**<br>Løs inn en kanals tilpassede belønning opptil 25 ganger på rad, hver serie i Journalen. | <img src="../media/en/spam-points.avif" width="320" alt="En belønning innløst 10 ganger, som dukker opp i kanalens chat"> |
| **Bruk på andre kontoer**<br>En endring gjort på én konto, gjort på nytt på kontoene du krysser av, uten at noe annet røres. | <img src="../media/en/apply-to-accounts.avif" width="320" alt="En innstilling endret, deretter brukt på to andre kontoer"> |
| **Journal**<br>Hver hendelse og hver forespørsel, filtrert etter konto, nivå og type, eksportert som CSV eller JSON. | <img src="../media/en/journal-requests.avif" width="320" alt="De tekniske loggene i Journalen, filtrert, deretter kopiert"> |
| **Statistikk**<br>Kanalpoeng, Drops, seertid og spådommer over 7, 30 eller 90 dager, og poengkurven til hver kanal. | <img src="../media/en/stats.avif" width="320" alt="Statistikken over 30 dager, deretter en kanals poengkurve"> |
| **Statistikken din på ttv-alerts.com**<br>Valgfritt: minutter sett, opptjente poeng og hentede Drops time for time, synlig eksternt, og Twitch Miners direktestatus på telefonen, PC-en og utvidelsen. Twitch Miner sender hva hver konto gjør (tilstanden, hva den ser på, fremdriften i kampanjene og problemene) hvert 15. minutt, og tidligere når en konto settes på pause eller har et problem. Der vises den med navnet fra «Navn som vises på Twitch Alerts», aldri navnet på datamaskinen. | <img src="../media/en/site-stats.avif" width="320" alt="ttv-alerts.com-kontoen i appinnstillingene, deretter «Synkroniser med Twitch Alerts» for en konto"> |
| **Varsler**<br>Discord, Telegram og webhooks: normale, kompakte eller dine egne meldinger med live forhåndsvisning, per konto og på eget språk. | <img src="../media/en/notifications.avif" width="320" alt="Meldingsformatene: normal, kompakt eller tilpasset"> |
| **Home Assistant**<br>En app med dashbordet i sidepanelet til Home Assistant, og en integrasjon med sensorene, hendelsene og handlingene til hver konto. Med integrasjonen viser sidepanelet Twitch Miners eget ikon. | <img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner i sidepanelet til Home Assistant"> |
| **Lokalt API og fjerntilgang**<br>Tokens med egne tillatelser, signerte webhooks og en live hendelsesstrøm; dashbordet på telefonen din via Cloudflare Quick Tunnel eller Tailscale. | <img src="../media/en/remote-access.avif" width="320" alt="Fjerntilgang åpnet via en Cloudflare Quick Tunnel, med adressen og QR-koden"> |
| **Skrivebord eller server**<br>Linux, Windows og macOS, eller Docker, en NAS, en Raspberry Pi eller systemd: det samme dashbordet, rundt 3 MB minne per konto. | <img src="../media/en/updates.avif" width="320" alt="Skrivebordsappen og Docker-dashbordet, som begge tilbyr oppdateringen sin"> |
| **Trygt som standard**<br>Ikke noe Twitch-passord, økter kryptert på disken, et valgfritt app-passord, signerte oppdateringer installert når du sier det. | <img src="../media/en/security-lock.avif" width="320" alt="Et app-passord angitt, appen låst, deretter låst opp"> |
| **29 språk**<br>Lyst og mørkt tema, et ikon i systemstatusfeltet, skrivebordsvarsler; hver side husker hvordan du forlot den. En grensesnittstørrelse fra 80 til 150 % i skrivebordsappen. | <img src="../media/en/basics.avif" width="320" alt="Språk, lyst og mørkt tema, et skrivebordsvarsel og start med systemet"> |

> [!NOTE]
> Innlogging på en [ttv-alerts.com](https://ttv-alerts.com)-konto, i
> **Appinnstillinger › Twitch Alerts › Twitch Alerts-konto**, er valgfri: den gir Drops-katalogen
> hvert 2. minutt og statistikken din på ttv-alerts.com. Hva appen sender, og når:
> [Sikkerhet og personvern](../wiki/security-and-privacy.md).

## <a name="download"></a>Last ned

| Windows | macOS | Linux | Server |
|---|---|---|---|
| [Installasjonsprogram](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [portabel](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [installasjonsprogram](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [portabel](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Diskbilde](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 eller nyere, Intel og Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux-server](../wiki/linux-server.md)<br><sub>amd64 og arm64</sub> |

<details>
<summary><strong>macOS</strong>: første oppstart</summary>

macOS-versjonen er ikke notarisert. Første gang du åpner appen, blokkerer macOS den. Gå
deretter til **Systeminnstillinger › Personvern og sikkerhet** og klikk på
**Åpne likevel**. Terminalkommandoer, datamapper og avinstallering: [Installer](../wiki/install.md).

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
      MINER_PASSWORD: "change-me"   # påkrevd: ditt eget, 12 tegn eller mer
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, åpne deretter <http://localhost:8080> og skriv inn passordet. Alle
variabler, HTTPS bak en omvendt proxy, enkel pålogging og NAS-veiledninger:
[Docker](../wiki/docker.md).

</details>

## Dokumentasjon

| | |
|---|---|
| **Kom i gang** | [Installer](../wiki/install.md) · [Legg til en konto](../wiki/add-an-account.md) · [Oppdater](../wiki/update.md) |
| **Samle** | [Drops & merker](../wiki/drops-and-badges.md) · [Kanalpoeng](../wiki/channel-points.md) · [Journal og statistikk](../wiki/journal-and-statistics.md) · [Varsler](../wiki/notifications.md) · [Twitch Alerts-konto](../wiki/twitch-alerts-account.md) |
| **Kjør på en server** | [Docker](../wiki/docker.md) · [Omvendt proxy og SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux-server](../wiki/linux-server.md) |
| **Skript** | [Lokalt API og fjerntilgang](../wiki/local-api-and-remote-access.md) · [Bygg fra kildekode](../wiki/build-from-source.md) |
| **Hjelp** | [Vanlige spørsmål](../wiki/faq.md) · [Slik fungerer det](../wiki/how-it-works.md) · [Sikkerhet og personvern](../wiki/security-and-privacy.md) · [Sammenligning](../wiki/comparison.md) |

> [!WARNING]
> Dette prosjektet er ikke tilknyttet Twitch. Å automatisere en konto kan bryte Twitchs
> vilkår eller reglene for en kampanje.

Fra teamet bak [**Twitch Alerts 🔔**](https://ttv-alerts.com) og
[**Kick Alerts 🔔**](https://kick-alerts.com), Discord-botene som kunngjør direktesendinger og
Drops-kampanjer. [MIT](../../LICENSE). Inspirert av [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
og forkene deres.
