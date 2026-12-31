<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Logo von Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Demo ausprobieren</a></h3>

<p align="center">
  <strong>Sammeln Sie Twitch-Drops, Abzeichen und Kanalpunkte mit so vielen Konten, wie Sie möchten, ohne Browser und ohne offenen Twitch-Tab.</strong><br>
  Eine Desktop-App für Linux, Windows und macOS oder dasselbe Web-Dashboard auf Docker, einem NAS, einem Raspberry Pi oder Home Assistant, <strong>ab etwa 50 MB RAM</strong> auf einem Server.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Neueste Version"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Downloads"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Plattformen: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Docker-Image für amd64 und arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home-Assistant-App"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="AGPL-3.0-Lizenz"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Aufrufe">
</p>

<p align="center">
  <a href="#download"><strong>Herunterladen</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Demo ausprobieren</a> •
  <a href="../wiki/README.md">Dokumentation</a> •
  <a href="#home-assistant">Home Assistant</a> •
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Video-Überblick über Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Was brauche ich?**

| App | Integration |
|---|---|
| Führt Twitch Miner auf dem Rechner aus, auf dem Home Assistant läuft. Benötigt Home Assistant OS. | Zeigt und steuert Twitch Miner in Home Assistant, egal wo es läuft: in der App, in Docker, auf einem NAS oder auf einem anderen Rechner. |
| [![App Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integration Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Beide arbeiten zusammen: Die App führt Twitch Miner aus, und die Integration bringt seine Konten in Ihre Dashboards und Automatisierungen.

## Funktionen

<table>
<tr><th>Funktion</th><th width="346">In Aktion</th></tr>
<tr>
<td><strong>Viele Konten, eine App</strong><br>Jedes Konto sammelt, was seine Schalter anlassen: Drops, Abzeichen, Kanalpunkte. Seine Übersicht zeigt, was es gerade schaut, was als Nächstes kommt und warum. Die Startseite zeigt die Kampagne, die jedes Konto sammelt, ihre Daten und ihren Fortschrittsbalken.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Drei Konten, die gleichzeitig sammeln, auf der Startseite"></a></td>
</tr>
<tr>
<td><strong>Was gesammelt wird, der Reihe nach</strong><br>Eine Sammelliste pro Konto: Prioritätskategorien, eigene Steam-Spiele, Abo erforderlich, Abzeichen und Quests, Ingame-Gegenstände, Emotes, verknüpfte und nicht verknüpfte Kategorien. Ziehen Sie die Zeilen, schalten Sie eine aus, behalten Sie nur Ihre angehefteten Kampagnen. Nicht verknüpfte Kategorien lassen sich auf Ihre Prioritätskategorien beschränken. Der Balken einer Kampagne hat einen Abschnitt pro Belohnung: Zeigen Sie darauf für ihre Minuten und ihren Stand.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="Die Sammelreihenfolge: eine Kampagne verschoben, eine Kategorie hinzugefügt, dann eine Kampagne zuerst gesammelt"></a></td>
</tr>
<tr>
<td><strong>Ihre Steam-Spiele zuerst</strong><br>Verknüpfen Sie Ihre Steam-Konten auf ttv-alerts.com oder geben Sie Ihren eigenen Steam-Web-API-Schlüssel ein: Die Kampagnen Ihrer eigenen Spiele bekommen eine eigene Zeile in der Sammelliste, und Sie erfahren, wenn eine nicht mehr rechtzeitig abgeschlossen werden kann. Das einzige verknüpfte Steam-Konto wird von selbst gewählt.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Ein Steam-Konto und seine eigenen Spiele, dann die Zeile „Eigene Steam-Spiele“"></a></td>
</tr>
<tr>
<td><strong>Alle Kampagnen und Abzeichen</strong><br>Alle laufenden Drops-Kampagnen und alle globalen Chat-Abzeichen, als Kalender oder als Karten, mit Suche, Filtern und den Details jeder Kampagne. Jede Kampagne zeigt ihr Start- und Enddatum und ihre Restzeit; eine Belohnung, wie viele Abonnements sie verlangt.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="Die Seite Drops & Abzeichen als Kalender, die Karten, dann die Details einer Kampagne"></a></td>
</tr>
<tr>
<td><strong>Abzeichen und Quests (Beta)</strong><br>Abzeichen-Drops, Twitch-Quests, Entwicklungen und Recap-Abzeichen, in Ihrer Reihenfolge gesammelt; die Abzeichensammlung jedes Kontos.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Alle Abzeichen, die Abzeichensammlung eines Kontos, dann seine Sammelliste"></a></td>
</tr>
<tr>
<td><strong>Creator-Abzeichen (Beta)</strong><br>Die Abzeichen, die Kanäle während eines Events fürs Zuschauen vergeben, gesammelt auf den Kanälen Ihrer Liste und denen, denen Sie folgen, sobald Sie es einschalten. Jedes Abzeichen ist nur auf dem Kanal seines Creators zu sehen und zu verwenden, nicht auf ganz Twitch. Auch die Abonnenten- und Bits-Abzeichen eines Kanals werden mit Ihrem Fortschritt aufgeführt.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Die Creator-Abzeichen der Kanäle eines Kontos, dann die anderen Abzeichen eines Kanals"></a></td>
</tr>
<tr>
<td><strong>Inventar und Abholen</strong><br>Abzuholende Belohnungen, solche, die auf die Verknüpfung des Herausgeberkontos warten, und abgeholte: „Alle abholen“ oder automatisch abgeholt.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Das Twitch-Inventar und „Alle abholen“"></a></td>
</tr>
<tr>
<td><strong>Ausschlüsse, Seite für Seite</strong><br>Ignorieren Sie eine Kampagne, einen Drop oder ein Abzeichen, schließen Sie eine Kategorie oder ein Wort aus, getrennt für Drops, Abzeichen oder Kanalpunkte; eine ausgelassene Kampagne sagt, warum. Ein Kanal lässt sich überall auslassen.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Eine Kategorie und ein Wort ausgeschlossen, dann eine Seite ausgeschaltet"></a></td>
</tr>
<tr>
<td><strong>Ihre Kanäle</strong><br>Fügen Sie sie über die Twitch-Suche hinzu, bearbeiten Sie mehrere auf einmal, importieren Sie eine Liste, die eines anderen Kontos oder die gefolgten Kanäle; eine Reihenfolge beim Zuschauen und ein Ziel pro Kanal. „Wechseln“ verlässt den geschauten Kanal, für eine Weile oder für immer.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Ein Kanal, über die Twitch-Suche hinzugefügt"></a></td>
</tr>
<tr>
<td><strong>Kanalpunkte</strong><br>Bonus-Truhen, Raids, Momente, Zuschauerserien, Chat-Präsenz; 3 Streams gleichzeitig, während ein Drop gesammelt wird. Eine Zuschauerserie wird nach einem verpassten Stream gerettet.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Ein Kanal aus der Liste, geschaut für einen Drop und für seine Kanalpunkte"></a></td>
</tr>
<tr>
<td><strong>Vorhersagen</strong><br>Wetten Sie mit einer Strategie oder Ihrer eigenen Wetttabelle, zu einem festen Zeitpunkt oder sobald Ihre Bedingungen erfüllt sind, oder auf das Ergebnis mit dem Titel Ihrer Wahl. Die Wirkung Ihrer eigenen Wette auf die Quote wird mitgerechnet, und ein Verlustlimit beendet das Wetten auf einem Kanal. Virtuelle Strategien testen andere Einstellungen, ohne Ihre Kanalpunkte auszugeben, und ein detaillierter Verlauf bewahrt jede Vorhersage auf. Standardmäßig aus.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Die Wettstrategien, eine neue aus einer Wetttabelle, dann der Verlauf der Wetten"></a></td>
</tr>
<tr>
<td><strong>Kanalpunkte-Spam</strong><br>Lösen Sie eine benutzerdefinierte Belohnung eines Kanals bis zu 25 Mal hintereinander ein, jede Serie im Journal.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="Eine Belohnung 10 Mal eingelöst, die im Chat des Kanals erscheint"></a></td>
</tr>
<tr>
<td><strong>Auf andere Konten anwenden</strong><br>Eine Änderung an einem Konto, auf den angehakten Konten wiederholt, ohne sonst etwas zu ändern. Kopieren Sie die Einstellungen eines anderen Kontos auf einmal, oder exportieren Sie die Konten und Einstellungen Ihrer Wahl in eine Datei.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Eine Einstellung geändert, dann auf zwei weitere Konten angewendet"></a></td>
</tr>
<tr>
<td><strong>Journal</strong><br>Jedes Ereignis, jede Anfrage und auf Wunsch jede Vorhersage, gefiltert nach Konto, Stufe und Typ, als CSV oder JSON exportiert. Eine Fehlermeldung sagt, was los ist, und führt zu ihren Details.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Die technischen Protokolle des Journals, gefiltert, dann kopiert"></a></td>
</tr>
<tr>
<td><strong>Statistik</strong><br>Kanalpunkte, Drops, Zuschauzeit und Vorhersagen über 7, 30 oder 90 Tage, und die Punktekurve jedes Kanals.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="Die Statistik über 30 Tage, dann die Punktekurve eines Kanals"></a></td>
</tr>
<tr>
<td><strong>Ihre Statistiken auf ttv-alerts.com</strong><br>Optional: Zuschauminuten, verdiente Punkte und abgeholte Drops Stunde für Stunde, aus der Ferne einsehbar, und der Live-Status von Twitch Miner auf Ihrem Handy, PC und in der Erweiterung. Twitch Miner sendet alle 15 Minuten, was jedes Konto tut (seinen Zustand, was es schaut, den Fortschritt seiner Kampagnen und seine Probleme), und früher, wenn ein Konto pausiert wird oder ein Problem hat. Dort erscheint es unter dem Namen aus „Auf Twitch Alerts angezeigter Name“, nie unter dem Namen des Computers.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="Das ttv-alerts.com-Konto in den App-Einstellungen, dann „Mit Twitch Alerts synchronisieren“ eines Kontos"></a></td>
</tr>
<tr>
<td><strong>Benachrichtigungen</strong><br>Discord, Telegram, ntfy und Webhooks: normal, kompakt oder eigene Nachrichten mit Live-Vorschau und Erwähnung einer Discord-Rolle oder eines Mitglieds, pro Konto und in eigener Sprache. Eine Zusammenfassung des Tages kommt als Bild oder als Text.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Die Nachrichtenformate: normal, kompakt oder benutzerdefiniert"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Eine App mit dem Dashboard in der Seitenleiste von Home Assistant und eine Integration mit Sensoren, Ereignissen und Aktionen für jedes Konto. Mit der Integration zeigt die Seitenleiste das eigene Symbol von Twitch Miner.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner in der Seitenleiste von Home Assistant"></a></td>
</tr>
<tr>
<td><strong>Lokale API und Fernzugriff</strong><br>Tokens mit eigenen Berechtigungen, signierte Webhooks und ein Live-Ereignisstream; das Dashboard auf Ihrem Smartphone über Cloudflare Quick Tunnel oder Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Fernzugriff über einen Cloudflare Quick Tunnel geöffnet, mit Adresse und QR-Code"></a></td>
</tr>
<tr>
<td><strong>Desktop oder Server</strong><br>Linux, Windows und macOS oder Docker, ein NAS, ein Raspberry Pi oder systemd: dasselbe Dashboard, etwa 80 MB Arbeitsspeicher mit 5 Konten. Der Computer bleibt wach, während ein Konto sammelt; auf einem Server wählen Sie das Passwort im Browser.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="Die Desktop-App und das Docker-Dashboard, die jeweils ihr Update anbieten"></a></td>
</tr>
<tr>
<td><strong>Standardmäßig sicher</strong><br>Kein Twitch-Passwort, verschlüsselt auf der Festplatte gespeicherte Sitzungen, ein optionales App-Passwort, signierte Updates, installiert, wann Sie es sagen.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Ein App-Passwort festgelegt, die App gesperrt, dann entsperrt"></a></td>
</tr>
<tr>
<td><strong>29 Sprachen</strong><br>Helles und dunkles Design, Symbol im Infobereich, Desktop-Benachrichtigungen; jede Seite merkt sich, wie Sie sie verlassen haben. Eine Oberflächengröße von 80 bis 150 % in der Desktop-App.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Sprachen, helles und dunkles Design, eine Desktop-Benachrichtigung und Start mit dem System"></a></td>
</tr>
</table>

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
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, dann öffnen Sie sofort <http://localhost:8080>: Wer es als Erstes öffnet, wählt das Passwort.
Alle Variablen, HTTPS hinter einem Reverse Proxy, Single Sign-on und Anleitungen für NAS:
[Docker](../wiki/docker.md).

</details>

## Dokumentation

| | |
|---|---|
| **Erste Schritte** | [Installation](../wiki/install.md) · [Ein Konto hinzufügen](../wiki/add-an-account.md) · [Auf dem Smartphone](../wiki/phone.md) · [Update](../wiki/update.md) |
| **Sammeln** | [Drops & Abzeichen](../wiki/drops-and-badges.md) · [Kanalpunkte](../wiki/channel-points.md) · [Journal & Statistik](../wiki/journal-and-statistics.md) · [Benachrichtigungen](../wiki/notifications.md) · [Konto bei Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Auf einem Server betreiben** | [Docker](../wiki/docker.md) · [Reverse Proxy & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux-Server](../wiki/linux-server.md) |
| **Skripte** | [Lokale API & Fernzugriff](../wiki/local-api-and-remote-access.md) · [Aus dem Quellcode bauen](../wiki/build-from-source.md) |
| **Hilfe** | [FAQ](../wiki/faq.md) · [Wie es funktioniert](../wiki/how-it-works.md) · [Sicherheit & Datenschutz](../wiki/security-and-privacy.md) · [Vergleich](../wiki/comparison.md) |

> [!WARNING]
> Dieses Projekt steht in keiner Verbindung zu Twitch. Ein Konto zu automatisieren kann
> gegen die Bedingungen von Twitch oder die Regeln einer Kampagne verstoßen.

Vom Team hinter [**Twitch Alerts 🔔**](https://ttv-alerts.com) und
[**Kick Alerts 🔔**](https://kick-alerts.com), den Discord-Bots, die Livestreams und
Drops-Kampagnen ankündigen. [AGPL-3.0](../../LICENSE). Inspiriert von [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
und ihren Forks.
