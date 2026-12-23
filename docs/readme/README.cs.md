<p align="center">
  <img src="../../ui/public/app-mark.svg" width="112" height="112" alt="Logo aplikace Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<p align="center">
  <strong>Farmí Twitch Drops, odznaky a body kanálu na tolika účtech, kolik chcete, bez prohlížeče a bez otevřené karty Twitche.</strong><br>
  Desktopová aplikace pro Linux, Windows a macOS nebo stejný webový ovládací panel v Dockeru, na NAS, na Raspberry Pi nebo v Home Assistant.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Nejnovější vydání"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Stažení"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Platformy: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Obraz pro Docker pro amd64 a arm64"></a>
  <a href="https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Aplikace pro Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-9146FF" alt="Licence MIT"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Zobrazení">
</p>

<p align="center">
  <a href="https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps"><img src="https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg" alt="Přidat repozitář do vaší instance Home Assistant"></a>
</p>

<p align="center">
  <a href="#download"><strong>Stáhnout</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Vyzkoušet demo</a> •
  <a href="../wiki/README.md">Dokumentace</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Nahlásit chybu</a>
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
  <strong>Čeština</strong> ·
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
  <img src="../media/en/presentation.avif" alt="Videoukázka aplikace Twitch Miner">
</p>

## Funkce

| Funkce | V akci |
|---|---|
| **Mnoho účtů, jedna aplikace**<br>Každý účet farmí to, co mu jeho přepínače nechají zapnuté: Drops, odznaky, body kanálu. Jeho Přehled ukazuje, co právě sleduje, co přijde dál a proč. Stránka Domů ukazuje kampaň, kterou každý účet farmí, její data a její ukazatel průběhu. | <img src="../media/en/accounts-mining.avif" width="320" alt="Tři účty farmí současně, na stránce Domů"> |
| **Co farmit a v jakém pořadí**<br>Seznam farmení pro každý účet: prioritní kategorie, vlastněné hry na Steamu, vyžaduje předplatné, odznaky a úkoly, herní předměty, emotikony, propojené a nepropojené kategorie. Přetáhněte řádky, některý vypněte, ponechte jen své připnuté kampaně. Ukazatel kampaně má úsek pro každou odměnu: najeďte na něj a uvidíte její minuty a stav. | <img src="../media/en/drops-order.avif" width="320" alt="Pořadí farmení: přesunutá kampaň, přidaná kategorie a pak kampaň farmená jako první"> |
| **Nejdřív vaše hry ze Steamu**<br>Propojte své účty Steam na ttv-alerts.com, nebo zadejte vlastní klíč Steam Web API: kampaně her, které vlastníte, dostanou v seznamu farmení vlastní řádek a dozvíte se, když některou už nepůjde včas dokončit. Jediný propojený účet Steam se vybere sám. | <img src="../media/en/steam-games.avif" width="320" alt="Účet Steam a jeho vlastněné hry, pak řádek „Vlastněné hry na Steamu“"> |
| **Všechny kampaně a odznaky**<br>Všechny probíhající kampaně Drops a všechny globální chatové odznaky, jako kalendář nebo jako karty, s vyhledáváním, filtry a podrobnostmi každé kampaně. Každá kampaň ukazuje datum začátku a konce a zbývající čas; odměna, kolik předplatných vyžaduje. | <img src="../media/en/drops-catalogue.avif" width="320" alt="Stránka Drops & odznaky jako kalendář, karty a pak podrobnosti kampaně"> |
| **Odznaky a úkoly (beta)**<br>Drops s odznaky, úkoly na Twitchi, vývoje a odznaky Recap, farmené ve vašem pořadí; sbírka odznaků každého účtu. | <img src="../media/en/badges.avif" width="320" alt="Všechny odznaky, sbírka odznaků jednoho účtu a pak jeho seznam farmení"> |
| **Inventář a vyzvedávání**<br>Odměny k vyzvednutí, čekající na propojení účtu vydavatele a vyzvednuté: „Vyzvednout vše“, nebo vyzvedávané automaticky. | <img src="../media/en/drops-inventory.avif" width="320" alt="Inventář na Twitchi a „Vyzvednout vše“"> |
| **Vyloučení, strana po straně**<br>Ignorujte kampaň, Drop nebo odznak, vylučte kategorii nebo slovo, zvlášť pro Drops, odznaky nebo body kanálu; vynechaná kampaň uvádí proč. | <img src="../media/en/exclusions.avif" width="320" alt="Vyloučená kategorie a slovo, pak vypnutá strana"> |
| **Vaše kanály**<br>Přidávejte je přes vyhledávání na Twitchi, upravujte několik najednou, importujte seznam, seznam jiného účtu nebo sledované kanály; pořadí sledování a cíl pro každý kanál. | <img src="../media/en/streamer-add.avif" width="320" alt="Kanál přidaný přes vyhledávání na Twitchi"> |
| **Body kanálu**<br>Bonusové truhly, raidy, momenty, série sledování, předpovědi, přítomnost v chatu; 3 streamy najednou, zatímco se farmí Drop. | <img src="../media/en/drops-streamers-first.avif" width="320" alt="Kanál ze seznamu sledovaný kvůli Drop i kvůli svým bodům kanálu"> |
| **Spam bodů kanálu**<br>Uplatněte vlastní odměnu kanálu až 25krát za sebou, každá série v Deníku. | <img src="../media/en/spam-points.avif" width="320" alt="Odměna uplatněná 10krát, objevující se v chatu kanálu"> |
| **Použít na další účty**<br>Změna provedená na jednom účtu, zopakovaná na zaškrtnutých účtech, nic dalšího se nemění. | <img src="../media/en/apply-to-accounts.avif" width="320" alt="Změněné nastavení, pak použité na dva další účty"> |
| **Deník**<br>Každá událost a každý požadavek, filtrované podle účtu, úrovně a typu, exportované jako CSV nebo JSON. | <img src="../media/en/journal-requests.avif" width="320" alt="Technické logy v Deníku, filtrované a pak zkopírované"> |
| **Statistiky**<br>Body kanálu, Drops, čas sledování a předpovědi za 7, 30 nebo 90 dní a křivka bodů každého kanálu. | <img src="../media/en/stats.avif" width="320" alt="Statistiky za 30 dní, pak křivka bodů kanálu"> |
| **Vaše statistiky na ttv-alerts.com**<br>Volitelné: sledované minuty, získané body a vyzvednuté Drops po hodinách, k prohlížení na dálku, a živý stav Twitch Miner na telefonu, PC a v rozšíření. Twitch Miner posílá, co každý účet dělá (jeho stav, co sleduje, postup jeho kampaní a jeho problémy), každých 15 minut a dříve, když se účet pozastaví nebo má problém. Zobrazuje se tam pod názvem z „Název zobrazený v Twitch Alerts“, nikdy pod názvem počítače. | <img src="../media/en/site-stats.avif" width="320" alt="Účet ttv-alerts.com v nastavení aplikace, pak „Synchronizovat s Twitch Alerts“ u účtu"> |
| **Oznámení**<br>Discord, Telegram a webhooky: normální, kompaktní nebo vlastní zprávy s živým náhledem, pro každý účet a ve vlastním jazyce. | <img src="../media/en/notifications.avif" width="320" alt="Formáty zpráv: normální, kompaktní nebo vlastní"> |
| **Home Assistant**<br>Aplikace s ovládacím panelem v postranním panelu Home Assistant a integrace se senzory, událostmi a akcemi každého účtu. S integrací ukazuje postranní panel vlastní ikonu Twitch Miner. | <img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner v postranním panelu Home Assistant"> |
| **Lokální API a vzdálený přístup**<br>Tokeny s vlastními oprávněními, podepsané webhooky a živý proud událostí; ovládací panel ve vašem telefonu přes Cloudflare Quick Tunnel nebo Tailscale. | <img src="../media/en/remote-access.avif" width="320" alt="Vzdálený přístup otevřený přes Cloudflare Quick Tunnel, s adresou a QR kódem"> |
| **Počítač nebo server**<br>Linux, Windows a macOS, nebo Docker, NAS, Raspberry Pi či systemd: stejný ovládací panel, asi 3&nbsp;MB paměti na účet. | <img src="../media/en/updates.avif" width="320" alt="Desktopová aplikace a ovládací panel Dockeru, každý nabízí svou aktualizaci"> |
| **Bezpečné ve výchozím stavu**<br>Žádné heslo k Twitchi, relace šifrované na disku, volitelné heslo aplikace, podepsané aktualizace nainstalované, až řeknete. | <img src="../media/en/security-lock.avif" width="320" alt="Nastavené heslo aplikace, aplikace zamčená a pak odemčená"> |
| **29 jazyků**<br>Světlý a tmavý motiv, ikona v liště, oznámení na ploše; každá stránka si pamatuje, jak jste ji opustili. Velikost rozhraní od 80 do 150 % v desktopové aplikaci. | <img src="../media/en/basics.avif" width="320" alt="Jazyky, světlý a tmavý motiv, oznámení na ploše a spouštění se systémem"> |

> [!NOTE]
> Přihlášení k účtu [ttv-alerts.com](https://ttv-alerts.com), v
> **Nastavení aplikace › Twitch Alerts › Účet Twitch Alerts**, je volitelné: přináší katalog Drops
> každé 2 minuty a vaše statistiky na ttv-alerts.com. Co aplikace odesílá a kdy:
> [Zabezpečení a soukromí](../wiki/security-and-privacy.md).

## <a name="download"></a>Stažení

| Windows | macOS | Linux | Server |
|---|---|---|---|
| [Instalátor](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [přenosná verze](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [instalátor](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [přenosná verze](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Obraz disku](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 nebo novější, Intel a Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux server](../wiki/linux-server.md)<br><sub>amd64 a arm64</sub> |

<details>
<summary><strong>macOS</strong>: první spuštění</summary>

Sestavení pro macOS není notarizované: poprvé aplikaci otevřete a pak přejděte do
**Nastavení systému › Soukromí a zabezpečení** a klikněte na **Přesto otevřít**. Příkazy pro
terminál, složky s daty a odinstalace: [Instalace](../wiki/install.md).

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
      MINER_PASSWORD: "change-me"   # povinné: vlastní heslo, 12 nebo více znaků
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, pak otevřete <http://localhost:8080> a zadejte heslo. Všechny
proměnné, HTTPS za reverzní proxy, jednotné přihlášení a návody pro NAS:
[Docker](../wiki/docker.md).

</details>

## Dokumentace

| | |
|---|---|
| **Začínáme** | [Instalace](../wiki/install.md) · [Přidání účtu](../wiki/add-an-account.md) · [Aktualizace](../wiki/update.md) |
| **Farmení** | [Drops & odznaky](../wiki/drops-and-badges.md) · [Body kanálu](../wiki/channel-points.md) · [Deník a statistiky](../wiki/journal-and-statistics.md) · [Oznámení](../wiki/notifications.md) · [Účet Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Provoz na serveru** | [Docker](../wiki/docker.md) · [Reverzní proxy a SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux server](../wiki/linux-server.md) |
| **Skripty** | [Lokální API a vzdálený přístup](../wiki/local-api-and-remote-access.md) · [Sestavení ze zdrojového kódu](../wiki/build-from-source.md) |
| **Nápověda** | [Časté otázky](../wiki/faq.md) · [Jak to funguje](../wiki/how-it-works.md) · [Zabezpečení a soukromí](../wiki/security-and-privacy.md) · [Srovnání](../wiki/comparison.md) |

> [!WARNING]
> Tento projekt není spojen s Twitchem. Automatizace účtu může porušovat podmínky Twitche
> nebo pravidla kampaně.

Od týmu, který stojí za [**Twitch Alerts 🔔**](https://ttv-alerts.com) a
[**Kick Alerts 🔔**](https://kick-alerts.com), boty pro Discord, které oznamují živá vysílání a
kampaně Drops. [MIT](../../LICENSE). Inspirováno projekty [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
a jejich forky.
