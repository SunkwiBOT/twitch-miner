<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Logo aplikace Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Vyzkoušet demo</a></h3>

<p align="center">
  <strong>Farmí Twitch Drops, odznaky a body kanálu na tolika účtech, kolik chcete, bez prohlížeče a bez otevřené karty Twitche.</strong><br>
  Desktopová aplikace pro Linux, Windows a macOS nebo stejný webový ovládací panel v Dockeru, na NAS, na Raspberry Pi nebo v Home Assistant, <strong>od přibližně 50 MB RAM</strong> na serveru.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Nejnovější vydání"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Stažení"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Platformy: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Obraz pro Docker pro amd64 a arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Aplikace pro Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="Licence AGPL-3.0"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Zobrazení">
</p>

<p align="center">
  <a href="#download"><strong>Stáhnout</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Vyzkoušet demo</a> •
  <a href="../wiki/README.md">Dokumentace</a> •
  <a href="#home-assistant">Home Assistant</a> •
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
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Videoukázka aplikace Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Potřebuji aplikaci, nebo integraci?**

| Aplikace | Integrace |
|---|---|
| Spouští Twitch Miner na zařízení s Home Assistant. Vyžaduje Home Assistant OS. | Zobrazuje Twitch Miner v Home Assistant a ovládá ho, ať běží kdekoli: v aplikaci, v Dockeru, na NAS nebo na jiném počítači. |
| [![Aplikace Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integrace Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

Fungují společně: aplikace spouští Twitch Miner a integrace přidává jeho účty do vašich ovládacích panelů a automatizací.

## Funkce

<table>
<tr><th>Funkce</th><th width="346">V akci</th></tr>
<tr>
<td><strong>Mnoho účtů, jedna aplikace</strong><br>Každý účet farmí to, co mu jeho přepínače nechají zapnuté: Drops, odznaky, body kanálu. Jeho Přehled ukazuje, co právě sleduje, co přijde dál a proč. Stránka Domů ukazuje kampaň, kterou každý účet farmí, její data a její ukazatel průběhu.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="Tři účty farmí současně, na stránce Domů"></a></td>
</tr>
<tr>
<td><strong>Co farmit a v jakém pořadí</strong><br>Seznam farmení pro každý účet: prioritní kategorie, vlastněné hry na Steamu, vyžaduje předplatné, odznaky a úkoly, herní předměty, emotikony, propojené a nepropojené kategorie. Přetáhněte řádky, některý vypněte, ponechte jen své připnuté kampaně. Nepropojené kategorie lze omezit na vaše prioritní. Ukazatel kampaně má úsek pro každou odměnu: najeďte na něj a uvidíte její minuty a stav.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="Pořadí farmení: přesunutá kampaň, přidaná kategorie a pak kampaň farmená jako první"></a></td>
</tr>
<tr>
<td><strong>Nejdřív vaše hry ze Steamu</strong><br>Propojte své účty Steam na ttv-alerts.com, nebo zadejte vlastní klíč Steam Web API: kampaně her, které vlastníte, dostanou v seznamu farmení vlastní řádek a dozvíte se, když některou už nepůjde včas dokončit. Jediný propojený účet Steam se vybere sám.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Účet Steam a jeho vlastněné hry, pak řádek „Vlastněné hry na Steamu“"></a></td>
</tr>
<tr>
<td><strong>Všechny kampaně a odznaky</strong><br>Všechny probíhající kampaně Drops a všechny globální chatové odznaky, jako kalendář nebo jako karty, s vyhledáváním, filtry a podrobnostmi každé kampaně. Každá kampaň ukazuje datum začátku a konce a zbývající čas; odměna, kolik předplatných vyžaduje.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="Stránka Drops & odznaky jako kalendář, karty a pak podrobnosti kampaně"></a></td>
</tr>
<tr>
<td><strong>Odznaky a úkoly (beta)</strong><br>Drops s odznaky, úkoly na Twitchi, vývoje a odznaky Recap, farmené ve vašem pořadí; sbírka odznaků každého účtu.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="Všechny odznaky, sbírka odznaků jednoho účtu a pak jeho seznam farmení"></a></td>
</tr>
<tr>
<td><strong>Odznaky tvůrců (beta)</strong><br>Odznaky, které kanály dávají za sledování během události, farmené na kanálech z vašeho seznamu a na těch, které sledujete, jakmile to zapnete. Každý odznak je vidět a dá se použít jen na kanálu svého tvůrce, ne na celém Twitchi. Uvedeny jsou i odznaky kanálu za předplatné a Bits s vaším postupem.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="Odznaky tvůrců z kanálů účtu, potom další odznaky jednoho kanálu"></a></td>
</tr>
<tr>
<td><strong>Inventář a vyzvedávání</strong><br>Odměny k vyzvednutí, čekající na propojení účtu vydavatele a vyzvednuté: „Vyzvednout vše“, nebo vyzvedávané automaticky.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Inventář na Twitchi a „Vyzvednout vše“"></a></td>
</tr>
<tr>
<td><strong>Vyloučení, strana po straně</strong><br>Ignorujte kampaň, Drop nebo odznak, vylučte kategorii nebo slovo, zvlášť pro Drops, odznaky nebo body kanálu; vynechaná kampaň uvádí proč. Kanál lze vynechat všude.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="Vyloučená kategorie a slovo, pak vypnutá strana"></a></td>
</tr>
<tr>
<td><strong>Vaše kanály</strong><br>Přidávejte je přes vyhledávání na Twitchi, upravujte několik najednou, importujte seznam, seznam jiného účtu nebo sledované kanály; pořadí sledování a cíl pro každý kanál. „Změnit“ opustí sledovaný kanál, na chvíli nebo natrvalo.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Kanál přidaný přes vyhledávání na Twitchi"></a></td>
</tr>
<tr>
<td><strong>Body kanálu</strong><br>Bonusové truhly, raidy, momenty, série sledování, přítomnost v chatu; 3 streamy najednou, zatímco se farmí Drop. Série sledování se zachrání i po zmeškaném vysílání.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="Kanál ze seznamu sledovaný kvůli Drop i kvůli svým bodům kanálu"></a></td>
</tr>
<tr>
<td><strong>Předpovědi</strong><br>Sázejte podle strategie nebo vlastní tabulky sázek, v pevný čas nebo jakmile jsou splněny vaše podmínky, případně na možnost s názvem, který si zvolíte. Vliv vaší sázky na kurz se počítá a limit ztrát sázení na kanálu zastaví. Virtuální strategie zkoušejí jiná nastavení, aniž by utratily vaše body kanálu, a podrobná historie uchovává každou předpověď. Ve výchozím nastavení vypnuto.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="Sázkové strategie, nová vytvořená z tabulky sázek a potom historie sázek"></a></td>
</tr>
<tr>
<td><strong>Spam bodů kanálu</strong><br>Uplatněte vlastní odměnu kanálu až 25krát za sebou, každá série v Deníku.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="Odměna uplatněná 10krát, objevující se v chatu kanálu"></a></td>
</tr>
<tr>
<td><strong>Použít na další účty</strong><br>Změna provedená na jednom účtu, zopakovaná na zaškrtnutých účtech, nic dalšího se nemění. Zkopírujte najednou nastavení jiného účtu, nebo exportujte do souboru účty a nastavení, které si zvolíte.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="Změněné nastavení, pak použité na dva další účty"></a></td>
</tr>
<tr>
<td><strong>Deník</strong><br>Každá událost, každý požadavek a, pokud chcete, každá předpověď, filtrované podle účtu, úrovně a typu, exportované jako CSV nebo JSON. Chybová zpráva řekne, co se děje, a vede k podrobnostem.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="Technické logy v Deníku, filtrované a pak zkopírované"></a></td>
</tr>
<tr>
<td><strong>Statistiky</strong><br>Body kanálu, Drops, čas sledování a předpovědi za 7, 30 nebo 90 dní a křivka bodů každého kanálu.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="Statistiky za 30 dní, pak křivka bodů kanálu"></a></td>
</tr>
<tr>
<td><strong>Vaše statistiky na ttv-alerts.com</strong><br>Volitelné: sledované minuty, získané body a vyzvednuté Drops po hodinách, k prohlížení na dálku, a živý stav Twitch Miner na telefonu, PC a v rozšíření. Twitch Miner posílá, co každý účet dělá (jeho stav, co sleduje, postup jeho kampaní a jeho problémy), každých 15 minut a dříve, když se účet pozastaví nebo má problém. Zobrazuje se tam pod názvem z „Název zobrazený v Twitch Alerts“, nikdy pod názvem počítače.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="Účet ttv-alerts.com v nastavení aplikace, pak „Synchronizovat s Twitch Alerts“ u účtu"></a></td>
</tr>
<tr>
<td><strong>Oznámení</strong><br>Discord, Telegram, ntfy a webhooky: normální, kompaktní nebo vlastní zprávy s živým náhledem a zmínkou role nebo člena na Discordu, pro každý účet a ve vlastním jazyce. Souhrn dne přijde jako obrázek nebo jako text.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="Formáty zpráv: normální, kompaktní nebo vlastní"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Aplikace s ovládacím panelem v postranním panelu Home Assistant a integrace se senzory, událostmi a akcemi každého účtu. S integrací ukazuje postranní panel vlastní ikonu Twitch Miner.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner v postranním panelu Home Assistant"></a></td>
</tr>
<tr>
<td><strong>Lokální API a vzdálený přístup</strong><br>Tokeny s vlastními oprávněními, podepsané webhooky a živý proud událostí; ovládací panel ve vašem telefonu přes Cloudflare Quick Tunnel nebo Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Vzdálený přístup otevřený přes Cloudflare Quick Tunnel, s adresou a QR kódem"></a></td>
</tr>
<tr>
<td><strong>Počítač nebo server</strong><br>Linux, Windows a macOS, nebo Docker, NAS, Raspberry Pi či systemd: stejný ovládací panel, asi 80&nbsp;MB paměti s 5 účty. Počítač zůstane vzhůru, dokud nějaký účet farmí; na serveru si heslo zvolíte v prohlížeči.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="Desktopová aplikace a ovládací panel Dockeru, každý nabízí svou aktualizaci"></a></td>
</tr>
<tr>
<td><strong>Bezpečné ve výchozím stavu</strong><br>Žádné heslo k Twitchi, relace šifrované na disku, volitelné heslo aplikace, podepsané aktualizace nainstalované, až řeknete.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="Nastavené heslo aplikace, aplikace zamčená a pak odemčená"></a></td>
</tr>
<tr>
<td><strong>29 jazyků</strong><br>Světlý a tmavý motiv, ikona v liště, oznámení na ploše; každá stránka si pamatuje, jak jste ji opustili. Velikost rozhraní od 80 do 150 % v desktopové aplikaci.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="Jazyky, světlý a tmavý motiv, oznámení na ploše a spouštění se systémem"></a></td>
</tr>
</table>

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
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, pak otevřete <http://localhost:8080> hned: heslo volí ten, kdo ho otevře jako první.
Všechny proměnné, HTTPS za reverzní proxy, jednotné přihlášení a návody pro NAS:
[Docker](../wiki/docker.md).

</details>

## Dokumentace

| | |
|---|---|
| **Začínáme** | [Instalace](../wiki/install.md) · [Přidání účtu](../wiki/add-an-account.md) · [V telefonu](../wiki/phone.md) · [Aktualizace](../wiki/update.md) |
| **Farmení** | [Drops & odznaky](../wiki/drops-and-badges.md) · [Body kanálu](../wiki/channel-points.md) · [Deník a statistiky](../wiki/journal-and-statistics.md) · [Oznámení](../wiki/notifications.md) · [Účet Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **Provoz na serveru** | [Docker](../wiki/docker.md) · [Reverzní proxy a SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux server](../wiki/linux-server.md) |
| **Skripty** | [Lokální API a vzdálený přístup](../wiki/local-api-and-remote-access.md) · [Sestavení ze zdrojového kódu](../wiki/build-from-source.md) |
| **Nápověda** | [Časté otázky](../wiki/faq.md) · [Jak to funguje](../wiki/how-it-works.md) · [Zabezpečení a soukromí](../wiki/security-and-privacy.md) · [Srovnání](../wiki/comparison.md) |

> [!WARNING]
> Tento projekt není spojen s Twitchem. Automatizace účtu může porušovat podmínky Twitche
> nebo pravidla kampaně.

Od týmu, který stojí za [**Twitch Alerts 🔔**](https://ttv-alerts.com) a
[**Kick Alerts 🔔**](https://kick-alerts.com), boty pro Discord, které oznamují živá vysílání a
kampaně Drops. [AGPL-3.0](../../LICENSE). Inspirováno projekty [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
a jejich forky.
