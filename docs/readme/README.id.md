<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Logo Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Coba demo</a></h3>

<p align="center">
  <strong>Farm Twitch Drops, lencana, dan poin channel di sebanyak apa pun akun yang Anda inginkan, tanpa browser dan tanpa tab Twitch yang terbuka.</strong><br>
  Aplikasi desktop untuk Linux, Windows, dan macOS, atau dasbor web yang sama di Docker, NAS, Raspberry Pi, atau Home Assistant, <strong>mulai sekitar 50 MB RAM</strong> di server.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Rilis terbaru"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Unduhan"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Platform: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Image Docker untuk amd64 dan arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Aplikasi Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="Lisensi AGPL-3.0"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Tayangan">
</p>

<p align="center">
  <a href="#download"><strong>Unduh</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Coba demo</a> •
  <a href="../wiki/README.md">Dokumentasi</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Laporkan bug</a>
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
  <a href="README.nb.md">Norsk&nbsp;bokmål</a> ·
  <a href="README.fi.md">Suomi</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.vi.md">Tiếng&nbsp;Việt</a> ·
  <strong>Bahasa&nbsp;Indonesia</strong>
</sub></p>

<p align="center">
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Video pengenalan Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Mana yang saya perlukan?**

| Aplikasi | Integrasi |
|---|---|
| Menjalankan Twitch Miner di mesin Home Assistant. Memerlukan Home Assistant OS. | Menampilkan dan mengontrol Twitch Miner di Home Assistant, di mana pun ia berjalan: di aplikasi, Docker, NAS, atau komputer lain. |
| [![Aplikasi Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integrasi Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Keduanya bekerja bersama: aplikasi menjalankan Twitch Miner, dan integrasi membawa akun-akunnya ke dasbor dan otomasi Anda.

## Fitur

<table>
<tr><th>Fitur</th><th width="346">Cara kerjanya</th></tr>
<tr>
<td><strong>Banyak akun, satu aplikasi</strong><br>Setiap akun mem-farm apa yang dibiarkan aktif oleh sakelarnya: Drops, lencana, poin channel. Halaman Ringkasan-nya menampilkan apa yang sedang ditontonnya, apa yang berikutnya, dan alasannya. Halaman Beranda menampilkan kampanye yang di-farm setiap akun, tanggalnya, dan bilah progresnya.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Tiga akun melakukan farming bersamaan, di halaman Beranda"></a></td>
</tr>
<tr>
<td><strong>Apa yang di-farm, berurutan</strong><br>Daftar farm per akun: kategori prioritas, game Steam yang dimiliki, perlu langganan, lencana dan quest, item dalam game, emote, kategori tertaut dan belum tertaut. Seret barisnya, matikan salah satunya, sisakan hanya kampanye yang Anda sematkan. Kategori yang belum tertaut bisa dibatasi pada kategori prioritas Anda. Bilah sebuah kampanye punya satu bagian per hadiah: arahkan ke salah satunya untuk melihat menit dan statusnya.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="Urutan farming: sebuah kampanye dipindahkan, sebuah kategori ditambahkan, lalu sebuah kampanye di-farm lebih dulu"></a></td>
</tr>
<tr>
<td><strong>Game Steam Anda lebih dulu</strong><br>Tautkan akun Steam Anda di ttv-alerts.com, atau masukkan sendiri kunci Steam Web API Anda: kampanye dari game yang Anda miliki mendapat barisnya sendiri di daftar farm, dan Anda diberi tahu jika salah satunya tidak bisa lagi selesai tepat waktu. Satu-satunya akun Steam yang ditautkan dipilih dengan sendirinya.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Sebuah akun Steam dan game yang dimilikinya, lalu baris “Game Steam yang dimiliki”"></a></td>
</tr>
<tr>
<td><strong>Setiap kampanye dan lencana</strong><br>Setiap kampanye Drops yang sedang berjalan dan setiap lencana obrolan global, sebagai kalender atau kartu, dengan pencarian, filter, dan detail setiap kampanye. Setiap kampanye menampilkan tanggal mulai dan berakhirnya serta sisa waktunya; sebuah hadiah, berapa langganan yang dibutuhkan.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="Halaman Drops & lencana sebagai kalender, kartu-kartunya, lalu detail sebuah kampanye"></a></td>
</tr>
<tr>
<td><strong>Lencana dan quest (beta)</strong><br>Drops lencana, quest Twitch, evolusi, dan lencana Recap, di-farm sesuai urutan Anda; koleksi lencana setiap akun.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Semua lencana, koleksi lencana sebuah akun, lalu daftar farm-nya"></a></td>
</tr>
<tr>
<td><strong>Lencana kreator (beta)</strong><br>Lencana yang diberikan channel karena menontonnya selama sebuah event, di-farm di channel dalam daftar Anda dan yang Anda ikuti begitu Anda mengaktifkannya. Setiap lencana hanya terlihat dan bisa dipakai di channel kreatornya, bukan di seluruh Twitch. Lencana pelanggan dan Bits sebuah channel juga ditampilkan, beserta progres Anda.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Lencana kreator dari channel sebuah akun, lalu lencana lain dari sebuah channel"></a></td>
</tr>
<tr>
<td><strong>Inventaris dan klaim</strong><br>Hadiah yang siap diklaim, yang menunggu akun penerbit ditautkan, dan yang sudah diklaim: “Klaim semua”, atau diklaim otomatis.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Inventaris Twitch dan “Klaim semua”"></a></td>
</tr>
<tr>
<td><strong>Pengecualian, berdampingan</strong><br>Abaikan satu kampanye, satu Drop, atau satu lencana, kecualikan kategori atau kata, terpisah untuk Drops, lencana, atau poin channel; kampanye yang tidak diikutkan menyebutkan alasannya. Sebuah channel bisa dikecualikan dari semuanya.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Sebuah kategori dan sebuah kata dikecualikan, lalu satu sisi dimatikan"></a></td>
</tr>
<tr>
<td><strong>Channel Anda</strong><br>Tambahkan lewat pencarian Twitch, edit beberapa sekaligus, impor daftar, daftar akun lain, atau channel yang diikuti; urutan menonton dan target per channel. "Ganti" meninggalkan channel yang ditonton, untuk sementara atau selamanya.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Sebuah channel ditambahkan lewat pencarian Twitch"></a></td>
</tr>
<tr>
<td><strong>Poin channel</strong><br>Peti bonus, raid, momen, watch streak, kehadiran di chat; 3 stream sekaligus saat sebuah Drop di-farm. Watch streak diselamatkan setelah siaran terlewat.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Sebuah channel dari daftar ditonton untuk sebuah Drop dan untuk poin channel-nya"></a></td>
</tr>
<tr>
<td><strong>Prediksi</strong><br>Bertaruh dengan strategi atau tabel taruhan Anda sendiri, pada waktu tetap atau begitu syarat Anda terpenuhi, atau pada hasil dengan judul yang Anda pilih. Pengaruh taruhan Anda sendiri terhadap odds ikut dihitung, dan batas kerugian menghentikan taruhan di sebuah channel. Strategi virtual mencoba setelan lain tanpa memakai poin channel Anda, dan riwayat terperinci menyimpan setiap prediksi. Nonaktif secara bawaan.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Strategi taruhan, strategi baru dari tabel taruhan, lalu riwayat taruhan"></a></td>
</tr>
<tr>
<td><strong>Spam poin channel</strong><br>Tukarkan hadiah kustom sebuah channel hingga 25 kali berturut-turut, setiap rentetan tercatat di Jurnal.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="Sebuah hadiah ditukarkan 10 kali, muncul di chat channel"></a></td>
</tr>
<tr>
<td><strong>Terapkan ke akun lain</strong><br>Perubahan yang dibuat di satu akun dilakukan lagi di akun yang Anda centang, tanpa menyentuh hal lain. Salin setelan akun lain sekaligus, atau ekspor akun dan setelan yang Anda pilih ke sebuah file.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Sebuah pengaturan diubah, lalu diterapkan ke dua akun lain"></a></td>
</tr>
<tr>
<td><strong>Jurnal</strong><br>Setiap peristiwa, setiap permintaan, dan jika Anda mau setiap prediksi, disaring berdasarkan akun, level, dan jenis, diekspor sebagai CSV atau JSON. Pesan error menjelaskan apa yang terjadi dan mengarah ke detailnya.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Log teknis Jurnal, disaring, lalu disalin"></a></td>
</tr>
<tr>
<td><strong>Statistik</strong><br>Poin channel, Drops, waktu tonton, dan prediksi selama 7, 30, atau 90 hari, serta kurva poin setiap channel.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="Statistik selama 30 hari, lalu kurva poin sebuah channel"></a></td>
</tr>
<tr>
<td><strong>Statistik Anda di ttv-alerts.com</strong><br>Opsional: menit tonton, poin yang didapat, dan Drops yang diklaim jam demi jam, bisa dilihat dari jarak jauh, serta status live Twitch Miner di ponsel, PC, dan ekstensi Anda. Twitch Miner mengirim apa yang dilakukan setiap akun (statusnya, yang ditontonnya, kemajuan kampanyenya, dan masalahnya) setiap 15 menit, dan lebih awal saat sebuah akun dijeda atau bermasalah. Di sana ia tampil dengan nama dari “Nama yang tampil di Twitch Alerts”, tidak pernah dengan nama komputer.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="Akun ttv-alerts.com di pengaturan aplikasi, lalu “Sinkronkan dengan Twitch Alerts” sebuah akun"></a></td>
</tr>
<tr>
<td><strong>Notifikasi</strong><br>Discord, Telegram, ntfy, dan webhook: pesan normal, ringkas, atau buatan Anda sendiri dengan pratinjau langsung dan penyebutan peran atau anggota Discord, per akun dan dalam bahasanya masing-masing. Ringkasan hari ini datang sebagai gambar atau teks.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Format pesan: normal, ringkas, atau kustom"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Sebuah aplikasi dengan dasbor di bilah samping Home Assistant, dan integrasi dengan sensor, peristiwa, dan aksi setiap akun. Dengan integrasinya, bilah samping menampilkan ikon Twitch Miner sendiri.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner di bilah samping Home Assistant"></a></td>
</tr>
<tr>
<td><strong>API lokal dan akses jarak jauh</strong><br>Token dengan izinnya sendiri, webhook bertanda tangan, dan aliran peristiwa langsung; dasbor di ponsel Anda lewat Cloudflare Quick Tunnel atau Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Akses jarak jauh dibuka lewat Cloudflare Quick Tunnel, dengan alamat dan kode QR-nya"></a></td>
</tr>
<tr>
<td><strong>Desktop atau server</strong><br>Linux, Windows, dan macOS, atau Docker, NAS, Raspberry Pi, atau systemd: dasbor yang sama, sekitar 80 MB memori dengan 5 akun. Komputer tetap menyala selama akun melakukan farm; di server, kamu memilih kata sandi di browser.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="Aplikasi desktop dan dasbor Docker, masing-masing menawarkan pembaruannya"></a></td>
</tr>
<tr>
<td><strong>Aman secara default</strong><br>Tanpa kata sandi Twitch, sesi dienkripsi di disk, kata sandi aplikasi opsional, pembaruan bertanda tangan dipasang saat Anda memintanya.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Kata sandi aplikasi diatur, aplikasi terkunci, lalu dibuka"></a></td>
</tr>
<tr>
<td><strong>29 bahasa</strong><br>Tema terang dan gelap, ikon tray, notifikasi desktop; setiap halaman mengingat keadaan terakhir saat Anda meninggalkannya. Ukuran antarmuka dari 80 hingga 150 % di aplikasi desktop.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Bahasa, tema terang dan gelap, notifikasi desktop, dan berjalan saat sistem dimulai"></a></td>
</tr>
</table>

> [!NOTE]
> Masuk ke akun [ttv-alerts.com](https://ttv-alerts.com), di **Pengaturan aplikasi › Twitch Alerts › Akun Twitch Alerts**,
> bersifat opsional: ini memberi Anda katalog Drops setiap 2 menit dan statistik Anda di
> ttv-alerts.com. Apa yang dikirim aplikasi, dan kapan:
> [Keamanan & privasi](../wiki/security-and-privacy.md).

## <a name="download"></a>Unduh

| Windows | macOS | Linux | Server |
|---|---|---|---|
| [Penginstal](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [portabel](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [penginstal](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [portabel](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Image disk](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 atau lebih baru, Intel dan Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Server Linux](../wiki/linux-server.md)<br><sub>amd64 dan arm64</sub> |

<details>
<summary><strong>macOS</strong>: peluncuran pertama</summary>

Build macOS tidak dinotarisasi. Saat pertama kali, buka aplikasinya: macOS akan memblokirnya.
Lalu buka **Pengaturan Sistem › Privasi & Keamanan** dan klik **Tetap Buka**. Perintah terminal,
folder data, dan cara mencopot: [Instalasi](../wiki/install.md).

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

`docker compose up -d`, lalu buka <http://localhost:8080> segera: orang pertama yang membukanya memilih kata sandi.
Semua variabel, HTTPS di belakang reverse proxy, sistem masuk tunggal, dan panduan NAS:
[Docker](../wiki/docker.md).

</details>

## Dokumentasi

| | |
|---|---|
| **Memulai** | [Instalasi](../wiki/install.md) · [Tambah akun](../wiki/add-an-account.md) · [Di ponsel](../wiki/phone.md) · [Pembaruan](../wiki/update.md) |
| **Farming** | [Drops & lencana](../wiki/drops-and-badges.md) · [Poin channel](../wiki/channel-points.md) · [Jurnal & statistik](../wiki/journal-and-statistics.md) · [Notifikasi](../wiki/notifications.md) · [Akun Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Jalankan di server** | [Docker](../wiki/docker.md) · [Reverse proxy & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Server Linux](../wiki/linux-server.md) |
| **Skrip** | [API lokal & akses jarak jauh](../wiki/local-api-and-remote-access.md) · [Build dari kode sumber](../wiki/build-from-source.md) |
| **Bantuan** | [Pertanyaan umum](../wiki/faq.md) · [Cara kerja](../wiki/how-it-works.md) · [Keamanan & privasi](../wiki/security-and-privacy.md) · [Perbandingan](../wiki/comparison.md) |

> [!WARNING]
> Proyek ini tidak berafiliasi dengan Twitch. Mengotomatiskan akun bisa melanggar
> ketentuan Twitch atau aturan kampanye.

Dari tim di balik [**Twitch Alerts 🔔**](https://ttv-alerts.com) dan
[**Kick Alerts 🔔**](https://kick-alerts.com), bot Discord yang mengumumkan live stream dan
kampanye Drops. [AGPL-3.0](../../LICENSE). Terinspirasi oleh [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
dan fork-fork mereka.
