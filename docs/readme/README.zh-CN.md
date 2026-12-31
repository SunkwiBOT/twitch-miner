<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Twitch Miner 标志">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">试用演示</a></h3>

<p align="center">
  <strong>刷取 Twitch 掉宝、徽章和频道点数，想用多少账号都行，无需浏览器，也无需打开 Twitch 标签页。</strong><br>
  适用于 Linux、Windows 和 macOS 的桌面应用，也可以在 Docker、NAS、Raspberry Pi 或 Home Assistant 上使用相同的网页控制面板。在服务器上<strong>内存占用约 50 MB 起</strong>。
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="最新版本"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="下载量"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="平台：Linux、Windows、macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="适用于 amd64 和 arm64 的 Docker 镜像"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant 应用"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="AGPL-3.0 许可证"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="浏览量">
</p>

<p align="center">
  <a href="#download"><strong>下载</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">试用演示</a> •
  <a href="../wiki/README.md">文档</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">报告错误</a>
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
  <strong>简体中文</strong> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.vi.md">Tiếng&nbsp;Việt</a> ·
  <a href="README.id.md">Bahasa&nbsp;Indonesia</a>
</sub></p>

<p align="center">
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Twitch Miner 视频介绍"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**我需要哪一个？**

| 应用 | 集成 |
|---|---|
| 在运行 Home Assistant 的设备上运行 Twitch Miner。需要 Home Assistant OS。 | 在 Home Assistant 中显示和控制 Twitch Miner，无论它在哪里运行：应用、Docker、NAS 或其他电脑。 |
| [![应用 Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![集成 Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

两者可以一起使用：应用负责运行 Twitch Miner，集成则把它的账号带到你的仪表盘和自动化中。

## 功能

<table>
<tr><th>功能</th><th width="346">实际效果</th></tr>
<tr>
<td><strong>一个应用，多个账号</strong><br>每个账号只刷取开关保持开启的内容：掉宝、徽章、频道点数。它的概览会显示它现在在看什么、接下来看什么以及原因。首页显示每个账号正在挂机的活动、活动日期和进度条。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="首页上三个账号同时刷取"></a></td>
</tr>
<tr>
<td><strong>刷取内容及顺序</strong><br>每个账号一个刷取列表：优先类别、拥有的 Steam 游戏、需要订阅、徽章和任务、游戏内物品、表情、已关联和未关联的类别。拖动各行，关闭其中一行，或只保留你固定的活动。未关联的类别可以只限你的优先类别。活动的进度条按奖励分段：指向某一段即可查看它的分钟数和状态。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="刷取顺序：移动一个活动，添加一个类别，然后某个活动被优先刷取"></a></td>
</tr>
<tr>
<td><strong>你的 Steam 游戏优先</strong><br>在 ttv-alerts.com 上关联你的 Steam 账号，或填写你自己的 Steam Web API 密钥：你拥有的游戏的活动会在刷取列表中拥有单独的一行，当某个活动已无法按时完成时，你会收到通知。只关联了一个 Steam 账号时，会自动选中它。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="一个 Steam 账号及其拥有的游戏，然后是“拥有的 Steam 游戏”行"></a></td>
</tr>
<tr>
<td><strong>所有活动和徽章</strong><br>所有进行中的掉宝活动和所有全局聊天徽章，以日历或卡片形式显示，支持搜索、筛选，并显示每个活动的详情。每个活动都会显示开始和结束日期以及剩余时间；奖励会显示需要几次订阅。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="日历视图的掉宝和徽章页面、卡片，然后是某个活动的详情"></a></td>
</tr>
<tr>
<td><strong>徽章和任务（测试版）</strong><br>徽章掉宝、Twitch 任务、进化和年度回顾徽章，按你的顺序刷取；每个账号的徽章收藏。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="所有徽章、一个账号的徽章收藏，然后是它的刷取列表"></a></td>
</tr>
<tr>
<td><strong>创作者徽章（测试版）</strong><br>频道在活动期间赠给观众的徽章：开启后，会在你列表中的频道和你关注的频道上刷取。每枚徽章只能在其创作者的频道中显示和使用，不能在整个 Twitch 使用。频道的订阅者徽章和 Bits 徽章也会列出，并显示你的进度。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="某个账号各频道的创作者徽章，然后是某个频道的其他徽章"></a></td>
</tr>
<tr>
<td><strong>库存与领取</strong><br>待领取、等待关联发行商账号和已领取的奖励：“全部领取”，或自动领取。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Twitch 库存和“全部领取”"></a></td>
</tr>
<tr>
<td><strong>排除项，分方面设置</strong><br>忽略某个活动、某个掉宝或某个徽章，排除某个类别或关键词，可分别针对掉宝、徽章或频道点数；被排除的活动会说明原因。可以把某个频道完全排除。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="排除一个类别和一个关键词，然后关闭其中一方面"></a></td>
</tr>
<tr>
<td><strong>你的频道</strong><br>通过 Twitch 搜索添加，一次编辑多个，导入列表、另一个账号的列表或关注的频道；每个频道都有观看顺序和目标。“更换”可暂时或永久离开正在观看的频道。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="通过 Twitch 搜索添加的频道"></a></td>
</tr>
<tr>
<td><strong>频道点数</strong><br>奖励宝箱、出团、精彩时刻、连续观看纪录、聊天室在线；刷取掉宝时同时观看 3 路直播。错过直播后也能保住连续观看纪录。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="列表中的一个频道，同时为掉宝和它的频道点数而观看"></a></td>
</tr>
<tr>
<td><strong>预测</strong><br>按策略或你自己的下注表下注，可在固定时间、条件一满足时下注，或押你指定标题的结果。会计入你自己的下注对赔率的影响，亏损上限会停止在该频道下注。虚拟策略可尝试其他设置而不花费你的频道点数，详细记录会保存每次预测。默认关闭。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="下注策略、用下注表新建的策略，然后是下注历史"></a></td>
</tr>
<tr>
<td><strong>频道点数刷屏</strong><br>将某个频道的自定义奖励连续兑换最多 25 次，每次连发都记录在“记录”中。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="一项奖励兑换 10 次，出现在频道的聊天中"></a></td>
</tr>
<tr>
<td><strong>应用到其他账号</strong><br>在一个账号上做的修改，会在你勾选的账号上再执行一次，其他设置保持不变。可一次复制另一个账号的设置，或将你选择的账号和设置导出到文件。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="更改一项设置，然后应用到另外两个账号"></a></td>
</tr>
<tr>
<td><strong>记录</strong><br>每个事件、每个请求，以及你需要时的每次预测，可按账号、级别和类型筛选，并导出为 CSV 或 JSON。错误消息会说明发生了什么，并带你查看详情。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="记录的技术日志，已筛选，然后复制"></a></td>
</tr>
<tr>
<td><strong>统计</strong><br>7 天、30 天或 90 天内的频道点数、掉宝、观看时间和预测，以及每个频道的点数曲线。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="30 天的统计，然后是某个频道的点数曲线"></a></td>
</tr>
<tr>
<td><strong>你在 ttv-alerts.com 上的统计</strong><br>可选：按小时统计的观看分钟数、获得的点数和已领取的掉宝，可远程查看，以及在你的手机、电脑和扩展程序上显示的 Twitch Miner 实时状态。Twitch Miner 每 15 分钟发送每个账号正在做的事（状态、正在观看的内容、活动进度和问题），账号暂停或出现问题时会更早发送。在那里它以“在 Twitch Alerts 上显示的名称”中设置的名称显示，绝不使用电脑名称。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="应用设置中的 ttv-alerts.com 账号，然后是某个账号的“与 Twitch Alerts 同步”"></a></td>
</tr>
<tr>
<td><strong>通知</strong><br>Discord、Telegram、ntfy 和 Webhook：完整、精简或自定义消息，带实时预览，可提及 Discord 身份组或成员，可按账号设置并使用各自的语言。今日总结以图片或文字发送。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="消息格式：普通、紧凑或自定义"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>一个在 Home Assistant 侧边栏中显示控制面板的应用，以及一个提供每个账号传感器、事件和操作的集成。设置集成后，侧边栏会显示 Twitch Miner 自己的图标。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Home Assistant 侧边栏中的 Twitch Miner"></a></td>
</tr>
<tr>
<td><strong>本地 API 与远程访问</strong><br>拥有各自权限的令牌、签名 Webhook 和实时事件流；通过 Cloudflare Quick Tunnel 或 Tailscale 在手机上打开控制面板。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="通过 Cloudflare Quick Tunnel 开启的远程访问，附带地址和二维码"></a></td>
</tr>
<tr>
<td><strong>桌面或服务器</strong><br>Linux、Windows 和 macOS，或 Docker、NAS、Raspberry Pi、systemd：同一个控制面板，5 个账号约占用 80 MB 内存。账号挂机时电脑保持唤醒；在服务器上，你在浏览器中设置密码。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="桌面应用和 Docker 控制面板，各自提示更新"></a></td>
</tr>
<tr>
<td><strong>默认安全</strong><br>不需要 Twitch 密码，会话在磁盘上加密，可选应用密码，签名更新只在你同意时安装。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="设置应用密码，应用被锁定，然后解锁"></a></td>
</tr>
<tr>
<td><strong>29 种语言</strong><br>浅色和深色主题、托盘图标、桌面通知；每个页面都会记住你离开时的状态。桌面应用的界面大小可在 80% 到 150% 之间调整。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="多种语言、浅色和深色主题、一条桌面通知以及随系统启动"></a></td>
</tr>
</table>

> [!NOTE]
> 在**应用设置 › Twitch Alerts › Twitch Alerts 账号**中登录 [ttv-alerts.com](https://ttv-alerts.com) 账号是可选的：
> 登录后可获得每 2 分钟更新一次的掉宝目录，以及你在 ttv-alerts.com 上的统计。
> 应用会发送什么、何时发送：[安全与隐私](../wiki/security-and-privacy.md)。

## <a name="download"></a>下载

| Windows | macOS | Linux | 服务器 |
|---|---|---|---|
| [安装程序](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [便携版](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64：[安装程序](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [便携版](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [磁盘映像](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 或更高版本，Intel 和 Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64：[AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux 服务器](../wiki/linux-server.md)<br><sub>amd64 和 arm64</sub> |

<details>
<summary><strong>macOS</strong>：首次启动</summary>

macOS 版本未经公证。首次运行时，先打开应用：macOS 会阻止它。然后前往
**系统设置 › 隐私与安全性**，点按**仍要打开**。终端命令、数据文件夹和卸载：
[安装](../wiki/install.md)。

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

运行 `docker compose up -d`，然后立即打开 <http://localhost:8080>：第一个打开的人选择密码。所有
变量、反向代理后的 HTTPS、单点登录以及 NAS 指南：
[Docker](../wiki/docker.md)。

</details>

## 文档

| | |
|---|---|
| **入门** | [安装](../wiki/install.md) · [添加账号](../wiki/add-an-account.md) · [在手机上打开](../wiki/phone.md) · [更新](../wiki/update.md) |
| **刷取** | [掉宝和徽章](../wiki/drops-and-badges.md) · [频道点数](../wiki/channel-points.md) · [记录和统计](../wiki/journal-and-statistics.md) · [通知](../wiki/notifications.md) · [Twitch Alerts 账号](../wiki/twitch-alerts-account.md) |
| **在服务器上运行** | [Docker](../wiki/docker.md) · [反向代理和 SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux 服务器](../wiki/linux-server.md) |
| **脚本** | [本地 API 与远程访问](../wiki/local-api-and-remote-access.md) · [从源码构建](../wiki/build-from-source.md) |
| **帮助** | [常见问题](../wiki/faq.md) · [工作原理](../wiki/how-it-works.md) · [安全与隐私](../wiki/security-and-privacy.md) · [对比](../wiki/comparison.md) |

> [!WARNING]
> 本项目与 Twitch 无关联。自动操作账号可能违反 Twitch 的
> 条款或活动规则。

由 [**Twitch Alerts 🔔**](https://ttv-alerts.com) 和
[**Kick Alerts 🔔**](https://kick-alerts.com) 背后的团队打造，这两个 Discord 机器人用于通知直播开播和
掉宝活动。[AGPL-3.0](../../LICENSE)。灵感来自 [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner)、
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
及其分支。
