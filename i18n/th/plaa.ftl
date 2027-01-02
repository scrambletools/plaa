# plaa's interface text in English, the source for every other language.
#
# Each line is `key = text`. Keys stay the same in every language; only the
# text after `=` is translated. `{ $name }` is a value plaa fills in, such
# as a time or a file name; keep it, and move it where the language needs
# it. Plural and other variants use Fluent's selectors:
# https://projectfluent.org/fluent/guide/selectors.html
#
# Sections follow the parts of the interface. Keys shared by several
# parts are under "Common".

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = ไทย

## Common

app-name = plaa
common-cancel = ยกเลิก
common-close = ปิด
common-more = เพิ่มเติม

## Command line

usage-help =
    วิธีใช้: plaa [FILE OR ADDRESS]...

    เล่น​ไฟล์​วิดีโอ​และ​เสียง รวมถึง​สตรีม​จาก​ที่อยู่ เช่น
    https://example.com/live.m3u8 แต่ละ​รายการ​จะ​เปิด​ใน​หน้าต่าง​ของ plaa
    ที่​กำลัง​ทำงาน​อยู่ ซึ่ง​จะ​เริ่ม​ทำงาน​เอง​หาก​จำเป็น

    ตัวเลือก:
      -h, --help        แสดง​วิธีใช้​นี้
      -V, --version     แสดง​เวอร์ชัน
          --interfaces  แสดง​อินเทอร์เฟซ​แบบ​มี​สาย และ​บอ​กว่า plaa ส่ง​สตรีม AVB
                        บน​อินเทอร์เฟซ​เหล่านั้น​ได้​หรือไม่
          --mcp         ให้บริการ MCP ผ่าน stdin และ stdout เพื่อให้​เอ​เจนต์ AI
                        ดู​ว่า plaa ที่​กำลัง​ทำงาน​อยู่​เล่น​อะไร และ​ควบคุม plaa ได้

## Start window

start-hint = เปิด​ไฟล์​วิดีโอ​หรือ​เสียง สตรีม หรือ​วิดีโอ​บน​เว็บ
start-open = เปิด
start-open-address = เปิด​ที่อยู่
# Opens a list of the talkers on the AVB network to listen to.
start-connect = เชื่อมต่อ

## Actions, as buttons, tooltips and menus name them

action-open = เปิด
action-open-address = เปิด​ที่อยู่
open-file = เปิด​ไฟล์…
open-address = เปิด​ที่อยู่…
action-settings = การ​ตั้งค่า
action-info = ตัว​ตรวจสอบ
action-loop = วน​ซ้ำ
action-screenshot = บันทึก​เฟรม​เป็น​รูปภาพ
action-play = เล่น
action-pause = หยุดชั่วคราว
# $seconds is how far the button moves, such as 10.
action-back = ย้อนกลับ { $seconds } วินาที
action-forward = ไป​ข้างหน้า { $seconds } วินาที
action-mute = ปิด​เสียง
action-unmute = เปิด​เสียง
action-speed = ความเร็ว
action-tracks = เสียง​และ​คำบรรยาย
action-full-screen = เต็ม​หน้าจอ
action-playlist = เพลย์​ลิสต์
action-chapters = บท
action-picture-in-picture = ภาพซ้อน​ภาพ
action-previous = ก่อนหน้า
action-next = ถัดไป
action-exit-full-screen = ออกจาก​โหมด​เต็ม​หน้าจอ
action-quality = คุณภาพ
action-visualizer = การแสดง​ภาพ​เสียง
action-network = เสียง​ผ่าน​เครือข่าย
action-cast = แคสต์
action-connect = เชื่อมต่อ
action-assistant = ผู้ช่วย

## What a sound file shows under its cover

visualizer-spectrum = สเปกตรัม
visualizer-waveform = รูป​คลื่น
visualizer-prism = ปริซึม
visualizer-cover = ภาพ​ปก​เท่านั้น

## The floating controls

overlay-keep-shown = ตรึง​ตัวควบคุม​ไว้​กับ​ที่
overlay-auto-hide = ให้​ตัวควบคุม​ลอย​เหนือ​ภาพ

## Audio and subtitle tracks

tracks-audio = เสียง
tracks-subtitles = คำบรรยาย
tracks-off = ปิด
# A track the file gives no name or language, by its number.
tracks-numbered = แทร็ก { $number }

## The qualities a stream or a web video comes in

# A picture's height in lines, as qualities are named: 1080p.
quality-lines = { $lines }p
quality-audio-only = เสียง​เท่านั้น

## Inspector

info-title = ตัว​ตรวจสอบ
playlist-title = เพลย์​ลิสต์
chapters-numbered = บท​ที่ { $number }
info-file = ไฟล์
info-name = ชื่อ
info-address = ที่อยู่
info-folder = โฟลเดอร์
info-size = ขนาด
info-format = รูปแบบ
info-duration = ความ​ยาว
info-bit-rate = บิต​เรต
info-video = วิดีโอ
info-audio = เสียง
info-codec = โค​เดก
info-dimensions = ขนาด​ภาพ
info-frame-rate = อัตรา​เฟรม
info-frames-per-second = { $rate } เฟรม​ต่อ​วินาที
info-pixel-format = รูปแบบ​พิกเซล
info-decoding = การ​ถอดรหัส
# $api is the graphics card interface, such as vaapi or d3d11va.
info-decoding-hardware = การ์ด​แสดงผล ({ $api })
info-decoding-software = โปรเซสเซอร์
info-sample-rate = อัตรา​สุ่มตัวอย่าง
info-hertz = { $rate } Hz
info-channels = ช่องสัญญาณ
info-language = ภาษา
info-no-sound = ไม่​มีเสียง
info-tags = แท็ก
# For a stream plaa listens to on the network: the talker sending it, and
# the stream as it comes.
info-talker = Talker
info-stream = สตรีม
# The talker's listeners other than plaa.
info-other-listeners = Listener อื่น
# The stream's SR class, A or B, by how often its frames come.
info-sr-class = คลาส SR
# Over the talker's formats to change to: its other listeners do not take
# the new one.
info-format-cuts-off = รูปแบบ​ใหม่​จะ​ตัด { $count ->
       *[other] Listener อื่น​ของ Talker อีก { $count } ตัว
    }

## Dialogs

dialog-open = เปิด
dialog-filter-media = วิดีโอ​และ​เสียง
dialog-filter-all = ไฟล์​ทั้งหมด
open-from-library = คลัง​รูปภาพ
open-from-files = ไฟล์

address-title = เปิด​ที่อยู่
address-note = หน้า​เว็บ​ที่​มี​วิดีโอ เช่น หน้า​วิดีโอ YouTube หรือ​สตรีม​หรือ​ไฟล์​บน​เครือข่าย เช่น https://example.com/live.m3u8
address-label = ที่อยู่
address-open = เปิด
address-recent = ล่าสุด
address-forget = เอา​ออกจาก​รายการ​ล่าสุด

## Notices

notice-dialog-failed = เปิด​กล่อง​โต้ตอบ​ไฟล์​ไม่​ได้: { $error }
notice-screenshot-saved = บันทึก “{ $name }” แล้ว
notice-screenshot-failed = บันทึก​รูปภาพ​ไม่​ได้: { $error }
notice-no-sound = กำลัง​เล่น​โดย​ไม่​มีเสียง: { $reason }
notice-loop-from = วน​ซ้ำ​จาก { $time } กด​อีกครั้ง​ที่​จุด​ที่​ต้องการ​ให้​สิ้นสุด
notice-loop-between = กำลัง​วน​ซ้ำ​จาก { $from } ถึง { $to }
notice-loop-off = ปิด​การวน​ซ้ำ​แล้ว

## Errors, shown in place of what could not play

error-needs-yt-dlp = ดูเหมือนว่า​นี่​เป็น​หน้า​เว็บ plaa เล่น​วิดีโอ​บน​หน้า​เว็บ​ด้วย yt-dlp ซึ่ง​ยัง​ไม่​ได้​ติดตั้ง
error-empty-list = รายการ​นี้​ไม่​มี​อะไร​ให้​เล่น

## Settings

settings-title = การ​ตั้งค่า
settings-tab-appearance = ลักษณะ​ที่​ปรากฏ
settings-tab-playback = การ​เล่น
settings-tab-storage = พื้นที่​จัดเก็บ
settings-tab-network = เครือข่าย
settings-tab-language = ภาษา
settings-tab-general = ทั่วไป
settings-tab-agents = เอ​เจนต์
settings-tab-assistant = ผู้ช่วย
settings-version = plaa { $version } ({ $build })
settings-version-development = plaa { $version } (บิลด์​สำหรับ​การพัฒนา, { $build })
settings-privacy = นโยบาย​ความเป็นส่วนตัว
settings-choose = เลือก…

settings-appearance-system = ตาม​ระบบ
settings-appearance-light = สว่าง
settings-appearance-dark = มืด
settings-colors = สี
settings-system-accent = ใช้​สี​เน้น​ของ​ระบบ
settings-omarchy-note = สี​สร้าง​จาก​สี​เน้น​ของ “{ $theme }”
settings-system-accent-note = สี​สร้าง​จาก​สี​เน้น​ของ​ระบบ
settings-system-accent-none = ระบบ​ไม่​มี​สี​เน้น plaa จึง​ใช้​สี​ที่​เลือก​ไว้​ด้านล่าง
settings-accent-chosen-note = สี​สร้าง​จาก​สี​ที่​เลือก​ไว้​ด้านล่าง
settings-controls = ตัวควบคุม
settings-overlay = ตัวควบคุม​แบบ​ลอย
settings-overlay-note = แถบ​เครื่องมือ​และ​ตัวควบคุม​การ​เล่น​จะ​ลอย​อยู่​เหนือ​ภาพ​หรือ​ภาพ​ปก และ​เลื่อน​หาย​ไป​เมื่อ​ตัว​ชี้​หยุดนิ่ง​หรือ​อยู่​นอก​หน้าต่าง
settings-overlay-delay = ซ่อน​หลังจาก
settings-overlay-delay-note = ระยะเวลา​ที่​ตัว​ชี้​หยุดนิ่ง​อยู่​เหนือ​สิ่ง​ที่​กำลัง​เล่น ก่อนที่​ตัวควบคุม​จะ​เลื่อน​หาย​ไป
settings-seconds = { $seconds } วินาที
settings-transparency = ความ​โปร่งใส
settings-transparency-note = ภาพ​จะ​มองเห็น​ผ่าน​ตัวควบคุม​แบบ​ลอย​ได้​มาก​เพียงใด
settings-percent = { $percent }%
settings-corner-radius = รัศมี​มุม
settings-corner-radius-note = สำหรับ​กล่อง​โต้ตอบ​และ​ตัวควบคุม​แบบ​ลอย
settings-pixels = { $pixels } px
settings-animations = ภาพเคลื่อนไหว
settings-animations-note = แถบ​และ​แผง​ที่​เลื่อน​เข้าออก กล่อง​โต้ตอบ​ที่​ขยาย​ขึ้น และ​ปุ่ม​ที่​เด้ง​ได้
settings-animations-reduced = ปิด​อยู่​ขณะที่​ระบบ​ขอให้​ลด​การเคลื่อนไหว

settings-hardware = ใช้​การ์ด​แสดงผล
settings-hardware-note = ถอดรหัส​วิดีโอ​และ​เข้ารหัส​งาน​ส่งออก​ด้วย​การ์ด​แสดงผล ซึ่ง​ใช้​พลังงาน​น้อยลง เล่น​วิดีโอ​ขนาดใหญ่​ได้​ลื่นไหล และ​ส่งออก​ได้​เร็ว​ขึ้น มีผล​กับ​ไฟล์​ที่​เปิด​หลังจากนี้
settings-audio-device = เอาต์พุต​เสียง
settings-audio-device-system = ค่า​เริ่มต้น​ของ​ระบบ
settings-microphone-note = การบันทึกเสียง​จะ​รับ​เสียง​จาก​ที่นี่ รวมถึง​การ​บันทึก​หน้าจอ​และ​กล้อง​เมื่อ​บันทึกเสียง​ด้วย
settings-camera-note = การ​บันทึก​กล้อง​จะ​รับ​ภาพ​จาก​ที่นี่
settings-camera-full = บันทึก​ด้วย​ความละเอียด​เต็ม
settings-camera-full-note = บันทึก​ใน​ขนาด​ใหญ่​ที่สุด​ที่​กล้อง​ให้​ได้ สูงสุด 4K แทน​ที่​จะ​ไม่​เกิน 1080p ไฟล์​จะ​ใหญ่​ขึ้น และ​อุปกรณ์​ที่​ช้า​อาจ​ทำ​ภาพ​ตกหล่น
settings-resume = เล่น​ต่อ​จาก​ที่​ค้าง​ไว้
settings-resume-note = ไฟล์​จะ​เริ่ม​เล่น​จาก​จุด​ที่​ปิด​ไว้​ครั้ง​ล่าสุด
settings-folder-playlists = เล่น​ไฟล์​อื่น​ใน​โฟลเดอร์
settings-folder-playlists-note = เมื่อ​เปิด​ไฟล์​หนึ่ง ไฟล์​อื่น​ใน​โฟลเดอร์​เดียวกัน​จะ​แสดง​ใน​รายการ​และ​เล่น​ต่อ​จาก​ไฟล์​นั้น
settings-streams = สตรีม​และ​วิดีโอ​บน​เว็บ
settings-stream-quality = คุณภาพ
settings-stream-quality-note = สำหรับ​สตรีม​และ​วิดีโอ​บน​เว็บ​ที่​มี​ให้​เลือก​หลาย​คุณภาพ มีผล​กับ​สิ่ง​ที่​เปิด​หลังจากนี้
settings-quality-auto = อัตโนมัติ สูง​เท่ากับ​หน้าจอ
settings-quality-best = ดี​ที่สุด
settings-web-pages = เล่น​วิดีโอ​บน​เว็บ​ด้วย yt-dlp
settings-web-pages-found = yt-dlp จะ​ค้นหา​วิดีโอ​บน​หน้า​เว็บ เช่น หน้า​ของ YouTube
settings-web-pages-missing = ยัง​ไม่​ได้​ติดตั้ง yt-dlp ติดตั้ง​เพื่อ​เล่น​วิดีโอ​บน​หน้า​เว็บ เช่น หน้า​ของ YouTube
settings-default-app = แอ​ป​เริ่มต้น
settings-default-app-label = เปิด​ไฟล์​ด้วย plaa
settings-default-app-note = ให้ plaa เป็น​แอ​ป​ที่​เปิด​ไฟล์​วิดีโอ​และ​ไฟล์​เสียง
settings-default-app-note-windows = Windows ให้​เลือก​แอ​ป​เริ่มต้น​ได้​เฉพาะ​ใน​การ​ตั้งค่า​ของ Windows เอง ปุ่ม​นี้​จะ​เปิด​หน้า​ของ plaa ใน​นั้น
settings-default-app-note-macos = macOS จะ​ขอให้​คุณ​ยืนยัน​ทีละ​ประเภท: MP4, MOV, MKV, WebM, MP3, M4A, FLAC และ WAV
settings-default-app-status = { $set } จาก { $total } ประเภท​ไฟล์​เปิด​ด้วย plaa
settings-default-app-button = ตั้ง​เป็น​ค่า​เริ่มต้น
settings-default-app-button-windows = เปิด​การ​ตั้งค่า
settings-default-app-no-entry = ไม่​ได้​ติดตั้ง​รายการ​เดสก์ท็อป​ของ plaa ระบบ​จึง​เปิด​ไฟล์​ด้วย plaa ไม่​ได้ ติดตั้ง plaa จาก​แพ็กเกจ
settings-default-app-no-bundle = เปิด plaa จาก plaa.app เพื่อ​ตั้ง​เป็น​ค่า​เริ่มต้น
settings-default-app-failed = ไม่​สามารถ​ตั้ง plaa เป็น​ค่า​เริ่มต้น​ได้: { $error }
settings-folders = โฟลเดอร์
settings-sound-recordings = การบันทึกเสียง
settings-video-recordings = การ​บันทึก​วิดีโอ
settings-screenshots = เฟรม​ที่​บันทึก​ไว้
settings-phone = จาก​โทรศัพท์
settings-phone-sending = ส่ง​จาก​โทรศัพท์
settings-phone-sending-note = ขณะที่ plaa เปิด​อยู่ โทรศัพท์​ใน​เครือข่าย​นี้​ส่ง​วิดีโอ​และ​เสียง​มา​ที่ plaa ได้​จาก​หน้า​เว็บ วิดีโอ​จะ​ไป​อยู่​ใน​โฟลเดอร์ “การ​บันทึก​วิดีโอ” และ​เสียง​จะ​ไป​อยู่​ใน​โฟลเดอร์ “การบันทึกเสียง” แต่ละ​ไฟล์​จะ​เล่น​ทันทีที่​มาถึง
settings-phone-open = เปิด​ที่อยู่​ใด​ที่อยู่​หนึ่ง​ต่อไปนี้​บน​โทรศัพท์ หรือ​ใช้​กล้อง​ของ​โทรศัพท์​สแกน​คิว​อาร์​โค้ด
settings-phone-copy = คัดลอก
settings-phone-certificate = เบราว์เซอร์​ของ​โทรศัพท์​จะ​เตือน​ว่า​ใบรับรอง​ของ​หน้า​นี้​ไม่​น่าเชื่อถือ เพราะ plaa สร้าง​ใบรับรอง​ขึ้น​เอง ไป​ที่​หน้า​นั้น​ต่อ แล้ว​บุ๊ก​มาร์ก​ไว้​เพื่อ​กลับมา​อีกครั้ง
# Keep the command as it is.
settings-phone-firewall = ไฟร์วอลล์​ของ​คอมพิวเตอร์​เครื่อง​นี้​ไม่​ให้​โทรศัพท์​เข้าถึง​พอร์ต { $port } หาก​ต้อง​การอนุญาต ให้​รัน​คำสั่ง: sudo ufw allow { $port }/tcp
# Keep phone-port and plaa.toml as they are.
settings-phone-not-started = plaa ให้บริการ​หน้า​เว็บ​บน​พอร์ต { $port } ไม่​ได้: { $reason } หาก​มี​โปรแกรม​อื่น​ใช้​พอร์ต​นั้น​อยู่ ให้​ตั้ง phone-port ใน plaa.toml เป็น​พอร์ต​อื่น
settings-phone-receiving = กำลัง​รับ { $name }: { $percent }%
settings-phone-received = รับ { $name } แล้ว
settings-phone-incomplete = { $name } มาถึง​ไม่​ครบ
settings-phone-new-address = ที่อยู่​ใหม่
settings-phone-new-address-note = ที่อยู่​ใหม่​จะ​ทำให้​ที่อยู่​เดิม​ใช้ไม่ได้​อีก​บน​โทรศัพท์​ทุก​เครื่อง​ที่​บันทึก​ที่อยู่​เดิม​ไว้
# The page the phone opens. Short, since phone screens are narrow.
phone-page-title = ส่ง​ไป​ยัง plaa
phone-page-intro = เลือก​วิดีโอ​หรือ​เสียง​ที่จะ​ส่ง ไฟล์​จะ​เล่น​ใน plaa บน​คอมพิวเตอร์​ทันทีที่​มาถึง
phone-page-pick = เลือก​ไฟล์
phone-page-waiting = กำลัง​รอ
# $done and $total are sizes such as 12 MB.
phone-page-sending = กำลัง​ส่ง: { $done } จาก { $total }
phone-page-sent = ส่ง​แล้ว
phone-page-keep-open = เปิด​หน้า​นี้​ค้าง​ไว้​จนกว่า​จะ​ส่ง​ครบ​ทุก​ไฟล์
phone-page-all-sent = ส่ง​ครบ​แล้ว
phone-page-not-media = plaa เล่น​ไฟล์​ประเภท​นี้​ไม่​ได้
phone-page-too-big = ไฟล์​นี้​ใหญ่​เกิน​กว่า​จะ​ส่ง​ได้
phone-page-incomplete = ไฟล์​มาถึง​ไม่​ครบ ส่ง​ใหม่​อีกครั้ง
phone-page-unreachable = เชื่อมต่อ​คอมพิวเตอร์​ไม่​ได้ ตรวจสอบ​ว่า​โทรศัพท์​อยู่​ใน​เครือข่าย​เดียวกัน​และ plaa เปิด​อยู่
phone-page-not-saved = คอมพิวเตอร์​บันทึก​ไฟล์​ไม่​ได้: { $reason }
phone-page-wrong-key = ที่อยู่​นี้​เป็น​ที่อยู่​เก่า เปิด​ที่อยู่​ที่ plaa แสดง​ใน “พื้นที่​จัดเก็บ” ของ “การ​ตั้งค่า”
# The name a received file gets when the phone sent none.
phone-file-name = จากโทรศัพท์

settings-interface-language = ภาษา​ของ​อินเทอร์เฟซ
# The first entry of the language list.
settings-language-system = ตาม​ระบบ
settings-track-languages = ภาษา​ของ​แทร็ก
settings-track-languages-note = รหัส​ภาษา เช่น en หรือ fra เรียง​จาก​ที่​ต้องการ​มาก​ที่สุด​ก่อน คั่น​ด้วย​จุลภาค plaa จะ​เลือก​เสียง​และ​คำบรรยาย​ใน​ภาษา​เหล่านี้​เมื่อ​ไฟล์​มี​ให้
settings-audio-languages = เสียง
settings-subtitle-languages = คำบรรยาย
settings-update-held = การ​อัปเดต​จะ​รอ​จนกว่า​การ​บันทึก​จะ​เสร็จ

## The AVB network, in Settings and the Network Audio sheet

settings-avb-interface = อินเทอร์เฟซ AVB
settings-avb-interface-note = พอร์ต​แบบ​มี​สาย​ที่ plaa ใช้​ค้นหา Talker และ Listener ของ AVB และ Milan การ​ส่ง​ต้อง​ใช้​พอร์ต​ที่​มี​ค​ล็อก​ฮาร์ดแวร์ PTP เช่น พอร์ต​ของ Intel I210
settings-avb-missing = AVB ปิด​อยู่ เพราะ​ยัง​ไม่​ได้​ติดตั้ง avb-endpointd และ gptpd ที่ AVB ต้อง​ใช้ ส่วน​อื่น​ทั้งหมด​ของ plaa ทำงาน​ได้​โดย​ไม่ต้อง​มี​ทั้งสอง​อย่าง ดาวน์โหลด​ได้ที่ plaa.run แล้ว​การ​ตั้งค่า AVB จะ​แสดง​ที่นี่​เมื่อ​ติดตั้ง​แล้ว
settings-avb-off = ปิด
# An interface plaa can list streams on but not send from.
settings-avb-no-clock = { $interface } (แสดง​รายการ​เท่านั้น: ไม่​มี​ค​ล็อก PTP)
settings-avb-off-mac = { $interface } (แสดง​รายการ​เท่านั้น: AVB ปิด​อยู่)
settings-avb-interface-note-mac = พอร์ต​แบบ​มี​สาย​ที่ plaa ใช้​ค้นหา Talker และ Listener ของ AVB และ Milan การ​ส่ง​จะ​ผ่าน​เอน​ทิ​ตี AVB ของ Mac เครื่อง​นี้​เอง ซึ่ง​ต้อง​เปิด AVB สำหรับ​พอร์ต​นั้น​ใน Network Device Browser ของ Audio MIDI Setup
settings-avb-talker-note-mac = plaa ส่งเสียง​ของ​หน้าต่าง​ที่​เล่น​ล่าสุด​ผ่าน​เอน​ทิ​ตี AVB ของ Mac เครื่อง​นี้​เอง ไป​ยัง Listener ที่​เชื่อมต่อ​อยู่​กับ​เอน​ทิ​ตี​นั้น
settings-avb-talker = ส่ง​สิ่ง​ที่​กำลัง​เล่น
settings-avb-talker-note = plaa จะ​เป็น Talker ของ Milan และ​ส่งเสียง​ของ​หน้าต่าง​ที่​เล่น​ล่าสุด​ไป​ยัง Listener ที่​เชื่อมต่อ​อยู่
settings-avb-video-input = แสดง​วิดีโอ​ที่​ส่ง​มา​ที่นี่
settings-avb-video-input-note = คอมพิวเตอร์​เครื่อง​นี้​จะ​มี​อินพุต​วิดีโอ​บน​เครือข่าย เมื่อ​ตัวควบคุม​เชื่อมต่อ​กล้อง​เข้ากับ​อินพุต​นี้ plaa จะ​แสดง​กล้อง​ใน​หน้าต่าง และ​การ​ปิด​หน้าต่าง​จะ​ตัด​การ​เชื่อมต่อ
settings-avb-wake = เปิด​เมื่อ​มี​การ​เชื่อมต่อ​สตรีม
settings-avb-wake-note = เมื่อ​ตัวควบคุม​เชื่อมต่อ​สตรีม​กับ​คอมพิวเตอร์​เครื่อง​นี้​ขณะที่ plaa ปิด​อยู่ plaa จะ​เปิด​ขึ้น​มา​เล่น: เสียง​เมื่อ​เปิด “ส่ง​สิ่ง​ที่​กำลัง​เล่น” และ​วิดีโอ​เมื่อ​เปิด “แสดง​วิดีโอ​ที่​ส่ง​มา​ที่นี่”
# $stream is the stream's name, as "Call"; $error is the sound
# device's own words, as avb-endpointd gives them, often in English.
settings-avb-audio-error-output = { $stream } กำลัง​ส่ง​ความ​เงียบ: { $error }
settings-avb-audio-error-input = { $stream } ไม่​ได้​เล่น​ที่ใด​เลย: { $error }
settings-camera-sharing = การ​แชร์​กล้อง
settings-camera-sharing-note = ขณะที่​เปิด​การ​แชร์ อุปกรณ์​อื่น​ใน​เครือข่าย​จะ​เชื่อมต่อ​กับ​กล้อง​ของ​คอมพิวเตอร์​เครื่อง​นี้​ได้ การ​ปิดกล้อง​ระหว่าง​การ​โทร​จะ​หยุด​การ​แชร์​ด้วย​จนกว่า​การ​โทร​จะ​จบ
settings-camera-share = แชร์​กล้อง​ของ​ฉัน
settings-camera-share-off = ปิด การ​โทร​ยัง​ใช้​กล้อง​ได้
settings-camera-share-on = เปิด ไม่​มี​ใคร​ดู​อยู่
settings-camera-share-watched = เปิด กำลัง​ดู​โดย { $names }
settings-camera-share-held = หยุดชั่วคราว​ขณะที่​การ​โทร​ปิดกล้อง​อยู่
settings-camera-sharing-unplugged = กล้อง​ที่​ไม่​ได้​เสียบ​อยู่
settings-camera-sharing-none = ไม่​มี​กล้อง​เสียบ​อยู่
settings-camera-sharing-old = avb-endpointd บน { $interface } เก่า​เกิน​กว่า​จะ​แชร์​กล้อง​ได้ อัปเดต​เพื่อ​แชร์​กล้อง
settings-mic-sharing = การ​แชร์​ไมโครโฟน
settings-mic-sharing-note = ขณะที่​เปิด​การ​แชร์ อุปกรณ์​อื่น​ใน​เครือข่าย​จะ​ฟัง​ไมโครโฟน​ของ​คอมพิวเตอร์​เครื่อง​นี้​ได้ การ​ปิด​เสียง​ตัวเอง​ระหว่าง​การ​โทร​จะ​ปิด​เสียง​การ​แชร์​ด้วย​จนกว่า​การ​โทร​จะ​จบ
settings-mic-share = แชร์​ไมโครโฟน​ของ​ฉัน
settings-mic-share-off = ปิด การ​โทร​ยัง​ใช้​ไมโครโฟน​ได้
settings-mic-share-on = เปิด ไม่​มี​ใคร​ฟัง​อยู่
settings-mic-share-heard = เปิด กำลัง​ฟัง​โดย { $names }
settings-mic-share-held = หยุดชั่วคราว​ขณะที่​คุณ​ปิด​เสียง​ใน​การ​โทร
settings-mic-sharing-unplugged = ไมโครโฟน​ที่​ไม่​ได้​เสียบ​อยู่
settings-mic-sharing-old = avb-endpointd บน { $interface } เก่า​เกิน​กว่า​จะ​แชร์​ไมโครโฟน​ได้ อัปเดต​เพื่อ​แชร์​ไมโครโฟน
settings-sharing-no-interface = เลือก​อินเทอร์เฟซ AVB ด้านบน​เพื่อ​แชร์
settings-sharing-not-running = avb-endpointd ไม่​ได้​ทำงาน​บน { $interface } การ​เปิด “ส่ง​สิ่ง​ที่​กำลัง​เล่น” จะ​เริ่ม​การทำงาน
# plaa's name as a Milan entity, by default.
avb-could-not-start = ใช้ { $interface } ไม่​ได้: { $error }
network-title = เสียง​ผ่าน​เครือข่าย
network-off = เปิด “ส่ง​สิ่ง​ที่​กำลัง​เล่น” ใน​การ​ตั้งค่า​เพื่อ​เล่น​บน​เครือข่าย
network-blocked = ไม่​ได้​ส่ง: { $reason }
network-waiting = พร้อม​ส่ง กำลัง​รอ​ให้ Listener เชื่อมต่อ
network-sending = กำลัง​ส่ง​ไป​ยัง Listener ที่​เชื่อมต่อ​อยู่
network-looking = กำลัง​ค้นหา Listener…
# gptpd keeps the network's time, which plaa's stream is sent by and
# listeners play it by. It is a program of its own, which plaa's and
# triib's releases offer.
network-ptp-starting = กำลัง​เริ่ม gptpd ซึ่ง​รักษาเวลา​เครือข่าย​ที่​สตรีม​ของ plaa ใช้​ใน​การ​ส่ง…
network-ptp-missing = gptpd ไม่​ได้​ทำงาน สตรีม​ของ plaa จึง​ไม่​มี​เวลา​เครือข่าย และ Listener อาจ​เล่น​ไม่​ได้ ติดตั้ง gptpd จา​กรุ่น​เผยแพร่​ของ plaa หรือ triib
network-ptp-failed = gptpd ไม่​ได้​ทำงาน สตรีม​ของ plaa จึง​ไม่​มี​เวลา​เครือข่าย และ Listener อาจ​เล่น​ไม่​ได้: { $reason }
network-ptp-watching = gptpd ไม่​ได้​ทำงาน plaa จึง​ไม่​มี​เวลา​เครือข่าย และ​อาจ​แสดง​วิดีโอ​จาก​เครือข่าย​ไม่​ตรงเวลา ติดตั้ง gptpd จา​กรุ่น​เผยแพร่​ของ plaa หรือ triib
# This computer's clock as the network's grandmaster, the clock every
# other one follows, as gptpd ranks it: $priority1 is its priority1, a
# number from 0 to 254 where lower ranks higher, and $config the file
# that sets it.
network-clock-grandmaster = คอมพิวเตอร์​เครื่อง​นี้​รักษาเวลา​ของ​เครือข่าย​ใน​ฐานะ grandmaster (priority1 { $priority1 }, ตั้งค่า​ใน { $config })
network-clock-capable = คอมพิวเตอร์​เครื่อง​นี้​รักษาเวลา​ของ​เครือข่าย​ได้ หาก​ได้​อันดับ​แรก (priority1 { $priority1 }, ตั้งค่า​ใน { $config })
network-clock-never = คอมพิวเตอร์​เครื่อง​นี้​ไม่​รักษาเวลา​ของ​เครือข่าย​เลย (priority1 255, ตั้งค่า​ใน { $config })
network-no-listeners = ไม่​มี Listener บน​เครือข่าย​ที่​เล่น​เสียง​ของ plaa ได้
network-no-video-listeners = ไม่​มี Listener วิดีโอ​บน​เครือข่าย​ที่​แสดง​กล้อง​ของ plaa ได้
avb-pipewire-alsa = ติดตั้ง pipewire-alsa เพื่อให้​สตรีม AVB ใช้​ไมโครโฟน​และ​ลำโพง​ของ​เซิร์ฟเวอร์​เสียง​ได้
# A listener with several inputs: its name and the input's.
network-stream = { $entity }: { $stream }
network-play-on = เล่น​บน { $listener }
network-stop-on = หยุด​เล่น​บน { $listener }
network-choose-format = เลือก​รูปแบบ​ที่จะ​ใช้​เล่น​บน { $listener }
network-failed = เชื่อมต่อ​ไม่​ได้: { $reason }
# Under a listener on this computer, such as one of triib's entities, while
# triib's entity service is too old to pass plaa's stream to it.
network-choose = เลือก Listener เพื่อ​ดู​ว่า​รับ​สตรีม​อย่างไร
network-no-sources = ไม่​มี Talker บน​เครือข่าย​ที่​ส่ง​ใน​รูปแบบ​ที่ plaa เล่น หรือ​เปลี่ยนเป็น​รูปแบบ​นั้น​ได้
# $talker is a talker's name, or its name and its output's.
network-listen-stop = หยุด​ฟัง { $talker }
network-listen-lite = พอร์ต​ใช้ AVB Lite ซึ่ง​ไม่​จอง​สตรีม: plaa เล่น​เฉพาะ​สิ่ง​ที่​มาถึง​คอมพิวเตอร์​เครื่อง​นี้​อยู่แล้ว

# The Connect menu: the talkers on the AVB network plaa can listen to,
# those sending in a format it plays, then those that change format.
connect-looking = กำลัง​ค้นหา Talker…
# plaa listens through its entity, which exists only while it sends.
connect-off = เปิด “ส่ง​สิ่ง​ที่​กำลัง​เล่น” ใน​การ​ตั้งค่า​เพื่อ​ฟัง Talker ที่นี่
# $reason is why plaa's entity cannot run, as network-blocked gives it.
connect-blocked = plaa ฟัง​ที่นี่​ไม่​ได้: { $reason }
connect-sending = ส่ง​ใน​รูปแบบ​ที่ plaa เล่น
connect-changing = เปลี่ยนเป็น​รูปแบบ​ที่ plaa เล่น
connect-video = วิดีโอ
connect-watch = { $talker } ({ $codec })
watch-finding = กำลัง​ค้นหา​สตรีม​ของ { $talker }…
watch-reserving = กำลัง​รอ​ให้ { $talker } ส่ง…
watch-failed = จอง​สตรีม​ของ { $talker } ไม่​ได้: { $reason }
watch-blocked = plaa ดู { $talker } ไม่​ได้: { $reason }
# A talker that changes to $format for plaa, under connect-changing.
connect-change = { $talker } ใน​รูปแบบ { $format }
connect-change-cuts-off = { $talker } ใน​รูปแบบ { $format } โดย​ตัด { $count ->
       *[other] Listener อื่น​อีก { $count } ตัว
    }

# The listener chosen: how its input takes its stream. A reservation is
# the bandwidth the network sets aside for a stream.
network-status = สถานะ
network-not-connected = ไม่​ได้​เชื่อมต่อ
network-from = จาก { $stream }
network-from-receiving = จาก { $stream } กำลัง​รับ
network-from-waiting = จาก { $stream } กำลัง​รอ Talker
network-from-failed = จาก { $stream } การ​จอง​ของ Talker ล้มเหลว: { $reason }
# Whether the listener's media clock follows the stream's.
network-media-clock = มีเดีย​ค​ล็อก
network-locked = ล็อก​กับ​สตรีม​แล้ว
network-not-locked = ไม่​ได้​ล็อก
network-format = รูปแบบ
# The formats both the listener and plaa's stream can be in.
network-formats = รูปแบบ​ที่​รับ​จาก plaa ได้
# A stream's ID, as in 0xd111e597f5440000.
network-stream-id = ID สตรีม
# The MAC address the stream is sent to.
network-destination = ปลายทาง
# How long the stream's frames take to reach the listener, as the
# switches on the way add it up.
network-latency = ความหน่วง
network-microseconds = { $time } µs
network-frames = เฟรม​ที่​รับ
# Frames that came with a sequence number other than the next, as when
# some were lost.
network-out-of-sequence = เฟรม​ผิด​ลำดับ
# How often the stream stopped coming while it was taken.
network-interrupted = การ​หยุดชะงัก
# Frames that came after, or long before, their time to be played.
network-late = เฟรม​ที่มา​ช้า
network-early = เฟรม​ที่มา​เร็ว​เกินไป
network-entity-id = ID เอน​ทิ​ตี

# Why a stream's reservation failed, by the MSRP failure codes of IEEE
# 802.1Q (35.2.2.8.7). A bridge is an AVB switch; the egress port is the
# port a stream leaves a bridge by.
msrp-failure-1 = แบนด์วิดท์​ไม่​พอ
msrp-failure-2 = ทรัพยากร​ของ​สวิตช์​ไม่​พอ
msrp-failure-3 = แบนด์วิดท์​ไม่​พอ​สำหรับ​คลาส​ท​รา​ฟฟิก​นี้
msrp-failure-4 = ID สตรีม​ถูก Talker อื่น​ใช้​อยู่
msrp-failure-5 = ที่อยู่​ปลายทาง​ถูก​ใช้​อยู่แล้ว
msrp-failure-6 = ถูก​สตรีม​ที่​มี​ลำดับ​สูง​กว่า​แย่ง​สิทธิ์
msrp-failure-7 = ความหน่วง​ที่​รายงาน​เปลี่ยนไป
msrp-failure-8 = พอร์ต​ขาออก​ไม่​รองรับ AVB
msrp-failure-9 = ใช้​ที่อยู่​ปลายทาง​อื่น
msrp-failure-10 = ทรัพยากร MSRP หมด
msrp-failure-11 = ทรัพยากร MMRP หมด
msrp-failure-12 = จัดเก็บ​ที่อยู่​ปลายทาง​ไม่​ได้
msrp-failure-13 = ลำดับความสำคัญ​ไม่​ใช่​ลำดับความสำคัญ​ของ​คลาส SR
msrp-failure-14 = เฟรม​ใหญ่​เกินไป​สำหรับ​สื่อกลาง
msrp-failure-15 = ถึง​ขีดจำกัด​พอร์ต fan-in แล้ว
msrp-failure-16 = ค่า​แรก​เปลี่ยนไป​สำหรับ​สตรีม​ที่​ลงทะเบียน​แล้ว
msrp-failure-17 = VLAN ถูก​บล็อก​ที่​พอร์ต​ขาออก
msrp-failure-18 = การ​แท็ก VLAN ถูก​ปิด​ที่​พอร์ต​ขาออก
msrp-failure-19 = ลำดับความสำคัญ​ของ​คลาส SR ไม่​ตรงกัน
msrp-failure-unknown = ไม่​ทราบ​สาเหตุ
# $bridge is the MAC address of the bridge reporting the failure.
msrp-failure-at = { $reason } ที่​สวิตช์ { $bridge }

## The macOS menu bar

menu-about = เกี่ยวกับ plaa
menu-settings = การ​ตั้งค่า…
menu-services = บริการ
menu-hide = ซ่อน plaa
menu-hide-others = ซ่อน​แอ​ป​อื่น
menu-show-all = แสดง​ทั้งหมด
menu-quit = ออกจาก plaa
menu-file = ไฟล์
menu-open = เปิด…
menu-open-address = เปิด​ที่อยู่…
menu-close = ปิด​หน้าต่าง
menu-edit = แก้ไข
menu-cut = ตัด
menu-copy = คัดลอก
menu-paste = วาง
menu-select-all = เลือก​ทั้งหมด
menu-undo = เลิก​ทำ
menu-redo = ทำซ้ำ
menu-trim = ตัดแต่ง…
menu-split = แยก​คลิป
menu-rotate-left = หมุน​ซ้าย
menu-rotate-right = หมุน​ขวา
menu-flip-horizontal = พลิก​แนวนอน
menu-flip-vertical = พลิก​แนวตั้ง
menu-revert = ย้อน​กลับเป็น​ต้นฉบับ
menu-export = ส่งออก…
menu-view = มุมมอง
menu-playback = การ​เล่น
menu-play-pause = เล่น​หรือ​หยุดชั่วคราว
menu-to-start = ไป​ที่​จุดเริ่มต้น
menu-previous-chapter = บท​ก่อนหน้า
menu-next-chapter = บท​ถัดไป
menu-faster = เร็ว​ขึ้น
menu-slower = ช้า​ลง
menu-normal-speed = ความเร็ว​ปกติ
menu-ab-loop = วน​ซ้ำ​ระหว่าง​สอง​จุด
menu-previous-frame = เฟรมก่อนหน้า
menu-next-frame = เฟรมถัดไป
menu-volume-up = ดัง​ขึ้น
menu-volume-down = เบา​ลง
menu-mute = ปิด​หรือ​เปิด​เสียง
menu-next-subtitles = คำบรรยาย​ถัดไป
menu-next-audio = แทร็ก​เสียง​ถัดไป
menu-window = หน้าต่าง
menu-minimize = ย่อ
menu-zoom = ซูม
menu-bring-all-to-front = นำ​ทั้งหมด​มา​ไว้​ด้านหน้า

## Editing

action-edit = แก้ไข
title-edited = { $name } (แก้ไข​แล้ว)
edit-trim = ตัดแต่ง
edit-trim-apply = ตัดแต่ง
edit-split = แยก​คลิป
edit-remove-clip = เอา​คลิป​ออก
edit-done = เสร็จสิ้น
edit-rotate-left = หมุน​ซ้าย
edit-rotate-right = หมุน​ขวา
edit-flip-horizontal = พลิก​แนวนอน
edit-flip-vertical = พลิก​แนวตั้ง
edit-undo = เลิก​ทำ
edit-redo = ทำซ้ำ
edit-revert = ย้อน​กลับเป็น​ต้นฉบับ
action-export = ส่งออก

## Exporting

export-title = ส่งออก
export-format = รูปแบบ
export-size = ขนาด
export-h264 = H.264
export-hevc = HEVC
export-av1 = AV1
export-gif = GIF
export-gif-note = ไม่​มีเสียง สูงสุด { $rate } เฟรม​ต่อ​วินาที: เล่น​วน​ซ้ำ
export-audio-only = เสียง​เท่านั้น
export-size-original = { $lines }p ตาม​ต้นฉบับ
export-on-graphics-card = เข้ารหัส​บน​การ์ด​แสดงผล ({ $api })
export-on-processor = เข้ารหัส​บน​โปรเซสเซอร์ ซึ่ง​ใช้เวลานาน​กว่า
export-no-encoder = ไม่​มี​ตัว​เข้ารหัส​สำหรับ​รูป​แบบนี้​ที่​ใช้ได้​ที่นี่
export-checking = กำลัง​ค้นหา​ตัว​เข้ารหัส…
export-sound-format = รูปแบบ​เสียง
export-quality = คุณภาพ
export-aac = AAC
export-mp3 = MP3
export-opus = Opus
export-flac = FLAC
export-alac = ALAC
export-wav = WAV
export-aac-note = บีบ​อัด: เล่น​ได้​แทบ​ทุกที่ รวมถึง​อุปกรณ์​ของ Apple
export-mp3-note = บีบ​อัด: เล่น​ได้​ทุกที่
export-opus-note = บีบ​อัด: ให้​เสียงดี​ที่สุด​เมื่อ​เทียบ​กับ​ขนาด แต่​ไม่​ใช่​ทุก​เครื่องเล่น​ที่​รองรับ
export-flac-note = ไม่​สูญเสีย​คุณภาพ: เสียง​ตรง​ตาม​ต้นฉบับ​ทุก​ประการ ใน​รูปแบบ​เปิด
export-alac-note = ไม่​สูญเสีย​คุณภาพ: เสียง​ตรง​ตาม​ต้นฉบับ​ทุก​ประการ ใน​รูปแบบ​ที่​อุปกรณ์​ของ Apple เล่น​ได้
export-wav-note = ไม่​บีบ​อัด: เสียง​ตรง​ตาม​ต้นฉบับ​ทุก​ประการ แต่​ไฟล์​มี​ขนาดใหญ่​ที่สุด
export-kilobits = { $rate } kb/s
export-bits = { $bits } บิต
export-rate-lower = บันทึก​ที่ { $rate } kHz ต่ำกว่า { $file } kHz ของ​ไฟล์
export-choose = ส่งออก…
export-name = { $name } ฉบับ​ส่งออก
export-name-edited = { $name } ฉบับ​แก้ไข
export-progress = กำลัง​ส่งออก “{ $name }”
export-stop = หยุด​การส่งออก
notice-exported = ส่งออก “{ $name }” แล้ว
notice-export-stopped = หยุด​การส่งออก​แล้ว
notice-export-failed = ส่งออก​ไม่​ได้: { $error }
close-title = ปิด​โดย​ไม่​ส่งออก​หรือไม่
close-unexported = การเปลี่ยนแปลง​ใน “{ $name }” จะ​หาย​ไป​หาก​คุณ​ไม่​ส่งออก
close-exporting = การส่งออก “{ $name }” จะ​หยุด​ลง และ​สิ่ง​ที่​เขียน​ไป​แล้​วจะ​หาย​ไป
close-anyway = ปิด
close-quit-anyway = ออก

## Recording

record-title = การบันทึกเสียง
record-file-name = การบันทึกเสียง
record-start = บันทึก
record-stop = หยุด​บันทึก
record-no-input = ไม่​มี​ไมโครโฟน
record-microphone = ไมโครโฟน
record-default-microphone = ค่า​เริ่มต้น​ของ​ระบบ
record-playing = เสียง​ที่​คอมพิวเตอร์​กำลัง​เล่น
record-mono = โม​โน
record-stereo = สเตอริโอ
record-channels = { $count } ช่อง
# The input's sample rate and channels, as "48 kHz · stereo".
record-input-format = { $rate } kHz · { $channels }
record-input-format-lowered = { $rate } kHz · { $channels } บันทึก​ที่ { $saved } kHz
action-record-sound = บันทึกเสียง
open-record-sound = การบันทึกเสียง​ใหม่
start-record-sound = บันทึกเสียง
menu-record-sound = การบันทึกเสียง​ใหม่
record-screen-title = การ​บันทึก​หน้าจอ
record-screen-file-name = การบันทึกหน้าจอ
record-screen-whole = หน้าจอ
record-screen-number = หน้าจอ { $number }
record-screen-main = หน้าจอ { $number } (หลัก)
record-screens = หน้าจอ
record-windows = หน้าต่าง
record-screen-what = สิ่ง​ที่จะ​บันทึก
# The most pictures a second a screen recording keeps, as "60 fps".
record-rate = { $rate } fps
record-rate-every = ทุก​เฟรม
record-rate-tip = เฟรม​ต่อ​วินาที
# The recording's size, and the pictures it dropped as the encoder fell
# behind, as "12.3 MB · 4 dropped".
record-dropped = { $size } · หลุด { $count } เฟรม
record-screen-window = หน้าต่าง
# What is shared and its size, as "Whole screen · 3840 × 2160".
record-screen-size = { $what } · { $width } × { $height }
record-screen-ended = หยุด​แชร์​แล้ว
record-screen-again = เลือก​อีกครั้ง
record-screen-failed = บันทึก​หน้าจอ​ไม่​ได้
record-sound = เสียง
record-no-sound = ไม่​มีเสียง
# How much louder the input is taken, for a quiet microphone.
record-gain = เพิ่ม​ความดัง
record-gain-value = +{ $decibels } dB
record-level-automatically = ปรับระดับ​อัตโนมัติ
record-hide-title = plaa จะ​ซ่อนตัว​ขณะ​บันทึก
record-hide-tray = หาก​ต้องการ​หยุด​บันทึก ให้​คลิก​จุด​สีแดง​ที่ plaa วาง​ไว้​ใน​ถาด​ระบบ หรือ​เปิด plaa อีกครั้ง
record-hide-reopen = หาก​ต้องการ​หยุด​บันทึก ให้​เปิด plaa อีกครั้ง
record-hide-start = เริ่ม​บันทึก
record-tray-title = plaa กำลัง​บันทึก​หน้าจอ
record-tray-tip = คลิก​เพื่อ​หยุด​บันทึก
action-record-screen = บันทึก​หน้าจอ
open-record-screen = การ​บันทึก​หน้าจอ​ใหม่
start-record-screen = บันทึก​หน้าจอ
menu-record-screen = การ​บันทึก​หน้าจอ​ใหม่
record-camera-title = การ​บันทึก​จาก​กล้อง
record-camera-file-name = การบันทึกจากกล้อง
record-camera = กล้อง
record-camera-failed = เปิดกล้อง​ไม่​ได้
record-name-title = ตั้งชื่อ​การ​บันทึก
record-name-note = บันทึก​ไว้​เป็น “{ $name }” ใน { $folder }
record-name-label = ชื่อ
record-name-keep = ใช้​ชื่อ​เดิม
record-name-rename = เปลี่ยน​ชื่อ
record-name-taken = มี​ไฟล์​ชื่อ “{ $name }” อยู่แล้ว
record-name-invalid = ชื่อ​ต้อง​ไม่​มี​อักขระ​เหล่านี้: / \ : * ? " < > |
record-name-failed = เปลี่ยน​ชื่อ​ไม่​ได้: { $error }
action-record-camera = บันทึก​จาก​กล้อง
open-record-camera = การ​บันทึก​จาก​กล้อง​ใหม่
start-record-camera = บันทึก​จาก​กล้อง
menu-record-camera = การ​บันทึก​จาก​กล้อง​ใหม่
notice-no-camera = ไม่​มี​กล้อง​ให้​บันทึก
notice-recorded = บันทึก “{ $name }” ไว้​ใน { $folder } แล้ว
notice-record-failed = บันทึก​ไม่​ได้: { $error }

## Outside control: AI agents, through plaa --mcp

settings-allow-outside-control = อนุญาต​การควบคุม​จาก​ภายนอก
settings-allow-outside-control-note = เอ​เจนต์ AI เช่น Claude Code สามารถ​ดู​สิ่ง​ที่​กำลัง​เล่น​ใน plaa และ​ควบคุม plaa ได้​ผ่าน plaa --mcp โดย plaa จะ​ถาม​ก่อน​ทุกครั้งที่​มี​เอ​เจนต์​ใหม่
# $agents is a list of agent names, such as claude-code.
settings-allowed-agents = อนุญาต​แล้ว: { $agents }
settings-forget-agents = ลืม
settings-ask-before-note = ถาม​ก่อน​เมื่อ​เอ​เจนต์​จะ:
settings-ask-reading = ดู​สิ่ง​ที่​กำลัง​เล่น​หรือ​ภาพ
settings-ask-playing = ควบคุม​การ​เล่น เสียง หรือ​โหมด​เต็ม​หน้าจอ
settings-ask-opening = เปิด​ไฟล์​หรือ​ปิด​หน้าต่าง
settings-ask-editing = แก้ไข​หรือ​ส่งออก​ไฟล์
# $agent is the agent's name, such as Claude Code.
agent-prompt-title = อนุญาต​ให้ { $agent } ควบคุม plaa หรือไม่
agent-prompt-body = { $agent } ขอ​ใช้​การควบคุม​จาก​ภายนอก​ของ plaa เพื่อ​ดู​สิ่ง​ที่​กำลัง​เล่น​และ​ควบคุม plaa คุณ​ปิด​การควบคุม​จาก​ภายนอก​ได้​ใน​การ​ตั้งค่า
agent-prompt-allow = อนุญาต
agent-prompt-deny = ไม่​อนุญาต
# The prompt before an agent's tool runs; $agent is the agent's name.
agent-ask-read = อนุญาต​ให้ { $agent } ดู​สิ่ง​ที่​กำลัง​เล่น​ที่นี่​หรือไม่
agent-ask-play = อนุญาต​ให้ { $agent } ควบคุม​การ​เล่น​ที่นี่​หรือไม่
agent-ask-open = อนุญาต​ให้ { $agent } เปิด​หรือ​ปิด​หน้าต่าง​หรือไม่
agent-ask-edit = อนุญาต​ให้ { $agent } แก้ไข​หรือ​ส่งออก​ที่นี่​หรือไม่
agent-working = { $agent } กำลัง​ทำงาน…
# $tool is the name of what the agent asks to do, such as Seek.
agent-ask-body = { $agent } ขอ​ใช้ “{ $tool }” คุณ​เลือก​ได้​ใน​การ​ตั้งค่า​ว่า​จะ​ให้ plaa ถาม​เรื่อง​ใด​บ้าง

## Casting to a TV or speaker on the network

cast-looking = กำลัง​ค้นหา​ทีวี​และ​ลำโพง…
cast-none = ไม่​พบ​ทีวี ลำโพง หรือ Chromecast
# $renderer is the TV's or speaker's name.
cast-stop = หยุด​เล่น​บน { $renderer }
notice-casting = กำลัง​เล่น​บน { $renderer }
notice-cast-failed = เล่น​บน { $renderer } ไม่​ได้: { $reason }
cast-web-page = ยัง​แคสต์​หน้า​เว็บ​ไม่​ได้: ให้​เปิด​ที่อยู่​ของ​วิดีโอ​นั้น​โดยตรง​แทน

## The assistant panel, and its models in Settings

assistant-add-another = เพิ่ม​โมเดล…
assistant-add-model = ผู้ช่วย​ต้อง​ใช้​โมเดล ได้แก่ โมเดล​บน​คลาวด์​พร้อม​คีย์ API หรือ​โมเดล​ภายใน​เครื่อง
assistant-ask = ถาม​เกี่ยวกับ​สิ่ง​ที่​กำลัง​เล่น
# $model is the model's name, as in assistant-problem-context.
assistant-compacted = แชท​เริ่ม​ยาว​เกิน​กว่า​ที่ { $model } จะ​อ่าน​ได้​ใน​ครั้ง​เดียว จึง​สรุป​ส่วน​ก่อนหน้า​ไว้ ผู้ช่วย​อาจ​กลับ​ไปดู​สิ่ง​ที่​เห็น​อีกครั้ง
assistant-compacting = กำลัง​สรุป​แชท​ก่อนหน้า
# A heading in the model menu for models on this computer; $provider is
# the server, such as Ollama.
assistant-group-local = { $provider } บน​คอมพิวเตอร์​เครื่อง​นี้
# A heading for models on another computer; $host is its address, such
# as 192.168.4.61.
assistant-group-remote = { $provider } ที่ { $host }
assistant-new-chat = แชท​ใหม่
assistant-no-model = เพิ่ม​โมเดล​ใน​การ​ตั้งค่า​ก่อน
assistant-open-settings = เพิ่ม​โมเดล
# Why the assistant's model did not answer. $model is the model's name,
# such as qwen3.8; $provider is who serves it, such as Anthropic or Ollama.
assistant-problem-context = บทสนทนา​ยาว​เกิน​กว่า​ที่ { $model } จะ​อ่าน​ได้​ใน​ครั้ง​เดียว เริ่ม​แชท​ใหม่ หรือ​เลือก​โมเดล​ที่​อ่าน​ได้​มากกว่า
assistant-problem-credit = { $provider } แจ้ง​ว่า​บัญชี​ไม่​มี​เครดิต บัญชี​ใหม่​ต้อง​ซื้อ​เครดิต​บน​เว็บไซต์​ของ { $provider } ก่อน​จึง​จะ​ใช้​คีย์​ได้ จากนั้น​ลอง​อีกครั้ง
assistant-problem-key = { $provider } ปฏิเสธ​คีย์ API ตรวจสอบ​คีย์​ใน​การ​ตั้งค่า
assistant-problem-model = { $provider } ไม่​มี​โมเดล​ชื่อ { $model } ตรวจสอบ​ชื่อ​ใน​การ​ตั้งค่า
# $message is what the provider said, untranslated.
assistant-problem-other = { $model } ไม่​ได้​ตอบ: { $message }
assistant-problem-rate = { $provider } ขอให้​ส่ง​คำขอ​ช้า​ลง ลอง​อีกครั้ง​ใน​อีกสักครู่
# $message is the provider's own words, untranslated, such as which limit
# was reached and when to try again.
assistant-problem-rate-said = { $provider } ขอให้​ส่ง​คำขอ​ช้า​ลง: { $message }
assistant-problem-refused = { $model } ปฏิเสธ​ที่จะ​ตอบ
assistant-problem-unavailable = { $provider } ไม่​ว่าง​หรือ​มีปัญหา ลอง​อีกครั้ง​ใน​อีกสักครู่
assistant-problem-unreachable = plaa เชื่อมต่อ​กับ { $provider } ไม่​ได้ ตรวจสอบ​การ​เชื่อมต่อ หรือ​ตรวจสอบ​ว่า​เซิร์ฟเวอร์​กำลัง​ทำงาน​อยู่
assistant-running = กำลัง​ทำงาน…
assistant-send = ส่ง
assistant-shortened = แชท​ยาว​เกิน​กว่า​ที่ { $model } จะ​อ่าน​ได้​ใน​ครั้ง​เดียว จึง​ตัด​ผลลัพธ์​ของ​เครื่องมือ​ก่อนหน้า​ออก ผู้ช่วย​อาจ​กลับ​ไปดู​สิ่ง​ที่​เห็น​อีกครั้ง
assistant-stop = หยุด
assistant-stopped = หยุด​แล้ว
# $model is the model's name, such as claude-sonnet-5.
assistant-switched = กำลัง​คุย​กับ { $model }
assistant-thinking = กำลัง​คิด…
# Folded away above a reply: what the model thought before it.
assistant-thoughts = ความคิด
assistant-title = ผู้ช่วย
settings-assistant-add = เพิ่ม​โมเดล
settings-assistant-add-button = เพิ่ม
# $model is the model's name.
settings-assistant-added = { $model } ตอบกลับ​แล้ว​และ​ถูก​เพิ่ม​แล้ว
settings-assistant-added-tag = เพิ่ม​แล้ว
# $example is an address, such as http://localhost:11434.
settings-assistant-address = ที่อยู่ เช่น { $example }
settings-assistant-change-key = เปลี่ยน​คีย์
# The menu entry for a server that speaks OpenAI's API.
settings-assistant-compatible = เซิร์ฟเวอร์​ที่​เข้ากันได้​กับ OpenAI
# The menu of how much a local model reads at once.
settings-assistant-context = บริบท
settings-assistant-context-note = ค่าที่​มากขึ้น​ทำให้​ผู้ช่วย​จดจำ​แชท​ได้​มากขึ้น แต่​โมเดล​จะ​ใช้​หน่วยความจำ​มากขึ้น​และ​อาจ​ตอบ​ช้า​ลง
# $thousands is the size in thousands of tokens, such as 32.
settings-assistant-context-size = { $thousands }K โท​เค็น
# Opens the provider's page that fixes the problem shown, such as billing.
settings-assistant-fix-it = เปิด​หน้า​เว็บ
# $provider is a local server, such as Ollama; $address is where it answered.
settings-assistant-found-at = { $provider } กำลัง​ทำงาน​อยู่​ที่ { $address }
settings-assistant-found-none = { $provider } ยัง​ไม่​มี​โมเดล ดาวน์โหลด​โมเดล​ด้วย { $provider } แล้ว​ค้นหา​อีกครั้ง
settings-assistant-get-key = รับ​คีย์ API
settings-assistant-get-server = รับ { $provider }
settings-assistant-in-use = กำลัง​ใช้
settings-assistant-key = คีย์ API
# $error is what the keychain said.
settings-assistant-key-failed = ไม่​สามารถ​เก็บ​คีย์​ไว้​ใน​พวงกุญแจ​ได้: { $error }
settings-assistant-key-kept = คีย์ { $provider } ของ​คุณ​เก็บ​ไว้​ใน​พวงกุญแจ​ของ​ระบบ
settings-assistant-key-needed = โมเดล​นี้​ต้อง​ใช้​คีย์ API
settings-assistant-key-refused = { $provider } ปฏิเสธ​คีย์​นี้ ตรวจสอบ​ว่า​คัดลอก​คีย์​มา​ครบถ้วน​และ​มาจาก​บัญชี​ที่​ถูกต้อง
# $provider is a cloud provider, such as Anthropic.
settings-assistant-key-where = สร้าง​คีย์​บน​เว็บไซต์​ของ { $provider } แล้ว​วาง​ที่นี่
settings-assistant-look-again = ค้นหา​อีกครั้ง
settings-assistant-looking = กำลัง​ค้นหา​โมเดล…
# $example is a model name, such as claude-sonnet-5-5.
settings-assistant-model = โมเดล เช่น { $example }
settings-assistant-no-server = plaa ไม่​พบ { $provider } ที่ทำงาน​อยู่​บน​คอมพิวเตอร์​เครื่อง​นี้ เริ่ม { $provider } หรือ​ใส่​ที่อยู่​ด้านล่าง
settings-assistant-https = บน Android นั้น plaa เชื่อมต่อ​กับ { $provider } ผ่าน https เท่านั้น ใส่​ที่อยู่​ที่​ขึ้นต้น​ด้วย https:// ด้านล่าง และ​ตรวจสอบ​ว่า​เซิร์ฟเวอร์​ทำงาน​อยู่
settings-assistant-no-tools = ใช้​เครื่องมือ​ไม่​ได้ ซึ่ง​ผู้ช่วย​จำเป็นต้อง​ใช้
settings-assistant-none = ยัง​ไม่​มี​โมเดล เพิ่ม​ได้​ด้านล่าง โมเดล​ภายใน​เครื่อง เช่น โมเดล​ของ Ollama จะ​ทำงาน​อยู่​บน​คอมพิวเตอร์​เครื่อง​นี้​เท่านั้น ส่วน​โมเดล​บน​คลาวด์​ต้อง​ใช้​คีย์ API จาก​ผู้ให้บริการ
settings-assistant-note = โมเดล​ที่​แผง​ผู้ช่วย​ใช้งาน​ได้ คีย์​จะ​เก็บ​ไว้​ใน​พวงกุญแจ​ของ​ระบบ
# Shows the address field, to use a server on another computer.
settings-assistant-other-address = ใช้​ที่อยู่​อื่น
settings-assistant-recommended = แนะนำ
settings-assistant-remove = เอา​ออก
settings-assistant-sees = ดู​รูปภาพ​ได้
settings-assistant-trying = กำ​ลังลอง…
settings-assistant-use = ใช้
settings-assistant-use-key = ดำเนินการ​ต่อ
settings-assistant-uses-tools = ใช้​เครื่องมือ​ได้
