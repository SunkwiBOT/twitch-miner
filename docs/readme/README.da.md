<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Logo for Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Prøv demoen</a></h3>

<p align="center">
  <strong>Farm Twitch Drops, badges og kanalpoint på så mange konti, du vil, uden browser og uden en åben Twitch-fane.</strong><br>
  En skrivebordsapp til Linux, Windows og macOS eller det samme webdashboard på Docker, en NAS, en Raspberry Pi eller Home Assistant, <strong>fra omkring 50 MB RAM</strong> på en server.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Seneste udgivelse"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Downloads"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Platforme: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Docker-image til amd64 og arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant-app"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="AGPL-3.0-licens"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Visninger">
</p>

<p align="center">
  <a href="#download"><strong>Download</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Prøv demoen</a> •
  <a href="../wiki/README.md">Dokumentation</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Rapportér en fejl</a>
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
  <strong>Dansk</strong> ·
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Videopræsentation af Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Hvilken har jeg brug for?**

| App | Integration |
|---|---|
| Kører Twitch Miner på maskinen med Home Assistant. Kræver Home Assistant OS. | Viser og styrer Twitch Miner i Home Assistant, uanset hvor det kører: i appen, i Docker, på en NAS eller på en anden computer. |
| [![App Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integration Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

De fungerer sammen: appen kører Twitch Miner, og integrationen bringer dets konti ind i dine dashboards og automatiseringer.

## Funktioner

<table>
<tr><th>Funktion</th><th width="346">I aktion</th></tr>
<tr>
<td><strong>Mange konti, én app</strong><br>Hver konto farmer det, dens kontakter lader være slået til: Drops, badges, kanalpoint. Dens Oversigt viser, hvad den ser nu, hvad der kommer bagefter og hvorfor. Siden Hjem viser den kampagne, hver konto farmer, dens datoer og dens statuslinje.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Tre konti, der farmer samtidig, på siden Hjem"></a></td>
</tr>
<tr>
<td><strong>Hvad der skal farmes, i rækkefølge</strong><br>En farmliste pr. konto: prioriterede kategorier, ejede Steam-spil, kræver abonnement, badges og quests, genstande i spillet, emotes, tilknyttede og ikke-tilknyttede kategorier. Ikke-tilknyttede kategorier kan begrænses til dine prioriterede. Træk rækkerne, slå en fra, behold kun dine fastgjorte kampagner. En kampagnes linje har et stykke pr. belønning: peg på et for at se dets minutter og tilstand.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="Farmrækkefølgen: en kampagne flyttet, en kategori tilføjet, derefter en kampagne farmet først"></a></td>
</tr>
<tr>
<td><strong>Dine Steam-spil først</strong><br>Tilknyt dine Steam-konti på ttv-alerts.com, eller angiv din egen Steam Web API-nøgle: kampagnerne for de spil, du ejer, får deres egen række i farmlisten, og du får besked, når en ikke længere kan nå at blive færdig. Den eneste tilknyttede Steam-konto vælges af sig selv.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="En Steam-konto og dens ejede spil, derefter rækken »Ejede Steam-spil«"></a></td>
</tr>
<tr>
<td><strong>Alle kampagner og badges</strong><br>Alle igangværende Drops-kampagner og alle globale chatbadges, som kalender eller som kort, med søgning, filtre og hver kampagnes detaljer. Hver kampagne viser sin start- og slutdato og den resterende tid; en belønning, hvor mange abonnementer den kræver.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="Siden Drops & badges som kalender, kortene, derefter en kampagnes detaljer"></a></td>
</tr>
<tr>
<td><strong>Badges og quests (beta)</strong><br>Badge-Drops, Twitch-quests, udviklinger og Recap-badges, farmet i din rækkefølge; hver kontos badgesamling.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Alle badges, en kontos badgesamling, derefter dens farmliste"></a></td>
</tr>
<tr>
<td><strong>Creator-badges (beta)</strong><br>De badges, kanaler giver for at blive set under et event, farmet på kanalerne på din liste og dem, du følger, så snart du slår det til. Hvert badge kan kun ses og bruges på sin creators kanal, ikke på hele Twitch. En kanals abonnent- og Bits-badges vises også, med din fremgang.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Creator-badges fra en kontos kanaler, derefter en kanals andre badges"></a></td>
</tr>
<tr>
<td><strong>Inventar og hentning</strong><br>Belønninger, der er klar til hentning, venter på tilknytning af udgiverkontoen eller er hentet: »Hent alle«, eller hentet automatisk.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Twitch-inventaret og »Hent alle«"></a></td>
</tr>
<tr>
<td><strong>Udelukkelser, side om side</strong><br>Ignorer en kampagne, en Drop eller et badge, udeluk en kategori eller et ord, for Drops, badges eller kanalpoint hver for sig; en udeladt kampagne fortæller hvorfor. En kanal kan udelades overalt.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="En kategori og et ord udelukket, derefter en side slået fra"></a></td>
</tr>
<tr>
<td><strong>Dine kanaler</strong><br>Tilføj dem via Twitch-søgningen, redigér flere på én gang, importér en liste, en anden kontos eller de fulgte kanaler; en rækkefølge for at se og et mål pr. kanal. »Skift« forlader den sete kanal, for en tid eller for altid.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="En kanal tilføjet via Twitch-søgningen"></a></td>
</tr>
<tr>
<td><strong>Kanalpoint</strong><br>Bonuskister, raids, moments, seerstimer, tilstedeværelse i chatten; 3 streams samtidig, mens en Drop farmes. En seerstime reddes efter en misset stream.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="En kanal fra listen, der ses for en Drop og for sine kanalpoint"></a></td>
</tr>
<tr>
<td><strong>Forudsigelser</strong><br>Sats med en strategi eller din egen indsatstabel, på et fast tidspunkt eller så snart dine betingelser er opfyldt, eller på udfaldet med den titel, du vælger. Din egen indsats' effekt på oddsene tælles med, og en tabsgrænse stopper satsningen på en kanal. Virtuelle strategier prøver andre indstillinger uden at bruge dine kanalpoint, og en detaljeret historik gemmer hver forudsigelse. Slået fra som standard.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Satsningsstrategierne, en ny lavet ud fra en indsatstabel og derefter indsatsernes historik"></a></td>
</tr>
<tr>
<td><strong>Kanalpoint-spam</strong><br>Indløs en kanals tilpassede belønning op til 25 gange i træk, hver serie i Journalen.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="En belønning indløst 10 gange, der dukker op i kanalens chat"></a></td>
</tr>
<tr>
<td><strong>Anvend på andre konti</strong><br>En ændring foretaget på én konto, foretaget igen på de konti, du sætter flueben ved, uden at røre andet. Kopiér en anden kontos indstillinger på én gang, eller eksportér de konti og indstillinger, du vælger, til en fil.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="En indstilling ændret, derefter anvendt på to andre konti"></a></td>
</tr>
<tr>
<td><strong>Journal</strong><br>Hver hændelse, hver forespørgsel og, hvis du vil, hver forudsigelse, filtreret efter konto, niveau og type, eksporteret som CSV eller JSON. En fejlmeddelelse siger, hvad der sker, og fører til sine detaljer.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Journalens tekniske logfiler, filtreret, derefter kopieret"></a></td>
</tr>
<tr>
<td><strong>Statistik</strong><br>Kanalpoint, Drops, seertid og forudsigelser over 7, 30 eller 90 dage og hver kanals pointkurve.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="Statistikken over 30 dage, derefter en kanals pointkurve"></a></td>
</tr>
<tr>
<td><strong>Din statistik på ttv-alerts.com</strong><br>Valgfrit: sete minutter, optjente point og hentede Drops time for time, som kan ses på afstand, og Twitch Miners livestatus på din telefon, pc og udvidelse. Twitch Miner sender, hvad hver konto laver (dens tilstand, hvad den ser, dens kampagners fremskridt og dens problemer), hvert 15. minut og før, når en konto sættes på pause eller har et problem. Der vises den under navnet fra »Navn vist på Twitch Alerts«, aldrig computerens navn.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="ttv-alerts.com-kontoen i appindstillingerne, derefter en kontos »Synkroniser med Twitch Alerts«"></a></td>
</tr>
<tr>
<td><strong>Notifikationer</strong><br>Discord, Telegram, ntfy og webhooks: fulde, kompakte eller dine egne beskeder med live forhåndsvisning og omtale af en Discord-rolle eller et medlem, pr. konto og på deres eget sprog. En oversigt over dagen kommer som billede eller som tekst.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Beskedformaterne: normal, kompakt eller tilpasset"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>En app med dashboardet i Home Assistants sidepanel og en integration med hver kontos sensorer, hændelser og handlinger. Med integrationen viser sidepanelet Twitch Miners eget ikon.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner i Home Assistants sidepanel"></a></td>
</tr>
<tr>
<td><strong>Lokalt API og fjernadgang</strong><br>Tokens med deres egne tilladelser, signerede webhooks og en live-strøm af hændelser; dashboardet på din telefon via Cloudflare Quick Tunnel eller Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Fjernadgang åbnet via en Cloudflare Quick Tunnel med dens adresse og QR-kode"></a></td>
</tr>
<tr>
<td><strong>Skrivebord eller server</strong><br>Linux, Windows og macOS eller Docker, en NAS, en Raspberry Pi eller systemd: det samme dashboard, omkring 80 MB hukommelse med 5 konti. Computeren holdes vågen, mens en konto farmer; på en server vælger du adgangskoden i din browser.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="Skrivebordsappen og Docker-dashboardet, der hver tilbyder sin opdatering"></a></td>
</tr>
<tr>
<td><strong>Sikker som standard</strong><br>Ingen Twitch-adgangskode, sessioner krypteret på disken, en valgfri appadgangskode, signerede opdateringer installeret, når du siger til.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="En appadgangskode angivet, appen låst og derefter låst op"></a></td>
</tr>
<tr>
<td><strong>29 sprog</strong><br>Lyst og mørkt tema, et ikon i proceslinjen, skrivebordsnotifikationer; hver side husker, hvordan du forlod den. En grænsefladestørrelse fra 80 til 150 % i skrivebordsappen.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Sprog, lyst og mørkt tema, en skrivebordsnotifikation og start sammen med systemet"></a></td>
</tr>
</table>

> [!NOTE]
> Det er valgfrit at logge ind på en [ttv-alerts.com](https://ttv-alerts.com)-konto, i
> **Appindstillinger › Twitch Alerts › Twitch Alerts-konto**: det giver Drops-kataloget hvert
> 2. minut og din statistik på ttv-alerts.com. Hvad appen sender, og hvornår:
> [Sikkerhed & privatliv](../wiki/security-and-privacy.md).

## <a name="download"></a>Download

| Windows | macOS | Linux | Server |
|---|---|---|---|
| [Installationsprogram](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [portabel](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [installationsprogram](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [portabel](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Diskbillede](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 eller nyere, Intel og Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux-server](../wiki/linux-server.md)<br><sub>amd64 og arm64</sub> |

<details>
<summary><strong>macOS</strong>: første start</summary>

macOS-versionen er ikke notariseret: første gang skal du åbne appen, gå derefter til
**Systemindstillinger › Anonymitet og sikkerhed** og klikke på **Åbn alligevel**.
Terminalkommandoer, datamapper og afinstallation: [Installation](../wiki/install.md).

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

`docker compose up -d`, åbn derefter <http://localhost:8080> med det samme: den første, der åbner det, vælger adgangskoden.
Alle variabler, HTTPS bag en reverse proxy, single sign-on og vejledninger til NAS:
[Docker](../wiki/docker.md).

</details>

## Dokumentation

| | |
|---|---|
| **Kom i gang** | [Installation](../wiki/install.md) · [Tilføj en konto](../wiki/add-an-account.md) · [På telefonen](../wiki/phone.md) · [Opdatering](../wiki/update.md) |
| **Farm** | [Drops & badges](../wiki/drops-and-badges.md) · [Kanalpoint](../wiki/channel-points.md) · [Journal & statistik](../wiki/journal-and-statistics.md) · [Notifikationer](../wiki/notifications.md) · [Twitch Alerts-konto](../wiki/twitch-alerts-account.md) |
| **Kør på en server** | [Docker](../wiki/docker.md) · [Reverse proxy & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux-server](../wiki/linux-server.md) |
| **Scripts** | [Lokalt API & fjernadgang](../wiki/local-api-and-remote-access.md) · [Byg fra kildekoden](../wiki/build-from-source.md) |
| **Hjælp** | [Ofte stillede spørgsmål](../wiki/faq.md) · [Sådan virker det](../wiki/how-it-works.md) · [Sikkerhed & privatliv](../wiki/security-and-privacy.md) · [Sammenligning](../wiki/comparison.md) |

> [!WARNING]
> Dette projekt er ikke tilknyttet Twitch. Automatisering af en konto kan bryde Twitchs
> vilkår eller en kampagnes regler.

Af holdet bag [**Twitch Alerts 🔔**](https://ttv-alerts.com) og
[**Kick Alerts 🔔**](https://kick-alerts.com), Discord-bottene, der annoncerer livestreams og
Drops-kampagner. [AGPL-3.0](../../LICENSE). Inspireret af [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
og deres forks.
