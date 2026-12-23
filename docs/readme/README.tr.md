<p align="center">
  <img src="../../ui/public/app-mark.svg" width="112" height="112" alt="Twitch Miner logosu">
</p>

<h1 align="center">Twitch Miner</h1>

<p align="center">
  <strong>Twitch Drops, rozet ve Kanal Puanlarını istediğiniz kadar hesapta, tarayıcı ve açık bir Twitch sekmesi olmadan toplayın.</strong><br>
  Linux, Windows ve macOS için bir masaüstü uygulaması ya da Docker, NAS, Raspberry Pi veya Home Assistant üzerinde aynı web paneli.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Son sürüm"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="İndirmeler"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Platformlar: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="amd64 ve arm64 için Docker imajı"></a>
  <a href="https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant uygulaması"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-9146FF" alt="MIT lisansı"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Görüntülenme">
</p>

<p align="center">
  <a href="https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps"><img src="https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg" alt="Depoyu Home Assistant örneğinize ekleyin"></a>
</p>

<p align="center">
  <a href="#download"><strong>İndir</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Demoyu dene</a> •
  <a href="../wiki/README.md">Belgeler</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Hata bildir</a>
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
  <strong>Türkçe</strong> ·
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
  <img src="../media/en/presentation.avif" alt="Twitch Miner'ın video tanıtımı">
</p>

## Özellikler

| Özellik | İş başında |
|---|---|
| **Tek uygulamada birçok hesap**<br>Her hesap, anahtarlarının açık bıraktığını toplar: Drops, rozetler, Kanal Puanları. Genel bakış sayfası şu anda neyi izlediğini, sırada ne olduğunu ve nedenini gösterir. Ana sayfa, her hesabın farmladığı kampanyayı, tarihlerini ve ilerleme çubuğunu gösterir. | <img src="../media/en/accounts-mining.avif" width="320" alt="Ana sayfada aynı anda toplama yapan üç hesap"> |
| **Ne toplanacak, sırayla**<br>Hesap başına bir toplama listesi: öncelikli kategoriler, sahip olunan Steam oyunları, abonelik gerekli, rozetler ve görevler, oyundaki eşyalar, ifadeler, bağlı ve bağlı olmayan kategoriler. Satırları sürükleyin, birini kapatın, yalnızca sabitlediğiniz kampanyaları tutun. Bir kampanyanın çubuğunda her ödül için bir bölüm vardır: dakikalarını ve durumunu görmek için üzerine gelin. | <img src="../media/en/drops-order.avif" width="320" alt="Toplama sırası: taşınan bir kampanya, eklenen bir kategori, ardından önce toplanan bir kampanya"> |
| **Önce Steam oyunlarınız**<br>Steam hesaplarınızı ttv-alerts.com'da bağlayın ya da kendi Steam Web API anahtarınızı girin: sahip olduğunuz oyunların kampanyaları toplama listesinde kendi satırını alır ve biri artık zamanında tamamlanamayacaksa haberiniz olur. Bağlı tek Steam hesabı kendiliğinden seçilir. | <img src="../media/en/steam-games.avif" width="320" alt="Bir Steam hesabı ve sahip olunan oyunları, ardından “Sahip olunan Steam oyunları” satırı"> |
| **Her kampanya ve rozet**<br>Süren her Drops kampanyası ve her genel sohbet rozeti, takvim ya da kart olarak, arama, filtreler ve her kampanyanın ayrıntılarıyla. Her kampanya başlangıç ve bitiş tarihlerini ve kalan süresini gösterir; bir ödül, kaç abonelik istediğini. | <img src="../media/en/drops-catalogue.avif" width="320" alt="Takvim olarak Drops & rozetler sayfası, kartlar, ardından bir kampanyanın ayrıntıları"> |
| **Rozetler ve görevler (beta)**<br>Rozet drop'ları, Twitch görevleri, evrimler ve Recap rozetleri, sizin sıranızla toplanır; her hesabın rozet koleksiyonu. | <img src="../media/en/badges.avif" width="320" alt="Tüm rozetler, bir hesabın rozet koleksiyonu, ardından toplama listesi"> |
| **Envanter ve alma**<br>Alınacak ödüller, yayımcı hesabının bağlanmasını bekleyenler ve alınanlar: “Tümünü al” ya da otomatik alma. | <img src="../media/en/drops-inventory.avif" width="320" alt="Twitch Envanteri ve “Tümünü al”"> |
| **Hariç tutmalar, yan yana**<br>Bir kampanyayı, bir Drop'u ya da bir rozeti yok sayın, bir kategoriyi veya bir kelimeyi Drops, rozetler ya da Kanal Puanları için ayrı ayrı hariç tutun; dışarıda bırakılan bir kampanya nedenini söyler. | <img src="../media/en/exclusions.avif" width="320" alt="Hariç tutulan bir kategori ve bir kelime, ardından kapatılan bir taraf"> |
| **Kanallarınız**<br>Onları Twitch aramasıyla ekleyin, birkaçını aynı anda düzenleyin, bir liste, başka bir hesabın listesini ya da takip edilen kanalları içe aktarın; kanal başına bir izleme sırası ve bir hedef. | <img src="../media/en/streamer-add.avif" width="320" alt="Twitch aramasıyla eklenen bir kanal"> |
| **Kanal Puanları**<br>Bonus sandıkları, baskınlar, anlar, izleme serileri, tahminler, sohbette bulunma; bir Drop toplanırken aynı anda 3 yayın. | <img src="../media/en/drops-streamers-first.avif" width="320" alt="Listeden bir kanal, hem bir Drop hem de Kanal Puanları için izleniyor"> |
| **Kanal Puanı spam'i**<br>Bir kanalın özel ödülünü art arda en fazla 25 kez kullanın, her seri Günlük'te. | <img src="../media/en/spam-points.avif" width="320" alt="10 kez kullanılan bir ödül, kanalın sohbetine düşüyor"> |
| **Diğer hesaplara uygula**<br>Bir hesapta yapılan bir değişiklik, işaretlediğiniz hesaplarda da yapılır, başka hiçbir şeye dokunulmaz. | <img src="../media/en/apply-to-accounts.avif" width="320" alt="Değiştirilen bir ayar, ardından iki başka hesaba uygulanıyor"> |
| **Günlük**<br>Her olay ve her istek, hesaba, seviyeye ve türe göre filtrelenir, CSV veya JSON olarak dışa aktarılır. | <img src="../media/en/journal-requests.avif" width="320" alt="Günlük'ün teknik kayıtları, filtrelenmiş, ardından kopyalanmış"> |
| **İstatistikler**<br>7, 30 veya 90 gün boyunca Kanal Puanları, Drops, izleme süresi ve tahminler, ayrıca her kanalın puan eğrisi. | <img src="../media/en/stats.avif" width="320" alt="30 günlük İstatistikler, ardından bir kanalın puan eğrisi"> |
| **ttv-alerts.com'daki istatistikleriniz**<br>İsteğe bağlı: izlenen dakika, kazanılan puan ve alınan Drops saat saat, uzaktan görüntülenebilir, ayrıca telefonunuzda, bilgisayarınızda ve eklentide Twitch Miner'ın canlı durumu. Twitch Miner her hesabın ne yaptığını (durumu, ne izlediği, kampanyalarının ilerlemesi ve sorunları) 15 dakikada bir, bir hesap duraklatıldığında veya sorun yaşadığında da daha erken gönderir. Orada “Twitch Alerts üzerinde görünen ad” ayarındaki adla görünür, asla bilgisayarın adıyla değil. | <img src="../media/en/site-stats.avif" width="320" alt="Uygulama ayarlarındaki ttv-alerts.com hesabı, ardından bir hesabın “Twitch Alerts ile eşitle” seçeneği"> |
| **Bildirimler**<br>Discord, Telegram ve webhook'lar: tam, kısa ya da kendi mesajlarınız, canlı önizlemeyle, hesap başına ve kendi dillerinde. | <img src="../media/en/notifications.avif" width="320" alt="Mesaj biçimleri: normal, kompakt veya özel"> |
| **Home Assistant**<br>Paneli Home Assistant'ın kenar çubuğuna getiren bir uygulama ve her hesabın sensörlerini, olaylarını ve eylemlerini sunan bir entegrasyon. Entegrasyonla birlikte kenar çubuğu Twitch Miner'ın kendi simgesini gösterir. | <img src="../media/en/home-assistant.avif" width="320" alt="Home Assistant'ın kenar çubuğunda Twitch Miner"> |
| **Yerel API ve uzaktan erişim**<br>Kendi izinlerine sahip token'lar, imzalı webhook'lar ve canlı bir olay akışı; Cloudflare Quick Tunnel veya Tailscale üzerinden telefonunuzda panel. | <img src="../media/en/remote-access.avif" width="320" alt="Cloudflare Quick Tunnel üzerinden açılan uzaktan erişim, adresi ve QR koduyla"> |
| **Masaüstü veya sunucu**<br>Linux, Windows ve macOS ya da Docker, NAS, Raspberry Pi veya systemd: aynı panel, hesap başına yaklaşık 3 MB bellek. | <img src="../media/en/updates.avif" width="320" alt="Masaüstü uygulaması ve Docker paneli, her biri güncellemesini sunuyor"> |
| **Varsayılan olarak güvenli**<br>Twitch şifresi yok, diskte şifrelenmiş oturumlar, isteğe bağlı bir uygulama şifresi, siz söylediğinizde yüklenen imzalı güncellemeler. | <img src="../media/en/security-lock.avif" width="320" alt="Ayarlanan bir uygulama şifresi, kilitlenen uygulama, ardından kilidinin açılması"> |
| **29 dil**<br>Açık ve koyu tema, sistem tepsisi simgesi, masaüstü bildirimleri; her sayfa onu nasıl bıraktığınızı hatırlar. Masaüstü uygulamasında %80 ile %150 arasında arayüz boyutu. | <img src="../media/en/basics.avif" width="320" alt="Diller, açık ve koyu tema, bir masaüstü bildirimi ve sistemle birlikte başlatma"> |

> [!NOTE]
> **Uygulama ayarları › Twitch Alerts › Twitch Alerts hesabı** bölümünden bir
> [ttv-alerts.com](https://ttv-alerts.com) hesabına giriş yapmak isteğe bağlıdır: her 2 dakikada bir
> Drops kataloğunu ve ttv-alerts.com üzerinde istatistiklerinizi sağlar. Uygulamanın ne gönderdiği
> ve ne zaman: [Güvenlik ve gizlilik](../wiki/security-and-privacy.md).

## <a name="download"></a>İndirme

| Windows | macOS | Linux | Sunucu |
|---|---|---|---|
| [Yükleyici](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [taşınabilir](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [yükleyici](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [taşınabilir](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Disk görüntüsü](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 veya üstü, Intel ve Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux sunucusu](../wiki/linux-server.md)<br><sub>amd64 ve arm64</sub> |

<details>
<summary><strong>macOS</strong>: ilk açılış</summary>

macOS derlemesi notarize edilmemiştir. İlk seferde uygulamayı açın: macOS onu engeller. Ardından
**Sistem Ayarları › Gizlilik ve Güvenlik** bölümüne gidip **Yine de Aç** düğmesine tıklayın.
Terminal komutları, veri klasörleri ve kaldırma: [Kurulum](../wiki/install.md).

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
      MINER_PASSWORD: "change-me"   # zorunlu: kendi şifreniz, 12 karakter veya daha uzun
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, ardından <http://localhost:8080> adresini açın ve şifreyi girin. Tüm
değişkenler, ters proxy arkasında HTTPS, tek oturum açma ve NAS kılavuzları:
[Docker](../wiki/docker.md).

</details>

## Belgeler

| | |
|---|---|
| **Başlarken** | [Kurulum](../wiki/install.md) · [Hesap ekleme](../wiki/add-an-account.md) · [Güncelleme](../wiki/update.md) |
| **Toplama** | [Drops & rozetler](../wiki/drops-and-badges.md) · [Kanal Puanları](../wiki/channel-points.md) · [Günlük ve istatistikler](../wiki/journal-and-statistics.md) · [Bildirimler](../wiki/notifications.md) · [Twitch Alerts hesabı](../wiki/twitch-alerts-account.md) |
| **Sunucuda çalıştırma** | [Docker](../wiki/docker.md) · [Ters proxy ve SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux sunucusu](../wiki/linux-server.md) |
| **Betikler** | [Yerel API ve uzaktan erişim](../wiki/local-api-and-remote-access.md) · [Kaynaktan derleme](../wiki/build-from-source.md) |
| **Yardım** | [Sık sorulan sorular](../wiki/faq.md) · [Nasıl çalışır](../wiki/how-it-works.md) · [Güvenlik ve gizlilik](../wiki/security-and-privacy.md) · [Karşılaştırma](../wiki/comparison.md) |

> [!WARNING]
> Bu proje Twitch ile bağlantılı değildir. Bir hesabı otomatikleştirmek Twitch'in
> koşullarını veya bir kampanyanın kurallarını ihlal edebilir.

Canlı yayınları ve Drops kampanyalarını duyuran Discord botları [**Twitch Alerts 🔔**](https://ttv-alerts.com) ve
[**Kick Alerts 🔔**](https://kick-alerts.com) ekibinden. [MIT](../../LICENSE). [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
ve onların fork'larından esinlenilmiştir.
