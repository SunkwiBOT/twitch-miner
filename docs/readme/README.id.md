<p align="center">
  <img src="../../ui/public/app-mark.svg" width="112" height="112" alt="Logo Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<p align="center">
  <strong>Farm Twitch Drops, lencana, dan poin channel di sebanyak apa pun akun yang Anda inginkan, tanpa browser dan tanpa tab Twitch yang terbuka.</strong><br>
  Aplikasi desktop untuk Linux, Windows, dan macOS, atau dasbor web yang sama di Docker, NAS, Raspberry Pi, atau Home Assistant.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Rilis terbaru"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Unduhan"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Platform: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Image Docker untuk amd64 dan arm64"></a>
  <a href="https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Aplikasi Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-9146FF" alt="Lisensi MIT"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Tayangan">
</p>

<p align="center">
  <a href="https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps"><img src="https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg" alt="Tambahkan repositori ke instance Home Assistant Anda"></a>
</p>

<p align="center">
  <a href="#download"><strong>Unduh</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Coba demo</a> •
  <a href="../wiki/README.md">Dokumentasi</a> •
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
  <img src="../media/en/presentation.avif" alt="Video pengenalan Twitch Miner">
</p>

## Fitur

| Fitur | Cara kerjanya |
|---|---|
| **Banyak akun, satu aplikasi**<br>Setiap akun mem-farm apa yang dibiarkan aktif oleh sakelarnya: Drops, lencana, poin channel. Halaman Ringkasan-nya menampilkan apa yang sedang ditontonnya, apa yang berikutnya, dan alasannya. Halaman Beranda menampilkan kampanye yang di-farm setiap akun, tanggalnya, dan bilah progresnya. | <img src="../media/en/accounts-mining.avif" width="320" alt="Tiga akun melakukan farming bersamaan, di halaman Beranda"> |
| **Apa yang di-farm, berurutan**<br>Daftar farm per akun: kategori prioritas, game Steam yang dimiliki, perlu langganan, lencana dan quest, item dalam game, emote, kategori tertaut dan belum tertaut. Seret barisnya, matikan salah satunya, sisakan hanya kampanye yang Anda sematkan. Bilah sebuah kampanye punya satu bagian per hadiah: arahkan ke salah satunya untuk melihat menit dan statusnya. | <img src="../media/en/drops-order.avif" width="320" alt="Urutan farming: sebuah kampanye dipindahkan, sebuah kategori ditambahkan, lalu sebuah kampanye di-farm lebih dulu"> |
| **Game Steam Anda lebih dulu**<br>Tautkan akun Steam Anda di ttv-alerts.com, atau masukkan sendiri kunci Steam Web API Anda: kampanye dari game yang Anda miliki mendapat barisnya sendiri di daftar farm, dan Anda diberi tahu jika salah satunya tidak bisa lagi selesai tepat waktu. Satu-satunya akun Steam yang ditautkan dipilih dengan sendirinya. | <img src="../media/en/steam-games.avif" width="320" alt="Sebuah akun Steam dan game yang dimilikinya, lalu baris “Game Steam yang dimiliki”"> |
| **Setiap kampanye dan lencana**<br>Setiap kampanye Drops yang sedang berjalan dan setiap lencana obrolan global, sebagai kalender atau kartu, dengan pencarian, filter, dan detail setiap kampanye. Setiap kampanye menampilkan tanggal mulai dan berakhirnya serta sisa waktunya; sebuah hadiah, berapa langganan yang dibutuhkan. | <img src="../media/en/drops-catalogue.avif" width="320" alt="Halaman Drops & lencana sebagai kalender, kartu-kartunya, lalu detail sebuah kampanye"> |
| **Lencana dan quest (beta)**<br>Drops lencana, quest Twitch, evolusi, dan lencana Recap, di-farm sesuai urutan Anda; koleksi lencana setiap akun. | <img src="../media/en/badges.avif" width="320" alt="Semua lencana, koleksi lencana sebuah akun, lalu daftar farm-nya"> |
| **Inventaris dan klaim**<br>Hadiah yang siap diklaim, yang menunggu akun penerbit ditautkan, dan yang sudah diklaim: “Klaim semua”, atau diklaim otomatis. | <img src="../media/en/drops-inventory.avif" width="320" alt="Inventaris Twitch dan “Klaim semua”"> |
| **Pengecualian, berdampingan**<br>Abaikan satu kampanye, satu Drop, atau satu lencana, kecualikan kategori atau kata, terpisah untuk Drops, lencana, atau poin channel; kampanye yang tidak diikutkan menyebutkan alasannya. | <img src="../media/en/exclusions.avif" width="320" alt="Sebuah kategori dan sebuah kata dikecualikan, lalu satu sisi dimatikan"> |
| **Channel Anda**<br>Tambahkan lewat pencarian Twitch, edit beberapa sekaligus, impor daftar, daftar akun lain, atau channel yang diikuti; urutan menonton dan target per channel. | <img src="../media/en/streamer-add.avif" width="320" alt="Sebuah channel ditambahkan lewat pencarian Twitch"> |
| **Poin channel**<br>Peti bonus, raid, momen, watch streak, prediksi, kehadiran di chat; 3 stream sekaligus saat sebuah Drop di-farm. | <img src="../media/en/drops-streamers-first.avif" width="320" alt="Sebuah channel dari daftar ditonton untuk sebuah Drop dan untuk poin channel-nya"> |
| **Spam poin channel**<br>Tukarkan hadiah kustom sebuah channel hingga 25 kali berturut-turut, setiap rentetan tercatat di Jurnal. | <img src="../media/en/spam-points.avif" width="320" alt="Sebuah hadiah ditukarkan 10 kali, muncul di chat channel"> |
| **Terapkan ke akun lain**<br>Perubahan yang dibuat di satu akun dilakukan lagi di akun yang Anda centang, tanpa menyentuh hal lain. | <img src="../media/en/apply-to-accounts.avif" width="320" alt="Sebuah pengaturan diubah, lalu diterapkan ke dua akun lain"> |
| **Jurnal**<br>Setiap peristiwa dan setiap permintaan, disaring berdasarkan akun, level, dan jenis, diekspor sebagai CSV atau JSON. | <img src="../media/en/journal-requests.avif" width="320" alt="Log teknis Jurnal, disaring, lalu disalin"> |
| **Statistik**<br>Poin channel, Drops, waktu tonton, dan prediksi selama 7, 30, atau 90 hari, serta kurva poin setiap channel. | <img src="../media/en/stats.avif" width="320" alt="Statistik selama 30 hari, lalu kurva poin sebuah channel"> |
| **Statistik Anda di ttv-alerts.com**<br>Opsional: menit tonton, poin yang didapat, dan Drops yang diklaim jam demi jam, bisa dilihat dari jarak jauh, serta status live Twitch Miner di ponsel, PC, dan ekstensi Anda. Twitch Miner mengirim apa yang dilakukan setiap akun (statusnya, yang ditontonnya, kemajuan kampanyenya, dan masalahnya) setiap 15 menit, dan lebih awal saat sebuah akun dijeda atau bermasalah. Di sana ia tampil dengan nama dari “Nama yang tampil di Twitch Alerts”, tidak pernah dengan nama komputer. | <img src="../media/en/site-stats.avif" width="320" alt="Akun ttv-alerts.com di pengaturan aplikasi, lalu “Sinkronkan dengan Twitch Alerts” sebuah akun"> |
| **Notifikasi**<br>Discord, Telegram, dan webhook: pesan normal, ringkas, atau buatan Anda sendiri dengan pratinjau langsung, per akun dan dalam bahasanya masing-masing. | <img src="../media/en/notifications.avif" width="320" alt="Format pesan, ringkas, atau kustom: normal, padat, atau kustom"> |
| **Home Assistant**<br>Sebuah aplikasi dengan dasbor di bilah samping Home Assistant, dan integrasi dengan sensor, peristiwa, dan aksi setiap akun. Dengan integrasinya, bilah samping menampilkan ikon Twitch Miner sendiri. | <img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner di bilah samping Home Assistant"> |
| **API lokal dan akses jarak jauh**<br>Token dengan izinnya sendiri, webhook bertanda tangan, dan aliran peristiwa langsung; dasbor di ponsel Anda lewat Cloudflare Quick Tunnel atau Tailscale. | <img src="../media/en/remote-access.avif" width="320" alt="Akses jarak jauh dibuka lewat Cloudflare Quick Tunnel, dengan alamat dan kode QR-nya"> |
| **Desktop atau server**<br>Linux, Windows, dan macOS, atau Docker, NAS, Raspberry Pi, atau systemd: dasbor yang sama, sekitar 3 MB memori per akun. | <img src="../media/en/updates.avif" width="320" alt="Aplikasi desktop dan dasbor Docker, masing-masing menawarkan pembaruannya"> |
| **Aman secara default**<br>Tanpa kata sandi Twitch, sesi dienkripsi di disk, kata sandi aplikasi opsional, pembaruan bertanda tangan dipasang saat Anda memintanya. | <img src="../media/en/security-lock.avif" width="320" alt="Kata sandi aplikasi diatur, aplikasi terkunci, lalu dibuka"> |
| **29 bahasa**<br>Tema terang dan gelap, ikon tray, notifikasi desktop; setiap halaman mengingat keadaan terakhir saat Anda meninggalkannya. Ukuran antarmuka dari 80 hingga 150 % di aplikasi desktop. | <img src="../media/en/basics.avif" width="320" alt="Bahasa, tema terang dan gelap, notifikasi desktop, dan berjalan saat sistem dimulai"> |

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
    environment:
      MINER_PASSWORD: "change-me"   # wajib: milik Anda sendiri, 12 karakter atau lebih
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, lalu buka <http://localhost:8080> dan masukkan kata sandi. Semua
variabel, HTTPS di belakang reverse proxy, sistem masuk tunggal, dan panduan NAS:
[Docker](../wiki/docker.md).

</details>

## Dokumentasi

| | |
|---|---|
| **Memulai** | [Instalasi](../wiki/install.md) · [Tambah akun](../wiki/add-an-account.md) · [Pembaruan](../wiki/update.md) |
| **Farming** | [Drops & lencana](../wiki/drops-and-badges.md) · [Poin channel](../wiki/channel-points.md) · [Jurnal & statistik](../wiki/journal-and-statistics.md) · [Notifikasi](../wiki/notifications.md) · [Akun Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Jalankan di server** | [Docker](../wiki/docker.md) · [Reverse proxy & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Server Linux](../wiki/linux-server.md) |
| **Skrip** | [API lokal & akses jarak jauh](../wiki/local-api-and-remote-access.md) · [Build dari kode sumber](../wiki/build-from-source.md) |
| **Bantuan** | [Pertanyaan umum](../wiki/faq.md) · [Cara kerja](../wiki/how-it-works.md) · [Keamanan & privasi](../wiki/security-and-privacy.md) · [Perbandingan](../wiki/comparison.md) |

> [!WARNING]
> Proyek ini tidak berafiliasi dengan Twitch. Mengotomatiskan akun bisa melanggar
> ketentuan Twitch atau aturan kampanye.

Dari tim di balik [**Twitch Alerts 🔔**](https://ttv-alerts.com) dan
[**Kick Alerts 🔔**](https://kick-alerts.com), bot Discord yang mengumumkan live stream dan
kampanye Drops. [MIT](../../LICENSE). Terinspirasi oleh [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
dan fork-fork mereka.
