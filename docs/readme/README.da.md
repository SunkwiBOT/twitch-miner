<p align="center">
  <img src="../../ui/public/app-mark.svg" width="112" height="112" alt="Logo for Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<p align="center">
  <strong>Farm Twitch Drops, badges og kanalpoint på så mange konti, du vil, uden browser og uden en åben Twitch-fane.</strong><br>
  En skrivebordsapp til Linux, Windows og macOS eller det samme webdashboard på Docker, en NAS, en Raspberry Pi eller Home Assistant.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Seneste udgivelse"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Downloads"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Platforme: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Docker-image til amd64 og arm64"></a>
  <a href="https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant-app"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-9146FF" alt="MIT-licens"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Visninger">
</p>

<p align="center">
  <a href="https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps"><img src="https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg" alt="Tilføj repositoryet til din Home Assistant-instans"></a>
</p>

<p align="center">
  <a href="#download"><strong>Download</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Prøv demoen</a> •
  <a href="../wiki/README.md">Dokumentation</a> •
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
  <img src="../media/en/presentation.avif" alt="Videopræsentation af Twitch Miner">
</p>

## Funktioner

| Funktion | I aktion |
|---|---|
| **Mange konti, én app**<br>Hver konto farmer det, dens kontakter lader være slået til: Drops, badges, kanalpoint. Dens Oversigt viser, hvad den ser nu, hvad der kommer bagefter og hvorfor. Siden Hjem viser den kampagne, hver konto farmer, dens datoer og dens statuslinje. | <img src="../media/en/accounts-mining.avif" width="320" alt="Tre konti, der farmer samtidig, på siden Hjem"> |
| **Hvad der skal farmes, i rækkefølge**<br>En farmliste pr. konto: prioriterede kategorier, ejede Steam-spil, kræver abonnement, badges og quests, genstande i spillet, emotes, tilknyttede og ikke-tilknyttede kategorier. Træk rækkerne, slå en fra, behold kun dine fastgjorte kampagner. En kampagnes linje har et stykke pr. belønning: peg på et for at se dets minutter og tilstand. | <img src="../media/en/drops-order.avif" width="320" alt="Farmrækkefølgen: en kampagne flyttet, en kategori tilføjet, derefter en kampagne farmet først"> |
| **Dine Steam-spil først**<br>Tilknyt dine Steam-konti på ttv-alerts.com, eller angiv din egen Steam Web API-nøgle: kampagnerne for de spil, du ejer, får deres egen række i farmlisten, og du får besked, når en ikke længere kan nå at blive færdig. Den eneste tilknyttede Steam-konto vælges af sig selv. | <img src="../media/en/steam-games.avif" width="320" alt="En Steam-konto og dens ejede spil, derefter rækken »Ejede Steam-spil«"> |
| **Alle kampagner og badges**<br>Alle igangværende Drops-kampagner og alle globale chatbadges, som kalender eller som kort, med søgning, filtre og hver kampagnes detaljer. Hver kampagne viser sin start- og slutdato og den resterende tid; en belønning, hvor mange abonnementer den kræver. | <img src="../media/en/drops-catalogue.avif" width="320" alt="Siden Drops & badges som kalender, kortene, derefter en kampagnes detaljer"> |
| **Badges og quests (beta)**<br>Badge-Drops, Twitch-quests, udviklinger og Recap-badges, farmet i din rækkefølge; hver kontos badgesamling. | <img src="../media/en/badges.avif" width="320" alt="Alle badges, en kontos badgesamling, derefter dens farmliste"> |
| **Inventar og hentning**<br>Belønninger, der er klar til hentning, venter på tilknytning af udgiverkontoen eller er hentet: »Hent alle«, eller hentet automatisk. | <img src="../media/en/drops-inventory.avif" width="320" alt="Twitch-inventaret og »Hent alle«"> |
| **Udelukkelser, side om side**<br>Ignorer en kampagne, en Drop eller et badge, udeluk en kategori eller et ord, for Drops, badges eller kanalpoint hver for sig; en udeladt kampagne fortæller hvorfor. | <img src="../media/en/exclusions.avif" width="320" alt="En kategori og et ord udelukket, derefter en side slået fra"> |
| **Dine kanaler**<br>Tilføj dem via Twitch-søgningen, redigér flere på én gang, importér en liste, en anden kontos eller de fulgte kanaler; en rækkefølge for at se og et mål pr. kanal. | <img src="../media/en/streamer-add.avif" width="320" alt="En kanal tilføjet via Twitch-søgningen"> |
| **Kanalpoint**<br>Bonuskister, raids, moments, seerstimer, forudsigelser, tilstedeværelse i chatten; 3 streams samtidig, mens en Drop farmes. | <img src="../media/en/drops-streamers-first.avif" width="320" alt="En kanal fra listen, der ses for en Drop og for sine kanalpoint"> |
| **Kanalpoint-spam**<br>Indløs en kanals tilpassede belønning op til 25 gange i træk, hver serie i Journalen. | <img src="../media/en/spam-points.avif" width="320" alt="En belønning indløst 10 gange, der dukker op i kanalens chat"> |
| **Anvend på andre konti**<br>En ændring foretaget på én konto, foretaget igen på de konti, du sætter flueben ved, uden at røre andet. | <img src="../media/en/apply-to-accounts.avif" width="320" alt="En indstilling ændret, derefter anvendt på to andre konti"> |
| **Journal**<br>Hver hændelse og hver forespørgsel, filtreret efter konto, niveau og type, eksporteret som CSV eller JSON. | <img src="../media/en/journal-requests.avif" width="320" alt="Journalens tekniske logfiler, filtreret, derefter kopieret"> |
| **Statistik**<br>Kanalpoint, Drops, seertid og forudsigelser over 7, 30 eller 90 dage og hver kanals pointkurve. | <img src="../media/en/stats.avif" width="320" alt="Statistikken over 30 dage, derefter en kanals pointkurve"> |
| **Din statistik på ttv-alerts.com**<br>Valgfrit: sete minutter, optjente point og hentede Drops time for time, som kan ses på afstand, og Twitch Miners livestatus på din telefon, pc og udvidelse. Twitch Miner sender, hvad hver konto laver (dens tilstand, hvad den ser, dens kampagners fremskridt og dens problemer), hvert 15. minut og før, når en konto sættes på pause eller har et problem. Der vises den under navnet fra »Navn vist på Twitch Alerts«, aldrig computerens navn. | <img src="../media/en/site-stats.avif" width="320" alt="ttv-alerts.com-kontoen i appindstillingerne, derefter en kontos »Synkroniser med Twitch Alerts«"> |
| **Notifikationer**<br>Discord, Telegram og webhooks: fulde, kompakte eller dine egne beskeder med live forhåndsvisning, pr. konto og på deres eget sprog. | <img src="../media/en/notifications.avif" width="320" alt="Beskedformaterne: normal, kompakt eller tilpasset"> |
| **Home Assistant**<br>En app med dashboardet i Home Assistants sidepanel og en integration med hver kontos sensorer, hændelser og handlinger. Med integrationen viser sidepanelet Twitch Miners eget ikon. | <img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner i Home Assistants sidepanel"> |
| **Lokalt API og fjernadgang**<br>Tokens med deres egne tilladelser, signerede webhooks og en live-strøm af hændelser; dashboardet på din telefon via Cloudflare Quick Tunnel eller Tailscale. | <img src="../media/en/remote-access.avif" width="320" alt="Fjernadgang åbnet via en Cloudflare Quick Tunnel med dens adresse og QR-kode"> |
| **Skrivebord eller server**<br>Linux, Windows og macOS eller Docker, en NAS, en Raspberry Pi eller systemd: det samme dashboard, omkring 3 MB hukommelse pr. konto. | <img src="../media/en/updates.avif" width="320" alt="Skrivebordsappen og Docker-dashboardet, der hver tilbyder sin opdatering"> |
| **Sikker som standard**<br>Ingen Twitch-adgangskode, sessioner krypteret på disken, en valgfri appadgangskode, signerede opdateringer installeret, når du siger til. | <img src="../media/en/security-lock.avif" width="320" alt="En appadgangskode angivet, appen låst og derefter låst op"> |
| **29 sprog**<br>Lyst og mørkt tema, et ikon i proceslinjen, skrivebordsnotifikationer; hver side husker, hvordan du forlod den. En grænsefladestørrelse fra 80 til 150 % i skrivebordsappen. | <img src="../media/en/basics.avif" width="320" alt="Sprog, lyst og mørkt tema, en skrivebordsnotifikation og start sammen med systemet"> |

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
    environment:
      MINER_PASSWORD: "change-me"   # påkrævet: din egen, 12 tegn eller flere
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, åbn derefter <http://localhost:8080>, og indtast adgangskoden. Alle
variabler, HTTPS bag en reverse proxy, single sign-on og vejledninger til NAS:
[Docker](../wiki/docker.md).

</details>

## Dokumentation

| | |
|---|---|
| **Kom i gang** | [Installation](../wiki/install.md) · [Tilføj en konto](../wiki/add-an-account.md) · [Opdatering](../wiki/update.md) |
| **Farm** | [Drops & badges](../wiki/drops-and-badges.md) · [Kanalpoint](../wiki/channel-points.md) · [Journal & statistik](../wiki/journal-and-statistics.md) · [Notifikationer](../wiki/notifications.md) · [Twitch Alerts-konto](../wiki/twitch-alerts-account.md) |
| **Kør på en server** | [Docker](../wiki/docker.md) · [Reverse proxy & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux-server](../wiki/linux-server.md) |
| **Scripts** | [Lokalt API & fjernadgang](../wiki/local-api-and-remote-access.md) · [Byg fra kildekoden](../wiki/build-from-source.md) |
| **Hjælp** | [Ofte stillede spørgsmål](../wiki/faq.md) · [Sådan virker det](../wiki/how-it-works.md) · [Sikkerhed & privatliv](../wiki/security-and-privacy.md) · [Sammenligning](../wiki/comparison.md) |

> [!WARNING]
> Dette projekt er ikke tilknyttet Twitch. Automatisering af en konto kan bryde Twitchs
> vilkår eller en kampagnes regler.

Af holdet bag [**Twitch Alerts 🔔**](https://ttv-alerts.com) og
[**Kick Alerts 🔔**](https://kick-alerts.com), Discord-bottene, der annoncerer livestreams og
Drops-kampagner. [MIT](../../LICENSE). Inspireret af [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
og deres forks.
