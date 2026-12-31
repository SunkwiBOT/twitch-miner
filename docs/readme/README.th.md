<p align="center">
  <img src="../../ui/public/logo.svg" width="112" height="98" alt="โลโก้ Twitch Miner">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">ลองใช้เดโม</a></h3>

<p align="center">
  <strong>ฟาร์ม Twitch Drops ยศ และแต้มช่องได้กี่บัญชีก็ได้ตามต้องการ โดยไม่ต้องใช้เบราว์เซอร์และไม่ต้องเปิดแท็บ Twitch</strong><br>
  แอปเดสก์ท็อปสำหรับ Linux, Windows และ macOS หรือแดชบอร์ดเว็บแบบเดียวกันบน Docker, NAS, Raspberry Pi หรือ Home Assistant <strong>ใช้ RAM เริ่มต้นราว 50 MB</strong> บนเซิร์ฟเวอร์
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="รุ่นล่าสุด"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="ยอดดาวน์โหลด"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="แพลตฟอร์ม: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="อิมเมจ Docker สำหรับ amd64 และ arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="แอป Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="สัญญาอนุญาต AGPL-3.0"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="ยอดเข้าชม">
</p>

<p align="center">
  <a href="#download"><strong>ดาวน์โหลด</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">ลองใช้เดโม</a> •
  <a href="../wiki/README.md">เอกสารประกอบ</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">รายงานบั๊ก</a>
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
  <a href="README.ko.md">한국어</a> ·
  <strong>ไทย</strong> ·
  <a href="README.vi.md">Tiếng&nbsp;Việt</a> ·
  <a href="README.id.md">Bahasa&nbsp;Indonesia</a>
</sub></p>

<p align="center">
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="วิดีโอแนะนำ Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**ฉันต้องใช้อันไหน**

| แอป | การผสานรวม |
|---|---|
| เรียกใช้ Twitch Miner บนเครื่องที่ติดตั้ง Home Assistant ต้องใช้ Home Assistant OS | แสดงและควบคุม Twitch Miner ใน Home Assistant ไม่ว่าจะทำงานอยู่ที่ใด ทั้งในแอป, Docker, NAS หรือคอมพิวเตอร์เครื่องอื่น |
| [![แอป Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![การผสานรวม Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

ใช้ร่วมกันได้ แอปเรียกใช้ Twitch Miner ส่วนการผสานรวมนำบัญชีมาไว้ในแดชบอร์ดและระบบอัตโนมัติของคุณ

## ฟีเจอร์

<table>
<tr><th>ฟีเจอร์</th><th width="346">การใช้งานจริง</th></tr>
<tr>
<td><strong>หลายบัญชีในแอปเดียว</strong><br>แต่ละบัญชีฟาร์มตามสวิตช์ที่เปิดไว้: Drops ยศ แต้มช่อง หน้าภาพรวมของบัญชีแสดงว่ากำลังดูอะไรอยู่ อะไรจะตามมา และเพราะอะไร หน้าแรกแสดงแคมเปญที่แต่ละบัญชีกำลังฟาร์ม วันที่ของแคมเปญ และแถบความคืบหน้า</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" width="320" alt="สามบัญชีกำลังฟาร์มพร้อมกันในหน้าแรก"></a></td>
</tr>
<tr>
<td><strong>ฟาร์มอะไรบ้าง ตามลำดับ</strong><br>รายการฟาร์มของแต่ละบัญชี: หมวดหมู่ที่ให้ความสำคัญ เกม Steam ที่มี ต้องติดตามแบบสมัครสมาชิก ยศและเควสต์ ไอเทมในเกม อีโมต หมวดหมู่ที่เชื่อมแล้วและยังไม่เชื่อม ลากแถว ปิดแถวใดแถวหนึ่ง หรือเก็บไว้เฉพาะแคมเปญที่ปักหมุด จำกัดหมวดหมู่ที่ยังไม่เชื่อมให้เหลือเฉพาะหมวดหมู่ที่ให้ความสำคัญได้ แถบของแคมเปญแบ่งเป็นช่วงตามรางวัล ชี้ที่ช่วงใดก็จะเห็นนาทีและสถานะของรางวัลนั้น</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" width="320" alt="ลำดับการฟาร์ม: ย้ายแคมเปญ เพิ่มหมวดหมู่ แล้วแคมเปญที่ถูกฟาร์มก่อน"></a></td>
</tr>
<tr>
<td><strong>เกม Steam ของคุณมาก่อน</strong><br>เชื่อมบัญชี Steam ของคุณบน ttv-alerts.com หรือใส่ Steam Web API key ของคุณเอง: แคมเปญของเกมที่คุณมีจะได้แถวของตัวเองในรายการฟาร์ม และคุณจะได้รับแจ้งเมื่อแคมเปญใดไม่สามารถทำให้เสร็จได้ทันเวลา บัญชี Steam ที่เชื่อมไว้เพียงบัญชีเดียวจะถูกเลือกให้เอง</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" width="320" alt="บัญชี Steam และเกมที่มี แล้วแถว “เกม Steam ที่มี”"></a></td>
</tr>
<tr>
<td><strong>ทุกแคมเปญและทุกยศ</strong><br>แคมเปญ Drops ทุกแคมเปญที่กำลังดำเนินอยู่และยศแชทส่วนกลางทุกอัน แบบปฏิทินหรือแบบการ์ด พร้อมการค้นหา ตัวกรอง และรายละเอียดของแต่ละแคมเปญ ทุกแคมเปญแสดงวันเริ่มและวันสิ้นสุดพร้อมเวลาที่เหลือ ส่วนรางวัลจะบอกว่าต้องสมัครสมาชิกกี่ครั้ง</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" width="320" alt="หน้า Drops และยศแบบปฏิทิน แบบการ์ด แล้วรายละเอียดของแคมเปญ"></a></td>
</tr>
<tr>
<td><strong>ยศและเควสต์ (เบต้า)</strong><br>Drops ที่ให้ยศ เควสต์ของ Twitch วิวัฒนาการ และยศ Recap ฟาร์มตามลำดับของคุณ พร้อมคอลเลกชันยศของแต่ละบัญชี</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" width="320" alt="ยศทั้งหมด คอลเลกชันยศของบัญชีหนึ่ง แล้วรายการฟาร์มของบัญชีนั้น"></a></td>
</tr>
<tr>
<td><strong>ยศครีเอเตอร์ (เบต้า)</strong><br>ยศที่ช่องมอบให้เมื่อรับชมระหว่างกิจกรรม ฟาร์มในช่องที่อยู่ในรายการของคุณและช่องที่คุณติดตามทันทีที่คุณเปิดใช้ ยศแต่ละอันแสดงและใช้ได้เฉพาะในช่องของครีเอเตอร์เท่านั้น ไม่ใช่ทั้ง Twitch พร้อมแสดงยศสมาชิกและยศ Bits ของช่องพร้อมความคืบหน้าของคุณ</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" width="320" alt="ยศครีเอเตอร์จากช่องของบัญชีหนึ่ง ตามด้วยยศอื่นของช่องหนึ่ง"></a></td>
</tr>
<tr>
<td><strong>คลังและการเคลม</strong><br>รางวัลที่รอเคลม รอเชื่อมบัญชีผู้เผยแพร่ และเคลมแล้ว: “เคลมทั้งหมด” หรือเคลมอัตโนมัติ</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" width="320" alt="คลัง Twitch และ “เคลมทั้งหมด”"></a></td>
</tr>
<tr>
<td><strong>การยกเว้น แยกตามฝั่ง</strong><br>ละเว้นแคมเปญ Drop หรือยศ ยกเว้นหมวดหมู่หรือคำ แยกกันสำหรับ Drops ยศ หรือแต้มช่อง แคมเปญที่ถูกตัดออกจะบอกเหตุผล ตัดช่องออกจากทุกอย่างได้</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" width="320" alt="ยกเว้นหมวดหมู่และคำ แล้วปิดฝั่งหนึ่ง"></a></td>
</tr>
<tr>
<td><strong>ช่องของคุณ</strong><br>เพิ่มผ่านการค้นหาของ Twitch แก้ไขหลายช่องพร้อมกัน นำเข้ารายการ รายการของบัญชีอื่น หรือช่องที่ติดตาม พร้อมลำดับการรับชมและเป้าหมายของแต่ละช่อง "เปลี่ยน" ใช้ออกจากช่องที่กำลังดู ชั่วคราวหรือถาวร</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" width="320" alt="เพิ่มช่องผ่านการค้นหาของ Twitch"></a></td>
</tr>
<tr>
<td><strong>แต้มช่อง</strong><br>หีบโบนัส บุกช่อง ช่วงเวลา รับชมต่อเนื่อง การอยู่ในแชท ดู 3 สตรีมพร้อมกันระหว่างฟาร์ม Drop รักษาการรับชมต่อเนื่องไว้ได้หลังพลาดสตรีม</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" width="320" alt="ช่องจากรายการที่ถูกดูทั้งเพื่อ Drop และเพื่อแต้มช่อง"></a></td>
</tr>
<tr>
<td><strong>การทายผล</strong><br>เดิมพันด้วยกลยุทธ์หรือตารางเดิมพันของคุณเอง ในเวลาที่กำหนดหรือทันทีที่ครบเงื่อนไขของคุณ หรือเดิมพันผลลัพธ์ที่มีชื่อตามที่คุณเลือก โดยคำนวณผลของเดิมพันของคุณต่ออัตราต่อรองด้วย และขีดจำกัดการเสียแต้มจะหยุดการเดิมพันในช่องนั้น กลยุทธ์เสมือนลองการตั้งค่าอื่นโดยไม่ใช้แต้มช่องของคุณ และประวัติแบบละเอียดเก็บทุกการทายผลไว้ ปิดอยู่ตามค่าเริ่มต้น</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" width="320" alt="กลยุทธ์การเดิมพัน กลยุทธ์ใหม่จากตารางเดิมพัน ตามด้วยประวัติการเดิมพัน"></a></td>
</tr>
<tr>
<td><strong>สแปมแต้มช่อง</strong><br>แลกรางวัลที่กำหนดเองของช่องได้สูงสุด 25 ครั้งติดกัน แต่ละชุดบันทึกไว้ในบันทึกกิจกรรม</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" width="320" alt="แลกรางวัล 10 ครั้ง ซึ่งปรากฏในแชทของช่อง"></a></td>
</tr>
<tr>
<td><strong>นำไปใช้กับบัญชีอื่น</strong><br>การเปลี่ยนแปลงที่ทำในบัญชีหนึ่งจะถูกทำซ้ำในบัญชีที่คุณติ๊กไว้ โดยไม่แตะสิ่งอื่น คัดลอกการตั้งค่าของอีกบัญชีได้ในครั้งเดียว หรือส่งออกบัญชีและการตั้งค่าที่คุณเลือกเป็นไฟล์</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" width="320" alt="เปลี่ยนการตั้งค่า แล้วนำไปใช้กับอีกสองบัญชี"></a></td>
</tr>
<tr>
<td><strong>บันทึกกิจกรรม</strong><br>ทุกเหตุการณ์ ทุกคำขอ และทุกการทายผลหากคุณต้องการ กรองตามบัญชี ระดับ และประเภท ส่งออกเป็น CSV หรือ JSON ข้อความแสดงข้อผิดพลาดบอกว่าเกิดอะไรขึ้นและพาไปยังรายละเอียด</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" width="320" alt="ล็อกทางเทคนิคของบันทึกกิจกรรม ที่กรองแล้ว แล้วคัดลอก"></a></td>
</tr>
<tr>
<td><strong>สถิติ</strong><br>แต้มช่อง Drops เวลารับชม และการทายผลในช่วง 7, 30 หรือ 90 วัน และกราฟแต้มของแต่ละช่อง</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" width="320" alt="สถิติในช่วง 30 วัน แล้วกราฟแต้มของช่อง"></a></td>
</tr>
<tr>
<td><strong>สถิติของคุณบน ttv-alerts.com</strong><br>ไม่บังคับ: นาทีที่รับชม แต้มที่ได้รับ และ Drops ที่เคลมแล้ว รายชั่วโมง ดูจากระยะไกลได้ และสถานะสดของ Twitch Miner บนโทรศัพท์ พีซี และส่วนขยาย Twitch Miner ส่งสิ่งที่แต่ละบัญชีกำลังทำ (สถานะ สิ่งที่กำลังดู ความคืบหน้าของแคมเปญ และปัญหา) ทุก 15 นาที และส่งเร็วกว่านั้นเมื่อบัญชีหยุดชั่วคราวหรือมีปัญหา ที่นั่นจะแสดงด้วยชื่อที่ตั้งใน “ชื่อที่แสดงบน Twitch Alerts” ไม่ใช้ชื่อคอมพิวเตอร์</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="../media/en/site-stats.avif" width="320" alt="บัญชี ttv-alerts.com ในการตั้งค่าแอป แล้ว “ซิงค์กับ Twitch Alerts” ของบัญชีหนึ่ง"></a></td>
</tr>
<tr>
<td><strong>การแจ้งเตือน</strong><br>Discord, Telegram, ntfy และ webhook: ข้อความแบบปกติ แบบกะทัดรัด หรือข้อความของคุณเองพร้อมตัวอย่างแบบสดและการกล่าวถึงบทบาทหรือสมาชิก Discord แยกตามบัญชีและในภาษาของแต่ละช่องทาง สรุปประจำวันส่งมาเป็นรูปภาพหรือข้อความ</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" width="320" alt="รูปแบบข้อความ ปกติ กะทัดรัด หรือกำหนดเอง"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>แอปที่มีแดชบอร์ดในแถบด้านข้างของ Home Assistant และการผสานรวมพร้อมเซนเซอร์ เหตุการณ์ และแอ็กชันของแต่ละบัญชี เมื่อตั้งค่าการผสานรวมแล้ว แถบด้านข้างจะแสดงไอคอนของ Twitch Miner เอง</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="Twitch Miner ในแถบด้านข้างของ Home Assistant"></a></td>
</tr>
<tr>
<td><strong>API ภายในเครื่องและการเข้าถึงจากระยะไกล</strong><br>โทเค็นที่มีสิทธิ์ของตัวเอง เว็บฮุกที่มีลายเซ็น และสตรีมเหตุการณ์สด แดชบอร์ดบนโทรศัพท์ของคุณผ่าน Cloudflare Quick Tunnel หรือ Tailscale</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" width="320" alt="การเข้าถึงระยะไกลที่เปิดผ่าน Cloudflare Quick Tunnel พร้อมที่อยู่และคิวอาร์โค้ด"></a></td>
</tr>
<tr>
<td><strong>เดสก์ท็อปหรือเซิร์ฟเวอร์</strong><br>Linux, Windows และ macOS หรือ Docker, NAS, Raspberry Pi หรือ systemd: แดชบอร์ดเดียวกัน ใช้หน่วยความจำราว 80 MB เมื่อมี 5 บัญชี คอมพิวเตอร์ไม่เข้าสู่โหมดสลีปขณะที่บัญชีกำลังฟาร์ม บนเซิร์ฟเวอร์ คุณเลือกรหัสผ่านในเบราว์เซอร์</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" width="320" alt="แอปเดสก์ท็อปและแดชบอร์ด Docker ซึ่งต่างก็เสนออัปเดตของตัวเอง"></a></td>
</tr>
<tr>
<td><strong>ปลอดภัยโดยค่าเริ่มต้น</strong><br>ไม่ต้องใช้รหัสผ่าน Twitch เซสชันเข้ารหัสบนดิสก์ รหัสผ่านแอปแบบไม่บังคับ อัปเดตที่มีลายเซ็นติดตั้งเมื่อคุณสั่ง</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" width="320" alt="ตั้งรหัสผ่านแอป แอปถูกล็อก แล้วปลดล็อก"></a></td>
</tr>
<tr>
<td><strong>29 ภาษา</strong><br>ธีมสว่างและมืด ไอคอนในถาดระบบ การแจ้งเตือนบนเดสก์ท็อป ทุกหน้าจำสภาพที่คุณทิ้งไว้ ปรับขนาดอินเทอร์เฟซได้ตั้งแต่ 80 ถึง 150 % ในแอปเดสก์ท็อป</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" width="320" alt="ภาษา ธีมสว่างและมืด การแจ้งเตือนบนเดสก์ท็อป และเริ่มพร้อมระบบ"></a></td>
</tr>
</table>

> [!NOTE]
> การเข้าสู่ระบบบัญชี [ttv-alerts.com](https://ttv-alerts.com) ใน **การตั้งค่าแอป › Twitch Alerts › บัญชี Twitch Alerts**
> เป็นตัวเลือกที่ไม่บังคับ: จะได้แค็ตตาล็อก Drops ทุก 2 นาทีและสถิติของคุณบน ttv-alerts.com
> แอปส่งอะไรและเมื่อใด: [ความปลอดภัยและความเป็นส่วนตัว](../wiki/security-and-privacy.md)

## <a name="download"></a>ดาวน์โหลด

| Windows | macOS | Linux | เซิร์ฟเวอร์ |
|---|---|---|---|
| [ตัวติดตั้ง](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [แบบพกพา](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [ตัวติดตั้ง](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [แบบพกพา](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [ดิสก์อิมเมจ](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 ขึ้นไป Intel และ Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [เซิร์ฟเวอร์ Linux](../wiki/linux-server.md)<br><sub>amd64 และ arm64</sub> |

<details>
<summary><strong>macOS</strong>: การเปิดครั้งแรก</summary>

บิลด์ macOS ไม่ได้ผ่านการ notarize ครั้งแรกให้เปิดแอปก่อน: macOS จะบล็อกไว้ จากนั้นไปที่
**การตั้งค่าระบบ › ความเป็นส่วนตัวและความปลอดภัย** แล้วคลิก **ยืนยันจะเปิด** คำสั่งเทอร์มินัล โฟลเดอร์ข้อมูล และ
การถอนการติดตั้ง: [การติดตั้ง](../wiki/install.md)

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

`docker compose up -d` แล้วเปิด <http://localhost:8080> ทันที: คนแรกที่เปิดเป็นผู้เลือกรหัสผ่าน ตัวแปร
ทั้งหมด HTTPS หลัง reverse proxy การเข้าสู่ระบบจุดเดียว และคู่มือสำหรับ NAS:
[Docker](../wiki/docker.md)

</details>

## เอกสารประกอบ

| | |
|---|---|
| **เริ่มต้นใช้งาน** | [การติดตั้ง](../wiki/install.md) · [เพิ่มบัญชี](../wiki/add-an-account.md) · [บนโทรศัพท์](../wiki/phone.md) · [อัปเดต](../wiki/update.md) |
| **ฟาร์ม** | [Drops และยศ](../wiki/drops-and-badges.md) · [แต้มช่อง](../wiki/channel-points.md) · [บันทึกกิจกรรมและสถิติ](../wiki/journal-and-statistics.md) · [การแจ้งเตือน](../wiki/notifications.md) · [บัญชี Twitch Alerts](../wiki/twitch-alerts-account.md) |
| **รันบนเซิร์ฟเวอร์** | [Docker](../wiki/docker.md) · [Reverse proxy และ SSO](../wiki/reverse-proxy-and-sso.md) · [NAS](../wiki/nas.md) · [Home Assistant](../wiki/home-assistant.md) · [เซิร์ฟเวอร์ Linux](../wiki/linux-server.md) |
| **สคริปต์** | [API ภายในเครื่องและการเข้าถึงจากระยะไกล](../wiki/local-api-and-remote-access.md) · [บิลด์จากซอร์สโค้ด](../wiki/build-from-source.md) |
| **ความช่วยเหลือ** | [คำถามที่พบบ่อย](../wiki/faq.md) · [วิธีการทำงาน](../wiki/how-it-works.md) · [ความปลอดภัยและความเป็นส่วนตัว](../wiki/security-and-privacy.md) · [การเปรียบเทียบ](../wiki/comparison.md) |

> [!WARNING]
> โปรเจกต์นี้ไม่มีส่วนเกี่ยวข้องกับ Twitch การทำให้บัญชีทำงานอัตโนมัติอาจละเมิดข้อกำหนดของ Twitch
> หรือกติกาของแคมเปญ

จากทีมผู้สร้าง [**Twitch Alerts 🔔**](https://ttv-alerts.com) และ
[**Kick Alerts 🔔**](https://kick-alerts.com) บอท Discord ที่ประกาศการถ่ายทอดสดและ
แคมเปญ Drops [AGPL-3.0](../../LICENSE) ได้แรงบันดาลใจจาก [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
และ fork ของทั้งสองโปรเจกต์
