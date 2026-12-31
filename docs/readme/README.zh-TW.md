<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Twitch Miner 標誌">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">試用展示</a></h3>

<p align="center">
  <strong>領取 Twitch 掉寶、徽章和忠誠點數，想用多少帳號都可以，不需要瀏覽器，也不必開著 Twitch 分頁。</strong><br>
  支援 Linux、Windows 和 macOS 的桌面應用程式，或在 Docker、NAS、Raspberry Pi 或 Home Assistant 上使用相同的網頁儀表板。在伺服器上<strong>記憶體用量約 50 MB 起</strong>。
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="最新版本"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="下載次數"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="平台：Linux、Windows、macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="支援 amd64 和 arm64 的 Docker 映像檔"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant 應用程式"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="AGPL-3.0 授權"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="瀏覽次數">
</p>

<p align="center">
  <a href="#download"><strong>下載</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">試用展示</a> •
  <a href="../wiki/README.md">說明文件</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">回報錯誤</a>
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
  <strong>繁體中文</strong> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.vi.md">Tiếng&nbsp;Việt</a> ·
  <a href="README.id.md">Bahasa&nbsp;Indonesia</a>
</sub></p>

<p align="center">
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Twitch Miner 影片介紹"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**我需要哪一個？**

| 應用程式 | 整合 |
|---|---|
| 在執行 Home Assistant 的裝置上執行 Twitch Miner。需要 Home Assistant OS。 | 在 Home Assistant 中顯示和控制 Twitch Miner，無論它在哪裡執行：應用程式、Docker、NAS 或其他電腦。 |
| [![應用程式 Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![整合 Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

兩者可以一起使用：應用程式負責執行 Twitch Miner，整合則把它的帳號帶到你的儀表板和自動化中。

## 功能

<table>
<tr><th>功能</th><th width="346">實際操作</th></tr>
<tr>
<td><strong>一個應用程式，多個帳號</strong><br>每個帳號只領取開關保持開啟的內容：掉寶、徽章、忠誠點數。它的總覽會顯示目前觀看的內容、接下來要看什麼以及原因。首頁顯示每個帳號正在掛機的活動、活動日期和進度條。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="首頁上三個帳號同時領取"></a></td>
</tr>
<tr>
<td><strong>領取項目與順序</strong><br>每個帳號一份領取清單：優先分類、擁有的 Steam 遊戲、需要訂閱、徽章與任務、遊戲內物品、表情符號、已連結和未連結的分類。拖曳各列、關閉其中一列，或只保留你釘選的活動。未連結的分類可以只限你的優先分類。活動的進度條按獎勵分段：指向某一段即可查看它的分鐘數和狀態。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="領取順序：移動一個活動、加入一個分類，接著一個活動被優先領取"></a></td>
</tr>
<tr>
<td><strong>你的 Steam 遊戲優先</strong><br>在 ttv-alerts.com 上連結你的 Steam 帳號，或輸入你自己的 Steam Web API 金鑰：你擁有的遊戲的活動會在領取清單中有自己的一列，當某個活動已無法及時完成時，你會收到通知。只連結一個 Steam 帳號時，會自動選取它。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="一個 Steam 帳號和它擁有的遊戲，接著是「擁有的 Steam 遊戲」列"></a></td>
</tr>
<tr>
<td><strong>所有活動與徽章</strong><br>每個進行中的掉寶活動和每個全域聊天徽章，以月曆或卡片呈現，提供搜尋、篩選和每個活動的詳細資料。每個活動都會顯示開始和結束日期以及剩餘時間；獎勵會顯示需要幾次訂閱。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="以月曆呈現的掉寶與徽章頁面、卡片，接著是某個活動的詳細資料"></a></td>
</tr>
<tr>
<td><strong>徽章與任務（測試版）</strong><br>徽章掉寶、Twitch 任務、進化和年度回顧徽章，依你的順序領取；每個帳號的徽章收藏。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="所有徽章、一個帳號的徽章收藏，接著是它的領取清單"></a></td>
</tr>
<tr>
<td><strong>創作者徽章（測試版）</strong><br>頻道在活動期間送給觀眾的徽章：開啟後，會在你清單中的頻道和你追隨的頻道上領取。每枚徽章只能在其創作者的頻道中顯示和使用，不能在整個 Twitch 使用。頻道的訂閱者徽章和 Bits 徽章也會列出，並顯示你的進度。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="某個帳號各頻道的創作者徽章，接著是某個頻道的其他徽章"></a></td>
</tr>
<tr>
<td><strong>庫存與領取</strong><br>待領取、等待連結發行商帳號和已領取的獎勵：「全部領取」，或自動領取。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Twitch 庫存和「全部領取」"></a></td>
</tr>
<tr>
<td><strong>排除，分方設定</strong><br>忽略某個活動、某個掉寶或某個徽章，排除某個分類或關鍵字，可分別針對掉寶、徽章或忠誠點數；被排除的活動會說明原因。可以把某個頻道完全排除。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="排除一個分類和一個關鍵字，接著關閉其中一方"></a></td>
</tr>
<tr>
<td><strong>你的頻道</strong><br>透過 Twitch 搜尋新增頻道，一次編輯多個，匯入一份清單、另一個帳號的清單或追隨的頻道；每個頻道都有觀看順序和目標。「更換」可暫時或永久離開正在觀看的頻道。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="透過 Twitch 搜尋新增一個頻道"></a></td>
</tr>
<tr>
<td><strong>忠誠點數</strong><br>獎勵寶箱、揪團、重要時刻、連續觀賞、聊天室在線；領取掉寶時同時觀看 3 個直播。錯過實況後也能保住連續觀賞。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="清單上的一個頻道，同時為了掉寶和它的忠誠點數而觀看"></a></td>
</tr>
<tr>
<td><strong>預測</strong><br>依策略或你自己的下注表下注，可在固定時間、條件一符合時下注，或押你指定標題的結果。會計入你自己的下注對賠率的影響，損失上限會停止在該頻道下注。虛擬策略可嘗試其他設定而不花費你的忠誠點數，詳細紀錄會保存每次預測。預設關閉。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="下注策略、用下注表新建的策略，接著是下注歷史"></a></td>
</tr>
<tr>
<td><strong>忠誠點數洗頻</strong><br>將某個頻道的自訂獎勵連續兌換最多 25 次，每次連發都記錄在紀錄中。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="一項獎勵兌換 10 次，出現在頻道的聊天室中"></a></td>
</tr>
<tr>
<td><strong>套用到其他帳號</strong><br>在一個帳號上做的變更，會在你勾選的帳號上再做一次，其他設定維持不變。可一次複製另一個帳號的設定，或將你選擇的帳號和設定匯出到檔案。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="變更一項設定，接著套用到另外兩個帳號"></a></td>
</tr>
<tr>
<td><strong>紀錄</strong><br>每個事件、每個請求，以及你需要時的每次預測，可依帳號、等級和類型篩選，並匯出為 CSV 或 JSON。錯誤訊息會說明發生了什麼，並帶你查看詳細資料。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="紀錄的技術日誌，已篩選，接著複製"></a></td>
</tr>
<tr>
<td><strong>統計</strong><br>7 天、30 天或 90 天內的忠誠點數、掉寶、觀看時間和預測，以及每個頻道的點數曲線。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="30 天的統計，接著是某個頻道的點數曲線"></a></td>
</tr>
<tr>
<td><strong>你在 ttv-alerts.com 上的統計</strong><br>選用：依小時統計的觀看分鐘數、獲得的點數和已領取的掉寶，可遠端查看，並在手機、電腦和擴充功能上查看 Twitch Miner 的即時狀態。Twitch Miner 每 15 分鐘傳送每個帳號正在做的事（狀態、正在觀看的內容、活動進度和問題），帳號暫停或出現問題時會更早傳送。在那裡它以「在 Twitch Alerts 上顯示的名稱」中設定的名稱顯示，絕不使用電腦名稱。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="應用程式設定中的 ttv-alerts.com 帳號，接著是某個帳號的「與 Twitch Alerts 同步」"></a></td>
</tr>
<tr>
<td><strong>通知</strong><br>Discord、Telegram、ntfy 和 Webhook：完整、精簡或自訂訊息，附即時預覽，可提及 Discord 身分組或成員，可依帳號設定並使用各自的語言。今日摘要以圖片或文字傳送。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="訊息格式：標準、精簡或自訂"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>一個在 Home Assistant 側邊欄中顯示儀表板的應用程式，以及提供每個帳號感測器、事件和動作的整合。設定整合後，側邊欄會顯示 Twitch Miner 自己的圖示。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Home Assistant 側邊欄中的 Twitch Miner"></a></td>
</tr>
<tr>
<td><strong>本機 API 與遠端存取</strong><br>擁有各自權限的權杖、簽署的 Webhook 和即時事件串流；透過 Cloudflare Quick Tunnel 或 Tailscale 在手機上開啟儀表板。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="透過 Cloudflare Quick Tunnel 開啟遠端存取，附位址和 QR 碼"></a></td>
</tr>
<tr>
<td><strong>桌面或伺服器</strong><br>Linux、Windows 和 macOS，或 Docker、NAS、Raspberry Pi 或 systemd：同一個儀表板，5 個帳號約使用 80 MB 記憶體。帳號掛機時電腦保持喚醒；在伺服器上，你在瀏覽器中設定密碼。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="桌面應用程式和 Docker 儀表板，各自提供更新"></a></td>
</tr>
<tr>
<td><strong>預設即安全</strong><br>不需要 Twitch 密碼，工作階段加密儲存在磁碟上，可選用應用程式密碼，簽章更新只在你同意時安裝。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="設定應用程式密碼，應用程式鎖定，接著解鎖"></a></td>
</tr>
<tr>
<td><strong>29 種語言</strong><br>淺色和深色主題、系統匣圖示、桌面通知；每個頁面都會記住你離開時的狀態。桌面應用程式的介面大小可在 80% 到 150% 之間調整。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="多種語言、淺色和深色主題、一則桌面通知和隨系統啟動"></a></td>
</tr>
</table>

> [!NOTE]
> 在**應用程式設定 › Twitch Alerts › Twitch Alerts 帳號**中登入 [ttv-alerts.com](https://ttv-alerts.com)
> 帳號是選用的：登入後每 2 分鐘取得一次掉寶目錄，並可在 ttv-alerts.com 上查看你的統計。
> 應用程式會傳送什麼內容、何時傳送：[安全性與隱私](../wiki/security-and-privacy.md)。

## <a name="download"></a>下載

| Windows | macOS | Linux | 伺服器 |
|---|---|---|---|
| [安裝程式](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [免安裝版](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64：[安裝程式](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [免安裝版](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [磁碟映像檔](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 或以上版本，Intel 和 Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64：[AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux 伺服器](../wiki/linux-server.md)<br><sub>amd64 和 arm64</sub> |

<details>
<summary><strong>macOS</strong>：第一次啟動</summary>

macOS 版本未經 Apple 公證：第一次執行時，先開啟應用程式，接著前往
**系統設定 › 隱私權與安全性**，按一下**強制打開**。終端機指令、資料資料夾和
解除安裝：[安裝](../wiki/install.md)。

</details>

<details>
<summary><a name="docker"></a><strong>Docker</strong>：<code>compose.yaml</code></summary>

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

執行 `docker compose up -d`，然後立即開啟 <http://localhost:8080>：第一個開啟的人選擇密碼。所有
變數、在反向代理伺服器後方使用 HTTPS、單一登入和 NAS 指南：
[Docker](../wiki/docker.md)。

</details>

## 說明文件

| | |
|---|---|
| **開始使用** | [安裝](../wiki/install.md) · [新增帳號](../wiki/add-an-account.md) · [在手機上開啟](../wiki/phone.md) · [更新](../wiki/update.md) |
| **領取** | [掉寶與徽章](../wiki/drops-and-badges.md) · [忠誠點數](../wiki/channel-points.md) · [紀錄與統計](../wiki/journal-and-statistics.md) · [通知](../wiki/notifications.md) · [Twitch Alerts 帳號](../wiki/twitch-alerts-account.md) |
| **在伺服器上執行** | [Docker](../wiki/docker.md) · [反向代理與 SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux 伺服器](../wiki/linux-server.md) |
| **指令碼** | [本機 API 與遠端存取](../wiki/local-api-and-remote-access.md) · [從原始碼建置](../wiki/build-from-source.md) |
| **說明** | [常見問題](../wiki/faq.md) · [運作原理](../wiki/how-it-works.md) · [安全性與隱私](../wiki/security-and-privacy.md) · [比較](../wiki/comparison.md) |

> [!WARNING]
> 本專案與 Twitch 無關聯。自動操作帳號可能違反 Twitch 的
> 條款或活動規則。

由 [**Twitch Alerts 🔔**](https://ttv-alerts.com) 和
[**Kick Alerts 🔔**](https://kick-alerts.com) 背後的團隊打造，這兩個 Discord 機器人會通知直播開台和
掉寶活動。[AGPL-3.0](../../LICENSE)。靈感來自 [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner)、
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
及它們的分支。
