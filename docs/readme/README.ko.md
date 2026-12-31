<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="Twitch Miner 로고">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">데모 체험하기</a></h3>

<p align="center">
  <strong>브라우저도, 열어 둔 Twitch 탭도 없이 원하는 만큼 많은 계정으로 Twitch 드롭스, 배지, 채널 포인트를 파밍해요.</strong><br>
  Linux, Windows, macOS용 데스크톱 앱이에요. 같은 웹 대시보드를 Docker, NAS, Raspberry Pi, Home Assistant에서 쓸 수도 있어요. 서버에서는 <strong>RAM 약 50 MB부터</strong> 써요.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="최신 릴리스"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="다운로드 수"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="플랫폼: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="amd64 및 arm64용 Docker 이미지"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant 앱"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="AGPL-3.0 라이선스"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="조회수">
</p>

<p align="center">
  <a href="#download"><strong>다운로드</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">데모 체험하기</a> •
  <a href="../wiki/README.md">문서</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">버그 신고</a>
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
  <strong>한국어</strong> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.vi.md">Tiếng&nbsp;Việt</a> ·
  <a href="README.id.md">Bahasa&nbsp;Indonesia</a>
</sub></p>

<p align="center">
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Twitch Miner 소개 영상"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**어느 것이 필요한가요?**

| 앱 | 통합 구성요소 |
|---|---|
| Home Assistant가 실행되는 기기에서 Twitch Miner 프로그램을 실행해요. Home Assistant OS가 필요해요. | Twitch Miner 프로그램이 앱, Docker, NAS, 다른 컴퓨터 중 어디에서 실행되든 Home Assistant에서 보여 주고 제어해요. |
| [![앱 Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![통합 구성요소 Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

함께 쓸 수 있어요. 앱은 Twitch Miner 프로그램을 실행하고, 통합 구성요소는 그 계정을 대시보드와 자동화로 가져와요.

## 기능

<table>
<tr><th>기능</th><th width="346">실제 모습</th></tr>
<tr>
<td><strong>앱 하나에 여러 계정</strong><br>계정마다 스위치로 켜 둔 것만 파밍해요: 드롭스, 배지, 채널 포인트. 계정의 개요에서 지금 시청 중인 것, 다음에 볼 것, 그 이유를 보여 줘요. 홈에서 각 계정이 파밍 중인 캠페인과 그 기간, 진행 막대를 보여줘요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="홈 페이지에서 계정 세 개가 동시에 파밍하는 모습"></a></td>
</tr>
<tr>
<td><strong>파밍할 대상과 순서</strong><br>계정마다 파밍 목록이 있어요: 우선 카테고리, 보유한 Steam 게임, 구독 필요, 배지와 퀘스트, 게임 내 아이템, 이모티콘, 연동된 카테고리와 연동 안 된 카테고리. 행을 끌어다 놓거나, 하나를 끄거나, 고정한 캠페인만 남길 수 있어요. 연동 안 된 카테고리는 우선 카테고리로만 제한할 수 있어요. 캠페인 막대는 보상마다 구간이 나뉘어 있어요. 구간을 가리키면 분과 상태가 보여요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="파밍 순서: 캠페인을 옮기고, 카테고리를 추가한 뒤, 한 캠페인을 먼저 파밍하는 모습"></a></td>
</tr>
<tr>
<td><strong>내 Steam 게임 우선</strong><br>ttv-alerts.com에서 Steam 계정을 연결하거나 내 Steam Web API 키를 입력하세요. 보유한 게임의 캠페인이 파밍 목록에 전용 행으로 들어가고, 그중 하나를 제때 끝낼 수 없게 되면 알려 줘요. 연결된 Steam 계정이 하나뿐이면 자동으로 선택돼요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="Steam 계정과 보유한 게임, 그다음 ‘보유한 Steam 게임’ 행"></a></td>
</tr>
<tr>
<td><strong>모든 캠페인과 배지</strong><br>진행 중인 모든 드롭스 캠페인과 모든 글로벌 채팅 배지를 달력이나 카드로 보여 주고, 검색, 필터, 캠페인마다 상세 정보가 있어요. 모든 캠페인에 시작일과 종료일, 남은 시간이 표시되고, 보상에는 필요한 구독 수가 표시돼요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="달력 형태의 드롭스와 배지 페이지, 카드, 그다음 캠페인 상세 정보"></a></td>
</tr>
<tr>
<td><strong>배지와 퀘스트(베타)</strong><br>배지 드롭스, Twitch 퀘스트, 진화, Recap 배지를 내가 정한 순서로 파밍해요. 계정마다 배지 컬렉션이 있어요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="모든 배지, 한 계정의 배지 컬렉션, 그다음 그 계정의 파밍 목록"></a></td>
</tr>
<tr>
<td><strong>크리에이터 배지(베타)</strong><br>이벤트 기간에 채널을 시청하면 주는 배지예요. 켜면 내 목록의 채널과 팔로우하는 채널에서 파밍해요. 각 배지는 Twitch 전체가 아니라 해당 크리에이터의 채널에서만 보이고 사용할 수 있어요. 채널의 구독자 배지와 비트 배지도 내 진행 상황과 함께 보여 줘요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="계정 채널들의 크리에이터 배지, 이어서 한 채널의 다른 배지"></a></td>
</tr>
<tr>
<td><strong>인벤토리와 받기</strong><br>받을 수 있는 보상, 퍼블리셔 계정 연동 대기 중인 보상, 받은 보상: ‘모두 받기’ 또는 자동으로 받기.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="Twitch 인벤토리와 ‘모두 받기’"></a></td>
</tr>
<tr>
<td><strong>항목별로 나눠 정하는 제외</strong><br>캠페인, 드롭스, 배지를 무시하거나 카테고리나 단어를 제외해요. 드롭스, 배지, 채널 포인트별로 따로 정하고, 빠진 캠페인은 그 이유를 알려 줘요. 채널을 모든 곳에서 제외할 수 있어요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="카테고리와 단어를 제외하고, 그다음 한쪽을 끄는 모습"></a></td>
</tr>
<tr>
<td><strong>내 채널</strong><br>Twitch 검색으로 추가하고, 여러 개를 한 번에 편집하고, 목록, 다른 계정의 목록, 팔로우한 채널을 가져와요. 시청 순서와 채널별 목표도 있어요. "변경"으로 시청 중인 채널을 잠시 또는 계속 떠날 수 있어요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="Twitch 검색으로 채널을 추가하는 모습"></a></td>
</tr>
<tr>
<td><strong>채널 포인트</strong><br>보너스 상자, 레이드, 추억의 순간, 연속 시청, 채팅 접속. 드롭스를 파밍하는 동안 방송 3개를 동시에 시청해요. 방송을 놓친 뒤에도 연속 시청을 지켜요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="목록의 채널을 드롭스와 그 채널의 채널 포인트를 위해 시청하는 모습"></a></td>
</tr>
<tr>
<td><strong>예측</strong><br>전략이나 내 베팅표로, 정해진 시간이나 조건이 충족되는 즉시, 또는 지정한 제목의 결과에 베팅해요. 내 베팅이 배당률에 미치는 영향을 계산에 넣고, 손실 한도에 이르면 그 채널의 베팅을 멈춰요. 가상 전략은 채널 포인트를 쓰지 않고 다른 설정을 시험해 보고, 상세 기록은 모든 예측을 보관해요. 기본값은 꺼짐이에요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="베팅 전략, 베팅표로 만든 새 전략, 이어서 베팅 기록"></a></td>
</tr>
<tr>
<td><strong>채널 포인트 스팸</strong><br>채널의 사용자 지정 보상을 최대 25번 연속으로 교환하고, 연속 교환마다 일지에 남아요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="보상을 10번 교환하자 채널의 채팅에 올라오는 모습"></a></td>
</tr>
<tr>
<td><strong>다른 계정에 적용</strong><br>한 계정에서 바꾼 내용을 체크한 계정에 그대로 다시 적용하고, 다른 것은 건드리지 않아요. 다른 계정의 설정을 한 번에 복사하거나, 고른 계정과 설정을 파일로 내보낼 수 있어요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="설정을 바꾼 뒤 다른 두 계정에 적용하는 모습"></a></td>
</tr>
<tr>
<td><strong>일지</strong><br>모든 이벤트와 모든 요청, 원하면 모든 예측까지 계정, 레벨, 유형별로 필터링하고, CSV나 JSON으로 내보내요. 오류 메시지는 무슨 일인지 알려 주고 자세한 내용으로 안내해요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="일지의 기술 로그를 필터링한 뒤 복사하는 모습"></a></td>
</tr>
<tr>
<td><strong>통계</strong><br>7일, 30일, 90일 동안의 채널 포인트, 드롭스, 시청 시간, 예측과 채널마다 포인트 곡선.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="30일 동안의 통계, 그다음 채널의 포인트 곡선"></a></td>
</tr>
<tr>
<td><strong>ttv-alerts.com에서 보는 내 통계</strong><br>선택 사항: 시청 시간, 획득한 포인트, 받은 드롭스를 시간별로 원격으로 볼 수 있고, 휴대폰, PC, 확장 프로그램에서 Twitch Miner의 실시간 상태를 볼 수 있어요. Twitch Miner는 각 계정이 하는 일(상태, 시청 중인 채널, 캠페인 진행 상황, 문제)을 15분마다, 계정이 일시정지되거나 문제가 생기면 더 일찍 보내요. 그곳에서는 ‘Twitch Alerts에 표시되는 이름’에서 정한 이름으로 표시되며, 컴퓨터 이름은 절대 쓰지 않아요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="앱 설정의 ttv-alerts.com 계정, 그다음 계정의 ‘Twitch Alerts와 동기화’"></a></td>
</tr>
<tr>
<td><strong>알림</strong><br>Discord, Telegram, ntfy, 웹훅: 전체, 간단 또는 직접 작성한 메시지를 실시간 미리보기와 Discord 역할이나 멤버 멘션과 함께, 계정별로, 알림만의 언어로 보내요. 오늘의 요약이 이미지나 텍스트로 와요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="메시지 형식: 일반, 간결 또는 사용자 지정"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>Home Assistant 사이드바에 대시보드를 담은 앱, 그리고 계정마다 센서, 이벤트, 동작을 제공하는 통합 구성요소. 통합을 설정하면 사이드바에 Twitch Miner 고유 아이콘이 표시돼요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Home Assistant 사이드바의 Twitch Miner"></a></td>
</tr>
<tr>
<td><strong>로컬 API와 원격 접속</strong><br>자체 권한을 가진 토큰, 서명된 웹훅, 실시간 이벤트 스트림. Cloudflare Quick Tunnel 또는 Tailscale을 통해 휴대폰으로 대시보드를 열어요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="Cloudflare Quick Tunnel로 연 원격 접속과 그 주소, QR 코드"></a></td>
</tr>
<tr>
<td><strong>데스크톱이든 서버든</strong><br>Linux, Windows, macOS, 또는 Docker, NAS, Raspberry Pi, systemd: 같은 대시보드에 계정 5개에 메모리 약 80 MB. 계정이 파밍하는 동안 컴퓨터가 잠들지 않아요. 서버에서는 브라우저에서 비밀번호를 정해요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="업데이트를 알려 주는 데스크톱 앱과 Docker 대시보드"></a></td>
</tr>
<tr>
<td><strong>기본부터 안전하게</strong><br>Twitch 비밀번호 불필요, 디스크에 암호화된 세션, 선택형 앱 비밀번호, 내가 원할 때 설치하는 서명된 업데이트.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="앱 비밀번호를 설정하고 앱을 잠근 뒤 잠금 해제하는 모습"></a></td>
</tr>
<tr>
<td><strong>29개 언어</strong><br>라이트·다크 테마, 트레이 아이콘, 데스크톱 알림. 모든 페이지가 내가 두고 간 상태를 기억해요. 데스크톱 앱에서 인터페이스 크기를 80~150 %로 바꿀 수 있어요.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="언어, 라이트·다크 테마, 데스크톱 알림, 시스템 시작 시 실행"></a></td>
</tr>
</table>

> [!NOTE]
> **앱 설정 › Twitch Alerts › Twitch Alerts 계정**에서 [ttv-alerts.com](https://ttv-alerts.com) 계정에
> 로그인하는 것은 선택 사항이에요. 로그인하면 드롭스 카탈로그가 2분마다 갱신되고 ttv-alerts.com에서
> 내 통계를 볼 수 있어요. 앱이 무엇을 언제 보내는지는
> [보안 및 개인정보](../wiki/security-and-privacy.md)를 참고하세요.

## <a name="download"></a>다운로드

| Windows | macOS | Linux | 서버 |
|---|---|---|---|
| [설치 프로그램](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [포터블](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [설치 프로그램](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [포터블](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [디스크 이미지](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 이상, Intel 및 Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux 서버](../wiki/linux-server.md)<br><sub>amd64 및 arm64</sub> |

<details>
<summary><strong>macOS</strong>: 처음 실행할 때</summary>

macOS 빌드는 공증을 받지 않았어요. 처음에는 앱을 연 다음
**시스템 설정 › 개인정보 보호 및 보안**으로 가서 **그래도 열기**를 클릭하세요. 터미널 명령어,
데이터 폴더, 제거 방법은 [설치](../wiki/install.md)를 참고하세요.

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

`docker compose up -d`를 실행한 다음 바로 <http://localhost:8080>을 여세요. 처음 여는 사람이 비밀번호를 정해요.
모든 변수, 리버스 프록시 뒤의 HTTPS, 싱글 사인온, NAS 가이드는
[Docker](../wiki/docker.md)를 참고하세요.

</details>

## 문서

| | |
|---|---|
| **시작하기** | [설치](../wiki/install.md) · [계정 추가](../wiki/add-an-account.md) · [휴대폰에서 열기](../wiki/phone.md) · [업데이트](../wiki/update.md) |
| **파밍** | [드롭스와 배지](../wiki/drops-and-badges.md) · [채널 포인트](../wiki/channel-points.md) · [일지와 통계](../wiki/journal-and-statistics.md) · [알림](../wiki/notifications.md) · [Twitch Alerts 계정](../wiki/twitch-alerts-account.md) |
| **서버에서 실행** | [Docker](../wiki/docker.md) · [리버스 프록시와 SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [Linux 서버](../wiki/linux-server.md) |
| **스크립트** | [로컬 API와 원격 접속](../wiki/local-api-and-remote-access.md) · [소스에서 빌드](../wiki/build-from-source.md) |
| **도움말** | [자주 묻는 질문](../wiki/faq.md) · [작동 방식](../wiki/how-it-works.md) · [보안 및 개인정보](../wiki/security-and-privacy.md) · [비교](../wiki/comparison.md) |

> [!WARNING]
> 이 프로젝트는 Twitch와 제휴 관계가 없어요. 계정을 자동화하면 Twitch
> 약관이나 캠페인 규칙을 위반할 수 있어요.

방송 시작과 드롭스 캠페인을 알려 주는 Discord 봇 [**Twitch Alerts 🔔**](https://ttv-alerts.com)와
[**Kick Alerts 🔔**](https://kick-alerts.com)를 만든 팀이 만들었어요. [AGPL-3.0](../../LICENSE). [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
및 그 포크에서 영감을 받았어요.
