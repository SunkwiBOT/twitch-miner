<p align="center">
  <img src="../../ui/public/app-mark.svg" width="112" height="112" alt="Λογότυπο του Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<p align="center">
  <strong>Μαζεύει Drops του Twitch, σήματα και πόντους καναλιού σε όσους λογαριασμούς θέλετε, χωρίς πρόγραμμα περιήγησης και χωρίς ανοιχτή καρτέλα του Twitch.</strong><br>
  Εφαρμογή επιφάνειας εργασίας για Linux, Windows και macOS ή ο ίδιος web πίνακας ελέγχου σε Docker, σε NAS, σε Raspberry Pi ή στο Home Assistant.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Τελευταία έκδοση"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Λήψεις"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Πλατφόρμες: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Εικόνα Docker για amd64 και arm64"></a>
  <a href="https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Εφαρμογή Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-9146FF" alt="Άδεια MIT"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Προβολές">
</p>

<p align="center">
  <a href="https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps"><img src="https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg" alt="Προσθήκη του αποθετηρίου στην εγκατάστασή σας Home Assistant"></a>
</p>

<p align="center">
  <a href="#download"><strong>Λήψη</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Δοκιμάστε το ντέμο</a> •
  <a href="../wiki/README.md">Τεκμηρίωση</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Αναφορά σφάλματος</a>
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
  <strong>Ελληνικά</strong> ·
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
  <img src="../media/en/presentation.avif" alt="Παρουσίαση του Twitch Miner σε βίντεο">
</p>

## Λειτουργίες

| Λειτουργία | Σε δράση |
|---|---|
| **Πολλοί λογαριασμοί, μία εφαρμογή**<br>Κάθε λογαριασμός μαζεύει ό,τι αφήνουν ενεργό οι διακόπτες του: Drops, σήματα, πόντους καναλιού. Η Επισκόπησή του δείχνει τι παρακολουθεί τώρα, τι ακολουθεί και γιατί. Η Αρχική δείχνει την καμπάνια που φαρμάρει κάθε λογαριασμός, τις ημερομηνίες της και τη γραμμή προόδου της. | <img src="../media/en/accounts-mining.avif" width="320" alt="Τρεις λογαριασμοί μαζεύουν ταυτόχρονα, στην Αρχική"> |
| **Τι θα μαζεύεται, κατά σειρά**<br>Μια λίστα μαζέματος ανά λογαριασμό: κατηγορίες προτεραιότητας, παιχνίδια Steam που έχετε, απαιτείται συνδρομή, σήματα και αποστολές, αντικείμενα παιχνιδιού, emote, συνδεδεμένες και μη συνδεδεμένες κατηγορίες. Σύρετε τις σειρές, απενεργοποιήστε κάποια, κρατήστε μόνο τις καρφιτσωμένες καμπάνιες σας. Η γραμμή μιας καμπάνιας έχει ένα τμήμα ανά ανταμοιβή: δείξτε το για να δείτε τα λεπτά και την κατάστασή της. | <img src="../media/en/drops-order.avif" width="320" alt="Η σειρά μαζέματος: μια καμπάνια μετακινείται, μια κατηγορία προστίθεται και μετά μια καμπάνια μαζεύεται πρώτη"> |
| **Πρώτα τα παιχνίδια σας στο Steam**<br>Συνδέστε τους λογαριασμούς σας Steam στο ttv-alerts.com ή εισαγάγετε το δικό σας κλειδί Steam Web API: οι καμπάνιες των παιχνιδιών που έχετε παίρνουν δική τους σειρά στη λίστα μαζέματος, και ενημερώνεστε όταν κάποια δεν μπορεί πλέον να ολοκληρωθεί εγκαίρως. Ο μόνος συνδεδεμένος λογαριασμός Steam επιλέγεται αυτόματα. | <img src="../media/en/steam-games.avif" width="320" alt="Ένας λογαριασμός Steam και τα παιχνίδια του και μετά η σειρά «Παιχνίδια Steam που έχετε»"> |
| **Κάθε καμπάνια και κάθε σήμα**<br>Κάθε ενεργή καμπάνια Drops και κάθε καθολικό σήμα συνομιλίας, ως ημερολόγιο ή ως κάρτες, με αναζήτηση, φίλτρα και τις λεπτομέρειες κάθε καμπάνιας. Κάθε καμπάνια δείχνει την ημερομηνία έναρξης και λήξης και τον χρόνο που απομένει· μια ανταμοιβή, πόσες συνδρομές απαιτεί. | <img src="../media/en/drops-catalogue.avif" width="320" alt="Η σελίδα Drop & σήματα ως ημερολόγιο, οι κάρτες και μετά οι λεπτομέρειες μιας καμπάνιας"> |
| **Σήματα και αποστολές (beta)**<br>Drops σημάτων, αποστολές του Twitch, εξελίξεις και σήματα Recap, που μαζεύονται με τη σειρά σας· η συλλογή σημάτων κάθε λογαριασμού. | <img src="../media/en/badges.avif" width="320" alt="Όλα τα σήματα, η συλλογή σημάτων ενός λογαριασμού και μετά η λίστα μαζέματός του"> |
| **Συλλογή και παραλαβές**<br>Ανταμοιβές προς παραλαβή, που περιμένουν σύνδεση του λογαριασμού εκδότη, και που παραλήφθηκαν: «Παραλαβή όλων» ή αυτόματη παραλαβή. | <img src="../media/en/drops-inventory.avif" width="320" alt="Η Συλλογή Drop στο Twitch και το «Παραλαβή όλων»"> |
| **Εξαιρέσεις, ανά πλευρά**<br>Αγνοήστε μια καμπάνια, ένα Drop ή ένα σήμα, εξαιρέστε μια κατηγορία ή μια λέξη, χωριστά για Drops, σήματα ή πόντους καναλιού· μια καμπάνια που μένει εκτός λέει γιατί. | <img src="../media/en/exclusions.avif" width="320" alt="Μια κατηγορία και μια λέξη εξαιρεμένες και μετά μια πλευρά απενεργοποιημένη"> |
| **Τα κανάλια σας**<br>Προσθέστε τα μέσω της αναζήτησης του Twitch, επεξεργαστείτε πολλά μαζί, εισαγάγετε μια λίστα, τη λίστα ενός άλλου λογαριασμού ή τα ακολουθούμενα κανάλια· μια σειρά παρακολούθησης και ένας στόχος ανά κανάλι. | <img src="../media/en/streamer-add.avif" width="320" alt="Ένα κανάλι που προστέθηκε μέσω της αναζήτησης του Twitch"> |
| **Πόντοι καναλιού**<br>Μπόνους σεντούκια, raid, στιγμές, σερί παρακολούθησης, προβλέψεις, παρουσία στη συνομιλία· 3 streams ταυτόχρονα όσο μαζεύεται ένα Drop. | <img src="../media/en/drops-streamers-first.avif" width="320" alt="Ένα κανάλι της λίστας, που παρακολουθείται για ένα Drop και για τους πόντους καναλιού του"> |
| **Spam πόντων καναλιού**<br>Εξαργυρώστε μια προσαρμοσμένη ανταμοιβή ενός καναλιού έως 25 φορές στη σειρά, με κάθε σειρά στο Χρονικό. | <img src="../media/en/spam-points.avif" width="320" alt="Μια ανταμοιβή εξαργυρωμένη 10 φορές, που εμφανίζεται στη συνομιλία του καναλιού"> |
| **Εφαρμογή σε άλλους λογαριασμούς**<br>Μια αλλαγή σε έναν λογαριασμό γίνεται ξανά στους λογαριασμούς που επιλέγετε, χωρίς να αγγίζεται τίποτε άλλο. | <img src="../media/en/apply-to-accounts.avif" width="320" alt="Μια ρύθμιση που άλλαξε και μετά εφαρμόστηκε σε δύο άλλους λογαριασμούς"> |
| **Χρονικό**<br>Κάθε συμβάν και κάθε αίτημα, φιλτραρισμένα ανά λογαριασμό, επίπεδο και τύπο, με εξαγωγή σε CSV ή JSON. | <img src="../media/en/journal-requests.avif" width="320" alt="Τα τεχνικά αρχεία καταγραφής του Χρονικού, φιλτραρισμένα και μετά αντιγραμμένα"> |
| **Στατιστικά**<br>Πόντοι καναλιού, Drops, χρόνος παρακολούθησης και προβλέψεις σε 7, 30 ή 90 ημέρες, και η καμπύλη πόντων κάθε καναλιού. | <img src="../media/en/stats.avif" width="320" alt="Τα Στατιστικά για 30 ημέρες και μετά η καμπύλη πόντων ενός καναλιού"> |
| **Τα στατιστικά σας στο ttv-alerts.com**<br>Προαιρετικό: λεπτά παρακολούθησης, πόντοι που κερδήθηκαν και Drops που παραλήφθηκαν ώρα προς ώρα, προβλέψιμα από απόσταση, και η ζωντανή κατάσταση του Twitch Miner στο κινητό, στον υπολογιστή και στην επέκτασή σας. Το Twitch Miner στέλνει τι κάνει κάθε λογαριασμός (την κατάστασή του, τι παρακολουθεί, την πρόοδο των καμπανιών του και τα προβλήματά του) κάθε 15 λεπτά, και νωρίτερα όταν ένας λογαριασμός μπαίνει σε παύση ή έχει πρόβλημα. Εκεί εμφανίζεται με το όνομα από το «Όνομα που εμφανίζεται στο Twitch Alerts», ποτέ με το όνομα του υπολογιστή. | <img src="../media/en/site-stats.avif" width="320" alt="Ο λογαριασμός ttv-alerts.com στις ρυθμίσεις εφαρμογής και μετά το «Συγχρονισμός με Twitch Alerts» ενός λογαριασμού"> |
| **Ειδοποιήσεις**<br>Discord, Telegram και webhook: πλήρη, σύντομα ή δικά σας μηνύματα με ζωντανή προεπισκόπηση, ανά λογαριασμό και στη δική τους γλώσσα. | <img src="../media/en/notifications.avif" width="320" alt="Οι μορφές μηνυμάτων: κανονική, συμπαγής ή προσαρμοσμένη"> |
| **Home Assistant**<br>Μια εφαρμογή με τον πίνακα ελέγχου στην πλαϊνή στήλη του Home Assistant και μια ενσωμάτωση με τους αισθητήρες, τα συμβάντα και τις ενέργειες κάθε λογαριασμού. Με την ενσωμάτωση, η πλαϊνή γραμμή δείχνει το δικό του εικονίδιο του Twitch Miner. | <img src="../media/en/home-assistant.avif" width="320" alt="Το Twitch Miner στην πλαϊνή στήλη του Home Assistant"> |
| **Τοπικό API και απομακρυσμένη πρόσβαση**<br>Token με δικά τους δικαιώματα, υπογεγραμμένα webhook και ζωντανή ροή συμβάντων· ο πίνακας ελέγχου στο τηλέφωνό σας μέσω Cloudflare Quick Tunnel ή Tailscale. | <img src="../media/en/remote-access.avif" width="320" alt="Απομακρυσμένη πρόσβαση ανοιγμένη μέσω Cloudflare Quick Tunnel, με τη διεύθυνση και τον κωδικό QR της"> |
| **Επιφάνεια εργασίας ή server**<br>Linux, Windows και macOS ή Docker, NAS, Raspberry Pi ή systemd: ο ίδιος πίνακας ελέγχου, περίπου 3 MB μνήμης ανά λογαριασμό. | <img src="../media/en/updates.avif" width="320" alt="Η εφαρμογή επιφάνειας εργασίας και ο πίνακας ελέγχου του Docker, καθένας προτείνει την ενημέρωσή του"> |
| **Ασφαλές από προεπιλογή**<br>Κανένας κωδικός Twitch, συνεδρίες κρυπτογραφημένες στον δίσκο, προαιρετικός κωδικός εφαρμογής, υπογεγραμμένες ενημερώσεις που εγκαθίστανται όταν το αποφασίσετε. | <img src="../media/en/security-lock.avif" width="320" alt="Ένας κωδικός εφαρμογής ορίζεται, η εφαρμογή κλειδώνει και μετά ξεκλειδώνει"> |
| **29 γλώσσες**<br>Φωτεινό και σκούρο θέμα, εικονίδιο στη γραμμή συστήματος, ειδοποιήσεις επιφάνειας εργασίας· κάθε σελίδα θυμάται πώς την αφήσατε. Μέγεθος διεπαφής από 80 έως 150 % στην εφαρμογή υπολογιστή. | <img src="../media/en/basics.avif" width="320" alt="Γλώσσες, φωτεινό και σκούρο θέμα, μια ειδοποίηση επιφάνειας εργασίας και εκκίνηση με το σύστημα"> |

> [!NOTE]
> Η σύνδεση σε λογαριασμό [ttv-alerts.com](https://ttv-alerts.com), στις
> **Ρυθμίσεις εφαρμογής › Twitch Alerts › Λογαριασμός Twitch Alerts**, είναι προαιρετική: φέρνει τον
> κατάλογο Drops κάθε 2 λεπτά και τα στατιστικά σας στο ttv-alerts.com. Τι στέλνει η εφαρμογή
> και πότε: [Ασφάλεια & απόρρητο](../wiki/security-and-privacy.md).

## <a name="download"></a>Λήψη

| Windows | macOS | Linux | Server |
|---|---|---|---|
| [Πρόγραμμα εγκατάστασης](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [φορητό](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [πρόγραμμα εγκατάστασης](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [φορητό](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Εικόνα δίσκου](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 ή νεότερο, Intel και Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux server](../wiki/linux-server.md)<br><sub>amd64 και arm64</sub> |

<details>
<summary><strong>macOS</strong>: η πρώτη εκκίνηση</summary>

Η έκδοση για macOS δεν έχει περάσει notarization: την πρώτη φορά, ανοίξτε την εφαρμογή και μετά
πηγαίνετε στις **Ρυθμίσεις συστήματος › Απόρρητο και ασφάλεια** και κάντε κλικ στο **Άνοιγμα οπωσδήποτε**.
Εντολές τερματικού, φάκελοι δεδομένων και απεγκατάσταση: [Εγκατάσταση](../wiki/install.md).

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
      MINER_PASSWORD: "change-me"   # υποχρεωτικός: δικός σας, 12 χαρακτήρες ή περισσότεροι
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, μετά ανοίξτε το <http://localhost:8080> και εισαγάγετε τον κωδικό. Όλες οι
μεταβλητές, HTTPS πίσω από reverse proxy, ενιαία σύνδεση (SSO) και οδηγοί για NAS:
[Docker](../wiki/docker.md).

</details>

## Τεκμηρίωση

| | |
|---|---|
| **Ξεκινώντας** | [Εγκατάσταση](../wiki/install.md) · [Προσθήκη λογαριασμού](../wiki/add-an-account.md) · [Ενημέρωση](../wiki/update.md) |
| **Μάζεμα** | [Drop & σήματα](../wiki/drops-and-badges.md) · [Πόντοι καναλιού](../wiki/channel-points.md) · [Χρονικό & στατιστικά](../wiki/journal-and-statistics.md) · [Ειδοποιήσεις](../wiki/notifications.md) · [Λογαριασμός Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Εκτέλεση σε server** | [Docker](../wiki/docker.md) · [Reverse proxy & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux server](../wiki/linux-server.md) |
| **Script** | [Τοπικό API & απομακρυσμένη πρόσβαση](../wiki/local-api-and-remote-access.md) · [Μεταγλώττιση από τον πηγαίο κώδικα](../wiki/build-from-source.md) |
| **Βοήθεια** | [Συχνές ερωτήσεις](../wiki/faq.md) · [Πώς λειτουργεί](../wiki/how-it-works.md) · [Ασφάλεια & απόρρητο](../wiki/security-and-privacy.md) · [Σύγκριση](../wiki/comparison.md) |

> [!WARNING]
> Αυτό το έργο δεν σχετίζεται με το Twitch. Η αυτοματοποίηση ενός λογαριασμού μπορεί να παραβιάζει τους όρους
> του Twitch ή τους κανόνες μιας καμπάνιας.

Από την ομάδα πίσω από τα [**Twitch Alerts 🔔**](https://ttv-alerts.com) και
[**Kick Alerts 🔔**](https://kick-alerts.com), τα bot Discord που ανακοινώνουν ζωντανές μεταδόσεις και
καμπάνιες Drops. [MIT](../../LICENSE). Εμπνευσμένο από το [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
το [Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
και τα fork τους.
