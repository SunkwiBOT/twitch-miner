<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Twitch Miner logosu">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Demoyu dene</a></h3>

<p align="center">
  <strong>Twitch Drops, rozet ve Kanal Puanlarını istediğiniz kadar hesapta, tarayıcı ve açık bir Twitch sekmesi olmadan toplayın.</strong><br>
  Linux, Windows ve macOS için bir masaüstü uygulaması ya da Docker, NAS, Raspberry Pi veya Home Assistant üzerinde aynı web paneli; sunucuda <strong>yaklaşık 50 MB RAM’den başlayarak</strong>.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Son sürüm"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="İndirmeler"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Platformlar: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="amd64 ve arm64 için Docker imajı"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant uygulaması"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="AGPL-3.0 lisansı"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Görüntülenme">
</p>

<p align="center">
  <a href="#download"><strong>İndir</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Demoyu dene</a> •
  <a href="../wiki/README.md">Belgeler</a> •
  <a href="#home-assistant">Home Assistant</a> •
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Twitch Miner'ın video tanıtımı"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Hangisine ihtiyacım var?**

| Uygulama | Entegrasyon |
|---|---|
| Twitch Miner programını Home Assistant'ın çalıştığı makinede çalıştırır. Home Assistant OS gerektirir. | Twitch Miner programını, nerede çalışırsa çalışsın (uygulama, Docker, NAS veya başka bir bilgisayar), Home Assistant'ta gösterir ve denetler. |
| [![Uygulama Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Entegrasyon Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Birlikte çalışırlar: uygulama Twitch Miner programını çalıştırır, entegrasyon da hesaplarını panellerinize ve otomasyonlarınıza getirir.

## Özellikler

<table>
<tr><th>Özellik</th><th width="346">İş başında</th></tr>
<tr>
<td><strong>Tek uygulamada birçok hesap</strong><br>Her hesap, anahtarlarının açık bıraktığını toplar: Drops, rozetler, Kanal Puanları. Genel bakış sayfası şu anda neyi izlediğini, sırada ne olduğunu ve nedenini gösterir. Ana sayfa, her hesabın farmladığı kampanyayı, tarihlerini ve ilerleme çubuğunu gösterir.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Ana sayfada aynı anda toplama yapan üç hesap"></a></td>
</tr>
<tr>
<td><strong>Ne toplanacak, sırayla</strong><br>Hesap başına bir toplama listesi: öncelikli kategoriler, sahip olunan Steam oyunları, abonelik gerekli, rozetler ve görevler, oyundaki eşyalar, ifadeler, bağlı ve bağlı olmayan kategoriler. Satırları sürükleyin, birini kapatın, yalnızca sabitlediğiniz kampanyaları tutun. Bağlı olmayan kategoriler, öncelikli kategorilerinizle sınırlanabilir. Bir kampanyanın çubuğunda her ödül için bir bölüm vardır: dakikalarını ve durumunu görmek için üzerine gelin.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="Toplama sırası: taşınan bir kampanya, eklenen bir kategori, ardından önce toplanan bir kampanya"></a></td>
</tr>
<tr>
<td><strong>Önce Steam oyunlarınız</strong><br>Steam hesaplarınızı ttv-alerts.com'da bağlayın ya da kendi Steam Web API anahtarınızı girin: sahip olduğunuz oyunların kampanyaları toplama listesinde kendi satırını alır ve biri artık zamanında tamamlanamayacaksa haberiniz olur. Bağlı tek Steam hesabı kendiliğinden seçilir.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Bir Steam hesabı ve sahip olunan oyunları, ardından “Sahip olunan Steam oyunları” satırı"></a></td>
</tr>
<tr>
<td><strong>Her kampanya ve rozet</strong><br>Süren her Drops kampanyası ve her genel sohbet rozeti, takvim ya da kart olarak, arama, filtreler ve her kampanyanın ayrıntılarıyla. Her kampanya başlangıç ve bitiş tarihlerini ve kalan süresini gösterir; bir ödül, kaç abonelik istediğini.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="Takvim olarak Drops & rozetler sayfası, kartlar, ardından bir kampanyanın ayrıntıları"></a></td>
</tr>
<tr>
<td><strong>Rozetler ve görevler (beta)</strong><br>Rozet drop'ları, Twitch görevleri, evrimler ve Recap rozetleri, sizin sıranızla toplanır; her hesabın rozet koleksiyonu.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Tüm rozetler, bir hesabın rozet koleksiyonu, ardından toplama listesi"></a></td>
</tr>
<tr>
<td><strong>İçerik üreticisi rozetleri (beta)</strong><br>Kanalların bir etkinlik sırasında izlendikçe verdiği rozetler; açtığınızda listenizdeki ve takip ettiğiniz kanallarda toplanır. Her rozet yalnızca üreticisinin kanalında görünür ve kullanılabilir, tüm Twitch'te değil. Bir kanalın abone ve Bits rozetleri de ilerlemenizle birlikte listelenir.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Bir hesabın kanallarının içerik üreticisi rozetleri, ardından bir kanalın diğer rozetleri"></a></td>
</tr>
<tr>
<td><strong>Envanter ve alma</strong><br>Alınacak ödüller, yayımcı hesabının bağlanmasını bekleyenler ve alınanlar: “Tümünü al” ya da otomatik alma.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Twitch Envanteri ve “Tümünü al”"></a></td>
</tr>
<tr>
<td><strong>Hariç tutmalar, yan yana</strong><br>Bir kampanyayı, bir Drop'u ya da bir rozeti yok sayın, bir kategoriyi veya bir kelimeyi Drops, rozetler ya da Kanal Puanları için ayrı ayrı hariç tutun; dışarıda bırakılan bir kampanya nedenini söyler. Bir kanal her yerden çıkarılabilir.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Hariç tutulan bir kategori ve bir kelime, ardından kapatılan bir taraf"></a></td>
</tr>
<tr>
<td><strong>Kanallarınız</strong><br>Onları Twitch aramasıyla ekleyin, birkaçını aynı anda düzenleyin, bir liste, başka bir hesabın listesini ya da takip edilen kanalları içe aktarın; kanal başına bir izleme sırası ve bir hedef. “Değiştir”, izlenen kanaldan bir süreliğine ya da tamamen ayrılır.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Twitch aramasıyla eklenen bir kanal"></a></td>
</tr>
<tr>
<td><strong>Kanal Puanları</strong><br>Bonus sandıkları, baskınlar, anlar, izleme serileri, sohbette bulunma; bir Drop toplanırken aynı anda 3 yayın. İzleme serisi, kaçırılan bir yayından sonra kurtarılır.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Listeden bir kanal, hem bir Drop hem de Kanal Puanları için izleniyor"></a></td>
</tr>
<tr>
<td><strong>Tahminler</strong><br>Bir stratejiyle ya da kendi bahis tablonuzla, belirli bir anda ya da koşullarınız sağlanır sağlanmaz veya seçtiğiniz başlığa sahip sonuca bahis yapın. Kendi bahsinizin orana etkisi hesaba katılır, bir kayıp sınırı da kanaldaki bahisleri durdurur. Sanal stratejiler Kanal Puanlarınızı harcamadan başka ayarları dener, ayrıntılı bir geçmiş her tahmini saklar. Varsayılan olarak kapalıdır.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Bahis stratejileri, bahis tablosundan oluşturulan yeni bir strateji, ardından bahis geçmişi"></a></td>
</tr>
<tr>
<td><strong>Kanal Puanı spam'i</strong><br>Bir kanalın özel ödülünü art arda en fazla 25 kez kullanın, her seri Günlük'te.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="10 kez kullanılan bir ödül, kanalın sohbetine düşüyor"></a></td>
</tr>
<tr>
<td><strong>Diğer hesaplara uygula</strong><br>Bir hesapta yapılan bir değişiklik, işaretlediğiniz hesaplarda da yapılır, başka hiçbir şeye dokunulmaz. Başka bir hesabın ayarlarını tek seferde kopyalayın ya da seçtiğiniz hesapları ve ayarları bir dosyaya aktarın.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Değiştirilen bir ayar, ardından iki başka hesaba uygulanıyor"></a></td>
</tr>
<tr>
<td><strong>Günlük</strong><br>Her olay, her istek ve isterseniz her tahmin, hesaba, seviyeye ve türe göre filtrelenir, CSV veya JSON olarak dışa aktarılır. Hata mesajı ne olduğunu söyler ve ayrıntılarına götürür.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Günlük'ün teknik kayıtları, filtrelenmiş, ardından kopyalanmış"></a></td>
</tr>
<tr>
<td><strong>İstatistikler</strong><br>7, 30 veya 90 gün boyunca Kanal Puanları, Drops, izleme süresi ve tahminler, ayrıca her kanalın puan eğrisi.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="30 günlük İstatistikler, ardından bir kanalın puan eğrisi"></a></td>
</tr>
<tr>
<td><strong>ttv-alerts.com'daki istatistikleriniz</strong><br>İsteğe bağlı: izlenen dakika, kazanılan puan ve alınan Drops saat saat, uzaktan görüntülenebilir, ayrıca telefonunuzda, bilgisayarınızda ve eklentide Twitch Miner'ın canlı durumu. Twitch Miner her hesabın ne yaptığını (durumu, ne izlediği, kampanyalarının ilerlemesi ve sorunları) 15 dakikada bir, bir hesap duraklatıldığında veya sorun yaşadığında da daha erken gönderir. Orada “Twitch Alerts üzerinde görünen ad” ayarındaki adla görünür, asla bilgisayarın adıyla değil.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="Uygulama ayarlarındaki ttv-alerts.com hesabı, ardından bir hesabın “Twitch Alerts ile eşitle” seçeneği"></a></td>
</tr>
<tr>
<td><strong>Bildirimler</strong><br>Discord, Telegram, ntfy ve webhook'lar: tam, kısa ya da kendi mesajlarınız, canlı önizleme ve bir Discord rolünden ya da üyesinden bahsetme seçeneğiyle, hesap başına ve kendi dillerinde. Günün özeti resim ya da metin olarak gelir.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Mesaj biçimleri: normal, kompakt veya özel"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Paneli Home Assistant'ın kenar çubuğuna getiren bir uygulama ve her hesabın sensörlerini, olaylarını ve eylemlerini sunan bir entegrasyon. Entegrasyonla birlikte kenar çubuğu Twitch Miner'ın kendi simgesini gösterir.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Home Assistant'ın kenar çubuğunda Twitch Miner"></a></td>
</tr>
<tr>
<td><strong>Yerel API ve uzaktan erişim</strong><br>Kendi izinlerine sahip token'lar, imzalı webhook'lar ve canlı bir olay akışı; Cloudflare Quick Tunnel veya Tailscale üzerinden telefonunuzda panel.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Cloudflare Quick Tunnel üzerinden açılan uzaktan erişim, adresi ve QR koduyla"></a></td>
</tr>
<tr>
<td><strong>Masaüstü veya sunucu</strong><br>Linux, Windows ve macOS ya da Docker, NAS, Raspberry Pi veya systemd: aynı panel, 5 hesapla yaklaşık 80 MB bellek. Bir hesap toplarken bilgisayar uyanık kalır; sunucuda parolayı tarayıcında seçersin.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="Masaüstü uygulaması ve Docker paneli, her biri güncellemesini sunuyor"></a></td>
</tr>
<tr>
<td><strong>Varsayılan olarak güvenli</strong><br>Twitch şifresi yok, diskte şifrelenmiş oturumlar, isteğe bağlı bir uygulama şifresi, siz söylediğinizde yüklenen imzalı güncellemeler.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Ayarlanan bir uygulama şifresi, kilitlenen uygulama, ardından kilidinin açılması"></a></td>
</tr>
<tr>
<td><strong>29 dil</strong><br>Açık ve koyu tema, sistem tepsisi simgesi, masaüstü bildirimleri; her sayfa onu nasıl bıraktığınızı hatırlar. Masaüstü uygulamasında %80 ile %150 arasında arayüz boyutu.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Diller, açık ve koyu tema, bir masaüstü bildirimi ve sistemle birlikte başlatma"></a></td>
</tr>
</table>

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
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, ardından <http://localhost:8080> adresini hemen açın: şifreyi ilk açan kişi seçer.
Tüm değişkenler, ters proxy arkasında HTTPS, tek oturum açma ve NAS kılavuzları:
[Docker](../wiki/docker.md).

</details>

## Belgeler

| | |
|---|---|
| **Başlarken** | [Kurulum](../wiki/install.md) · [Hesap ekleme](../wiki/add-an-account.md) · [Telefonda](../wiki/phone.md) · [Güncelleme](../wiki/update.md) |
| **Toplama** | [Drops & rozetler](../wiki/drops-and-badges.md) · [Kanal Puanları](../wiki/channel-points.md) · [Günlük ve istatistikler](../wiki/journal-and-statistics.md) · [Bildirimler](../wiki/notifications.md) · [Twitch Alerts hesabı](../wiki/twitch-alerts-account.md) |
| **Sunucuda çalıştırma** | [Docker](../wiki/docker.md) · [Ters proxy ve SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux sunucusu](../wiki/linux-server.md) |
| **Betikler** | [Yerel API ve uzaktan erişim](../wiki/local-api-and-remote-access.md) · [Kaynaktan derleme](../wiki/build-from-source.md) |
| **Yardım** | [Sık sorulan sorular](../wiki/faq.md) · [Nasıl çalışır](../wiki/how-it-works.md) · [Güvenlik ve gizlilik](../wiki/security-and-privacy.md) · [Karşılaştırma](../wiki/comparison.md) |

> [!WARNING]
> Bu proje Twitch ile bağlantılı değildir. Bir hesabı otomatikleştirmek Twitch'in
> koşullarını veya bir kampanyanın kurallarını ihlal edebilir.

Canlı yayınları ve Drops kampanyalarını duyuran Discord botları [**Twitch Alerts 🔔**](https://ttv-alerts.com) ve
[**Kick Alerts 🔔**](https://kick-alerts.com) ekibinden. [AGPL-3.0](../../LICENSE). [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
ve onların fork'larından esinlenilmiştir.
