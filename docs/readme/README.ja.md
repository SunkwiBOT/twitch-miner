<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Twitch Miner のロゴ">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">デモを試す</a></h3>

<p align="center">
  <strong>Twitch の Drops、バッジ、チャンネルポイントを、いくつものアカウントで、ブラウザも Twitch のタブも開かずに獲得します。</strong><br>
  Linux、Windows、macOS 向けのデスクトップアプリ、または同じ Web ダッシュボードを Docker、NAS、Raspberry Pi、Home Assistant で使えます。サーバーでの<strong>メモリ使用量は約 50 MB から</strong>です。
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="最新リリース"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="ダウンロード数"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="対応プラットフォーム：Linux、Windows、macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="amd64 と arm64 向けの Docker イメージ"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant アプリ"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="AGPL-3.0 ライセンス"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="閲覧数">
</p>

<p align="center">
  <a href="#download"><strong>ダウンロード</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">デモを試す</a> •
  <a href="../wiki/README.md">ドキュメント</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">バグを報告</a>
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
  <strong>日本語</strong> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.vi.md">Tiếng&nbsp;Việt</a> ·
  <a href="README.id.md">Bahasa&nbsp;Indonesia</a>
</sub></p>

<p align="center">
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Twitch Miner の紹介動画"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**どちらが必要ですか？**

| アプリ | 統合 |
|---|---|
| Home Assistant が動いているマシンで Twitch Miner を実行します。Home Assistant OS が必要です。 | Twitch Miner がどこで動いていても（アプリ、Docker、NAS、別のコンピューター）、Home Assistant に表示して操作できます。 |
| [![アプリ Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![統合 Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

両方を一緒に使えます。アプリが Twitch Miner を実行し、統合がそのアカウントをダッシュボードとオートメーションに取り込みます。

## 機能

<table>
<tr><th>機能</th><th width="346">実際の動作</th></tr>
<tr>
<td><strong>1 つのアプリでいくつものアカウントを</strong><br>各アカウントは、スイッチでオンにしたものを獲得します：Drops、バッジ、チャンネルポイント。概要には、いま視聴しているもの、次に視聴するものとその理由が表示されます。ホームには、各アカウントがファームしているキャンペーン、その期間、進行バーが表示されます。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="ホームで 3 つのアカウントが同時に獲得している様子"></a></td>
</tr>
<tr>
<td><strong>獲得する内容と順番</strong><br>アカウントごとの獲得リスト：優先カテゴリー、所有している Steam のゲーム、サブスク必須、バッジとクエスト、ゲーム内アイテム、スタンプ、連携済みと未連携のカテゴリー。行をドラッグしたり、オフにしたり、ピン留めしたキャンペーンだけを残したりできます。未連携のカテゴリーは、優先カテゴリーだけに絞れます。キャンペーンのバーは報酬ごとに区切られ、ポインターを合わせるとその分数と状態が表示されます。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="獲得の順番：キャンペーンを移動し、カテゴリーを追加し、そのキャンペーンを先に獲得する様子"></a></td>
</tr>
<tr>
<td><strong>自分の Steam のゲームを優先</strong><br>ttv-alerts.com で Steam アカウントを連携するか、自分の Steam Web API キーを入力します。所有しているゲームのキャンペーンが獲得リストに専用の行を持ち、期限までに完了できなくなると通知されます。連携している Steam アカウントが 1 つだけなら、自動で選ばれます。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Steam アカウントと所有しているゲーム、そして「所有している Steam のゲーム」の行"></a></td>
</tr>
<tr>
<td><strong>すべてのキャンペーンとバッジ</strong><br>開催中のすべての Drops キャンペーンと、すべてのグローバルチャットバッジを、カレンダーまたはカードで、検索、フィルター、各キャンペーンの詳細付きで表示します。各キャンペーンには開始日と終了日、残り時間が表示され、報酬には必要なサブスクの数が表示されます。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="カレンダー表示の Drops とバッジページ、カード、そしてキャンペーンの詳細"></a></td>
</tr>
<tr>
<td><strong>バッジとクエスト（ベータ）</strong><br>バッジの Drops、Twitch のクエスト、進化、Recap のバッジを好きな順番で獲得します。各アカウントのバッジコレクションも表示されます。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="すべてのバッジ、アカウントのバッジコレクション、そしてその獲得リスト"></a></td>
</tr>
<tr>
<td><strong>クリエイターバッジ（ベータ）</strong><br>イベント中にチャンネルを視聴するともらえるバッジです。オンにすると、リストのチャンネルとフォロー中のチャンネルで獲得します。各バッジが表示され使えるのは、そのクリエイターのチャンネルだけです。Twitch 全体では使えません。チャンネルのサブスクライバーバッジと Bits バッジも、進み具合とともに一覧できます。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="アカウントのチャンネルのクリエイターバッジ、続いて 1 つのチャンネルのほかのバッジ"></a></td>
</tr>
<tr>
<td><strong>インベントリと受け取り</strong><br>受け取り可能、パブリッシャーアカウントの連携待ち、受け取り済みの報酬：「すべて受け取る」か、自動で受け取ります。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Twitch のインベントリと「すべて受け取る」"></a></td>
</tr>
<tr>
<td><strong>除外を項目ごとに</strong><br>キャンペーン、Drop、バッジを無視したり、カテゴリーや語句を除外したりでき、Drops、バッジ、チャンネルポイントで別々に設定できます。外されたキャンペーンにはその理由が表示されます。チャンネルをすべてから除外することもできます。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="除外したカテゴリーと語句、そしてオフにした項目"></a></td>
</tr>
<tr>
<td><strong>自分のチャンネル</strong><br>Twitch の検索で追加し、まとめて編集し、リスト、別のアカウントのリスト、フォロー中のチャンネルをインポートできます。視聴の順番と、チャンネルごとの目標も設定できます。「変更」で、視聴中のチャンネルをしばらくの間、またはずっと離れられます。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Twitch の検索で追加したチャンネル"></a></td>
</tr>
<tr>
<td><strong>チャンネルポイント</strong><br>ボーナスチェスト、Raid、モーメント、連続視聴記録、チャット参加。Drop の獲得中も 3 配信を同時に視聴します。見逃した配信のあとも、連続視聴記録を救えます。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="リストのチャンネルを、Drop とそのチャンネルのチャンネルポイントのために視聴している様子"></a></td>
</tr>
<tr>
<td><strong>予想</strong><br>戦略または自分のベット表で、決まった時間や条件がそろった時点で、または指定したタイトルの結果にベットします。自分のベットがオッズに与える影響も計算に入れ、損失上限に達するとそのチャンネルでのベットを止めます。仮想戦略はチャンネルポイントを使わずに別の設定を試し、詳細履歴はすべての予想を残します。初期設定ではオフです。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="ベット戦略、ベット表から作る新しい戦略、続いてベットの履歴"></a></td>
</tr>
<tr>
<td><strong>チャンネルポイントのスパム</strong><br>チャンネルのカスタム報酬を最大 25 回続けて交換し、連続交換ごとに「履歴」に記録します。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="報酬を 10 回交換し、チャンネルのチャットに流れる様子"></a></td>
</tr>
<tr>
<td><strong>ほかのアカウントに適用</strong><br>あるアカウントで行った変更を、チェックしたアカウントにも適用し、それ以外は変えません。別のアカウントの設定をまとめてコピーしたり、選んだアカウントと設定をファイルに書き出したりできます。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="設定を変更し、ほかの 2 つのアカウントに適用する様子"></a></td>
</tr>
<tr>
<td><strong>履歴</strong><br>すべてのイベントとリクエスト、必要ならすべての予想を、アカウント、レベル、種類で絞り込み、CSV または JSON で書き出せます。エラーメッセージは何が起きているかを伝え、詳細へ案内します。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="履歴の技術ログを絞り込み、コピーする様子"></a></td>
</tr>
<tr>
<td><strong>統計</strong><br>チャンネルポイント、Drops、視聴時間、予想を7日間、30日間、90日間で表示し、チャンネルごとのポイント推移グラフも表示します。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="30日間の統計、そしてチャンネルのポイント推移グラフ"></a></td>
</tr>
<tr>
<td><strong>ttv-alerts.com で自分の統計を</strong><br>任意：視聴時間、獲得ポイント、受け取った Drops を 1 時間ごとにリモートで確認でき、Twitch Miner のリアルタイムの状態をスマートフォン、PC、拡張機能で見られます。Twitch Miner は各アカウントの動作（状態、視聴中の内容、キャンペーンの進捗、問題）を 15 分ごとに、アカウントが一時停止したり問題が起きたりしたときはそれより早く送信します。そこでは「Twitch Alerts に表示される名前」で設定した名前で表示され、コンピューター名は使われません。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="アプリの設定の ttv-alerts.com アカウント、そしてアカウントの「Twitch Alerts と同期」"></a></td>
</tr>
<tr>
<td><strong>通知</strong><br>Discord、Telegram、ntfy、Webhook：完全版、コンパクト版、または独自のメッセージをライブプレビュー付きで、Discord のロールやメンバーへのメンションも入れて、アカウントごとに、通知専用の言語で送れます。今日のまとめが画像またはテキストで届きます。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="通常、コンパクト、またはカスタムのメッセージ形式"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Home Assistant のサイドバーにダッシュボードを表示するアプリと、各アカウントのセンサー、イベント、アクションを備えた統合があります。統合を設定すると、サイドバーに Twitch Miner 独自のアイコンが表示されます。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Home Assistant のサイドバーの Twitch Miner"></a></td>
</tr>
<tr>
<td><strong>ローカル API とリモートアクセス</strong><br>専用の権限を持つトークン、署名付き Webhook、ライブのイベントストリーム。Cloudflare Quick Tunnel または Tailscale 経由でスマートフォンからダッシュボードを開けます。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Cloudflare Quick Tunnel 経由で開いたリモートアクセスと、そのアドレスと QR コード"></a></td>
</tr>
<tr>
<td><strong>デスクトップでもサーバーでも</strong><br>Linux、Windows、macOS、または Docker、NAS、Raspberry Pi、systemd：同じダッシュボードで、メモリは 5 アカウントで約 80 MB。アカウントの獲得中はコンピューターがスリープしません。サーバーでは、パスワードをブラウザで決めます。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="デスクトップアプリと Docker のダッシュボードが、それぞれアップデートを知らせる様子"></a></td>
</tr>
<tr>
<td><strong>初期設定から安全</strong><br>Twitch のパスワードは不要、セッションはディスク上で暗号化、任意で設定できるアプリのパスワード、署名付きのアップデートは指示したときにインストールされます。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="アプリのパスワードを設定し、アプリをロックし、解除する様子"></a></td>
</tr>
<tr>
<td><strong>29 言語</strong><br>ライトとダークのテーマ、トレイアイコン、デスクトップ通知。どのページも離れたときの状態を覚えています。デスクトップアプリでは表示サイズを 80～150 % で変更できます。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="言語、ライトとダークのテーマ、デスクトップ通知、システム起動時の開始"></a></td>
</tr>
</table>

> [!NOTE]
> [ttv-alerts.com](https://ttv-alerts.com) アカウントへのサインイン（**アプリの設定 › Twitch Alerts › Twitch Alerts アカウント**）は
> 任意です。2 分ごとの Drops カタログと、ttv-alerts.com 上での自分の統計が使えるようになります。
> アプリが何をいつ送るかは：[セキュリティとプライバシー](../wiki/security-and-privacy.md)。

## <a name="download"></a>ダウンロード

| Windows | macOS | Linux | サーバー |
|---|---|---|---|
| [インストーラー](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [ポータブル版](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64：[インストーラー](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [ポータブル版](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [ディスクイメージ](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 以降、Intel と Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64：[AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux サーバー](../wiki/linux-server.md)<br><sub>amd64 と arm64</sub> |

<details>
<summary><strong>macOS</strong>：初回の起動</summary>

macOS 版は公証を受けていません。初回は、まずアプリを開いてください。macOS がブロックするので、
**システム設定 › プライバシーとセキュリティ**で**このまま開く**をクリックします。ターミナルのコマンド、
データフォルダ、アンインストールについては：[インストール](../wiki/install.md)。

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

`docker compose up -d` を実行したら、すぐに <http://localhost:8080> を開いてください。最初に開いた人がパスワードを決めます。すべての
変数、リバースプロキシの背後での HTTPS、シングルサインオン、NAS のガイドは：
[Docker](../wiki/docker.md)。

</details>

## ドキュメント

| | |
|---|---|
| **はじめに** | [インストール](../wiki/install.md) · [アカウントを追加](../wiki/add-an-account.md) · [スマートフォンで開く](../wiki/phone.md) · [アップデート](../wiki/update.md) |
| **獲得** | [Drops とバッジ](../wiki/drops-and-badges.md) · [チャンネルポイント](../wiki/channel-points.md) · [履歴と統計](../wiki/journal-and-statistics.md) · [通知](../wiki/notifications.md) · [Twitch Alerts アカウント](../wiki/twitch-alerts-account.md) |
| **サーバーで動かす** | [Docker](../wiki/docker.md) · [リバースプロキシと SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux サーバー](../wiki/linux-server.md) |
| **スクリプト** | [ローカル API とリモートアクセス](../wiki/local-api-and-remote-access.md) · [ソースからビルド](../wiki/build-from-source.md) |
| **ヘルプ** | [よくある質問](../wiki/faq.md) · [仕組み](../wiki/how-it-works.md) · [セキュリティとプライバシー](../wiki/security-and-privacy.md) · [比較](../wiki/comparison.md) |

> [!WARNING]
> このプロジェクトは Twitch とは無関係です。アカウントの自動化は、Twitch の
> 規約やキャンペーンのルールに違反する可能性があります。

配信開始や Drops キャンペーンを知らせる Discord ボット、[**Twitch Alerts 🔔**](https://ttv-alerts.com) と
[**Kick Alerts 🔔**](https://kick-alerts.com) を手がけるチームによるものです。
[AGPL-3.0](../../LICENSE)。[DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner)、
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
とそのフォークから着想を得ています。
