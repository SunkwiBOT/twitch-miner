<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Logo for Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Prøv demoen</a></h3>

<p align="center">
  <strong>Samle Twitch Drops, merker og kanalpoeng på så mange kontoer du vil, uten nettleser og uten noen Twitch-fane åpen.</strong><br>
  En skrivebordsapp for Linux, Windows og macOS, eller det samme webdashbordet på Docker, en NAS, en Raspberry Pi eller Home Assistant, <strong>fra rundt 50 MB RAM</strong> på en server.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Siste versjon"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Nedlastinger"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Plattformer: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Docker-image for amd64 og arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant-app"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="AGPL-3.0-lisens"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Visninger">
</p>

<p align="center">
  <a href="#download"><strong>Last ned</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Prøv demoen</a> •
  <a href="../wiki/README.md">Dokumentasjon</a> •
  <a href="#home-assistant">Home Assistant</a> •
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Videopresentasjon av Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Hvilken trenger jeg?**

| App | Integrasjon |
|---|---|
| Kjører Twitch Miner på maskinen med Home Assistant. Krever Home Assistant OS. | Viser og styrer Twitch Miner i Home Assistant, uansett hvor det kjører: i appen, i Docker, på en NAS eller på en annen datamaskin. |
| [![App Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integrasjon Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

De fungerer sammen: appen kjører Twitch Miner, og integrasjonen henter kontoene inn i dashbordene og automasjonene dine.

## Funksjoner

<table>
<tr><th>Funksjon</th><th width="346">I bruk</th></tr>
<tr>
<td><strong>Mange kontoer, én app</strong><br>Hver konto samler det bryterne lar være på: Drops, merker, kanalpoeng. Oversikten viser hva den ser nå, hva som kommer etterpå og hvorfor. Siden Hjem viser kampanjen hver konto farmer, datoene og fremdriftslinjen.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Tre kontoer som samler samtidig, på Hjem-siden"></a></td>
</tr>
<tr>
<td><strong>Hva som skal samles, i rekkefølge</strong><br>En samleliste per konto: prioriterte kategorier, eide Steam-spill, krever abonnement, merker og quests, gjenstander i spillet, emotes, koblede og ukoblede kategorier. Dra radene, slå av en av dem, behold bare de festede kampanjene dine. Ukoblede kategorier kan begrenses til de prioriterte dine. Linjen til en kampanje har en del per belønning: pek på en for å se minuttene og tilstanden.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="Samlerekkefølgen: en kampanje flyttet, en kategori lagt til, deretter en kampanje samlet først"></a></td>
</tr>
<tr>
<td><strong>Steam-spillene dine først</strong><br>Koble Steam-kontoene dine på ttv-alerts.com, eller skriv inn din egen Steam Web API-nøkkel: kampanjene for spillene du eier, får sin egen rad i samlelisten, og du får beskjed når en ikke lenger rekker å bli ferdig. Den eneste koblede Steam-kontoen velges av seg selv.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="En Steam-konto og spillene den eier, deretter raden «Eide Steam-spill»"></a></td>
</tr>
<tr>
<td><strong>Alle kampanjer og merker</strong><br>Alle pågående Drops-kampanjer og alle globale chattemerker, som kalender eller som kort, med søk, filtre og detaljene til hver kampanje. Hver kampanje viser start- og sluttdato og gjenstående tid; en belønning, hvor mange abonnementer den krever.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="Siden Drops & merker som kalender, kortene, deretter detaljene til en kampanje"></a></td>
</tr>
<tr>
<td><strong>Merker og quests (beta)</strong><br>Merke-Drops, Twitch-quests, utviklinger og Recap-merker, samlet i din rekkefølge; merkesamlingen til hver konto.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Alle merker, merkesamlingen til en konto, deretter samlelisten dens"></a></td>
</tr>
<tr>
<td><strong>Skapermerker (beta)</strong><br>Merkene kanaler gir for å bli sett under et arrangement, samlet på kanalene i listen din og dem du følger, så snart du slår det på. Hvert merke kan bare ses og brukes på kanalen til skaperen sin, ikke på hele Twitch. Abonnent- og Bits-merkene til en kanal vises også, med fremgangen din.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Skapermerkene fra kanalene til en konto, deretter de andre merkene til en kanal"></a></td>
</tr>
<tr>
<td><strong>Inventar og henting</strong><br>Belønninger klare til henting, som venter på kobling av utgiverkontoen, og hentede: «Hent alle», eller hentet automatisk.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Twitch-inventaret og «Hent alle»"></a></td>
</tr>
<tr>
<td><strong>Ekskluderinger, side for side</strong><br>Ignorer en kampanje, en Drop eller et merke, ekskluder en kategori eller et ord, for Drops, merker eller kanalpoeng hver for seg; en kampanje som er utelatt, sier hvorfor. En kanal kan utelates overalt.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="En kategori og et ord ekskludert, deretter en side slått av"></a></td>
</tr>
<tr>
<td><strong>Kanalene dine</strong><br>Legg dem til via Twitch-søket, rediger flere samtidig, importer en liste, listen til en annen konto eller de fulgte kanalene; en rekkefølge for seing og et mål per kanal. «Bytt» forlater kanalen som ses, for en stund eller for godt.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="En kanal lagt til via Twitch-søket"></a></td>
</tr>
<tr>
<td><strong>Kanalpoeng</strong><br>Bonuskister, raids, øyeblikk, seerrekker, tilstedeværelse i chatten; 3 sendinger samtidig mens en Drop samles. En seerrekke reddes etter en tapt sending.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="En kanal fra listen, sett på for en Drop og for kanalpoengene sine"></a></td>
</tr>
<tr>
<td><strong>Spådommer</strong><br>Sats med en strategi eller din egen innsatstabell, på et fast tidspunkt eller så snart betingelsene dine er oppfylt, eller på utfallet med tittelen du velger. Effekten av din egen innsats på oddsen regnes med, og en tapsgrense stopper satsingen på en kanal. Virtuelle strategier prøver andre innstillinger uten å bruke kanalpoengene dine, og en detaljert historikk tar vare på hver spådom. Av som standard.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Innsatsstrategiene, en ny laget fra en innsatstabell og deretter innsatshistorikken"></a></td>
</tr>
<tr>
<td><strong>Kanalpoengspam</strong><br>Løs inn en kanals tilpassede belønning opptil 25 ganger på rad, hver serie i Journalen.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="En belønning innløst 10 ganger, som dukker opp i kanalens chat"></a></td>
</tr>
<tr>
<td><strong>Bruk på andre kontoer</strong><br>En endring gjort på én konto, gjort på nytt på kontoene du krysser av, uten at noe annet røres. Kopier innstillingene til en annen konto på én gang, eller eksporter kontoene og innstillingene du velger til en fil.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="En innstilling endret, deretter brukt på to andre kontoer"></a></td>
</tr>
<tr>
<td><strong>Journal</strong><br>Hver hendelse, hver forespørsel og, hvis du vil, hver spådom, filtrert etter konto, nivå og type, eksportert som CSV eller JSON. En feilmelding sier hva som skjer, og leder til detaljene.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="De tekniske loggene i Journalen, filtrert, deretter kopiert"></a></td>
</tr>
<tr>
<td><strong>Statistikk</strong><br>Kanalpoeng, Drops, seertid og spådommer over 7, 30 eller 90 dager, og poengkurven til hver kanal.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="Statistikken over 30 dager, deretter en kanals poengkurve"></a></td>
</tr>
<tr>
<td><strong>Statistikken din på ttv-alerts.com</strong><br>Valgfritt: minutter sett, opptjente poeng og hentede Drops time for time, synlig eksternt, og Twitch Miners direktestatus på telefonen, PC-en og utvidelsen. Twitch Miner sender hva hver konto gjør (tilstanden, hva den ser på, fremdriften i kampanjene og problemene) hvert 15. minutt, og tidligere når en konto settes på pause eller har et problem. Der vises den med navnet fra «Navn som vises på Twitch Alerts», aldri navnet på datamaskinen.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="ttv-alerts.com-kontoen i appinnstillingene, deretter «Synkroniser med Twitch Alerts» for en konto"></a></td>
</tr>
<tr>
<td><strong>Varsler</strong><br>Discord, Telegram, ntfy og webhooks: normale, kompakte eller dine egne meldinger med live forhåndsvisning og omtale av en Discord-rolle eller et medlem, per konto og på eget språk. Et sammendrag av dagen kommer som bilde eller som tekst.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Meldingsformatene: normal, kompakt eller tilpasset"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>En app med dashbordet i sidepanelet til Home Assistant, og en integrasjon med sensorene, hendelsene og handlingene til hver konto. Med integrasjonen viser sidepanelet Twitch Miners eget ikon.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner i sidepanelet til Home Assistant"></a></td>
</tr>
<tr>
<td><strong>Lokalt API og fjerntilgang</strong><br>Tokens med egne tillatelser, signerte webhooks og en live hendelsesstrøm; dashbordet på telefonen din via Cloudflare Quick Tunnel eller Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Fjerntilgang åpnet via en Cloudflare Quick Tunnel, med adressen og QR-koden"></a></td>
</tr>
<tr>
<td><strong>Skrivebord eller server</strong><br>Linux, Windows og macOS, eller Docker, en NAS, en Raspberry Pi eller systemd: det samme dashbordet, rundt 80 MB minne med 5 kontoer. Datamaskinen holdes våken mens en konto farmer; på en server velger du passordet i nettleseren.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="Skrivebordsappen og Docker-dashbordet, som begge tilbyr oppdateringen sin"></a></td>
</tr>
<tr>
<td><strong>Trygt som standard</strong><br>Ikke noe Twitch-passord, økter kryptert på disken, et valgfritt app-passord, signerte oppdateringer installert når du sier det.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Et app-passord angitt, appen låst, deretter låst opp"></a></td>
</tr>
<tr>
<td><strong>29 språk</strong><br>Lyst og mørkt tema, et ikon i systemstatusfeltet, skrivebordsvarsler; hver side husker hvordan du forlot den. En grensesnittstørrelse fra 80 til 150 % i skrivebordsappen.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Språk, lyst og mørkt tema, et skrivebordsvarsel og start med systemet"></a></td>
</tr>
</table>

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
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, åpne deretter <http://localhost:8080> med en gang: den første som åpner det, velger passordet.
Alle variabler, HTTPS bak en omvendt proxy, enkel pålogging og NAS-veiledninger:
[Docker](../wiki/docker.md).

</details>

## Dokumentasjon

| | |
|---|---|
| **Kom i gang** | [Installer](../wiki/install.md) · [Legg til en konto](../wiki/add-an-account.md) · [På telefonen](../wiki/phone.md) · [Oppdater](../wiki/update.md) |
| **Samle** | [Drops & merker](../wiki/drops-and-badges.md) · [Kanalpoeng](../wiki/channel-points.md) · [Journal og statistikk](../wiki/journal-and-statistics.md) · [Varsler](../wiki/notifications.md) · [Twitch Alerts-konto](../wiki/twitch-alerts-account.md) |
| **Kjør på en server** | [Docker](../wiki/docker.md) · [Omvendt proxy og SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux-server](../wiki/linux-server.md) |
| **Skript** | [Lokalt API og fjerntilgang](../wiki/local-api-and-remote-access.md) · [Bygg fra kildekode](../wiki/build-from-source.md) |
| **Hjelp** | [Vanlige spørsmål](../wiki/faq.md) · [Slik fungerer det](../wiki/how-it-works.md) · [Sikkerhet og personvern](../wiki/security-and-privacy.md) · [Sammenligning](../wiki/comparison.md) |

> [!WARNING]
> Dette prosjektet er ikke tilknyttet Twitch. Å automatisere en konto kan bryte Twitchs
> vilkår eller reglene for en kampanje.

Fra teamet bak [**Twitch Alerts 🔔**](https://ttv-alerts.com) og
[**Kick Alerts 🔔**](https://kick-alerts.com), Discord-botene som kunngjør direktesendinger og
Drops-kampanjer. [AGPL-3.0](../../LICENSE). Inspirert av [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
og forkene deres.
