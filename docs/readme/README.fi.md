<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Twitch Miner -logo">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Kokeile demoa</a></h3>

<p align="center">
  <strong>Kerää Twitch-Dropseja, merkkejä ja kanavapisteitä niin monella tilillä kuin haluat, ilman selainta ja ilman avointa Twitch-välilehteä.</strong><br>
  Työpöytäsovellus Linuxille, Windowsille ja macOS:lle tai sama verkkohallintapaneeli Dockerissa, NAS-laitteella, Raspberry Pi:llä tai Home Assistantissa, palvelimella <strong>alkaen noin 50 Mt RAM-muistia</strong>.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Uusin julkaisu"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Lataukset"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Alustat: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Docker-image alustoille amd64 ja arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant -sovellus"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="AGPL-3.0-lisenssi"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Katselukerrat">
</p>

<p align="center">
  <a href="#download"><strong>Lataa</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Kokeile demoa</a> •
  <a href="../wiki/README.md">Dokumentaatio</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Ilmoita bugista</a>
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
  <strong>Suomi</strong> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.vi.md">Tiếng&nbsp;Việt</a> ·
  <a href="README.id.md">Bahasa&nbsp;Indonesia</a>
</sub></p>

<p align="center">
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Videoesittely Twitch Miner -sovelluksesta"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Kumman tarvitsen?**

| Sovellus | Integraatio |
|---|---|
| Ajaa ohjelmaa Twitch Miner Home Assistant -koneella. Vaatii Home Assistant OS:n. | Näyttää ohjelman Twitch Miner Home Assistantissa ja ohjaa sitä, missä tahansa se toimii: sovelluksessa, Dockerissa, NAS-palvelimella tai toisella tietokoneella. |
| [![Sovellus Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integraatio Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Ne toimivat yhdessä: sovellus ajaa ohjelmaa Twitch Miner, ja integraatio tuo sen tilit hallintapaneeleihisi ja automaatioihisi.

## Ominaisuudet

<table>
<tr><th>Ominaisuus</th><th width="346">Käytössä</th></tr>
<tr>
<td><strong>Monta tiliä, yksi sovellus</strong><br>Jokainen tili kerää sen, minkä sen kytkimet jättävät päälle: Dropsit, merkit, kanavapisteet. Sen Yleiskatsaus näyttää, mitä se katsoo nyt, mitä tulee seuraavaksi ja miksi. Etusivu näyttää kampanjan, jota kukin tili farmaa, sen päivämäärät ja sen edistymispalkin.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Kolme tiliä keräämässä samaan aikaan Etusivulla"></a></td>
</tr>
<tr>
<td><strong>Mitä kerätään, järjestyksessä</strong><br>Keräyslista tiliä kohden: prioriteettikategoriat, omistetut Steam-pelit, vaatii tilauksen, merkit ja questit, peliesineet, hymiöt, linkitetyt ja linkittämättömät kategoriat. Vedä rivejä, kytke jokin pois, pidä vain kiinnittämäsi kampanjat. Linkittämättömät kategoriat voi rajata prioriteettikategorioihisi. Kampanjan palkissa on osa jokaista palkintoa kohden: osoita sitä nähdäksesi sen minuutit ja tilan.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="Keräysjärjestys: kampanja siirretty, kategoria lisätty ja sitten kampanja kerätty ensin"></a></td>
</tr>
<tr>
<td><strong>Steam-pelisi ensin</strong><br>Linkitä Steam-tilisi ttv-alerts.com-palvelussa tai syötä oma Steam Web API -avaimesi: omistamiesi pelien kampanjat saavat oman rivinsä keräyslistalla, ja saat tiedon, kun jokin ei enää ehdi valmistua ajoissa. Ainoa linkitetty Steam-tili valitaan itsestään.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Steam-tili ja sen omistetut pelit, sitten ”Omistetut Steam-pelit” -rivi"></a></td>
</tr>
<tr>
<td><strong>Jokainen kampanja ja merkki</strong><br>Jokainen käynnissä oleva Drops-kampanja ja jokainen yleinen chattimerkki kalenterina tai kortteina, haun, suodattimien ja kunkin kampanjan tietojen kera. Jokainen kampanja näyttää alkamis- ja päättymispäivänsä ja jäljellä olevan ajan; palkinto, montako tilausta se vaatii.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="Dropsit & merkit -sivu kalenterina, kortit ja sitten kampanjan tiedot"></a></td>
</tr>
<tr>
<td><strong>Merkit ja questit (beta)</strong><br>Merkki-Dropsit, Twitch-questit, kehitykset ja Recap-merkit kerättynä järjestykselläsi; kunkin tilin merkkikokoelma.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Kaikki merkit, tilin merkkikokoelma ja sitten sen keräyslista"></a></td>
</tr>
<tr>
<td><strong>Tekijämerkit (beta)</strong><br>Merkit, joita kanavat antavat katsomisesta tapahtuman aikana: ne kerätään listasi kanavilta ja seuraamiltasi kanavilta heti, kun otat sen käyttöön. Jokainen merkki näkyy ja on käytettävissä vain tekijänsä kanavalla, ei koko Twitchissä. Myös kanavan tilaaja- ja Bits-merkit luetellaan edistymisesi kanssa.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Tilin kanavien tekijämerkit, sitten yhden kanavan muut merkit"></a></td>
</tr>
<tr>
<td><strong>Varasto ja lunastukset</strong><br>Lunastettavat palkinnot, julkaisijatilin linkitystä odottavat ja lunastetut: ”Lunasta kaikki” tai automaattinen lunastus.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Twitch-varasto ja ”Lunasta kaikki”"></a></td>
</tr>
<tr>
<td><strong>Poissulkemiset puolittain</strong><br>Ohita kampanja, Drop tai merkki, sulje pois kategoria tai sana erikseen Dropseille, merkeille tai kanavapisteille; pois jätetty kampanja kertoo syyn. Kanavan voi jättää pois kaikkialta.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Kategoria ja sana poissuljettuina, sitten puoli kytketty pois"></a></td>
</tr>
<tr>
<td><strong>Kanavasi</strong><br>Lisää niitä Twitch-haulla, muokkaa useita kerralla, tuo lista, toisen tilin lista tai seuratut kanavat; katselujärjestys ja tavoite kanavaa kohden. ”Vaihda” jättää katsotun kanavan hetkeksi tai lopullisesti.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Kanava lisätty Twitch-haulla"></a></td>
</tr>
<tr>
<td><strong>Kanavapisteet</strong><br>Bonusarkut, raidit, hetket, katseluputket, läsnäolo chatissa; 3 lähetystä kerralla, kun Dropia kerätään. Katseluputki pelastetaan väliin jääneen lähetyksen jälkeen.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Listan kanava, jota katsotaan Dropin ja sen kanavapisteiden vuoksi"></a></td>
</tr>
<tr>
<td><strong>Ennustukset</strong><br>Panosta strategialla tai omalla panostaulukollasi, kiinteänä hetkenä tai heti kun ehtosi täyttyvät, tai vaihtoehtoon, jonka otsikon valitset. Oman panoksesi vaikutus kertoimeen lasketaan mukaan, ja tappioraja lopettaa panostamisen kanavalla. Virtuaalistrategiat kokeilevat muita asetuksia käyttämättä kanavapisteitäsi, ja yksityiskohtainen historia säilyttää jokaisen ennustuksen. Oletuksena pois päältä.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Panostusstrategiat, uusi panostaulukosta tehty strategia ja sitten panosten historia"></a></td>
</tr>
<tr>
<td><strong>Kanavapisteiden spämmi</strong><br>Lunasta kanavan oma palkinto enintään 25 kertaa peräkkäin, jokainen sarja Päiväkirjassa.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="Palkinto lunastettu 10 kertaa, ilmestyen kanavan chattiin"></a></td>
</tr>
<tr>
<td><strong>Käytä muihin tileihin</strong><br>Yhdellä tilillä tehty muutos tehdään uudelleen valitsemillesi tileille, muuhun koskematta. Kopioi toisen tilin asetukset kerralla tai vie valitsemasi tilit ja asetukset tiedostoon.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Asetus muutettu ja sitten otettu käyttöön kahdella muulla tilillä"></a></td>
</tr>
<tr>
<td><strong>Päiväkirja</strong><br>Jokainen tapahtuma, jokainen pyyntö ja halutessasi jokainen ennustus, suodatettuna tilin, tason ja tyypin mukaan, vietynä CSV- tai JSON-muodossa. Virheilmoitus kertoo, mitä tapahtuu, ja johtaa tietoihinsa.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Päiväkirjan tekniset lokit suodatettuina ja sitten kopioituina"></a></td>
</tr>
<tr>
<td><strong>Tilastot</strong><br>Kanavapisteet, Dropsit, katseluaika ja ennustukset 7, 30 tai 90 päivältä sekä kunkin kanavan pistekäyrä.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="Tilastot 30 päivältä, sitten kanavan pistekäyrä"></a></td>
</tr>
<tr>
<td><strong>Tilastosi ttv-alerts.com-palvelussa</strong><br>Valinnainen: katsellut minuutit, ansaitut pisteet ja lunastetut Dropsit tunneittain etänä nähtävissä sekä Twitch Minerin live-tila puhelimessasi, PC:lläsi ja laajennuksessa. Twitch Miner lähettää 15 minuutin välein, mitä kukin tili tekee (sen tilan, mitä se katsoo, sen kampanjoiden edistymisen ja sen ongelmat), ja aiemmin, kun tili keskeytetään tai sillä on ongelma. Siellä se näkyy kohdan ”Twitch Alerts-palvelussa näkyvä nimi” nimellä, ei koskaan tietokoneen nimellä.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="ttv-alerts.com-tili sovelluksen asetuksissa, sitten tilin ”Synkronoi Twitch Alertsiin”"></a></td>
</tr>
<tr>
<td><strong>Ilmoitukset</strong><br>Discord, Telegram, ntfy ja webhookit: normaalit, tiiviit tai omat viestisi reaaliaikaisella esikatselulla ja Discord-roolin tai -jäsenen maininnalla, tilikohtaisesti ja omalla kielellään. Päivän yhteenveto tulee kuvana tai tekstinä.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Viestimuodot: normaali, tiivis tai mukautettu"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Sovellus, jonka hallintapaneeli on Home Assistantin sivupalkissa, ja integraatio kunkin tilin antureineen, tapahtumineen ja toimintoineen. Integraation kanssa sivupalkki näyttää Twitch Minerin oman kuvakkeen.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner Home Assistantin sivupalkissa"></a></td>
</tr>
<tr>
<td><strong>Paikallinen API ja etäkäyttö</strong><br>Tokenit omine oikeuksineen, allekirjoitetut webhookit ja suora tapahtumavirta; hallintapaneeli puhelimessasi Cloudflare Quick Tunnelin tai Tailscalen kautta.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Etäkäyttö avattuna Cloudflare Quick Tunnelin kautta, osoitteineen ja QR-koodeineen"></a></td>
</tr>
<tr>
<td><strong>Työpöydällä tai palvelimella</strong><br>Linux, Windows ja macOS tai Docker, NAS, Raspberry Pi tai systemd: sama hallintapaneeli, noin 80 Mt muistia 5 tilillä. Tietokone pysyy hereillä, kun tili kerää; palvelimella valitset salasanan selaimessasi.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="Työpöytäsovellus ja Docker-hallintapaneeli, kumpikin tarjoamassa päivitystään"></a></td>
</tr>
<tr>
<td><strong>Turvallinen oletuksena</strong><br>Ei Twitch-salasanaa, istunnot salattuina levyllä, valinnainen sovelluksen salasana, allekirjoitetut päivitykset asennetaan, kun itse päätät.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Sovelluksen salasana asetettu, sovellus lukittu ja sitten avattu"></a></td>
</tr>
<tr>
<td><strong>29 kieltä</strong><br>Vaalea ja tumma teema, ilmoitusalueen kuvake, työpöytäilmoitukset; jokainen sivu muistaa, miten jätit sen. Käyttöliittymän koko 80–150 % työpöytäsovelluksessa.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Kielet, vaalea ja tumma teema, työpöytäilmoitus ja käynnistys järjestelmän mukana"></a></td>
</tr>
</table>

> [!NOTE]
> Kirjautuminen [ttv-alerts.com](https://ttv-alerts.com)-tilille kohdassa
> **Sovelluksen asetukset › Twitch Alerts › Twitch Alerts -tili** on valinnaista: se tuo
> Drops-katalogin 2 minuutin välein ja tilastosi ttv-alerts.comiin. Mitä sovellus lähettää ja
> milloin: [Tietoturva ja yksityisyys](../wiki/security-and-privacy.md).

## <a name="download"></a>Lataus

| Windows | macOS | Linux | Palvelin |
|---|---|---|---|
| [Asennusohjelma](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [siirrettävä](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [asennusohjelma](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [siirrettävä](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Levykuva](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 tai uudempi, Intel ja Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux-palvelin](../wiki/linux-server.md)<br><sub>amd64 ja arm64</sub> |

<details>
<summary><strong>macOS</strong>: ensimmäinen käynnistys</summary>

macOS-versiota ei ole notarisoitu: avaa sovellus ensimmäisellä kerralla, siirry sitten kohtaan
**Järjestelmäasetukset › Tietosuoja ja suojaus** ja napsauta **Avaa kuitenkin**. Päätekomennot,
datakansiot ja asennuksen poisto: [Asennus](../wiki/install.md).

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

`docker compose up -d`, avaa sitten <http://localhost:8080> heti: salasanan valitsee se, joka avaa sen ensimmäisenä.
Kaikki muuttujat, HTTPS käänteisen välityspalvelimen takana, kertakirjautuminen ja NAS-oppaat:
[Docker](../wiki/docker.md).

</details>

## Dokumentaatio

| | |
|---|---|
| **Aloitus** | [Asennus](../wiki/install.md) · [Lisää tili](../wiki/add-an-account.md) · [Puhelimessa](../wiki/phone.md) · [Päivitys](../wiki/update.md) |
| **Kerääminen** | [Dropsit & merkit](../wiki/drops-and-badges.md) · [Kanavapisteet](../wiki/channel-points.md) · [Päiväkirja & tilastot](../wiki/journal-and-statistics.md) · [Ilmoitukset](../wiki/notifications.md) · [Twitch Alerts -tili](../wiki/twitch-alerts-account.md) |
| **Ajo palvelimella** | [Docker](../wiki/docker.md) · [Käänteinen välityspalvelin & SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux-palvelin](../wiki/linux-server.md) |
| **Skriptit** | [Paikallinen API & etäkäyttö](../wiki/local-api-and-remote-access.md) · [Kääntäminen lähdekoodista](../wiki/build-from-source.md) |
| **Ohje** | [Usein kysytyt kysymykset](../wiki/faq.md) · [Näin se toimii](../wiki/how-it-works.md) · [Tietoturva & yksityisyys](../wiki/security-and-privacy.md) · [Vertailu](../wiki/comparison.md) |

> [!WARNING]
> Tämä projekti ei ole yhteydessä Twitchiin. Tilin automatisointi voi rikkoa Twitchin
> käyttöehtoja tai kampanjan sääntöjä.

Tekijänä [**Twitch Alerts 🔔**](https://ttv-alerts.com)- ja
[**Kick Alerts 🔔**](https://kick-alerts.com)-tiimi, joiden Discord-botit ilmoittavat livelähetyksistä ja
Drops-kampanjoista. [AGPL-3.0](../../LICENSE). Inspiraationa [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
ja niiden forkit.
