<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Logoul Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Încearcă demo-ul</a></h3>

<p align="center">
  <strong>Colectează Dropuri Twitch, embleme și puncte de canal pe câte conturi vrei, fără browser și fără vreo filă Twitch deschisă.</strong><br>
  O aplicație desktop pentru Linux, Windows și macOS sau același panou web pe Docker, un NAS, un Raspberry Pi sau Home Assistant, <strong>de la circa 50 MB de RAM</strong> pe un server.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Cea mai recentă versiune"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Descărcări"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Platforme: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Imagine Docker pentru amd64 și arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Aplicație Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="Licență AGPL-3.0"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Vizualizări">
</p>

<p align="center">
  <a href="#download"><strong>Descarcă</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Încearcă demo-ul</a> •
  <a href="../wiki/README.md">Documentație</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Raportează o eroare</a>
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
  <strong>Română</strong> ·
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Prezentare video Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**De care am nevoie?**

| Aplicație | Integrare |
|---|---|
| Rulează Twitch Miner pe dispozitivul cu Home Assistant. Necesită Home Assistant OS. | Afișează și controlează Twitch Miner în Home Assistant, oriunde ar rula: în aplicație, în Docker, pe un NAS sau pe alt computer. |
| [![Aplicație Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integrare Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Funcționează împreună: aplicația rulează Twitch Miner, iar integrarea aduce conturile lui în panourile și automatizările tale.

## Funcționalități

<table>
<tr><th>Funcționalitate</th><th width="346">În acțiune</th></tr>
<tr>
<td><strong>Multe conturi, o singură aplicație</strong><br>Fiecare cont colectează ce îi lasă activat comutatoarele: Dropuri, embleme, puncte de canal. Pagina sa Prezentare arată ce vizionează acum, ce urmează și de ce. Pagina Acasă arată campania pe care o farmează fiecare cont, datele ei și bara ei de progres.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Trei conturi care colectează în același timp, pe pagina Acasă"></a></td>
</tr>
<tr>
<td><strong>Ce să se colecteze, în ordine</strong><br>O listă de colectare pentru fiecare cont: categorii prioritare, jocuri Steam deținute, abonament necesar, embleme și misiuni, obiecte în joc, emoticoane, categorii conectate și neconectate. Trage rândurile, dezactivează unul, păstrează doar campaniile tale fixate. Categoriile neconectate se pot limita la categoriile tale prioritare. Bara unei campanii are câte un segment pentru fiecare recompensă: indicați-l pentru minutele și starea ei.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="Ordinea de colectare: o campanie mutată, o categorie adăugată, apoi o campanie colectată prima"></a></td>
</tr>
<tr>
<td><strong>Jocurile tale Steam mai întâi</strong><br>Conectează-ți conturile Steam pe ttv-alerts.com sau introdu propria cheie Steam Web API: campaniile jocurilor pe care le deții primesc propriul rând în lista de colectare și afli când una nu se mai poate termina la timp. Singurul cont Steam conectat este ales de la sine.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Un cont Steam și jocurile lui deținute, apoi rândul „Jocuri Steam deținute”"></a></td>
</tr>
<tr>
<td><strong>Fiecare campanie și emblemă</strong><br>Fiecare campanie de Dropuri în desfășurare și fiecare emblemă de chat globală, sub formă de calendar sau de carduri, cu căutare, filtre și fișa fiecărei campanii. Fiecare campanie își arată data de început și de sfârșit și timpul rămas; o recompensă, câte abonamente cere.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="Pagina Dropuri și embleme sub formă de calendar, cardurile, apoi fișa unei campanii"></a></td>
</tr>
<tr>
<td><strong>Embleme și misiuni (beta)</strong><br>Dropuri cu embleme, misiuni Twitch, evoluții și embleme Recap, colectate în ordinea ta; colecția de embleme a fiecărui cont.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Toate emblemele, colecția de embleme a unui cont, apoi lista lui de colectare"></a></td>
</tr>
<tr>
<td><strong>Embleme de creator (beta)</strong><br>Emblemele pe care canalele le dau pentru vizionare în timpul unui eveniment, colectate pe canalele din lista ta și pe cele pe care le urmărești, imediat ce activezi opțiunea. Fiecare emblemă se vede și se poate folosi doar pe canalul creatorului ei, nu pe tot Twitch. Sunt afișate și emblemele de abonat și de Bits ale unui canal, cu progresul tău.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Emblemele de creator ale canalelor unui cont, apoi celelalte embleme ale unui canal"></a></td>
</tr>
<tr>
<td><strong>Inventar și revendicări</strong><br>Recompense de revendicat, care așteaptă conectarea contului de editor și revendicate: „Revendică tot” sau revendicate automat.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Inventarul Twitch și „Revendică tot”"></a></td>
</tr>
<tr>
<td><strong>Excluderi, una lângă alta</strong><br>Ignoră o campanie, un Drop sau o emblemă, exclude o categorie sau un cuvânt, separat pentru Dropuri, embleme sau puncte de canal; o campanie lăsată deoparte spune de ce. Un canal poate fi exclus de peste tot.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="O categorie și un cuvânt excluse, apoi o parte dezactivată"></a></td>
</tr>
<tr>
<td><strong>Canalele tale</strong><br>Adaugă-le prin căutarea Twitch, editează mai multe deodată, importă o listă, lista altui cont sau canalele urmărite; o ordine de vizionare și un obiectiv pentru fiecare canal. „Schimbă” părăsește canalul vizionat, pentru o vreme sau definitiv.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Un canal adăugat prin căutarea Twitch"></a></td>
</tr>
<tr>
<td><strong>Puncte de canal</strong><br>Cufere bonus, raiduri, momente, serii de vizionare, prezență în chat; 3 streamuri simultan cât timp se colectează un Drop. O serie de vizionare este salvată după o transmisiune ratată.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Un canal din listă, vizionat pentru un Drop și pentru punctele lui de canal"></a></td>
</tr>
<tr>
<td><strong>Predicții</strong><br>Pariază cu o strategie sau cu propriul tabel de pariuri, la o oră fixă sau imediat ce condițiile tale sunt îndeplinite, ori pe rezultatul cu titlul ales de tine. Efectul propriului pariu asupra cotei este luat în calcul, iar o limită de pierderi oprește pariurile pe un canal. Strategiile virtuale încearcă alte setări fără să îți cheltuie punctele de canal, iar un istoric detaliat păstrează fiecare predicție. Dezactivat implicit.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Strategiile de pariere, una nouă creată dintr-un tabel de pariuri, apoi istoricul pariurilor"></a></td>
</tr>
<tr>
<td><strong>Spam de puncte de canal</strong><br>Răscumpără o recompensă personalizată a unui canal de până la 25 de ori la rând, fiecare serie în Jurnal.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="O recompensă răscumpărată de 10 ori, ajunsă în chatul canalului"></a></td>
</tr>
<tr>
<td><strong>Aplică la alte conturi</strong><br>O modificare făcută pe un cont, repetată pe conturile pe care le bifezi, fără să atingă altceva. Copiază dintr-o dată setările altui cont sau exportă într-un fișier conturile și setările pe care le alegi.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="O setare schimbată, apoi aplicată la alte două conturi"></a></td>
</tr>
<tr>
<td><strong>Jurnal</strong><br>Fiecare eveniment, fiecare cerere și, dacă vrei, fiecare predicție, filtrate după cont, nivel și tip, exportate ca CSV sau JSON. Un mesaj de eroare spune ce se întâmplă și duce la detalii.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Logurile tehnice ale Jurnalului, filtrate, apoi copiate"></a></td>
</tr>
<tr>
<td><strong>Statistici</strong><br>Puncte de canal, Dropuri, timp de vizionare și predicții în ultimele 7, 30 sau 90 de zile și curba de puncte a fiecărui canal.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="Statisticile pe 30 de zile, apoi curba de puncte a unui canal"></a></td>
</tr>
<tr>
<td><strong>Statisticile tale pe ttv-alerts.com</strong><br>Opțional: minute vizionate, puncte câștigate și Dropuri revendicate oră cu oră, vizibile de la distanță, și starea live a Twitch Miner pe telefon, PC și extensie. Twitch Miner trimite ce face fiecare cont (starea lui, ce urmărește, progresul campaniilor lui și problemele lui) la fiecare 15 minute și mai devreme când un cont este pus pe pauză sau are o problemă. Acolo apare cu numele din „Numele afișat pe Twitch Alerts”, niciodată cu numele computerului.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="Contul ttv-alerts.com în setările aplicației, apoi „Sincronizează cu Twitch Alerts” al unui cont"></a></td>
</tr>
<tr>
<td><strong>Notificări</strong><br>Discord, Telegram, ntfy și webhookuri: mesaje normale, compacte sau proprii cu previzualizare live și menționarea unui rol sau membru Discord, pentru fiecare cont și în propria lor limbă. Un rezumat al zilei vine ca imagine sau ca text.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Formatele de mesaj: normal, compact sau personalizat"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>O aplicație cu panoul în bara laterală a Home Assistant și o integrare cu senzorii, evenimentele și acțiunile fiecărui cont. Cu integrarea, bara laterală arată pictograma proprie a Twitch Miner.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner în bara laterală a Home Assistant"></a></td>
</tr>
<tr>
<td><strong>API local și acces de la distanță</strong><br>Tokenuri cu propriile permisiuni, webhookuri semnate și un flux live de evenimente; panoul pe telefonul tău prin Cloudflare Quick Tunnel sau Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Acces de la distanță deschis printr-un Cloudflare Quick Tunnel, cu adresa și codul QR"></a></td>
</tr>
<tr>
<td><strong>Desktop sau server</strong><br>Linux, Windows și macOS sau Docker, un NAS, un Raspberry Pi ori systemd: același panou, în jur de 80 MB de memorie cu 5 conturi. Computerul rămâne treaz cât timp un cont colectează; pe un server, alegi parola în browser.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="Aplicația desktop și panoul Docker, fiecare oferind actualizarea sa"></a></td>
</tr>
<tr>
<td><strong>Sigur implicit</strong><br>Fără parola Twitch, sesiuni criptate pe disc, o parolă opțională a aplicației, actualizări semnate instalate când spui tu.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="O parolă a aplicației setată, aplicația blocată, apoi deblocată"></a></td>
</tr>
<tr>
<td><strong>29 de limbi</strong><br>Teme luminoasă și întunecată, pictogramă în bara de sistem, notificări desktop; fiecare pagină ține minte cum ai lăsat-o. O dimensiune a interfeței de la 80 la 150 % în aplicația desktop.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Limbi, temele luminoasă și întunecată, o notificare desktop și pornirea odată cu sistemul"></a></td>
</tr>
</table>

> [!NOTE]
> Autentificarea într-un cont [ttv-alerts.com](https://ttv-alerts.com), în **Setările aplicației › Twitch Alerts › Cont Twitch Alerts**, este opțională:
> aduce catalogul de Dropuri la fiecare 2 minute și statisticile tale pe ttv-alerts.com. Ce trimite
> aplicația și când: [Securitate și confidențialitate](../wiki/security-and-privacy.md).

## <a name="download"></a>Descărcare

| Windows | macOS | Linux | Server |
|---|---|---|---|
| [Program de instalare](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [portabil](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [program de instalare](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [portabil](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Imagine de disc](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 sau mai nou, Intel și Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Server Linux](../wiki/linux-server.md)<br><sub>amd64 și arm64</sub> |

<details>
<summary><strong>macOS</strong>: prima pornire</summary>

Versiunea pentru macOS nu este notarizată: prima dată, deschide aplicația, apoi mergi la
**Configurări sistem › Confidențialitate și securitate** și fă clic pe **Deschide oricum**.
Comenzi de terminal, dosare de date și dezinstalare: [Instalare](../wiki/install.md).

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

`docker compose up -d`, apoi deschide <http://localhost:8080> imediat: prima persoană care îl deschide alege parola.
Toate variabilele, HTTPS în spatele unui reverse proxy, autentificare unică și ghiduri pentru NAS:
[Docker](../wiki/docker.md).

</details>

## Documentație

| | |
|---|---|
| **Primii pași** | [Instalare](../wiki/install.md) · [Adaugă un cont](../wiki/add-an-account.md) · [Pe telefon](../wiki/phone.md) · [Actualizare](../wiki/update.md) |
| **Colectare** | [Dropuri & embleme](../wiki/drops-and-badges.md) · [Puncte de canal](../wiki/channel-points.md) · [Jurnal & statistici](../wiki/journal-and-statistics.md) · [Notificări](../wiki/notifications.md) · [Cont Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Rulare pe un server** | [Docker](../wiki/docker.md) · [Reverse proxy & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Server Linux](../wiki/linux-server.md) |
| **Scripturi** | [API local & acces de la distanță](../wiki/local-api-and-remote-access.md) · [Compilare din sursă](../wiki/build-from-source.md) |
| **Ajutor** | [Întrebări frecvente](../wiki/faq.md) · [Cum funcționează](../wiki/how-it-works.md) · [Securitate & confidențialitate](../wiki/security-and-privacy.md) · [Comparație](../wiki/comparison.md) |

> [!WARNING]
> Acest proiect nu este afiliat cu Twitch. Automatizarea unui cont poate încălca termenii
> Twitch sau regulile unei campanii.

De la echipa din spatele [**Twitch Alerts 🔔**](https://ttv-alerts.com) și
[**Kick Alerts 🔔**](https://kick-alerts.com), boturile Discord care anunță transmisiunile live și
campaniile de Dropuri. [AGPL-3.0](../../LICENSE). Inspirat de [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
și fork-urile lor.
