<p align="center">
  <img src="../../ui/public/app-mark.svg" width="112" height="112" alt="Logo von Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<p align="center">
  <strong>Sammeln Sie Twitch-Drops, Abzeichen und Kanalpunkte mit so vielen Konten, wie Sie möchten, ohne Browser und ohne offenen Twitch-Tab.</strong><br>
  Eine Desktop-App für Linux, Windows und macOS oder dasselbe Web-Dashboard auf Docker, einem NAS, einem Raspberry Pi oder Home Assistant.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Neueste Version"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Downloads"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Plattformen: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Docker-Image für amd64 und arm64"></a>
  <a href="https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home-Assistant-App"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-9146FF" alt="MIT-Lizenz"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Aufrufe">
</p>

<p align="center">
  <a href="https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps"><img src="https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg" alt="Das Repository zu Ihrer Home-Assistant-Instanz hinzufügen"></a>
</p>

<p align="center">
  <a href="#download"><strong>Herunterladen</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Demo ausprobieren</a> •
  <a href="../wiki/README.md">Dokumentation</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Fehler melden</a>
</p>

<p align="center"><sub>
  <a href="../../README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <strong>Deutsch</strong> ·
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
  <img src="../media/en/presentation.avif" alt="Video-Überblick über Twitch Miner">
</p>

## Funktionen

| Funktion | In Aktion |
|---|---|
| **Viele Konten, eine App**<br>Jedes Konto sammelt, was seine Schalter anlassen: Drops, Abzeichen, Kanalpunkte. Seine Übersicht zeigt, was es gerade schaut, was als Nächstes kommt und warum. Die Startseite zeigt die Kampagne, die jedes Konto sammelt, ihre Daten und ihren Fortschrittsbalken. | <img src="../media/en/accounts-mining.avif" width="320" alt="Drei Konten, die gleichzeitig sammeln, auf der Startseite"> |
| **Was gesammelt wird, der Reihe nach**<br>Eine Sammelliste pro Konto: Prioritätskategorien, eigene Steam-Spiele, Abo erforderlich, Abzeichen und Quests, Ingame-Gegenstände, Emotes, verknüpfte und nicht verknüpfte Kategorien. Ziehen Sie die Zeilen, schalten Sie eine aus, behalten Sie nur Ihre angehefteten Kampagnen. Der Balken einer Kampagne hat einen Abschnitt pro Belohnung: Zeigen Sie darauf für ihre Minuten und ihren Stand. | <img src="../media/en/drops-order.avif" width="320" alt="Die Sammelreihenfolge: eine Kampagne verschoben, eine Kategorie hinzugefügt, dann eine Kampagne zuerst gesammelt"> |
| **Ihre Steam-Spiele zuerst**<br>Verknüpfen Sie Ihre Steam-Konten auf ttv-alerts.com oder geben Sie Ihren eigenen Steam-Web-API-Schlüssel ein: Die Kampagnen Ihrer eigenen Spiele bekommen eine eigene Zeile in der Sammelliste, und Sie erfahren, wenn eine nicht mehr rechtzeitig abgeschlossen werden kann. Das einzige verknüpfte Steam-Konto wird von selbst gewählt. | <img src="../media/en/steam-games.avif" width="320" alt="Ein Steam-Konto und seine eigenen Spiele, dann die Zeile „Eigene Steam-Spiele“"> |
| **Alle Kampagnen und Abzeichen**<br>Alle laufenden Drops-Kampagnen und alle globalen Chat-Abzeichen, als Kalender oder als Karten, mit Suche, Filtern und den Details jeder Kampagne. Jede Kampagne zeigt ihr Start- und Enddatum und ihre Restzeit; eine Belohnung, wie viele Abonnements sie verlangt. | <img src="../media/en/drops-catalogue.avif" width="320" alt="Die Seite Drops & Abzeichen als Kalender, die Karten, dann die Details einer Kampagne"> |
| **Abzeichen und Quests (Beta)**<br>Abzeichen-Drops, Twitch-Quests, Entwicklungen und Recap-Abzeichen, in Ihrer Reihenfolge gesammelt; die Abzeichensammlung jedes Kontos. | <img src="../media/en/badges.avif" width="320" alt="Alle Abzeichen, die Abzeichensammlung eines Kontos, dann seine Sammelliste"> |
| **Inventar und Abholen**<br>Abzuholende Belohnungen, solche, die auf die Verknüpfung des Herausgeberkontos warten, und abgeholte: „Alle abholen“ oder automatisch abgeholt. | <img src="../media/en/drops-inventory.avif" width="320" alt="Das Twitch-Inventar und „Alle abholen“"> |
| **Ausschlüsse, Seite für Seite**<br>Ignorieren Sie eine Kampagne, einen Drop oder ein Abzeichen, schließen Sie eine Kategorie oder ein Wort aus, getrennt für Drops, Abzeichen oder Kanalpunkte; eine ausgelassene Kampagne sagt, warum. | <img src="../media/en/exclusions.avif" width="320" alt="Eine Kategorie und ein Wort ausgeschlossen, dann eine Seite ausgeschaltet"> |
| **Ihre Kanäle**<br>Fügen Sie sie über die Twitch-Suche hinzu, bearbeiten Sie mehrere auf einmal, importieren Sie eine Liste, die eines anderen Kontos oder die gefolgten Kanäle; eine Reihenfolge beim Zuschauen und ein Ziel pro Kanal. | <img src="../media/en/streamer-add.avif" width="320" alt="Ein Kanal, über die Twitch-Suche hinzugefügt"> |
| **Kanalpunkte**<br>Bonus-Truhen, Raids, Momente, Zuschauerserien, Vorhersagen, Chat-Präsenz; 3 Streams gleichzeitig, während ein Drop gesammelt wird. | <img src="../media/en/drops-streamers-first.avif" width="320" alt="Ein Kanal aus der Liste, geschaut für einen Drop und für seine Kanalpunkte"> |
| **Kanalpunkte-Spam**<br>Lösen Sie eine benutzerdefinierte Belohnung eines Kanals bis zu 25 Mal hintereinander ein, jede Serie im Journal. | <img src="../media/en/spam-points.avif" width="320" alt="Eine Belohnung 10 Mal eingelöst, die im Chat des Kanals erscheint"> |
| **Auf andere Konten anwenden**<br>Eine Änderung an einem Konto, auf den angehakten Konten wiederholt, ohne sonst etwas zu ändern. | <img src="../media/en/apply-to-accounts.avif" width="320" alt="Eine Einstellung geändert, dann auf zwei weitere Konten angewendet"> |
| **Journal**<br>Jedes Ereignis und jede Anfrage, gefiltert nach Konto, Stufe und Typ, als CSV oder JSON exportiert. | <img src="../media/en/journal-requests.avif" width="320" alt="Die technischen Protokolle des Journals, gefiltert, dann kopiert"> |
| **Statistik**<br>Kanalpunkte, Drops, Zuschauzeit und Vorhersagen über 7, 30 oder 90 Tage, und die Punktekurve jedes Kanals. | <img src="../media/en/stats.avif" width="320" alt="Die Statistik über 30 Tage, dann die Punktekurve eines Kanals"> |
| **Ihre Statistiken auf ttv-alerts.com**<br>Optional: Zuschauminuten, verdiente Punkte und abgeholte Drops Stunde für Stunde, aus der Ferne einsehbar, und der Live-Status von Twitch Miner auf Ihrem Handy, PC und in der Erweiterung. Twitch Miner sendet alle 15 Minuten, was jedes Konto tut (seinen Zustand, was es schaut, den Fortschritt seiner Kampagnen und seine Probleme), und früher, wenn ein Konto pausiert wird oder ein Problem hat. Dort erscheint es unter dem Namen aus „Auf Twitch Alerts angezeigter Name“, nie unter dem Namen des Computers. | <img src="../media/en/site-stats.avif" width="320" alt="Das ttv-alerts.com-Konto in den App-Einstellungen, dann „Mit Twitch Alerts synchronisieren“ eines Kontos"> |
| **Benachrichtigungen**<br>Discord, Telegram und Webhooks: normal, kompakt oder eigene Nachrichten mit Live-Vorschau, pro Konto und in eigener Sprache. | <img src="../media/en/notifications.avif" width="320" alt="Die Nachrichtenformate: normal, kompakt oder benutzerdefiniert"> |
| **Home Assistant**<br>Eine App mit dem Dashboard in der Seitenleiste von Home Assistant und eine Integration mit Sensoren, Ereignissen und Aktionen für jedes Konto. Mit der Integration zeigt die Seitenleiste das eigene Symbol von Twitch Miner. | <img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner in der Seitenleiste von Home Assistant"> |
| **Lokale API und Fernzugriff**<br>Tokens mit eigenen Berechtigungen, signierte Webhooks und ein Live-Ereignisstream; das Dashboard auf Ihrem Smartphone über Cloudflare Quick Tunnel oder Tailscale. | <img src="../media/en/remote-access.avif" width="320" alt="Fernzugriff über einen Cloudflare Quick Tunnel geöffnet, mit Adresse und QR-Code"> |
| **Desktop oder Server**<br>Linux, Windows und macOS oder Docker, ein NAS, ein Raspberry Pi oder systemd: dasselbe Dashboard, etwa 3 MB Arbeitsspeicher pro Konto. | <img src="../media/en/updates.avif" width="320" alt="Die Desktop-App und das Docker-Dashboard, die jeweils ihr Update anbieten"> |
| **Standardmäßig sicher**<br>Kein Twitch-Passwort, verschlüsselt auf der Festplatte gespeicherte Sitzungen, ein optionales App-Passwort, signierte Updates, installiert, wann Sie es sagen. | <img src="../media/en/security-lock.avif" width="320" alt="Ein App-Passwort festgelegt, die App gesperrt, dann entsperrt"> |
| **29 Sprachen**<br>Helles und dunkles Design, Symbol im Infobereich, Desktop-Benachrichtigungen; jede Seite merkt sich, wie Sie sie verlassen haben. Eine Oberflächengröße von 80 bis 150 % in der Desktop-App. | <img src="../media/en/basics.avif" width="320" alt="Sprachen, helles und dunkles Design, eine Desktop-Benachrichtigung und Start mit dem System"> |

> [!NOTE]
> Die Anmeldung bei einem [ttv-alerts.com](https://ttv-alerts.com)-Konto unter
> **App-Einstellungen › Twitch Alerts › Konto bei Twitch Alerts** ist optional: Sie bringt den
> Drops-Katalog alle 2 Minuten und Ihre Statistiken auf ttv-alerts.com. Was die App sendet und
> wann: [Sicherheit & Datenschutz](../wiki/security-and-privacy.md).

## <a name="download"></a>Download

| Windows | macOS | Linux | Server |
|---|---|---|---|
| [Installationsprogramm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [portabel](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [Installationsprogramm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [portabel](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Disk-Image](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 oder neuer, Intel und Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux-Server](../wiki/linux-server.md)<br><sub>amd64 und arm64</sub> |

<details>
<summary><strong>macOS</strong>: der erste Start</summary>

Der macOS-Build ist nicht notarisiert: Öffnen Sie die App beim ersten Mal, gehen Sie dann zu
**Systemeinstellungen › Datenschutz und Sicherheit** und klicken Sie auf **Dennoch öffnen**.
Terminal-Befehle, Datenordner und Deinstallation: [Installation](../wiki/install.md).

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
      MINER_PASSWORD: "change-me"   # erforderlich: Ihr eigenes, 12 Zeichen oder mehr
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, dann öffnen Sie <http://localhost:8080> und geben das Passwort ein. Alle
Variablen, HTTPS hinter einem Reverse Proxy, Single Sign-on und Anleitungen für NAS:
[Docker](../wiki/docker.md).

</details>

## Dokumentation

| | |
|---|---|
| **Erste Schritte** | [Installation](../wiki/install.md) · [Ein Konto hinzufügen](../wiki/add-an-account.md) · [Update](../wiki/update.md) |
| **Sammeln** | [Drops & Abzeichen](../wiki/drops-and-badges.md) · [Kanalpunkte](../wiki/channel-points.md) · [Journal & Statistik](../wiki/journal-and-statistics.md) · [Benachrichtigungen](../wiki/notifications.md) · [Konto bei Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Auf einem Server betreiben** | [Docker](../wiki/docker.md) · [Reverse Proxy & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux-Server](../wiki/linux-server.md) |
| **Skripte** | [Lokale API & Fernzugriff](../wiki/local-api-and-remote-access.md) · [Aus dem Quellcode bauen](../wiki/build-from-source.md) |
| **Hilfe** | [FAQ](../wiki/faq.md) · [Wie es funktioniert](../wiki/how-it-works.md) · [Sicherheit & Datenschutz](../wiki/security-and-privacy.md) · [Vergleich](../wiki/comparison.md) |

> [!WARNING]
> Dieses Projekt steht in keiner Verbindung zu Twitch. Ein Konto zu automatisieren kann
> gegen die Bedingungen von Twitch oder die Regeln einer Kampagne verstoßen.

Vom Team hinter [**Twitch Alerts 🔔**](https://ttv-alerts.com) und
[**Kick Alerts 🔔**](https://kick-alerts.com), den Discord-Bots, die Livestreams und
Drops-Kampagnen ankündigen. [MIT](../../LICENSE). Inspiriert von [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
und ihren Forks.
