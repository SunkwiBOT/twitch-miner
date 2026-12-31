<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Logo di Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Prova la demo</a></h3>

<p align="center">
  <strong>Farma i Drops, i badge e i punti canale di Twitch su quanti account vuoi, senza browser e senza schede di Twitch aperte.</strong><br>
  Un'app desktop per Linux, Windows e macOS, oppure la stessa dashboard web su Docker, un NAS, un Raspberry Pi o Home Assistant, <strong>da circa 50 MB di RAM</strong> su un server.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Ultima versione"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Download"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Piattaforme: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Immagine Docker per amd64 e arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="App per Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="Licenza AGPL-3.0"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Visualizzazioni">
</p>

<p align="center">
  <a href="#download"><strong>Scarica</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Prova la demo</a> •
  <a href="../wiki/README.md">Documentazione</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Segnala un bug</a>
</p>

<p align="center"><sub>
  <a href="../../README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es-ES.md">Español&nbsp;(España)</a> ·
  <a href="README.es-419.md">Español&nbsp;(Latinoamérica)</a> ·
  <a href="README.pt-PT.md">Português&nbsp;(Portugal)</a> ·
  <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a> ·
  <strong>Italiano</strong> ·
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Presentazione video di Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Di quale ho bisogno?**

| App | Integrazione |
|---|---|
| Esegue Twitch Miner sulla macchina di Home Assistant. Richiede Home Assistant OS. | Mostra e controlla Twitch Miner in Home Assistant, ovunque sia in esecuzione: nell’app, in Docker, su un NAS o su un altro computer. |
| [![App Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integrazione Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Funzionano insieme: l’app esegue Twitch Miner e l’integrazione porta i suoi account nelle tue dashboard e automazioni.

## Funzionalità

<table>
<tr><th>Funzionalità</th><th width="346">In azione</th></tr>
<tr>
<td><strong>Tanti account, un'unica app</strong><br>Ogni account farma ciò che i suoi interruttori lasciano attivo: Drops, badge, punti canale. La sua Panoramica mostra cosa guarda adesso, cosa viene dopo e perché. La pagina Home mostra la campagna che ogni account farma, le sue date e la sua barra di avanzamento.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Tre account che farmano contemporaneamente, nella pagina Home"></a></td>
</tr>
<tr>
<td><strong>Cosa farmare, in ordine</strong><br>Una lista di farm per account: categorie prioritarie, giochi Steam posseduti, abbonamento richiesto, badge e missioni, oggetti di gioco, emote, categorie collegate e non collegate. Trascina le righe, disattivane una, tieni solo le tue campagne fissate. Le categorie non collegate possono limitarsi alle tue categorie prioritarie. La barra di una campagna ha un tratto per ricompensa: puntane uno per vederne i minuti e lo stato.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="L'ordine di farming: una campagna spostata, una categoria aggiunta, poi una campagna farmata per prima"></a></td>
</tr>
<tr>
<td><strong>Prima i tuoi giochi Steam</strong><br>Collega i tuoi account Steam su ttv-alerts.com, oppure inserisci la tua chiave Steam Web API: le campagne dei giochi che possiedi hanno una riga propria nella lista di farm, e vieni avvisato quando una non può più finire in tempo. L’unico account Steam collegato viene scelto da solo.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Un account Steam e i suoi giochi posseduti, poi la riga «Giochi Steam posseduti»"></a></td>
</tr>
<tr>
<td><strong>Ogni campagna e ogni badge</strong><br>Ogni campagna di Drops in corso e ogni badge globale della chat, in vista calendario o a schede, con ricerca, filtri e i dettagli di ogni campagna. Ogni campagna mostra le date di inizio e fine e il tempo rimasto; una ricompensa, quanti abbonamenti richiede.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="La pagina Drops & badge in vista calendario, le schede, poi i dettagli di una campagna"></a></td>
</tr>
<tr>
<td><strong>Badge e missioni (beta)</strong><br>Badge dei Drops, missioni Twitch, evoluzioni e badge Recap, farmati nel tuo ordine; la collezione di badge di ogni account.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Tutti i badge, la collezione di badge di un account, poi la sua lista di farm"></a></td>
</tr>
<tr>
<td><strong>Badge dei creator (beta)</strong><br>I badge che i canali danno a chi li guarda durante un evento, farmati sui canali della tua lista e su quelli che segui appena lo attivi. Ogni badge si vede e si usa solo sul canale del suo creator, non su tutta Twitch. Sono elencati anche i badge per abbonati e per Bit di un canale, con i tuoi progressi.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="I badge dei creator dei canali di un account, poi gli altri badge di un canale"></a></td>
</tr>
<tr>
<td><strong>Inventario e riscatti</strong><br>Ricompense da riscattare, in attesa del collegamento dell'account editore e riscattate: «Riscatta tutto», o riscattate automaticamente.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="L'inventario Twitch e «Riscatta tutto»"></a></td>
</tr>
<tr>
<td><strong>Esclusioni, lato per lato</strong><br>Ignora una campagna, un Drop o un badge, escludi una categoria o una parola, separatamente per Drops, badge o punti canale; una campagna esclusa dice perché. Un canale si può escludere da tutto.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Una categoria e una parola escluse, poi un lato disattivato"></a></td>
</tr>
<tr>
<td><strong>I tuoi canali</strong><br>Aggiungili con la ricerca di Twitch, modificane più di uno insieme, importa una lista, quella di un altro account o i canali seguiti; un ordine di visione e un obiettivo per canale. «Cambia» lascia il canale guardato, per un po’ o per sempre.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Un canale aggiunto con la ricerca di Twitch"></a></td>
</tr>
<tr>
<td><strong>Punti canale</strong><br>Forzieri bonus, raid, momenti, serie di visione, presenza in chat; 3 live contemporaneamente mentre si farma un Drop. Una serie di visione si salva dopo una live persa.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Un canale della lista guardato per un Drop e per i suoi punti canale"></a></td>
</tr>
<tr>
<td><strong>Previsioni</strong><br>Punta con una strategia o con la tua tabella delle puntate, a un'ora fissa o appena le tue condizioni sono soddisfatte, oppure sull'esito di cui scegli il titolo. L'effetto della tua puntata sulla quota viene calcolato, e un limite di perdita ferma le puntate su un canale. Le strategie virtuali provano altre impostazioni senza spendere i tuoi punti canale, e una cronologia dettagliata conserva ogni previsione. Disattivato per impostazione predefinita.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Le strategie di puntata, una nuova creata da una tabella delle puntate, poi la cronologia delle puntate"></a></td>
</tr>
<tr>
<td><strong>Spam di punti canale</strong><br>Riscatta un premio personalizzato di un canale fino a 25 volte di fila, ogni raffica nel Registro.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="Un premio riscattato 10 volte, che arriva nella chat del canale"></a></td>
</tr>
<tr>
<td><strong>Applica ad altri account</strong><br>Una modifica fatta su un account, ripetuta sugli account che spunti, senza toccare nient'altro. Copia in un colpo solo le impostazioni di un altro account, oppure esporta in un file gli account e le impostazioni che scegli.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Un'impostazione cambiata, poi applicata ad altri due account"></a></td>
</tr>
<tr>
<td><strong>Registro</strong><br>Ogni evento, ogni richiesta e, se vuoi, ogni previsione, filtrati per account, livello e tipo, esportati in CSV o JSON. Un messaggio di errore dice che cosa succede e porta ai suoi dettagli.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="I log tecnici del Registro, filtrati, poi copiati"></a></td>
</tr>
<tr>
<td><strong>Statistiche</strong><br>Punti canale, Drops, tempo di visione e previsioni su 7, 30 o 90 giorni, e la curva dei punti di ogni canale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="Le Statistiche su 30 giorni, poi la curva dei punti di un canale"></a></td>
</tr>
<tr>
<td><strong>Le tue statistiche su ttv-alerts.com</strong><br>Facoltativo: minuti di visione, punti guadagnati e Drops riscattati ora per ora, consultabili a distanza, e lo stato in tempo reale di Twitch Miner sul telefono, sul PC e nell'estensione. Twitch Miner invia cosa fa ogni account (il suo stato, cosa guarda, l'avanzamento delle sue campagne e i suoi problemi) ogni 15 minuti, e prima quando un account va in pausa o ha un problema. Lì appare con il nome scelto in «Nome mostrato su Twitch Alerts», mai con il nome del computer.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="L'account ttv-alerts.com nelle impostazioni dell'app, poi «Sincronizza con Twitch Alerts» di un account"></a></td>
</tr>
<tr>
<td><strong>Notifiche</strong><br>Discord, Telegram, ntfy e webhook: messaggi normali, compatti o tuoi con un'anteprima in tempo reale e la menzione di un ruolo o di un membro Discord, per account e in una lingua a sé. Un riepilogo della giornata arriva come immagine o come testo.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="I formati dei messaggi: normale, compatto o personalizzato"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Un'app con la dashboard nella barra laterale di Home Assistant, e un'integrazione con i sensori, gli eventi e le azioni di ogni account. Con l’integrazione, la barra laterale mostra l’icona di Twitch Miner.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner nella barra laterale di Home Assistant"></a></td>
</tr>
<tr>
<td><strong>API locale e accesso remoto</strong><br>Token con permessi propri, webhook firmati e un flusso di eventi in tempo reale; la dashboard sul tuo telefono tramite Cloudflare Quick Tunnel o Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Accesso remoto aperto tramite un Cloudflare Quick Tunnel, con il suo indirizzo e il codice QR"></a></td>
</tr>
<tr>
<td><strong>Desktop o server</strong><br>Linux, Windows e macOS, oppure Docker, un NAS, un Raspberry Pi o systemd: la stessa dashboard, circa 80 MB di memoria con 5 account. Il computer resta attivo mentre un account farma; su un server, scegli la password nel browser.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="L'app desktop e la dashboard Docker, ognuna che propone il suo aggiornamento"></a></td>
</tr>
<tr>
<td><strong>Sicuro per impostazione predefinita</strong><br>Nessuna password di Twitch, sessioni cifrate su disco, una password dell'app facoltativa, aggiornamenti firmati installati quando lo decidi tu.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Una password dell'app impostata, l'app bloccata, poi sbloccata"></a></td>
</tr>
<tr>
<td><strong>29 lingue</strong><br>Temi chiaro e scuro, un'icona nell'area di notifica, notifiche desktop; ogni pagina ricorda come l'hai lasciata. Una dimensione dell’interfaccia dall’80 al 150 % nell’app desktop.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Lingue, temi chiaro e scuro, una notifica desktop e l'avvio con il sistema"></a></td>
</tr>
</table>

> [!NOTE]
> L'accesso a un account [ttv-alerts.com](https://ttv-alerts.com), in
> **Impostazioni dell'app › Twitch Alerts › Account Twitch Alerts**, è facoltativo: porta il
> catalogo dei Drops ogni 2 minuti e le tue statistiche su ttv-alerts.com. Cosa invia l'app,
> e quando: [Sicurezza e privacy](../wiki/security-and-privacy.md).

## <a name="download"></a>Download

| Windows | macOS | Linux | Server |
|---|---|---|---|
| [Programma di installazione](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [portatile](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [programma di installazione](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [portatile](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Immagine disco](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 o successivo, Intel e Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Server Linux](../wiki/linux-server.md)<br><sub>amd64 e arm64</sub> |

<details>
<summary><strong>macOS</strong>: il primo avvio</summary>

La build per macOS non è notarizzata: la prima volta, apri l'app, poi consentila in
**Impostazioni di sistema › Privacy e sicurezza** con **Apri comunque**. Comandi da terminale,
cartelle dei dati e disinstallazione: [Installazione](../wiki/install.md).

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

`docker compose up -d`, poi apri <http://localhost:8080> subito: la prima persona che lo apre sceglie la password.
Tutte le variabili, HTTPS dietro un reverse proxy, single sign-on e guide per NAS:
[Docker](../wiki/docker.md).

</details>

## Documentazione

| | |
|---|---|
| **Per iniziare** | [Installazione](../wiki/install.md) · [Aggiungere un account](../wiki/add-an-account.md) · [Sul telefono](../wiki/phone.md) · [Aggiornamento](../wiki/update.md) |
| **Farmare** | [Drops & badge](../wiki/drops-and-badges.md) · [Punti canale](../wiki/channel-points.md) · [Registro e statistiche](../wiki/journal-and-statistics.md) · [Notifiche](../wiki/notifications.md) · [Account Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Su un server** | [Docker](../wiki/docker.md) · [Reverse proxy e SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Server Linux](../wiki/linux-server.md) |
| **Script** | [API locale e accesso remoto](../wiki/local-api-and-remote-access.md) · [Compilare dai sorgenti](../wiki/build-from-source.md) |
| **Aiuto** | [Domande frequenti](../wiki/faq.md) · [Come funziona](../wiki/how-it-works.md) · [Sicurezza e privacy](../wiki/security-and-privacy.md) · [Confronto](../wiki/comparison.md) |

> [!WARNING]
> Questo progetto non è affiliato a Twitch. Automatizzare un account può violare i termini
> di Twitch o le regole di una campagna.

Dal team di [**Twitch Alerts 🔔**](https://ttv-alerts.com) e
[**Kick Alerts 🔔**](https://kick-alerts.com), i bot Discord che annunciano le live e le
campagne di Drops. [AGPL-3.0](../../LICENSE). Ispirato a [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
e ai loro fork.
