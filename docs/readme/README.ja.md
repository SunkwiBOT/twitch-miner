<p align="center">
  <img src="../../ui/public/app-mark.svg" width="112" height="112" alt="Twitch Miner のロゴ">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://dropsalerts.com/twitch-miner/demo">デモを試す</a></h3>

<p align="center">
  <strong>Twitch の Drops、バッジ、チャンネルポイントを、好きなだけのアカウントで、ブラウザも Twitch のタブも開かずにマイニングします。</strong>
</p>

<p align="center">
  Linux、Windows、macOS 向けのデスクトップアプリです。同じ Web ダッシュボードを備えた Docker イメージもあり、自宅サーバーや Raspberry Pi で動かせます。メモリ使用量はアカウントごとに約 3 MB で、CPU はほとんど使いません。
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="最新リリース"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/github/downloads/SunkwiBOT/twitch-miner/total?label=downloads&color=9146FF" alt="ダウンロード数"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="対応プラットフォーム：Linux、Windows、macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="amd64 と arm64 向けの Docker イメージ"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-9146FF" alt="MIT ライセンス"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-drops-points-miner&label=views&color=9146FF&style=flat" alt="閲覧数">
</p>

<p align="center">
  <a href="#download"><strong>ダウンロード</strong></a> •
  <a href="https://dropsalerts.com/twitch-miner/demo">デモを試す</a> •
  <a href="#docker">Docker</a> •
  <a href="https://dropsalerts.com">Drops Alerts</a> •
  <a href="https://twitch.sunkwi.com">Twitch Alerts 🔔</a> •
  <a href="https://kick.sunkwi.com">Kick Alerts 🔔</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">バグを報告</a>
</p>

<p align="center">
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
</p>

<p align="center">
  <img src="../media/ja/presentation.avif" alt="Twitch Miner の紹介動画">
</p>

## <a name="download"></a>ダウンロード

[最新リリース](https://github.com/SunkwiBOT/twitch-miner/releases/latest)から、お使いのシステム用のファイルをダウンロードしてください。

| システム | パッケージ |
|---|---|
| **Windows** · x64 | [インストーラー](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe)または[ポータブル版の実行ファイル](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe) |
| **Windows** · ARM64 | [インストーラー](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe)または[ポータブル版の実行ファイル](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe) |
| **macOS** 13 以降 · universal：Intel と Apple Silicon | [ディスクイメージ](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)（`.dmg`） |
| **Linux** · x86-64 | [`.AppImage`](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage)、[`.deb`](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb)（Debian、Ubuntu）、[`.rpm`](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)（Fedora、openSUSE） |
| **Linux** · ARM64 | [`.AppImage`](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage)、[`.deb`](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb)（Debian、Ubuntu、Raspberry Pi OS）、[`.rpm`](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)（Fedora、openSUSE） |
| **Linux サーバー** · x86-64 または ARM64 | サーバー単体、Docker 不要（[x86-64](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner-server_linux_x64) または [ARM64](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner-server_linux_arm64)）：[Docker を使わない場合](#systemd)を参照 |

Linux では、ターミナルからもインストールできます。ARM64 では、コマンドの `x64` を `arm64` に置き換えてください。

Debian、Ubuntu、Raspberry Pi OS：

```bash
curl -LO https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb
sudo apt install ./twitch-miner_linux_x64.deb
```

Fedora、openSUSE：

```bash
curl -LO https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm
sudo dnf install ./twitch-miner_linux_x64.rpm
# openSUSE: sudo zypper install ./twitch-miner_linux_x64.rpm
```

AppImage（どのディストリビューションでも可）：

```bash
curl -LO https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage
chmod +x twitch-miner_linux_x64.AppImage
./twitch-miner_linux_x64.AppImage
```

ファイル名は変わらないので、同じコマンドで既存のインストールも更新できます。

macOS 版は公証を受けていません。初回は、まずアプリを開いてください。macOS がブロックするので、**システム設定 › プライバシーとセキュリティ**で**このまま開く**をクリックします。

アップデートには署名が付いています。アプリは起動時に新しいバージョンを確認し、その後は 1 時間ごとに確認します（間隔は**設定 › 情報**で変更できます）。自動でインストールすることはありません。表示されるメッセージか**設定 › 情報**から、ワンクリックでインストールします。

データはユーザーデータフォルダに保存されます：

- Linux：`~/.local/share/twitch-miner`
- Windows：`%APPDATA%\twitch-miner`
- macOS：`~/Library/Application Support/twitch-miner`

## <a name="features"></a>機能

### アカウントと配信者

- **1 つのアプリで好きなだけアカウントを。** 各アカウントが、それぞれのモードで個別にマイニングします。**Drops とポイント**（1 チャンネルで最適なキャンペーン、もう 1 チャンネルで自分の配信者）、**Drops のみ**、**ポイントのみ**から選べます。

  <img src="../media/ja/accounts-mining.avif" alt="ホームで複数のアカウントが同時にマイニングしている様子">

- **新しいアカウントごとにセットアップウィザード。** ログインしたら、既定の設定から始めるか、別のアカウントの設定を引き継ぎます。モード、キャンペーン、配信者を選び、「マイニングを開始」または「保存してあとで開始」を押します。

  <img src="../media/ja/account-setup.avif" alt="新しいアカウントのセットアップウィザードを順に進める様子">

- **1 つの変更をワンクリックでほかのアカウントにも。** あるアカウントで設定を変えると、確認メッセージに「ほかのアカウントに適用」が表示されます。チェックしたアカウントにも同じ変更が適用され、それ以外の設定はそのまま残ります。

  <img src="../media/ja/apply-to-accounts.avif" alt="「ほかのアカウントに適用」で同じ変更をほかのアカウントにも反映する様子">

- **配信者を追加。** 追加した配信者は、既定のオプションですぐにマイニングを始めます。既定のオプションとは、アプリの既定値か、このアカウント用に選んだものです。必要ならその場で調整できます：ボーナスチェスト、レイド、モーメント、視聴ストリーク、チャット、予想。

  <img src="../media/ja/streamer-add.avif" alt="Twitch の検索で配信者を追加し、そのオプションを開く様子">

- **配信者を編集。** 「編集」でその配信者のオプションが開きます：ボーナスチェスト、レイド、モーメント、視聴ストリーク、チャット、予想など。スイッチ 1 つで、リストから外さずにオン・オフを切り替えられます。

  <img src="../media/ja/streamer-edit.avif" alt="配信者の行から開いたオプション">

- **複数の配信者をまとめて編集。** チェックを入れてから「選択した N 人の配信者を編集」を押します。適用されるのは変更したオプションだけです。配信者によって値が異なるオプションは「混在」と表示され、スイッチが「はい」と「いいえ」の 2 つのボタンに変わります。そのあと、アプリがこれを新しい配信者の既定オプションにするかどうかを尋ねます。

  <img src="../media/ja/streamers-group-edit.avif" alt="「混在」のオプションを含む、複数の配信者の一括編集">

- **配信者をインポート。** リストを貼り付ける（最大 500 件）か、別のアカウントのリストやそのアカウントがフォローしているチャンネルを使います。リストは確認され、実在するチャンネルだけが追加されます。ライブ更新が届くのはアカウントごとに 46 人の配信者までで、リストのそれ以降の配信者にはレイド、モーメント、予想が届きません。

  <img src="../media/ja/streamers-import.avif" alt="配信者のインポート：貼り付けたリスト、別のアカウント、フォロー中のチャンネル">

- **Spam Points。** チャンネルのカスタム報酬を続けて何度も交換します。ポイントリストのチャンネルか、Twitch の検索で見つけた任意のチャンネルを選ぶと、その報酬がアカウントの残高とともに表示されます。残高はリアルタイムで読み直されます。数量を設定し（最大 25 件、残高の範囲内）、「交換」を押します。結果は連続交換の終わりに表示され、連続交換ごとに「履歴」に 1 行が記録されます。

  <img src="../media/ja/spam-points.avif" alt="Spam Points：チャンネルを選んでメッセージ付きの報酬を 10 回交換し、交換がチャンネルの Twitch チャットに流れたあと、履歴に記録された行を確認する様子">

### Drops

- **開催中のすべての Drops キャンペーン。** キャンペーンごとに詳細があります：報酬、パブリッシャーアカウントの連携、「優先してマイニング」。一覧は [Drops Alerts](https://dropsalerts.com) プロジェクトから取得し、5 分ごとに更新されます。

  <img src="../media/ja/drops-catalogue.avif" alt="カレンダー表示のカタログ、検索、キャンペーンの詳細">

- **自分で決めるマイニング順。** キャンペーンをドラッグして好きな順番に並べます。新しいキャンペーンは自動で適切な位置に入ります。まず優先カテゴリー、次に終了が近いものや残り時間（分）が少ないものの順です。カテゴリー、語句、キャンペーン、個別の報酬を除外でき、期限内に終わらないキャンペーンはスキップできます。キャンペーンの詳細で「優先してマイニング」を押すと、先頭に移動します。

  <img src="../media/ja/drops-order.avif" alt="マイニング順、優先カテゴリー、除外設定">

- **インベントリと「すべて受け取る」。** 「インベントリ」ページでは、報酬が「受け取り可能」「進行中」「受け取り済み」に分かれています。1 つずつ受け取ることも、まとめて受け取ることも、「ドロップを自動で受け取る」をオンにすることもできます。「パブリッシャーアカウントを連携」のあと、アプリに戻るとすぐにアカウントが読み直され、連携がそのまま反映されます。

  <img src="../media/ja/drops-inventory.avif" alt="インベントリと「すべて受け取る」ボタン">

- **「Drops とバッジで自分の配信者を優先」。** 現在のキャンペーンについて、リストにいる配信者の配信がそのキャンペーンの対象なら、ほかのチャンネルより先に視聴します。同じチャンネルでドロップが進み、そのチャンネルのチャンネルポイントも貯まります。既定でオンです。

  <img src="../media/ja/drops-streamers-first.avif" alt="リストの配信者を、Drops とそのチャンネルのポイントのために視聴している様子">

- **報酬の優先順位。** 2 つのキャンペーンの順位が同じ場合、マイナーは、希望する種類（バッジ、エモート、ゲーム内アイテム）の報酬があるキャンペーンを先に選びます。マイニングの順番を上書きすることはありません。

- **バッジ（ベータ）。** バッジページには、Twitch のグローバルチャットバッジがすべて、入手方法とあわせて表示されます。アカウントごとにバッジページがあり、進行中のバッジとその進み具合、まだ入手できるバッジ、持っているバッジが並びます。マイナーは、Drops キャンペーンと Twitch のクエストのバッジを狙い、アカウントがすでに持っているものは飛ばします。毎日視聴が必要なバッジは、最終日まで毎日あらためてマイニングされ（「1日 20 分、3 日間」）、キャンペーンのどのカテゴリーのチャンネルでもカウントされます。チェストは「N 個からランダムに 1 個」のバッジをくれます。サブスクが必要なバッジは、キャンペーン期間中に、カテゴリーのチャンネルでご自身がサブスクするかサブスクをギフトし、Twitch がそれをカウントしてからマイニングされます。継続中のサブスク、Prime サブスク、更新はカウントされません。キャンペーンが始まる前には何もマイニングされません。「マイニングする内容と順番」では、優先カテゴリー、バッジ、その他の Drops キャンペーンをドラッグして好きな順番に並べたり、どれかをオフにしたりできます。Twitch のクエストは、Twitch がその Drops パネルで提供しているチャンネルでのみマイニングされます。進化(Pichu → Pikachu)は、進化元のバッジをアカウントが持った時点でマイニングされます。マイナーが直前にそのバッジを自分で装備し、元のバッジには戻しません。アカウントのバッジ設定にある「バッジの進化をマイニング」でオフにできます。バッジをクリックすると詳細が開き、条件のすべて、全カテゴリーとチャンネル、コレクション、進化、各アカウントの進み具合を確認できます。この機能はベータ版です。

  <img src="../media/ja/badges.avif" alt="バッジページ、アカウントのバッジ、そして「マイニングする内容と順番」でバッジを先頭にドラッグした様子">

### 記録

- **すべてを記録し、リクエストも 1 件残らず表示。** 「履歴」には、ドロップ、獲得・使用したポイント、チェスト、ベット、レイド、配信開始など、すべてのイベントが残ります。アカウント、タブ（Drops、バッジ、ポイント、その他）、種類で絞り込めます。**技術ログ › リクエスト**には、Twitch やほかのサービスに送ったすべてのリクエストが、結果と所要時間つきで一覧表示されます。ログにもリクエストにもトークンや秘密情報は含まれません。「バグ報告用にコピー」でコピーすれば、そのまま [GitHub](https://github.com/SunkwiBOT/twitch-miner/issues) や [Discord](https://discord.gg/support-bots-891685895781113886) のバグ報告に貼り付けられます。

  <img src="../media/ja/journal-requests.avif" alt="絞り込んだ履歴と、技術ログ › リクエスト">

- **統計ページ。** 獲得したポイント、獲得したドロップ、視聴時間、当たった予想を 7 日間、30 日間、90 日間で表示し、それぞれの数字の裏にいる上位の配信者やカテゴリーも示します。配信者ごとのポイント推移グラフは時間ごとの残高を表示し、ストリーク、レイド、モーメント、予想の目印がつき、それぞれにツールチップが表示されます。

  <img src="../media/ja/stats.avif" alt="30日間の統計タイル、それから目印付きの配信者のポイント推移グラフ">

- **一時停止と毎日の一時停止。** 一時停止のボタンは 1 つで、1 つのアカウントにもすべてのアカウントにも使えます。「再開するまで」、または 30 分、1 時間、4 時間、明日の 09:00 まで、あるいは日時を指定して一時停止でき、停止中は同じボタンが「再開」と表示されます。バッジには時間指定の一時停止が終わる時刻が表示され、サイドバーの各アカウントには状態（実行中、一時停止中、確認が必要な問題）が表示されます。毎日の一時停止は、選んだタイムゾーンで毎日 2 つの時刻の間、すべてのアカウントのマイニングを止め、終了すると自動的に再開し、上部のバーに専用のバッジが表示されます。
- **CSV の書き出しとカテゴリー別件数。** 「履歴」は獲得したドロップを CSV ファイル（日付、アカウント、カテゴリー、キャンペーン、ドロップ、分）として、アカウントで絞り込んで書き出せます。ダイアログには、カテゴリーごとに獲得したドロップの件数が一覧表示されます。デスクトップアプリは保存ダイアログでファイルを保存し、Web ダッシュボードではダウンロードされます。
- **予想の履歴。** 見たすべての予想を、ベットの有無にかかわらず、各選択肢のポイント・参加人数・オッズ（ベット時点と締め切り時点）とともに記録し、統計ページから CSV または JSON で書き出せます。初期設定ではオフで、アカウントごとにポイントタブでオンにします。

### デスクトップでもサーバーでも

- **どこでも同じインターフェース。** デスクトップアプリ（Linux、Windows、macOS）と Docker イメージは、同じダッシュボードを表示します。Docker は VPS、NAS、Raspberry Pi で動き、そのマシンに画面もブラウザも要りません。ダッシュボードはどのブラウザからでも開けます。スマートフォンではダッシュボードが画面に合わせて表示され、HTTPS ならアプリのようにインストールできます。
- **軽量。** アカウントごとにメモリは約 3 MB、CPU はほとんど使わず、Docker イメージは約 12 MB です。

### セキュリティとアップデート

- **セッションを守る仕組み。** Twitch のパスワードは不要です。ログインは自分のブラウザで `twitch.tv/activate` から行います。セッションはディスク上で暗号化され、[Twitch の設定](https://www.twitch.tv/settings/connections)から取り消せます。デスクトップでは、任意のアプリのパスワードでアプリをロックでき、入力するまで何もマイニングしません。Docker では、ダッシュボードに専用のパスワードがあり、操作のないまま数分たつと自動でロックされ、プロキシの背後で HTTPS で動作します。パスワードを 5 回続けて間違えると、その IP アドレスは 30 秒間ブロックされます。

  <img src="../media/ja/security-lock.avif" alt="南京錠：ロックされたアプリを、パスワードで解除する様子">

- **署名付きのアップデート、自動では入りません。** 上部のバーに、バージョン番号つきの「アップデート」バッジが表示され、デスクトップ通知でも知らされます。これは既定でオンで、**設定 › 通知**のスイッチでオフにでき、ブラウザでは確認が出たら「許可」をクリックします。「インストールして再起動」を押すとまず確認を求められ、そのあとアプリがそのバージョンをインストールして再起動します。アプリのパスワードを設定している場合は、ロックされた状態で再起動するので、もう一度入力するとマイニングが再開します。インストールされるのは、プロジェクトが署名したバージョンだけです。Docker のダッシュボードと systemd のバイナリも、実行するコマンドとあわせて知らせてくれます。

  <img src="../media/ja/updates.avif" alt="「アップデート」バッジ、確認、そしてインストール">

### そのほか

- ほかのマイナーと同じく対応しているもの：ボーナスチェスト、レイド、モーメント、コミュニティゴール、予想（戦略、賭けるタイミング、条件）、視聴ストリークとサブスク中のチャンネルの優先、チャット参加（オフにできます）、新しい配信者の既定オプション、画像付きでそれぞれに「テスト」ボタンのある Discord・Telegram・Webhook 通知（サーバーでは、通知の言語を**設定 › 通知**で選べます）、全体またはアカウントごとのプロキシ、そして dropsalerts.com（キャンペーンとバッジのカタログ）がお住まいの地域でブロックされているときに使う、そのサイト専用のプロキシ（アカウントの Twitch 通信はそのまま）。
- 29 言語、ダークとライトのテーマ、デスクトップ通知、トレイアイコン、システム起動時の開始。

  <img src="../media/ja/basics.avif" alt="言語、ライトとダークのテーマ、デスクトップ通知、トレイアイコン">

- **複数のトークンを貼り付けてアカウントを追加する。** すでに他の場所でサインイン済みですか? デバイスコードの代わりにアクセストークンのリストを1行に1つずつ（最大50件）貼り付けてください。各トークンはその場で確認され、「確認済み: n/N」のカウンターと、失敗した行の再試行が表示されます。その後、1回の設定ステップがすべてのアカウントに適用されます。インポートはバックグラウンドで実行され、アカウントごとの進行状況が表示され、途中でキャンセルできます。再試行では失敗したアカウントだけを再送します。この方法でインポートしたアカウントを削除すると、Twitch上でトークンを取り消すかどうかも選べます。

> [!WARNING]
> このプロジェクトは Twitch とは無関係です。アカウントの自動化は、Twitch の規約やキャンペーンのルールに違反する可能性があります。

## 目次

- [比較](#comparison)
- [Docker](#docker)
- [仕組み](#how-it-works)
- [よくある質問](#faq)
- [関連プロジェクト](#related-projects)
- [セキュリティ](#security)
- [ソースからビルド](#build)
- [ライセンス](#license)

## <a name="comparison"></a>比較

[Twitch Miner](https://github.com/SunkwiBOT/twitch-miner) と、[Twitch Channel Points Miner v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)（チャンネルポイント）および [TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner)（Drops）との比較です。2026 年 11 月に、それぞれのコードと README で確認しました。

| | このプロジェクト | Channel Points Miner v2 | TwitchDropsMiner |
|---|:---:|:---:|:---:|
| Drops キャンペーン：探して、マイニングして、受け取る | ✅ | ❌ ¹ | ✅ |
| Twitch バッジ：全バッジの一覧、アカウントごとのバッジ、バッジの Drops と Twitch のクエストを好きな順番でマイニング（ベータ） | ✅ | ❌ | 一部 ² |
| チャンネルポイント：チェスト、レイド、モーメント、予想 | ✅ | ✅ | ❌ |
| Spam Points：チャンネルのカスタム報酬を続けて何度も交換 | ✅ | ❌ | ❌ |
| 1 つのアカウントで Drops とチャンネルポイントを同時に | ✅ | 一部 ¹ | ❌ |
| 1 つのアプリで好きなだけアカウントを | ✅ | ❌ ³ | ❌ |
| 複数のアカウントの設定を一度に変更 | ✅ | ❌ | ❌ |
| グラフィカルインターフェース | ✅ デスクトップと Web ⁴ | ❌ ⁵ | ✅ デスクトップ |
| 自宅サーバー向けの Web ダッシュボード（Docker）、パスワード付き、HTTPS でアクセス可能 | ✅ | ❌ ⁵ | ❌ |
| ディスク上で暗号化されたセッション、任意のアプリのパスワード | ✅ | ❌ | ❌ |
| 29 言語に対応したインターフェース | ✅ | ❌ | 一部 ⁶ |
| アプリ内からの署名付きアップデート（デスクトップ） | ✅ | ❌ | ❌ |
| 新しいアカウントごとのセットアップウィザード | ✅ | ❌ ⁵ | ❌ |
| インターフェース上で配信者を追加・編集（1 人ずつでも、まとめてでも） | ✅ | ❌ ⁵ | — |
| 検索、リスト、別のアカウント、フォロー中のチャンネルから配信者をインポート | ✅ | 一部 ⁷ | — |
| 画像付きの Discord、Telegram、Webhook 通知 | ✅ | 一部 ⁸ | ❌ |
| すべての Drops キャンペーンのカレンダーと検索 | ✅ | ❌ | 一部 ⁹ |
| キャンペーン単位のマイニング順、除外する語、無視するキャンペーンや報酬 | ✅ | ❌ | ❌ ¹⁰ |
| キャンペーンの Drops のために、リストにある配信者を優先して視聴 | ✅ | 一部 ¹¹ | ❌ |
| 絞り込める履歴と、すべてのリクエストの一覧をインターフェース上で表示 | ✅ | ❌ ⁵ | ❌ |
| メモリ約 3 MB／アカウント（Docker サーバー） | ✅ | — ¹² | — ¹² |

¹ リストにある配信者だけを視聴します。その配信の Drops を進めて受け取りますが、キャンペーンは選びません。\
² 報酬がバッジやエモートの Drops キャンペーンをマイニングするか除外するかの設定があります。Twitch のクエストとバッジの一覧はありません。\
³ アカウントごとに 1 プロセス。\
⁴ PC 上のデスクトップアプリとして、または Docker でサーバー（VPS、NAS、Raspberry Pi）上で、あるいはその両方で動かせます。そのマシンにはグラフィカル環境もブラウザも不要で、ダッシュボードはどのブラウザでも開けます。\
⁵ Python ファイルで設定します。Web ページにはポイントのグラフとログファイルが表示されます。\
⁶ 21 言語。\
⁷ アカウントがフォローしているチャンネルを対象にできます。\
⁸ テキストのみで、画像はありません。Matrix、Pushover、Gotify にも対応していますが、このプロジェクトは未対応です。\
⁹ フィルター付きのキャンペーン一覧で、カレンダーや検索はありません。\
¹⁰ 優先カテゴリーと除外カテゴリーがあり、カテゴリー名で指定します。\
¹¹ 既定では、リストの配信者のうち Drops 対象の配信をしている人を先に視聴します（`DROPS` 優先度）が、ほかのチャンネルは視聴しません。\
¹² 未計測。

## <a name="docker"></a>Docker

サーバーは同じダッシュボードをブラウザに表示します。イメージは `ghcr.io/sunkwibot/twitch-miner` で、`amd64` と `arm64` に対応しています。新しいバージョンが出るとダッシュボードに表示されるので、`docker compose pull` を実行してから `docker compose up -d` を実行します。

```yaml
services:
  miner:
    image: ghcr.io/sunkwibot/twitch-miner:latest
    pull_policy: always   # 起動のたびに最新のイメージを取得する
    restart: unless-stopped
    ports: ["8080:8080"]   # HTTPS リバースプロキシの背後に置く場合：この行を削除するか "127.0.0.1:8080:8080" にする
    environment:
      MINER_PASSWORD: "change-me"   # 必須、12 文字以上
      # MINER_PUBLIC_URL: "https://miner.example.com"   # HTTPS リバースプロキシの背後に置く場合のみ
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

```bash
docker compose up -d
```

<http://localhost:8080>（またはネットワーク上のそのマシンのアドレス）を開き、パスワードを入力します。

### 変数

| 変数 | 既定値 | 用途 |
|---|---|---|
| `MINER_PASSWORD` | なし | ダッシュボードのパスワード。必須で、設定されていないとサーバーは起動を拒否します。12 文字以上にします（短い場合は起動時に警告が表示されます）。例の値 `change-me` は拒否されます。 |
| `MINER_PASSWORD_FILE` | なし | `MINER_PASSWORD` をファイルから読み込みます（Docker secret など）。どちらか一方だけを設定してください。 |
| `MINER_PUBLIC_URL` | なし | HTTPS リバースプロキシ（Caddy、nginx、Traefik、Cloudflare Tunnel など）の背後に置く場合のみ：ダッシュボードの `https://` アドレス。パスは含めず、`https://miner.example.com` のように指定します。プロキシは `X-Forwarded-Proto`、`X-Forwarded-For`、websocket を転送する必要があり（一般的なプロキシは既定でそうします）、コンテナーのポートに直接アクセスできてはいけません。これにより、ダッシュボードはプロキシを経由した HTTPS 以外のアクセスをすべて拒否し、パスワードを 5 回間違えたアドレスを 30 秒間ブロックします。プロキシは同じマシンかそのローカルネットワーク上で動かす必要があり、パブリックアドレスからの接続は拒否されます。 |
| `MINER_TRUSTED_HOPS` | `1` | `MINER_PUBLIC_URL` を使う場合のみ：`X-Forwarded-For` にエントリを追加するプロキシの数（1〜10）。プロキシを 2 段に重ねる場合（Traefik の前に Cloudflare など）は `2` です。 |
| `MINER_PROXY_NETWORKS` | なし | `MINER_PUBLIC_URL` と併用する場合のみ：プロキシの接続元となるネットワーク。カンマ、スペース、改行区切りで、単一のアドレスか `192.168.1.0/24` や `2001:db8:1::/64` のようなネットワークを指定します。設定すると、プロキシはループバックアドレスとこれらのネットワークからのみ受け付けられ、プライベートなローカルネットワーク全体からは受け付けられなくなります。空の値、`/0`、ホストビットが設定されたネットワークは、`MINER_AUTH_HEADER` も設定されている場合にのみ起動を止めます。設定されていない場合は、警告付きで受け入れられます。 |
| `MINER_AUTH_HEADER` | なし | Forward auth / SSO：プロキシがサインイン済みのユーザーを設定するヘッダー名：Authelia は `Remote-User`、Authentik は `X-authentik-username`、oauth2-proxy は `X-Auth-Request-User`（`--set-xauthrequest` を指定）。プロキシ経由で許可されたリクエスト——`MINER_PROXY_NETWORKS` に含まれるアドレスから、`Host` が `MINER_PUBLIC_URL` と一致するもの——で、そのヘッダーに空でない行が一つだけあれば、`MINER_PASSWORD` なしでサインインできます。`MINER_PUBLIC_URL` と明示的に設定した `MINER_PROXY_NETWORKS` が必要で、ループバックだけでは決して十分ではありません。プロキシ、ブラウザ、クライアントのいずれかがすでに書き込んでいるヘッダー（`X-Forwarded-*`、`Host`、`Cookie`、`Authorization`、`X-Real-IP`、`Forwarded`、`Via`、`User-Agent`、`Accept*`、`Sec-Fetch-*`、`Cache-Control`、`CF-Connecting-IP`、`Priority`、`Connection`、`Origin`、`Referer`、`X-Request-Id`、`Content-Type`…）は拒否します。 |
| `MINER_AUTH_USERS` | なし | `MINER_AUTH_HEADER` と併用した場合のみ：サインインを許可するヘッダー値。`MINER_PROXY_NETWORKS` と同様にカンマ、スペース、改行で区切ります。大文字小文字は区別します。設定されているが値が空の場合は拒否されます。これは、ヘッダーを設定した状態で `MINER_PROXY_NETWORKS` を空にした場合と同じです。設定しない場合、プロキシが設定した値ならどれでもサインインでき——サインインした SSO ユーザーは全員管理者になり——サーバーは起動時にこれを警告します。設定した場合は、起動時に認識した値の数を記録します。 |
| `MINER_VAULT_PASSPHRASE` | なし | アプリのパスワードを設定したデスクトップアプリからコピーしたデータフォルダ専用です。起動時にロックを解除します。一から構築したサーバーでは必要ありません。 |
| `MINER_VAULT_PASSPHRASE_FILE` | なし | `MINER_VAULT_PASSPHRASE` をファイルから読み込みます。どちらか一方だけを設定してください。 |
| `DATA_DIR` | イメージ内では `/data`、それ以外は作業ディレクトリの `data` | データベース、鍵ファイル、ログ。 |
| `LOG_DIR` | `$DATA_DIR/logs` | ログファイル：1 日 1 ファイル、直近 14 個を保持。 |
| `HOST` / `PORT` | `0.0.0.0` / `8080` | 待ち受けアドレス：IP アドレスと、1〜65535 のポート。 |
| `RUST_LOG` | `info,hyper=warn,reqwest=warn` | ログレベル。 |

サーバーは起動時に一度だけ変数を読み込んで検証します。不正な値があると、黙って既定値に戻すのではなく、メッセージを出してサーバーを停止します。

リバースプロキシの後ろでは `MINER_PUBLIC_URL` を設定してください。設定がないと、プロキシ経由で届いた最初のリクエストがログに警告を書き込みます。ログインの試行がプロキシのアドレス単位で数えられ、1 人の訪問者のパスワード間違いで全員が締め出されてしまうからです。ライブ接続は 30 秒ごとに ping を送るので、何も起きていないときにプロキシが接続を閉じることはありません。Twitch やネットワークが失敗したとき、サーバーは `424` を返し、`502` や `504` は返しません。Cloudflare の後ろでも、Cloudflare のページではなく本当のエラーが表示されます。

#### 信頼できるプロキシからのサインイン（forward auth / SSO）

_v1.16.0 以降で利用できます。_

複数のセルフホストアプリ(Authelia、Authentik、oauth2-proxy…)の前に一つのサインインを
置く構成では、`MINER_AUTH_HEADER` によってダッシュボード独自のパスワードを省略できます。
プロキシ側のサインインだけで十分です。`MINER_AUTH_USERS` にも許可する値を設定してくださ
い。設定しないと、どの SSO ユーザーも管理者としてサインインできてしまいます。下記の
ルーターはすべてのリクエストを `forwardAuth` 経由で送るため、ダッシュボードを開くブラ
ウザは常に先に動作する SSO を必要とします。さらに二つのルーターが `MINER_PASSWORD` の
ためにこれを回避し、`forwardAuth` を外す代わりに自分でヘッダーを空にします——どちらの
ルールをその範囲より広げても、クライアントが偽造したヘッダーがそこを通ってしまいます。
一つは `/api/auth` への `POST` と `DELETE`——パスワードによるサインインとサインアウト
——にのみ反応し、通常どおりセッションクッキーを使いたいスクリプト向けです。もう一つは
`Authorization: Bearer` ヘッダーを持つあらゆるリクエストに、どのパスでも一致します——
そのため `MINER_PASSWORD` をこの方法で送るスクリプトは、`/api/snapshot` などすべてに
も到達できます(下記の「スクリプト」を参照)。

プロキシはリクエストの元の `Host` をマイナーへの経路上で変更せずに保つ必要があります。
さもないと `MINER_PUBLIC_URL` が決して一致せず、ヘッダーは黙って無視され、最初にそれが
起きたときにログへ警告が書き込まれます。nginx には `proxy_set_header Host $host;` が、
Apache には `ProxyPreserveHost On` が必要です。Traefik と Caddy は既定でこれを変更しない
ため、どちらも追加の設定は不要です。

これらの製品はいずれも、クライアント自身が送ったヘッダーを取り除きません。プロキシから
マイナーへの各ルートには、それを上書きする独自のルールが必要です（Traefik の
`forwardAuth` は `authResponseHeaders` に列挙したヘッダーしか削除せず、それ以外の
クライアントヘッダーはそのまま転送します）。プロキシとマイナーだけを専用のネットワーク上
で動かし、プロキシには静的アドレスを与え、マイナーのポートは決して公開しないでください。
それ以外の何か——別のコンテナ、ホスト上のプロセス——がそこに到達できれば、自分でヘッダー
を設定できてしまいます。

Traefik の後ろの Authelia が、`miner-net` 上に二つだけで、サインイン済みのユーザーを
`Remote-User` で転送する例：

```yaml
networks:
  edge: {}          # Traefik と Authelia がここで通信する
  miner-net:        # Traefik とマイナーだけがこちらにいる
    ipam:
      config:
        - subnet: 10.10.0.0/29

services:
  traefik:
    # 普段の Traefik 設定：エントリーポイント、他のネットワーク、他のアプリ
    networks:
      edge: {}
      miner-net:
        ipv4_address: 10.10.0.2

  authelia:
    # 普段の Authelia 設定
    networks:
      edge: {}
    labels:
      traefik.http.middlewares.authelia.forwardAuth.address: "http://authelia:9091/api/authz/forward-auth"
      traefik.http.middlewares.authelia.forwardAuth.trustForwardHeader: "true"
      traefik.http.middlewares.authelia.forwardAuth.authResponseHeaders: "Remote-User"
      # 下記のスクリプト向けルーター用：認証をスキップする代わりに Remote-User を
      # 空にするので、クライアントが偽造したヘッダーはこのルートでも効かない
      traefik.http.middlewares.blank-remote-user.headers.customrequestheaders.Remote-User: ""

  miner:
    image: ghcr.io/sunkwibot/twitch-miner:latest
    networks:
      miner-net:
        ipv4_address: 10.10.0.3   # これも静的：ランダムに選んだアドレスは衝突しうる
    # "ports" なし：このネットワークは 10.10.0.2 から Traefik にしか届かない
    environment:
      MINER_PASSWORD: "change-me"
      MINER_PUBLIC_URL: "https://miner.example.com"
      MINER_PROXY_NETWORKS: "10.10.0.2"
      MINER_AUTH_HEADER: "Remote-User"
      MINER_AUTH_USERS: "alice,bob"
    volumes:
      - miner-data:/data
    labels:
      traefik.http.routers.miner.rule: "Host(`miner.example.com`)"
      traefik.http.routers.miner.middlewares: "authelia@docker" # マイナーへの各ルーターで繰り返す
      # スクリプト向け、MINER_PASSWORD と共に：Authelia を迂回するが、ヘッダーの空化は迂回しない
      traefik.http.routers.miner-api.rule: "Host(`miner.example.com`) && Path(`/api/auth`) && (Method(`POST`) || Method(`DELETE`))"
      traefik.http.routers.miner-api.middlewares: "blank-remote-user@docker"
      # MINER_PASSWORD をベアラートークンとして持つあらゆるリクエスト：/api/auth だけで
      # なくどのパスでも Authelia を迂回するので、スクリプトの GET /api/snapshot も
      # 動作する——ヘッダーの空化は依然として迂回しない
      traefik.http.routers.miner-scripts.rule: "Host(`miner.example.com`) && HeaderRegexp(`Authorization`, `^Bearer `)"
      traefik.http.routers.miner-scripts.middlewares: "blank-remote-user@docker"

volumes:
  miner-data:
```

#### スクリプト

スクリプトは SSO の独自セッションを決して持たないため、代わりにマイナー自身のパス
ワードを渡してください。`/api/auth` だけでなく、すべての呼び出しでベアラートークン
として送ることで、`/api/snapshot` のように `forwardAuth` が通常は遮断するルートにも
到達できます：

```bash
curl -H "Authorization: Bearer $MINER_PASSWORD" https://miner.example.com/api/snapshot
```

フォームによるサインインと同様にカウントされ、同じように制限されます：誤った
ベアラートークンを5回連続で送ると、そのアドレスは30秒間ロックアウトされます。ゼロ
から構築したプロキシ(下記の五つの例のいずれでもない場合)は、この迂回のために独自の
ルールが必要です——各例の `README.md` を参照してください。

#### 他のプロキシを堅牢化する

これらの製品はいずれも、クライアントが送ったヘッダーのコピーを自分では取り除きません。
SSO の応答からそれを設定するディレクティブの前に、下記の削除行を、スクリプト用のルート
を含むマイナーへのすべてのルートに追加してください。

- **Caddy**：`forward_auth` の直前に `request_header -Remote-User`。展開形
  (`request_header <名前> {rp.header.<名前>}`) はゲートウェイ自身のヘッダーを追加する
  だけで、クライアントのものを削除することはありません。
- **nginx**：`auth_request` の前に `proxy_set_header Remote-User "";`、および
  `proxy_set_header Host $host;`（`auth_request` 自体は `--with-http_auth_request_module`
  付きのビルドが必要です）。nginx は `underscores_in_headers on;` が設定されていない限り、
  名前にアンダースコアを含むヘッダーも破棄します。これが `MINER_AUTH_HEADER` がそうした
  名前を拒否する理由です。
- **Apache**：本物を追加する `RequestHeader set` の前に `RequestHeader unset Remote-User`、
  そして上記と同じ `Host` の要件のために `ProxyPreserveHost On`。
- **HAProxy**：認証応答から設定するルールの前に `http-request del-header Remote-User`。
- **Cloudflare Tunnel**：`httpHostHeader` を未設定のままにします（既定でクライアントが
  要求した公開 `Host` をすでに転送します）。これはトンネルであり、ヘッダーを掃除する
  プロキシではないため、`MINER_AUTH_HEADER` のためには単独で信頼するのではなく、上記の
  プロキシのいずれかと組み合わせてください。
- **Tailscale Serve**：`Tailscale-User-Login`。`tailscaled` は自分の値を設定する前に、
  クライアントが送ったコピーをすでに削除しているため、自分で掃除する必要はありません。
  重要なのは、直接の接続ではなく `tailscale serve` だけがマイナーに到達できることです
  ——`127.0.0.1` にバインドし、Serve だけに仲介させてください。

どのプロキシを選んでも、信頼する前に一度テストしてください。SSO からサインアウトした
状態で、マイナー自身のアドレスに直接（プロキシを迂回して、実行しているマシンや
コンテナーから）手で設定したヘッダー付きで `curl` を実行します。例えば
`curl -H "Remote-User: mallory" http://127.0.0.1:8080/api/snapshot`。これは `401` を
返さなければならず、スナップショットを返してはいけません。

5 つのよくある構成について、テスト済みでそのままコピーして使える Compose の例：

| プロキシ | 例 | 何がわかるか |
|---|---|---|
| Traefik + Authelia | [`docs/reverse-proxy/traefik-authelia/`](docs/reverse-proxy/traefik-authelia/) | 完全なシングルサインオン構成：実際の Authelia、ファイルバックエンド、Traefik 経由の forward-auth。 |
| Caddy | [`docs/reverse-proxy/caddy/`](docs/reverse-proxy/caddy/) | `forward_auth` + `copy_headers`、5 つの中で最も短い設定。 |
| nginx | [`docs/reverse-proxy/nginx/`](docs/reverse-proxy/nginx/) | `auth_request` と、うっかり省略しがちな上書き行——それを省くとどうなるか。 |
| Apache httpd | [`docs/reverse-proxy/apache/`](docs/reverse-proxy/apache/) | 組み込みの forward-auth がないため、代わりに Apache とマイナーの間に小さな SSO 対応プロキシを配置する。 |
| HAProxy | [`docs/reverse-proxy/haproxy/`](docs/reverse-proxy/haproxy/) | Apache と同じパターンで、`http-request del-header` によりクライアント自身のコピーを除去する。 |

### <a name="systemd"></a>Docker を使わない場合（systemd）

Docker を使わない Linux サーバーでは、リリースにはダッシュボードを内蔵した単一ファイルのサーバーも含まれています：`twitch-miner-server_<バージョン>_linux_x64` または `twitch-miner-server_<バージョン>_linux_arm64`。これは Docker イメージが実行しているのと同じプログラムで、静的リンクされていますが、HTTPS のために読み込むシステムの CA 証明書は別で、Docker イメージも同じ理由でそれらをコピーしています。使う変数も同じです。

```bash
# ARM64: twitch-miner-server_<バージョン>_linux_arm64
sudo install -m 755 twitch-miner-server_<バージョン>_linux_x64 /usr/local/bin/twitch-miner
sudo install -m 600 /dev/null /etc/twitch-miner.env
```

root だけが読める `/etc/twitch-miner.env` に、12 文字以上の自分のパスワードを書き込みます：

```ini
MINER_PASSWORD=change-me
```

続いて、`/etc/systemd/system/twitch-miner.service` にサービスを用意します：

```ini
[Unit]
Description=Twitch Miner
Wants=network-online.target
After=network-online.target

[Service]
ExecStart=/usr/local/bin/twitch-miner
EnvironmentFile=/etc/twitch-miner.env
Environment=DATA_DIR=/var/lib/twitch-miner
DynamicUser=yes
StateDirectory=twitch-miner
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now twitch-miner
```

systemd がデータ用に `/var/lib/twitch-miner` を作成し、root としてではなく専用のユーザーでサーバーを実行します。`http://<サーバーのアドレス>:8080` を開いてください。ログは `journalctl -u twitch-miner` で確認できます。

このファイルは自動更新されません。ダッシュボードに新しいバージョンが表示されると、このサーバー用のコマンドも表示されます。そのバージョンのファイルをダウンロードし、古いものと入れ替えて再起動します：

```bash
# ARM64: twitch-miner-server_linux_arm64; <バージョン>: ダッシュボードに表示されたもの
curl -LO https://github.com/SunkwiBOT/twitch-miner/releases/download/v<バージョン>/twitch-miner-server_linux_x64
sudo install -m 755 twitch-miner-server_linux_x64 /usr/local/bin/twitch-miner
sudo systemctl restart twitch-miner
```

## <a name="how-it-works"></a>仕組み

各アカウントは 20 秒ごとに 2 つのチャンネルを選びます。まずキューの先頭にあるキャンペーンに最適なライブチャンネル、次にポイントリストの配信者です。ライブ中のチャンネルがないキャンペーンは、ライブ中のチャンネルがある次のキャンペーンのためにスキップされます（キューでは「ライブ中のチャンネルなし」と表示）。ライブ中のチャンネルは 90 秒ごとに再確認され、配信者の誰かがライブを始めると、アカウントはすぐにそのキャンペーンへ戻ります。

Twitch がカウントするのは、1 アカウントにつき同時に**Drops キャンペーン 1 つ**と**ポイント用のチャンネル 2 つ**までです。2026 年 10 月以降、ドロップを受け取れるのは、パブリッシャーアカウントを連携している場合だけです。未連携のキャンペーンでも進捗は貯まり、ダッシュボードに連携用のリンクが表示されます。

Twitch は Drops のセッションも 1 アカウントにつき 1 つしか持たず、最後に動画を読み込んだ配信がそれを取ります。そのため動画を読み込むのは Drops 用チャンネルだけで、ポイント用チャンネルには Twitch の「1 分視聴」シグナルだけを送ります。キャンペーンをマイニング中は、アカウントがまだ獲得できる別のキャンペーンやクエスト（保留中や除外したものも含む）のカテゴリーを配信しているポイント用チャンネルもスキップしてリストの次の配信者に移り、ポイントページでは一時停止と表示します。ほかにライブ中の配信者がいなければ、Drops の視聴時間を失うよりも、ポイント用チャンネルを視聴しません。**ほかの Drops がある配信をスキップ**設定は初期設定でオンです。オフにすると、これらのチャンネルもポイントのために視聴します。

Twitch 側の進捗が、キューの先頭にあるキャンペーンで実際に30分視聴しても動かない場合、そのキャンペーンはカウントされていません：アカウントはそれを保留にし、次の順位のキャンペーンがその枠を引き継ぎ、6時間後（キャンペーンが24時間以内に終了する場合は1時間後、終了時刻を過ぎることはありません）に自動的に再試行されます — その前に進捗が現れればもっと早く再試行されますが、再試行されたキャンペーンは現在マイニング中のキャンペーンの後ろで待つこともあります。何らかの進捗があれば待機時間はリセットされ、これはすべての種類のキャンペーン（Drops、バッジ、クエスト）に当てはまります。Twitch が代わりに同じカテゴリーの別のキャンペーンをカウントし、それが完了または受け取られた場合は、待機時間をすべて待つのではなく、保留はすぐに解除されます。アプリやサーバーを再起動すると、保留になっていたキャンペーンはすべて忘れられます：行き詰まっていたキャンペーンは単純に新しい30分からやり直されます。

キャンペーン一覧は [Drops Alerts](https://dropsalerts.com) プロジェクトから取得します（5 分ごとに更新）。Twitch が TV クライアントには一覧を見せないためです。

## <a name="faq"></a>よくある質問

### リスクと Twitch

**アカウントが BAN される可能性はありますか？**\
絶対にないとは誰にも言えません。このプロジェクトは Twitch とは無関係で、アカウントの自動化は Twitch の規約やキャンペーンのルールに違反する可能性があります。マイナーが視聴するのは 1 アカウントにつき最大 2 チャンネル（Twitch の上限）で、動画は一切ダウンロードしません。使うかどうかはご自身で判断してください。

**動画は本当に視聴されているのですか？**\
いいえ、動画はダウンロードしません。Drops では、マイナーが 15 秒ごとに配信のプレイリストを最低画質で読み込み、新しいセグメントごとにヘッダーだけをリクエストします。ポイントでは、Twitch の「1 分視聴」シグナルを毎分送ります。プレイリストを読み込むのは Drops 用チャンネルだけで、そのチャンネルにリクエストしたセグメント数が表示されます。

**なぜ最大 2 チャンネルなのですか？**\
Twitch の上限だからです。Twitch がカウントするのは、1 アカウントにつき同時に視聴している 2 チャンネルまでで、Drops キャンペーンは一度に 1 つだけです。**Drops とポイント**モードでは、1 チャンネルがキャンペーン用、もう 1 チャンネルが自分の配信者用になります。**アカウント設定**の「1 チャンネル」にすると、より控えめに動きます。

### Drops

そのアカウントの **Drops** ページを開いてください。「マイニング順」では、待機中の各キャンペーンに理由が表示されます：「ライブ中のチャンネルなし」または「待機中（一度に 1 キャンペーン）」。「Twitchがカウントしません — …に再試行」は、実際に30分視聴してもTwitch側で進捗がなかったことを意味します：そのキャンペーンは保留にされ、表示されている時間内に自動的に再試行されます。その前に進捗が現れればもっと早く再試行されます。この一覧にないキャンペーンは対象から外れています。原因は「マイニングする内容と順番」、「対象のキャンペーン」の設定、**除外**タブのルール、期限内に終わらないこと、または残りの報酬がすべてサブスク必須であることのいずれかです。サブスクが必要な報酬は、キャンペーン期間中に、カテゴリーのチャンネルでご自身がサブスクするかサブスクをギフトするまで待ち（継続中のサブスク、Prime サブスク、更新はカウントされません）、毎日視聴が必要なバッジは翌日を待ち、キャンペーンが始まる前には何もマイニングされません。また、別のドロップに続くドロップは、前のドロップが終わるまで待ちます。**ポイントのみ**モードでは、マイナーはキャンペーンを選びません。キャンペーンの詳細で「優先してマイニング」を押すと先頭に移動し、無視したキャンペーンは**除外**タブの「再びマイニング」で戻せます。**キャンペーン** タブの **ブロック中** グループにも同じ理由が表示されます。

**パブリッシャーアカウントの連携は必要ですか？**\
受け取るには必要です。2026 年 10 月以降、Twitch ではパブリッシャーアカウントを連携していないとドロップを受け取れません。既定では、未連携のキャンペーンも進捗は貯まり、受け取りは連携するまで待ちます。「未連携」バッジでわかるようになっていて、キャンペーンの詳細にある「パブリッシャーアカウントを連携」で連携ページが開きます。連携済みのカテゴリーだけをマイニングするには、「パブリッシャーアカウント連携済みのカテゴリーのみ」を選んでください。

### インストールとデータ

**デスクトップアプリと Docker、どちらがいいですか？**\
デスクトップアプリは PC が起動している間マイニングし、トレイアイコン、任意のパスワード、ワンクリックのアップデートを備えています。Docker は常時稼働のマシン（VPS、NAS、Raspberry Pi）で昼夜を問わずマイニングし、ブラウザで開いて `MINER_PASSWORD` で保護します。インターフェースは同じです。

**データはどこにありますか？**\
データフォルダにあります。Linux では `~/.local/share/twitch-miner`、Windows では `%APPDATA%\twitch-miner`、macOS では `~/Library/Application Support/twitch-miner`、Docker では `/data` ボリュームです。デスクトップでは、**設定 › デスクトップ**からワンクリックで開けます。中には `miner.db`（アカウント、設定、履歴）、`master.key`（アプリのパスワードを設定していない場合のセッション鍵）、ログがあります。

**アップデートの方法は？**\
デスクトップアプリは起動時に新しいバージョンを確認し、その後は 1 時間ごとに確認します（**設定 › 情報**で変更でき、見つかると通知してくれます）。「アップデート」バッジを押し、次に「インストールして再起動」を押します。Docker では、ダッシュボードが知らせてくれるので、`docker compose pull` を実行してから `docker compose up -d` を実行します。Docker を使わない場合も同じようにダッシュボードが知らせてくれます。ファイルの入れ替えとサービスの再起動は[Docker を使わない場合](#systemd)を参照してください。アプリには、今のバージョン以降のすべてのバージョンの変更点が新しい順に表示されます。各バージョンのノートは GitHub のリリースページでも確認できます。

**アプリのパスワードを忘れました。**\
パスワードは復元できません。Twitch のセッションを暗号化しているのがこのパスワードだからです。アプリを終了してデータフォルダを削除し、アカウントを追加し直してください。各アカウントの設定もやり直しになります。Docker では、ダッシュボードのパスワードを `MINER_PASSWORD` で変更してから `docker compose up -d` を実行します。

### ポイントと予想

**1 時間に何ポイント貯まりますか？**\
Twitch とチャンネルによって異なります。マイナーが獲得するのは、Twitch が視聴者に与えるものと同じです：視聴時間のポイント、ボーナスチェスト（約 15 分ごとに 1 つ）、視聴ストリークのボーナス。サブスクをしていると、ティアに応じてポイントが ×1.2〜×2 になり、既定でオンの「サブスク中のチャンネルを優先」により、それらのチャンネルがリストのほかのチャンネルより先に視聴されます。獲得したポイントは「ホーム」に、1 回ごとの獲得は「履歴」に表示されます。

**ベットにリスクはありますか？**\
はい、ポイントを失うことがあります。予想は既定でオフで、配信者ごとに設定します。戦略、賭けるタイミング、賭け額（既定は残高の 5%、最大 50,000 ポイント）、最低残高を設定でき、必要なら「オッズ 1.5 以上」のような条件も付けられます。賭け額は小さくしておきましょう。10 ポイント未満の賭けは行いません。

**配信者が視聴されない。**\
視聴されるのは、オンになっていてライブ中の配信者だけで、しかも空いているチャンネルがある場合に限られます。**Drops とポイント**モードでは 2 つのうち 1 つが現在のキャンペーン用です。**Drops のみ**モードでは配信者は視聴されず、一時停止中のアカウントは何も視聴しません。チャンネルの枠は次の順で割り当てられ、視聴中の各チャンネルにバッジで表示されます：「ストリークが危険」「ストリークボーナス」「サブスク中」、そして「リスト順」。その配信者をリストの上のほうに移すか、「視聴ストリークを優先」と「サブスク中のチャンネルを優先」をオフにしてください。

## <a name="related-projects"></a>関連プロジェクト

同じ作者によるほかのプロジェクト：

- [**Drops Alerts**](https://dropsalerts.com)：開催中のすべての Twitch Drops と報酬キャンペーンをまとめた無料の公開 API で、毎分更新されます。このアプリのキャンペーンカタログは、ここから読み込んでいます。
- [**Twitch Alerts 🔔**](https://twitch.sunkwi.com)：Twitch の配信開始と Drops キャンペーンを、あなたのサーバーで告知する Discord ボットです。
- [**Kick Alerts 🔔**](https://kick.sunkwi.com)：Kick の配信開始と Drops キャンペーンを、あなたのサーバーで告知する Discord ボットです。

## <a name="security"></a>セキュリティ

- トークンは AES-256-GCM で封印されます。鍵は、データベースの隣に置かれるランダムな `master.key`（既定、何もする必要はありません）か、アプリのパスワードから Argon2id で導出したもののどちらかです。
- データフォルダとログフォルダは非公開（`0700`）で、マイナーを実行しているユーザーしか開けません。
- HTTP ダッシュボードは、定数時間でのパスワード照合と、HttpOnly・SameSite=Strict の Cookie（HTTPS の背後では `Secure` 付き、`__Host-` プレフィックス付き）を使います。サーバーに保存されるのは各セッションの SHA-256 だけです。セッションは 30 日後またはログアウト時に終了します。リクエストボディを読む前にセッションを確認し、ボディは 256 KiB までに制限します。
- 同じ IP アドレスから 5 回続けてパスワードを間違えると（ログインフォームまたは bearer）、そのアドレスは 30 秒待たされます。サーバーはパスワードを確認せずに `429` と `Retry-After` を返します。また、パスワードを間違えるたびに、応答に 0.5 秒かかります。同じ接続元アドレス（共有プロキシを含む）から 1 分間に 30 回を超えてパスワードを間違えると、そのアドレスは 2 秒に 1 回しか試せなくなります。推測は遅くなり、誰も締め出されません。
- 自分のネットワークの外から使う場合は、`MINER_PUBLIC_URL` を設定して、ダッシュボードを HTTPS リバースプロキシの背後に置いてください（[Docker](#docker) を参照）。
- マイナーが通信するのは、`twitch.tv`、`ttvnw.net`、`jtvnw.net`、`twitchcdn.net`、`dropsalerts.com` と、設定した通知先だけです。アプリ（デスクトップ版と Docker 版）は `github.com` と `api.github.com` で新しいバージョンとそのノートを確認し、デスクトップアプリはプロジェクトの GitHub releases からダウンロードします。新しいバージョンには署名があり、表示されたバージョンだけがインストールされます。

## <a name="build"></a>ソースからビルド

**前提条件：** Rust、Node.js、およびお使いのシステム向けの [Tauri の前提条件](https://v2.tauri.app/start/prerequisites/)。

```bash
npm ci
npm run build          # ダッシュボード
cargo build --release -p miner-server   # サーバー：target/release/twitch-miner
npm run bundle:linux   # デスクトップ用バンドル（Tauri の Linux 依存パッケージが必要）
```

コードチェック：

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
npm run verify         # prettier、oxlint（型情報を利用）、svelte-check、inlang の i18n チェック
```

インターフェースの TypeScript 型は、[ts-rs](https://github.com/Aleph-Alpha/ts-rs) によって Rust の型から `ui/src/lib/bindings` に生成されます。インターフェースが参照する型を変更したら、`npm run bindings` を実行してください。

## <a name="license"></a>ライセンス

[MIT](../../LICENSE)。[DevilXD の TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner)、[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)、およびそれらのフォークに着想を得ています。

<img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner" width="1" height="1" alt="">
