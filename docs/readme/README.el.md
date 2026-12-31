<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Λογότυπο του Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Δοκιμάστε το ντέμο</a></h3>

<p align="center">
  <strong>Μαζεύει Drops του Twitch, σήματα και πόντους καναλιού σε όσους λογαριασμούς θέλετε, χωρίς πρόγραμμα περιήγησης και χωρίς ανοιχτή καρτέλα του Twitch.</strong><br>
  Εφαρμογή επιφάνειας εργασίας για Linux, Windows και macOS ή ο ίδιος web πίνακας ελέγχου σε Docker, σε NAS, σε Raspberry Pi ή στο Home Assistant, <strong>από περίπου 50 MB RAM</strong> σε server.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Τελευταία έκδοση"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Λήψεις"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Πλατφόρμες: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Εικόνα Docker για amd64 και arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Εφαρμογή Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="Άδεια AGPL-3.0"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Προβολές">
</p>

<p align="center">
  <a href="#download"><strong>Λήψη</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Δοκιμάστε το ντέμο</a> •
  <a href="../wiki/README.md">Τεκμηρίωση</a> •
  <a href="#home-assistant">Home Assistant</a> •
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Παρουσίαση του Twitch Miner σε βίντεο"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Ποιο χρειάζομαι;**

| Εφαρμογή | Ενσωμάτωση |
|---|---|
| Εκτελεί το Twitch Miner στο μηχάνημα του Home Assistant. Απαιτεί Home Assistant OS. | Δείχνει και ελέγχει το Twitch Miner στο Home Assistant, όπου κι αν εκτελείται: στην εφαρμογή, στο Docker, σε NAS ή σε άλλον υπολογιστή. |
| [![Εφαρμογή Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Ενσωμάτωση Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Λειτουργούν μαζί: η εφαρμογή εκτελεί το Twitch Miner και η ενσωμάτωση φέρνει τους λογαριασμούς του στους πίνακες ελέγχου και στους αυτοματισμούς σας.

## Λειτουργίες

<table>
<tr><th>Λειτουργία</th><th width="346">Σε δράση</th></tr>
<tr>
<td><strong>Πολλοί λογαριασμοί, μία εφαρμογή</strong><br>Κάθε λογαριασμός μαζεύει ό,τι αφήνουν ενεργό οι διακόπτες του: Drops, σήματα, πόντους καναλιού. Η Επισκόπησή του δείχνει τι παρακολουθεί τώρα, τι ακολουθεί και γιατί. Η Αρχική δείχνει την καμπάνια που φαρμάρει κάθε λογαριασμός, τις ημερομηνίες της και τη γραμμή προόδου της.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Τρεις λογαριασμοί μαζεύουν ταυτόχρονα, στην Αρχική"></a></td>
</tr>
<tr>
<td><strong>Τι θα μαζεύεται, κατά σειρά</strong><br>Μια λίστα μαζέματος ανά λογαριασμό: κατηγορίες προτεραιότητας, παιχνίδια Steam που έχετε, απαιτείται συνδρομή, σήματα και αποστολές, αντικείμενα παιχνιδιού, emote, συνδεδεμένες και μη συνδεδεμένες κατηγορίες. Σύρετε τις σειρές, απενεργοποιήστε κάποια, κρατήστε μόνο τις καρφιτσωμένες καμπάνιες σας. Οι μη συνδεδεμένες κατηγορίες μπορούν να περιοριστούν στις κατηγορίες προτεραιότητάς σας. Η γραμμή μιας καμπάνιας έχει ένα τμήμα ανά ανταμοιβή: δείξτε το για να δείτε τα λεπτά και την κατάστασή της.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="Η σειρά μαζέματος: μια καμπάνια μετακινείται, μια κατηγορία προστίθεται και μετά μια καμπάνια μαζεύεται πρώτη"></a></td>
</tr>
<tr>
<td><strong>Πρώτα τα παιχνίδια σας στο Steam</strong><br>Συνδέστε τους λογαριασμούς σας Steam στο ttv-alerts.com ή εισαγάγετε το δικό σας κλειδί Steam Web API: οι καμπάνιες των παιχνιδιών που έχετε παίρνουν δική τους σειρά στη λίστα μαζέματος, και ενημερώνεστε όταν κάποια δεν μπορεί πλέον να ολοκληρωθεί εγκαίρως. Ο μόνος συνδεδεμένος λογαριασμός Steam επιλέγεται αυτόματα.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Ένας λογαριασμός Steam και τα παιχνίδια του και μετά η σειρά «Παιχνίδια Steam που έχετε»"></a></td>
</tr>
<tr>
<td><strong>Κάθε καμπάνια και κάθε σήμα</strong><br>Κάθε ενεργή καμπάνια Drops και κάθε καθολικό σήμα συνομιλίας, ως ημερολόγιο ή ως κάρτες, με αναζήτηση, φίλτρα και τις λεπτομέρειες κάθε καμπάνιας. Κάθε καμπάνια δείχνει την ημερομηνία έναρξης και λήξης και τον χρόνο που απομένει· μια ανταμοιβή, πόσες συνδρομές απαιτεί.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="Η σελίδα Drop & σήματα ως ημερολόγιο, οι κάρτες και μετά οι λεπτομέρειες μιας καμπάνιας"></a></td>
</tr>
<tr>
<td><strong>Σήματα και αποστολές (beta)</strong><br>Drops σημάτων, αποστολές του Twitch, εξελίξεις και σήματα Recap, που μαζεύονται με τη σειρά σας· η συλλογή σημάτων κάθε λογαριασμού.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Όλα τα σήματα, η συλλογή σημάτων ενός λογαριασμού και μετά η λίστα μαζέματός του"></a></td>
</tr>
<tr>
<td><strong>Σήματα δημιουργών (beta)</strong><br>Τα σήματα που δίνουν τα κανάλια για την παρακολούθησή τους σε μια εκδήλωση, που μαζεύονται στα κανάλια της λίστας σας και σε όσα ακολουθείτε, μόλις το ενεργοποιήσετε. Κάθε σήμα φαίνεται και χρησιμοποιείται μόνο στο κανάλι του δημιουργού του, όχι σε όλο το Twitch. Εμφανίζονται και τα σήματα συνδρομητών και Bits ενός καναλιού, με την πρόοδό σας.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Τα σήματα δημιουργών των καναλιών ενός λογαριασμού και μετά τα άλλα σήματα ενός καναλιού"></a></td>
</tr>
<tr>
<td><strong>Συλλογή και παραλαβές</strong><br>Ανταμοιβές προς παραλαβή, που περιμένουν σύνδεση του λογαριασμού εκδότη, και που παραλήφθηκαν: «Παραλαβή όλων» ή αυτόματη παραλαβή.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Η Συλλογή Drop στο Twitch και το «Παραλαβή όλων»"></a></td>
</tr>
<tr>
<td><strong>Εξαιρέσεις, ανά πλευρά</strong><br>Αγνοήστε μια καμπάνια, ένα Drop ή ένα σήμα, εξαιρέστε μια κατηγορία ή μια λέξη, χωριστά για Drops, σήματα ή πόντους καναλιού· μια καμπάνια που μένει εκτός λέει γιατί. Ένα κανάλι μπορεί να εξαιρεθεί παντού.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Μια κατηγορία και μια λέξη εξαιρεμένες και μετά μια πλευρά απενεργοποιημένη"></a></td>
</tr>
<tr>
<td><strong>Τα κανάλια σας</strong><br>Προσθέστε τα μέσω της αναζήτησης του Twitch, επεξεργαστείτε πολλά μαζί, εισαγάγετε μια λίστα, τη λίστα ενός άλλου λογαριασμού ή τα ακολουθούμενα κανάλια· μια σειρά παρακολούθησης και ένας στόχος ανά κανάλι. «Αλλαγή» αφήνει το κανάλι που παρακολουθείται, για λίγο ή για πάντα.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Ένα κανάλι που προστέθηκε μέσω της αναζήτησης του Twitch"></a></td>
</tr>
<tr>
<td><strong>Πόντοι καναλιού</strong><br>Μπόνους σεντούκια, raid, στιγμές, σερί παρακολούθησης, παρουσία στη συνομιλία· 3 streams ταυτόχρονα όσο μαζεύεται ένα Drop. Ένα σερί παρακολούθησης σώζεται μετά από μια χαμένη μετάδοση.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Ένα κανάλι της λίστας, που παρακολουθείται για ένα Drop και για τους πόντους καναλιού του"></a></td>
</tr>
<tr>
<td><strong>Προβλέψεις</strong><br>Στοιχηματίστε με μια στρατηγική ή με τον δικό σας πίνακα στοιχημάτων, σε σταθερή ώρα ή μόλις εκπληρωθούν οι όροι σας, ή στην επιλογή με τον τίτλο που ορίζετε. Η επίδραση του δικού σας στοιχήματος στην απόδοση υπολογίζεται, και ένα όριο απωλειών σταματά τα στοιχήματα σε ένα κανάλι. Οι εικονικές στρατηγικές δοκιμάζουν άλλες ρυθμίσεις χωρίς να ξοδεύουν τους πόντους καναλιού σας, και ένα αναλυτικό ιστορικό κρατά κάθε πρόβλεψη. Ανενεργό από προεπιλογή.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Οι στρατηγικές στοιχήματος, μια νέα από πίνακα στοιχημάτων και μετά το ιστορικό των στοιχημάτων"></a></td>
</tr>
<tr>
<td><strong>Spam πόντων καναλιού</strong><br>Εξαργυρώστε μια προσαρμοσμένη ανταμοιβή ενός καναλιού έως 25 φορές στη σειρά, με κάθε σειρά στο Χρονικό.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="Μια ανταμοιβή εξαργυρωμένη 10 φορές, που εμφανίζεται στη συνομιλία του καναλιού"></a></td>
</tr>
<tr>
<td><strong>Εφαρμογή σε άλλους λογαριασμούς</strong><br>Μια αλλαγή σε έναν λογαριασμό γίνεται ξανά στους λογαριασμούς που επιλέγετε, χωρίς να αγγίζεται τίποτε άλλο. Αντιγράψτε μονομιάς τις ρυθμίσεις ενός άλλου λογαριασμού ή εξαγάγετε σε αρχείο τους λογαριασμούς και τις ρυθμίσεις που επιλέγετε.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Μια ρύθμιση που άλλαξε και μετά εφαρμόστηκε σε δύο άλλους λογαριασμούς"></a></td>
</tr>
<tr>
<td><strong>Χρονικό</strong><br>Κάθε συμβάν, κάθε αίτημα και, αν θέλετε, κάθε πρόβλεψη, φιλτραρισμένα ανά λογαριασμό, επίπεδο και τύπο, με εξαγωγή σε CSV ή JSON. Ένα μήνυμα σφάλματος λέει τι συμβαίνει και οδηγεί στις λεπτομέρειές του.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Τα τεχνικά αρχεία καταγραφής του Χρονικού, φιλτραρισμένα και μετά αντιγραμμένα"></a></td>
</tr>
<tr>
<td><strong>Στατιστικά</strong><br>Πόντοι καναλιού, Drops, χρόνος παρακολούθησης και προβλέψεις σε 7, 30 ή 90 ημέρες, και η καμπύλη πόντων κάθε καναλιού.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="Τα Στατιστικά για 30 ημέρες και μετά η καμπύλη πόντων ενός καναλιού"></a></td>
</tr>
<tr>
<td><strong>Τα στατιστικά σας στο ttv-alerts.com</strong><br>Προαιρετικό: λεπτά παρακολούθησης, πόντοι που κερδήθηκαν και Drops που παραλήφθηκαν ώρα προς ώρα, προβλέψιμα από απόσταση, και η ζωντανή κατάσταση του Twitch Miner στο κινητό, στον υπολογιστή και στην επέκτασή σας. Το Twitch Miner στέλνει τι κάνει κάθε λογαριασμός (την κατάστασή του, τι παρακολουθεί, την πρόοδο των καμπανιών του και τα προβλήματά του) κάθε 15 λεπτά, και νωρίτερα όταν ένας λογαριασμός μπαίνει σε παύση ή έχει πρόβλημα. Εκεί εμφανίζεται με το όνομα από το «Όνομα που εμφανίζεται στο Twitch Alerts», ποτέ με το όνομα του υπολογιστή.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="Ο λογαριασμός ttv-alerts.com στις ρυθμίσεις εφαρμογής και μετά το «Συγχρονισμός με Twitch Alerts» ενός λογαριασμού"></a></td>
</tr>
<tr>
<td><strong>Ειδοποιήσεις</strong><br>Discord, Telegram, ntfy και webhook: πλήρη, σύντομα ή δικά σας μηνύματα με ζωντανή προεπισκόπηση και αναφορά ενός ρόλου ή μέλους του Discord, ανά λογαριασμό και στη δική τους γλώσσα. Μια σύνοψη της ημέρας έρχεται ως εικόνα ή ως κείμενο.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Οι μορφές μηνυμάτων: κανονική, συμπαγής ή προσαρμοσμένη"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Μια εφαρμογή με τον πίνακα ελέγχου στην πλαϊνή στήλη του Home Assistant και μια ενσωμάτωση με τους αισθητήρες, τα συμβάντα και τις ενέργειες κάθε λογαριασμού. Με την ενσωμάτωση, η πλαϊνή γραμμή δείχνει το δικό του εικονίδιο του Twitch Miner.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Το Twitch Miner στην πλαϊνή στήλη του Home Assistant"></a></td>
</tr>
<tr>
<td><strong>Τοπικό API και απομακρυσμένη πρόσβαση</strong><br>Token με δικά τους δικαιώματα, υπογεγραμμένα webhook και ζωντανή ροή συμβάντων· ο πίνακας ελέγχου στο τηλέφωνό σας μέσω Cloudflare Quick Tunnel ή Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Απομακρυσμένη πρόσβαση ανοιγμένη μέσω Cloudflare Quick Tunnel, με τη διεύθυνση και τον κωδικό QR της"></a></td>
</tr>
<tr>
<td><strong>Επιφάνεια εργασίας ή server</strong><br>Linux, Windows και macOS ή Docker, NAS, Raspberry Pi ή systemd: ο ίδιος πίνακας ελέγχου, περίπου 80 MB μνήμης με 5 λογαριασμούς. Ο υπολογιστής μένει ξύπνιος όσο ένας λογαριασμός κάνει farm· σε διακομιστή, επιλέγετε τον κωδικό στο πρόγραμμα περιήγησής σας.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="Η εφαρμογή επιφάνειας εργασίας και ο πίνακας ελέγχου του Docker, καθένας προτείνει την ενημέρωσή του"></a></td>
</tr>
<tr>
<td><strong>Ασφαλές από προεπιλογή</strong><br>Κανένας κωδικός Twitch, συνεδρίες κρυπτογραφημένες στον δίσκο, προαιρετικός κωδικός εφαρμογής, υπογεγραμμένες ενημερώσεις που εγκαθίστανται όταν το αποφασίσετε.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Ένας κωδικός εφαρμογής ορίζεται, η εφαρμογή κλειδώνει και μετά ξεκλειδώνει"></a></td>
</tr>
<tr>
<td><strong>29 γλώσσες</strong><br>Φωτεινό και σκούρο θέμα, εικονίδιο στη γραμμή συστήματος, ειδοποιήσεις επιφάνειας εργασίας· κάθε σελίδα θυμάται πώς την αφήσατε. Μέγεθος διεπαφής από 80 έως 150 % στην εφαρμογή υπολογιστή.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Γλώσσες, φωτεινό και σκούρο θέμα, μια ειδοποίηση επιφάνειας εργασίας και εκκίνηση με το σύστημα"></a></td>
</tr>
</table>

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
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, μετά ανοίξτε το <http://localhost:8080> αμέσως: ο πρώτος που το ανοίγει επιλέγει τον κωδικό.
Όλες οι μεταβλητές, HTTPS πίσω από reverse proxy, ενιαία σύνδεση (SSO) και οδηγοί για NAS:
[Docker](../wiki/docker.md).

</details>

## Τεκμηρίωση

| | |
|---|---|
| **Ξεκινώντας** | [Εγκατάσταση](../wiki/install.md) · [Προσθήκη λογαριασμού](../wiki/add-an-account.md) · [Στο κινητό](../wiki/phone.md) · [Ενημέρωση](../wiki/update.md) |
| **Μάζεμα** | [Drop & σήματα](../wiki/drops-and-badges.md) · [Πόντοι καναλιού](../wiki/channel-points.md) · [Χρονικό & στατιστικά](../wiki/journal-and-statistics.md) · [Ειδοποιήσεις](../wiki/notifications.md) · [Λογαριασμός Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Εκτέλεση σε server** | [Docker](../wiki/docker.md) · [Reverse proxy & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux server](../wiki/linux-server.md) |
| **Script** | [Τοπικό API & απομακρυσμένη πρόσβαση](../wiki/local-api-and-remote-access.md) · [Μεταγλώττιση από τον πηγαίο κώδικα](../wiki/build-from-source.md) |
| **Βοήθεια** | [Συχνές ερωτήσεις](../wiki/faq.md) · [Πώς λειτουργεί](../wiki/how-it-works.md) · [Ασφάλεια & απόρρητο](../wiki/security-and-privacy.md) · [Σύγκριση](../wiki/comparison.md) |

> [!WARNING]
> Αυτό το έργο δεν σχετίζεται με το Twitch. Η αυτοματοποίηση ενός λογαριασμού μπορεί να παραβιάζει τους όρους
> του Twitch ή τους κανόνες μιας καμπάνιας.

Από την ομάδα πίσω από τα [**Twitch Alerts 🔔**](https://ttv-alerts.com) και
[**Kick Alerts 🔔**](https://kick-alerts.com), τα bot Discord που ανακοινώνουν ζωντανές μεταδόσεις και
καμπάνιες Drops. [AGPL-3.0](../../LICENSE). Εμπνευσμένο από το [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
το [Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
και τα fork τους.
