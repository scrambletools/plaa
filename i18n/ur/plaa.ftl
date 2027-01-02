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
language-name = اردو

## Common

app-name = plaa
common-cancel = منسوخ کریں
common-close = بند کریں
common-more = مزید

## Command line

usage-help =
    استعمال: plaa [FILE OR ADDRESS]...

    ویڈیو اور آڈیو فائلیں، اور https://example.com/live.m3u8 جیسے پتوں پر
    اسٹریمز چلائیں۔ ہر ایک چلتے ہوئے plaa کی ایک ونڈو میں کھلتی ہے، جو
    ضرورت ہو تو شروع ہو جاتا ہے۔

    اختیارات:
      -h, --help        یہ مدد دکھائیں
      -V, --version     ورژن دکھائیں
          --interfaces  وائرڈ انٹرفیسز دکھائیں، اور یہ کہ کیا plaa ان پر AVB
                        اسٹریمز بھیج سکتا ہے
          --mcp         stdin اور stdout پر MCP فراہم کریں، تاکہ AI ایجنٹ دیکھ سکیں
                        کہ چلتا ہوا plaa کیا چلا رہا ہے، اور اسے کنٹرول کر سکیں

## Start window

start-hint = کوئی ویڈیو یا آڈیو فائل، اسٹریم یا ویب ویڈیو کھولیں۔
start-open = کھولیں
start-open-address = پتہ کھولیں
# Opens a list of the talkers on the AVB network to listen to.
start-connect = کنیکٹ کریں

## Actions, as buttons, tooltips and menus name them

action-open = کھولیں
action-open-address = پتہ کھولیں
open-file = فائل کھولیں…
open-address = پتہ کھولیں…
action-settings = ترتیبات
action-info = انسپکٹر
action-loop = لوپ
action-screenshot = فریم بطور تصویر محفوظ کریں
action-play = چلائیں
action-pause = موقوف کریں
# $seconds is how far the button moves, such as 10.
action-back = { $seconds } سیکنڈ پیچھے
action-forward = { $seconds } سیکنڈ آگے
action-mute = آواز بند کریں
action-unmute = آواز چالو کریں
action-speed = رفتار
action-tracks = آڈیو اور سب ٹائٹلز
action-full-screen = پوری اسکرین
action-playlist = پلے لسٹ
action-chapters = ابواب
action-picture-in-picture = تصویر میں تصویر
action-previous = پچھلا
action-next = اگلا
action-exit-full-screen = پوری اسکرین سے باہر نکلیں
action-quality = معیار
action-visualizer = ویژولائزر
action-network = نیٹ ورک آڈیو
action-cast = کاسٹ کریں
action-connect = کنیکٹ کریں
action-assistant = اسسٹنٹ

## What a sound file shows under its cover

visualizer-spectrum = اسپیکٹرم
visualizer-waveform = ویوفارم
visualizer-prism = پرزم
visualizer-cover = صرف کور

## The floating controls

overlay-keep-shown = کنٹرولز ایک جگہ جما کر رکھیں
overlay-auto-hide = کنٹرولز کو تصویر کے اوپر تیرنے دیں

## Audio and subtitle tracks

tracks-audio = آڈیو
tracks-subtitles = سب ٹائٹلز
tracks-off = بند
# A track the file gives no name or language, by its number.
tracks-numbered = ٹریک { $number }

## The qualities a stream or a web video comes in

# A picture's height in lines, as qualities are named: 1080p.
quality-lines = { $lines }p
quality-audio-only = صرف آڈیو

## Inspector

info-title = انسپکٹر
playlist-title = پلے لسٹ
chapters-numbered = باب { $number }
info-file = فائل
info-name = نام
info-address = پتہ
info-folder = فولڈر
info-size = سائز
info-format = فارمیٹ
info-duration = دورانیہ
info-bit-rate = بٹ ریٹ
info-video = ویڈیو
info-audio = آڈیو
info-codec = کوڈیک
info-dimensions = ابعاد
info-frame-rate = فریم ریٹ
info-frames-per-second = { $rate } فریم فی سیکنڈ
info-pixel-format = پکسل فارمیٹ
info-decoding = ڈی کوڈنگ
# $api is the graphics card interface, such as vaapi or d3d11va.
info-decoding-hardware = گرافکس کارڈ ({ $api })
info-decoding-software = پروسیسر
info-sample-rate = سیمپل ریٹ
info-hertz = { $rate } Hz
info-channels = چینلز
info-language = زبان
info-no-sound = کوئی آواز نہیں
info-tags = ٹیگز
# For a stream plaa listens to on the network: the talker sending it, and
# the stream as it comes.
info-talker = ٹاکر
info-stream = اسٹریم
# The talker's listeners other than plaa.
info-other-listeners = دوسرے لسنرز
# The stream's SR class, A or B, by how often its frames come.
info-sr-class = SR کلاس
# Over the talker's formats to change to: its other listeners do not take
# the new one.
info-format-cuts-off = نئے فارمیٹ سے { $count ->
        [one] ٹاکر کا دوسرا لسنر منقطع ہو جائے گا۔
       *[other] ٹاکر کے { $count } دوسرے لسنرز منقطع ہو جائیں گے۔
    }

## Dialogs

dialog-open = کھولیں
dialog-filter-media = ویڈیو اور آڈیو
dialog-filter-all = تمام فائلیں
open-from-library = فوٹو لائبریری
open-from-files = فائلیں

address-title = پتہ کھولیں
address-note = ویڈیو والا کوئی ویب صفحہ، جیسے YouTube ویڈیو کا صفحہ، یا نیٹ ورک پر کوئی اسٹریم یا فائل، جیسے https://example.com/live.m3u8۔
address-label = پتہ
address-open = کھولیں
address-recent = حالیہ
address-forget = حالیہ سے ہٹائیں

## Notices

notice-dialog-failed = فائل ڈائیلاگ نہیں کھل سکا: { $error }
notice-screenshot-saved = “{ $name }” محفوظ ہو گیا۔
notice-screenshot-failed = تصویر محفوظ نہیں کی جا سکی: { $error }
notice-no-sound = آواز کے بغیر چل رہا ہے: { $reason }
notice-loop-from = { $time } سے لوپ۔ جہاں ختم کرنا ہو وہاں دوبارہ دبائیں۔
notice-loop-between = { $from } سے { $to } تک لوپ ہو رہا ہے۔
notice-loop-off = لوپ بند۔

## Errors, shown in place of what could not play

error-needs-yt-dlp = یہ ایک ویب صفحہ لگتا ہے۔ plaa ویب صفحات پر موجود ویڈیوز yt-dlp سے چلاتا ہے، جو انسٹال نہیں ہے۔
error-empty-list = اس فہرست میں چلانے کے لیے کچھ نہیں ہے۔

## Settings

settings-title = ترتیبات
settings-tab-appearance = ظاہری شکل
settings-tab-playback = پلے بیک
settings-tab-storage = اسٹوریج
settings-tab-network = نیٹ ورک
settings-tab-language = زبان
settings-tab-general = عمومی
settings-tab-agents = ایجنٹ
settings-tab-assistant = اسسٹنٹ
settings-version = plaa { $version } ({ $build })
settings-version-development = plaa { $version } (ڈیولپمنٹ بلڈ، { $build })
settings-privacy = رازداری کی پالیسی
settings-choose = منتخب کریں…

settings-appearance-system = سسٹم کے مطابق
settings-appearance-light = روشن
settings-appearance-dark = تاریک
settings-colors = رنگ
settings-system-accent = سسٹم کا ایکسنٹ رنگ استعمال کریں
settings-omarchy-note = رنگ “{ $theme }” کے ایکسنٹ رنگ سے بنائے جاتے ہیں۔
settings-system-accent-note = رنگ سسٹم کے ایکسنٹ رنگ سے بنائے جاتے ہیں۔
settings-system-accent-none = سسٹم میں کوئی ایکسنٹ رنگ نہیں ہے، اس لیے plaa نیچے منتخب کیا گیا رنگ استعمال کرتا ہے۔
settings-accent-chosen-note = رنگ نیچے منتخب کیے گئے رنگ سے بنائے جاتے ہیں۔
settings-controls = کنٹرولز
settings-overlay = تیرتے کنٹرولز
settings-overlay-note = ٹول بار اور پلے بیک کنٹرولز تصویر یا کور کے اوپر تیرتے ہیں، اور جب پوائنٹر رکا ہو یا ونڈو سے باہر ہو تو کھسک کر ہٹ جاتے ہیں۔
settings-overlay-delay = اتنی دیر بعد چھپائیں
settings-overlay-delay-note = کنٹرولز کے کھسک کر ہٹنے سے پہلے پوائنٹر چلتی ہوئی چیز پر کتنی دیر رکا رہے۔
settings-seconds = { $seconds } سیکنڈ
settings-transparency = شفافیت
settings-transparency-note = تیرتے کنٹرولز میں سے تصویر کتنی نظر آئے۔
settings-percent = { $percent }%
settings-corner-radius = کونوں کی گولائی
settings-corner-radius-note = ڈائیلاگز اور تیرتے کنٹرولز کے لیے۔
settings-pixels = { $pixels } پکسل
settings-animations = اینیمیشنز
settings-animations-note = کھسکتی بارز اور پینلز، پھیلتے ڈائیلاگز اور لچکدار بٹن۔
settings-animations-reduced = جب سسٹم کم حرکت کا تقاضا کرے تو بند رہتی ہیں۔

settings-hardware = گرافکس کارڈ استعمال کریں
settings-hardware-note = ویڈیو کی ڈی کوڈنگ اور برآمدات کی انکوڈنگ اسی پر ہوتی ہے: کم بجلی لگتی ہے، بڑی ویڈیوز روانی سے چلتی ہیں اور برآمد تیزی سے ہوتی ہے۔ اس کے بعد کھولی گئی فائلوں پر لاگو ہوتا ہے۔
settings-audio-device = آواز کا آؤٹ پٹ
settings-audio-device-system = سسٹم ڈیفالٹ
settings-microphone-note = آواز کی ریکارڈنگز اپنی آواز اسی سے لیتی ہیں، اور اسکرین اور کیمرا ریکارڈنگز بھی جب وہ آواز ریکارڈ کریں۔
settings-camera-note = کیمرا ریکارڈنگز اپنی تصویر اسی سے لیتی ہیں۔
settings-camera-full = مکمل ریزولوشن میں ریکارڈ کریں
settings-camera-full-note = زیادہ سے زیادہ 1080p کے بجائے کیمرا جتنی بڑی تصویر دے سکے، 4K تک، اتنی بڑی ریکارڈ کرتا ہے۔ فائلیں بڑی ہو جاتی ہیں، اور سست ڈیوائس پر کچھ تصویریں رہ سکتی ہیں۔
settings-resume = جہاں چھوڑا تھا وہیں سے جاری رکھیں
settings-resume-note = فائلیں وہیں سے شروع ہوتی ہیں جہاں آخری بار بند کرتے وقت تھیں۔
settings-folder-playlists = فولڈر کی دوسری فائلیں چلائیں
settings-folder-playlists-note = ایک فائل کھولنے سے اس کے فولڈر کی دوسری فائلیں فہرست میں آ جاتی ہیں، جو اس کے بعد چلتی ہیں۔
settings-streams = اسٹریمز اور ویب ویڈیوز
settings-stream-quality = معیار
settings-stream-quality-note = ان اسٹریمز اور ویب ویڈیوز کے لیے جو کئی معیاروں میں آتی ہیں۔ اس کے بعد کھلنے والی چیزوں پر لاگو ہوتا ہے۔
settings-quality-auto = خودکار، اسکرین جتنی اونچائی
settings-quality-best = بہترین
settings-web-pages = ویب ویڈیوز yt-dlp سے چلائیں
settings-web-pages-found = yt-dlp ایسے صفحات پر ویڈیو ڈھونڈ لیتا ہے جیسے YouTube کے۔
settings-web-pages-missing = yt-dlp انسٹال نہیں ہے۔ YouTube جیسے صفحات پر ویڈیوز چلانے کے لیے اسے انسٹال کریں۔
settings-default-app = ڈیفالٹ ایپ
settings-default-app-label = فائلیں plaa سے کھولیں
settings-default-app-note = plaa کو وہ ایپ بنائیں جو ویڈیو اور آواز کی فائلیں کھولتی ہے۔
settings-default-app-note-windows = Windows ڈیفالٹ ایپس صرف اپنی ترتیبات میں منتخب کرنے دیتا ہے۔ یہ بٹن وہاں plaa کا صفحہ کھولتا ہے۔
settings-default-app-note-macos = macOS ہر قسم کی الگ تصدیق مانگتا ہے: MP4، MOV، MKV، WebM، MP3، M4A، FLAC اور WAV۔
settings-default-app-status = { $total } میں سے { $set } اقسام کی فائلیں plaa سے کھلتی ہیں۔
settings-default-app-button = ڈیفالٹ بنائیں
settings-default-app-button-windows = ترتیبات کھولیں
settings-default-app-no-entry = plaa کا ڈیسک ٹاپ اندراج انسٹال نہیں ہے، اس لیے سسٹم اس سے فائلیں نہیں کھول سکتا۔ plaa کو کسی پیکیج سے انسٹال کریں۔
settings-default-app-no-bundle = plaa کو ڈیفالٹ بنانے کے لیے اسے plaa.app سے کھولیں۔
settings-default-app-failed = plaa کو ڈیفالٹ نہیں بنایا جا سکا: { $error }
settings-folders = فولڈرز
settings-sound-recordings = آواز کی ریکارڈنگز
settings-video-recordings = ویڈیو ریکارڈنگز
settings-screenshots = محفوظ کردہ فریمز
settings-phone = فون سے
settings-phone-sending = فون سے بھیجیں
settings-phone-sending-note = جب تک plaa کھلا ہے، اس نیٹ ورک پر کوئی بھی فون ایک ویب صفحے سے اسے ویڈیوز اور آواز بھیج سکتا ہے۔ ویڈیوز ویڈیو ریکارڈنگز کے فولڈر میں جاتی ہیں اور آواز، آواز کی ریکارڈنگز کے فولڈر میں۔ ہر فائل پہنچتے ہی چلنے لگتی ہے۔
settings-phone-open = فون پر ان میں سے کوئی ایک پتہ کھولیں، یا فون کا کیمرا کوڈ کی طرف کریں۔
settings-phone-copy = کاپی کریں
settings-phone-certificate = فون کا براؤزر خبردار کرتا ہے کہ صفحے کا سرٹیفکیٹ قابل اعتماد نہیں، کیونکہ اسے plaa نے خود بنایا ہے۔ صفحے پر آگے بڑھیں، اور دوبارہ آنے کے لیے اسے بک مارک کر لیں۔
# Keep the command as it is.
settings-phone-firewall = اس کمپیوٹر کی فائر وال فونز کو پورٹ { $port } تک نہیں آنے دیتی۔ انہیں اجازت دینے کے لیے یہ چلائیں: sudo ufw allow { $port }/tcp
# Keep phone-port and plaa.toml as they are.
settings-phone-not-started = plaa پورٹ { $port } پر صفحہ پیش نہیں کر سکا: { $reason }۔ اگر یہ پورٹ کوئی اور پروگرام استعمال کر رہا ہے تو plaa.toml میں phone-port کو کسی اور پورٹ پر سیٹ کریں۔
settings-phone-receiving = { $name } موصول ہو رہی ہے: { $percent }%
settings-phone-received = { $name } موصول ہو گئی
settings-phone-incomplete = { $name } پوری نہیں پہنچی۔
settings-phone-new-address = نیا پتہ
settings-phone-new-address-note = نیا پتہ بنانے سے پرانا پتہ ہر اس فون پر کام کرنا چھوڑ دیتا ہے جس نے اسے محفوظ کیا ہو۔
# The page the phone opens. Short, since phone screens are narrow.
phone-page-title = plaa کو بھیجیں
phone-page-intro = بھیجنے کے لیے ویڈیوز یا آواز چنیں۔ یہ پہنچتے ہی کمپیوٹر پر plaa میں چلنے لگتی ہیں۔
phone-page-pick = فائلیں چنیں
phone-page-waiting = انتظار میں
# $done and $total are sizes such as 12 MB.
phone-page-sending = بھیجی جا رہی ہے: { $total } میں سے { $done }
phone-page-sent = بھیج دی گئی
phone-page-keep-open = جب تک ہر فائل بھیج نہ دی جائے، یہ صفحہ کھلا رکھیں۔
phone-page-all-sent = سب بھیج دی گئیں۔
phone-page-not-media = plaa اس قسم کی فائل نہیں چلاتا۔
phone-page-too-big = یہ فائل بھیجنے کے لیے بہت بڑی ہے۔
phone-page-incomplete = یہ پوری نہیں پہنچی۔ اسے دوبارہ بھیجیں۔
phone-page-unreachable = کمپیوٹر سے رابطہ نہیں ہو سکا۔ دیکھیں کہ فون اسی نیٹ ورک پر ہو اور plaa کھلا ہو۔
phone-page-not-saved = کمپیوٹر اسے محفوظ نہیں کر سکا: { $reason }
phone-page-wrong-key = یہ پتہ پرانا ہو چکا ہے۔ وہ پتہ کھولیں جو plaa ترتیبات، اسٹوریج میں دکھاتا ہے۔
# The name a received file gets when the phone sent none.
phone-file-name = فون سے

settings-interface-language = انٹرفیس کی زبان
# The first entry of the language list.
settings-language-system = سسٹم کے مطابق
settings-track-languages = ٹریکس کی زبانیں
settings-track-languages-note = زبانوں کے کوڈ جیسے en یا fra، سب سے زیادہ پسندیدہ پہلے، کوما سے الگ کیے ہوئے۔ جب فائل میں یہ زبانیں ہوں تو plaa آڈیو اور سب ٹائٹلز انہی زبانوں میں چنتا ہے۔
settings-audio-languages = آڈیو
settings-subtitle-languages = سب ٹائٹلز
settings-update-held = اپ ڈیٹ ریکارڈنگ ختم ہونے تک انتظار کرے گا۔

## The AVB network, in Settings and the Network Audio sheet

settings-avb-interface = AVB انٹرفیس
settings-avb-interface-note = وہ وائرڈ پورٹ جس پر plaa، AVB اور Milan ٹاکرز اور لسنرز ڈھونڈتا ہے۔ بھیجنے کے لیے PTP ہارڈویئر کلاک والا پورٹ درکار ہے، جیسے Intel I210 کا۔
settings-avb-missing = AVB بند ہے، کیونکہ اس کے لیے درکار avb-endpointd اور gptpd انسٹال نہیں ہیں۔ plaa میں باقی سب کچھ ان کے بغیر چلتا ہے۔ دونوں plaa.run سے لیں؛ انسٹال ہونے پر AVB کی ترتیبات یہاں نظر آئیں گی۔
settings-avb-off = بند
# An interface plaa can list streams on but not send from.
settings-avb-no-clock = { $interface } (صرف فہرست: PTP کلاک نہیں)
settings-avb-off-mac = { $interface } (صرف فہرست: AVB بند ہے)
settings-avb-interface-note-mac = وہ وائرڈ پورٹ جس پر plaa، AVB اور Milan ٹاکرز اور لسنرز ڈھونڈتا ہے۔ بھیجنا اس Mac کی اپنی AVB اینٹٹی کے ذریعے ہوتا ہے، جس کے لیے Audio MIDI Setup کے Network Device Browser میں اس پورٹ کے لیے AVB آن ہونا ضروری ہے۔
settings-avb-talker-note-mac = plaa آخری بار چلنے والی ونڈو کی آواز اس Mac کی اپنی AVB اینٹٹی کے ذریعے اس سے جڑے لسنرز کو بھیجتا ہے۔
settings-avb-talker = جو چل رہا ہے وہ بھیجیں
settings-avb-talker-note = plaa ایک Milan ٹاکر بن جاتا ہے، اور آخری بار چلنے والی ونڈو کی آواز اس سے جڑے لسنرز کو بھیجتا ہے۔
settings-avb-video-input = یہاں بھیجی گئی ویڈیو دکھائیں
settings-avb-video-input-note = اس کمپیوٹر کو نیٹ ورک پر ایک ویڈیو ان پٹ ملتا ہے۔ جب کوئی کنٹرولر اس سے کیمرا جوڑتا ہے تو plaa کیمرا ایک ونڈو میں دکھاتا ہے، اور ونڈو بند کرنے سے کنکشن ختم ہو جاتا ہے۔
settings-avb-wake = اسٹریم جڑنے پر کھولیں
settings-avb-wake-note = جب plaa بند ہو اور کوئی کنٹرولر اس کمپیوٹر سے کوئی اسٹریم جوڑے، تو plaa اسے چلانے کے لیے کھلتا ہے: “جو چل رہا ہے وہ بھیجیں” آن ہو تو آواز، اور “یہاں بھیجی گئی ویڈیو دکھائیں” آن ہو تو ویڈیو۔
# $stream is the stream's name, as "Call"; $error is the sound
# device's own words, as avb-endpointd gives them, often in English.
settings-avb-audio-error-output = { $stream } خاموشی بھیج رہا ہے: { $error }
settings-avb-audio-error-input = { $stream } کہیں نہیں چل رہا: { $error }
settings-camera-sharing = کیمرا شیئرنگ
settings-camera-sharing-note = جب تک شیئرنگ آن ہے، نیٹ ورک کے دوسرے آلات اس کمپیوٹر کے کیمرے سے جڑ سکتے ہیں۔ کال میں کیمرا بند کرنے سے کال ختم ہونے تک شیئرنگ بھی رک جاتی ہے۔
settings-camera-share = میرا کیمرا شیئر کریں
settings-camera-share-off = آف۔ کالیں اب بھی کیمرا استعمال کر سکتی ہیں۔
settings-camera-share-on = آن۔ کوئی نہیں دیکھ رہا۔
settings-camera-share-watched = آن۔ دیکھ رہے ہیں: { $names }۔
settings-camera-share-held = جب تک کال میں کیمرا بند ہے، رکا ہوا ہے۔
settings-camera-sharing-unplugged = ایسا کیمرا جو لگا ہوا نہیں
settings-camera-sharing-none = کوئی کیمرا لگا ہوا نہیں۔
settings-camera-sharing-old = { $interface } پر avb-endpointd کیمرا شیئر کرنے کے لیے بہت پرانا ہے۔ شیئر کرنے کے لیے اسے اپ ڈیٹ کریں۔
settings-mic-sharing = مائیک شیئرنگ
settings-mic-sharing-note = جب تک شیئرنگ آن ہے، نیٹ ورک کے دوسرے آلات اس کمپیوٹر کا مائیکروفون سن سکتے ہیں۔ کال میں خود کو میوٹ کرنے سے کال ختم ہونے تک شیئرنگ بھی خاموش رہتی ہے۔
settings-mic-share = میرا مائیکروفون شیئر کریں
settings-mic-share-off = آف۔ کالیں اب بھی مائیکروفون استعمال کر سکتی ہیں۔
settings-mic-share-on = آن۔ کوئی نہیں سن رہا۔
settings-mic-share-heard = آن۔ سن رہے ہیں: { $names }۔
settings-mic-share-held = جب تک آپ کال میں میوٹ ہیں، رکا ہوا ہے۔
settings-mic-sharing-unplugged = ایسا مائیکروفون جو لگا ہوا نہیں
settings-mic-sharing-old = { $interface } پر avb-endpointd مائیکروفون شیئر کرنے کے لیے بہت پرانا ہے۔ شیئر کرنے کے لیے اسے اپ ڈیٹ کریں۔
settings-sharing-no-interface = شیئر کرنے کے لیے اوپر ایک AVB انٹرفیس چنیں۔
settings-sharing-not-running = { $interface } پر avb-endpointd نہیں چل رہا۔ “جو چل رہا ہے وہ بھیجیں” آن کرنے سے یہ شروع ہوتا ہے۔
# plaa's name as a Milan entity, by default.
avb-could-not-start = { $interface } استعمال نہیں کیا جا سکا: { $error }
network-title = نیٹ ورک آڈیو
network-off = نیٹ ورک پر چلانے کے لیے ترتیبات میں “جو چل رہا ہے وہ بھیجیں” آن کریں۔
network-blocked = نہیں بھیجا جا رہا: { $reason }
network-waiting = بھیجنے کے لیے تیار، کسی لسنر کے جڑنے کا انتظار ہے۔
network-sending = جڑے ہوئے لسنرز کو بھیجا جا رہا ہے۔
network-looking = لسنرز تلاش کیے جا رہے ہیں…
# gptpd keeps the network's time, which plaa's stream is sent by and
# listeners play it by. It is a program of its own, which plaa's and
# triib's releases offer.
network-ptp-starting = gptpd شروع ہو رہا ہے، جو وہ نیٹ ورک ٹائم رکھتا ہے جس کے مطابق plaa کی اسٹریم بھیجی جاتی ہے…
network-ptp-missing = gptpd نہیں چل رہا، اس لیے plaa کی اسٹریم کا نیٹ ورک ٹائم سے کوئی تعلق نہیں اور ممکن ہے لسنرز اسے نہ چلا سکیں۔ plaa یا triib کی ریلیزز سے gptpd انسٹال کریں۔
network-ptp-failed = gptpd نہیں چل رہا، اس لیے plaa کی اسٹریم کا نیٹ ورک ٹائم سے کوئی تعلق نہیں اور ممکن ہے لسنرز اسے نہ چلا سکیں: { $reason }
network-ptp-watching = gptpd نہیں چل رہا، اس لیے plaa کے پاس نیٹ ورک ٹائم نہیں اور ممکن ہے وہ نیٹ ورک سے آنے والی ویڈیو وقت پر نہ دکھا سکے۔ plaa یا triib کی ریلیزز سے gptpd انسٹال کریں۔
# This computer's clock as the network's grandmaster, the clock every
# other one follows, as gptpd ranks it: $priority1 is its priority1, a
# number from 0 to 254 where lower ranks higher, and $config the file
# that sets it.
network-clock-grandmaster = یہ کمپیوٹر نیٹ ورک کا ٹائم رکھتا ہے، اس کے گرینڈ ماسٹر کے طور پر (priority1 { $priority1 }، { $config } میں سیٹ)۔
network-clock-capable = یہ کمپیوٹر نیٹ ورک کا ٹائم رکھ سکتا ہے، اگر یہ پہلے نمبر پر آئے (priority1 { $priority1 }، { $config } میں سیٹ)۔
network-clock-never = یہ کمپیوٹر کبھی نیٹ ورک کا ٹائم نہیں رکھتا (priority1 255، { $config } میں سیٹ)۔
network-no-listeners = نیٹ ورک پر کوئی لسنر plaa کی آواز نہیں چلا سکتا۔
network-no-video-listeners = نیٹ ورک پر کوئی ویڈیو لسنر plaa کا کیمرا نہیں دکھا سکتا۔
avb-pipewire-alsa = pipewire-alsa انسٹال کریں تاکہ AVB اسٹریمز ساؤنڈ سرور کے مائیکروفون اور اسپیکرز استعمال کر سکیں۔
# A listener with several inputs: its name and the input's.
network-stream = { $entity }: { $stream }
network-play-on = { $listener } پر چلائیں
network-stop-on = { $listener } پر چلانا بند کریں
network-choose-format = { $listener } پر چلانے کے لیے فارمیٹ منتخب کریں
network-failed = کنکشن نہیں ہو سکا: { $reason }
# Under a listener on this computer, such as one of triib's entities, while
# triib's entity service is too old to pass plaa's stream to it.
network-choose = کوئی لسنر منتخب کریں تاکہ دیکھ سکیں کہ وہ اپنی اسٹریم کیسے لیتا ہے۔
network-no-sources = نیٹ ورک پر کوئی ٹاکر ایسے فارمیٹ میں نہیں بھیج رہا جو plaa چلاتا ہے، اور نہ ہی ایسے فارمیٹ پر بدل سکتا ہے۔
# $talker is a talker's name, or its name and its output's.
network-listen-stop = { $talker } کو سننا بند کریں
network-listen-lite = پورٹ AVB Lite پر چل رہا ہے، جو کوئی اسٹریم ریزرو نہیں کرتا: plaa صرف وہی چلاتا ہے جو ویسے بھی اس کمپیوٹر تک پہنچتا ہے۔

# The Connect menu: the talkers on the AVB network plaa can listen to,
# those sending in a format it plays, then those that change format.
connect-looking = ٹاکرز تلاش کیے جا رہے ہیں…
# plaa listens through its entity, which exists only while it sends.
connect-off = یہاں ٹاکرز کو سننے کے لیے ترتیبات میں “جو چل رہا ہے وہ بھیجیں” آن کریں۔
# $reason is why plaa's entity cannot run, as network-blocked gives it.
connect-blocked = plaa یہاں نہیں سن سکتا: { $reason }
connect-sending = ایسے فارمیٹ میں بھیج رہے ہیں جو plaa چلاتا ہے
connect-changing = ایسے فارمیٹ پر بدلیں گے جو plaa چلاتا ہے
connect-video = ویڈیو
connect-watch = { $talker } ({ $codec })
watch-finding = { $talker } کی اسٹریم تلاش کی جا رہی ہے…
watch-reserving = { $talker } کے بھیجنے کا انتظار…
watch-failed = { $talker } کی اسٹریم محفوظ نہیں کی جا سکتی: { $reason }
watch-blocked = plaa { $talker } کو نہیں دیکھ سکتا: { $reason }
# A talker that changes to $format for plaa, under connect-changing.
connect-change = { $talker }، { $format } میں
connect-change-cuts-off = { $talker }، { $format } میں، جس سے { $count ->
        [one] اس کا دوسرا لسنر منقطع ہو جائے گا
       *[other] اس کے { $count } دوسرے لسنرز منقطع ہو جائیں گے
    }

# The listener chosen: how its input takes its stream. A reservation is
# the bandwidth the network sets aside for a stream.
network-status = حالت
network-not-connected = جڑا ہوا نہیں
network-from = { $stream } سے
network-from-receiving = { $stream } سے، وصول ہو رہا ہے
network-from-waiting = { $stream } سے، ٹاکر کا انتظار ہے
network-from-failed = { $stream } سے، ٹاکر کی ریزرویشن ناکام ہو گئی: { $reason }
# Whether the listener's media clock follows the stream's.
network-media-clock = میڈیا کلاک
network-locked = اسٹریم سے لاک ہے
network-not-locked = لاک نہیں
network-format = فارمیٹ
# The formats both the listener and plaa's stream can be in.
network-formats = وہ فارمیٹس جو یہ plaa سے لے سکتا ہے
# A stream's ID, as in 0xd111e597f5440000.
network-stream-id = اسٹریم ID
# The MAC address the stream is sent to.
network-destination = منزل
# How long the stream's frames take to reach the listener, as the
# switches on the way add it up.
network-latency = لیٹنسی
network-microseconds = { $time } µs
network-frames = موصول ہونے والے فریمز
# Frames that came with a sequence number other than the next, as when
# some were lost.
network-out-of-sequence = ترتیب سے ہٹے ہوئے فریمز
# How often the stream stopped coming while it was taken.
network-interrupted = رکاوٹیں
# Frames that came after, or long before, their time to be played.
network-late = دیر سے آنے والے فریمز
network-early = وقت سے پہلے آنے والے فریمز
network-entity-id = اینٹٹی ID

# Why a stream's reservation failed, by the MSRP failure codes of IEEE
# 802.1Q (35.2.2.8.7). A bridge is an AVB switch; the egress port is the
# port a stream leaves a bridge by.
msrp-failure-1 = ناکافی بینڈوڈتھ
msrp-failure-2 = برج کے ناکافی وسائل
msrp-failure-3 = ٹریفک کلاس کے لیے ناکافی بینڈوڈتھ
msrp-failure-4 = اسٹریم ID کسی دوسرے ٹاکر کے زیرِ استعمال ہے
msrp-failure-5 = منزل کا پتہ پہلے سے زیرِ استعمال ہے
msrp-failure-6 = زیادہ درجے والی اسٹریم نے جگہ لے لی
msrp-failure-7 = رپورٹ کردہ لیٹنسی بدل گئی ہے
msrp-failure-8 = باہر جانے والا پورٹ AVB کے قابل نہیں
msrp-failure-9 = کوئی دوسرا منزل کا پتہ استعمال کریں
msrp-failure-10 = MSRP وسائل ختم ہو گئے
msrp-failure-11 = MMRP وسائل ختم ہو گئے
msrp-failure-12 = منزل کا پتہ محفوظ نہیں کیا جا سکتا
msrp-failure-13 = ترجیح SR کلاس کی ترجیح نہیں ہے
msrp-failure-14 = فریمز میڈیم کے لیے بہت بڑے ہیں
msrp-failure-15 = فین اِن پورٹ کی حد پوری ہو گئی
msrp-failure-16 = رجسٹرڈ اسٹریم کی پہلی ویلیو بدل گئی
msrp-failure-17 = باہر جانے والے پورٹ پر VLAN بلاک ہے
msrp-failure-18 = باہر جانے والے پورٹ پر VLAN ٹیگنگ بند ہے
msrp-failure-19 = SR کلاس کی ترجیح مماثل نہیں
msrp-failure-unknown = نامعلوم وجہ
# $bridge is the MAC address of the bridge reporting the failure.
msrp-failure-at = { $reason }، برج { $bridge } پر

## The macOS menu bar

menu-about = plaa کے بارے میں
menu-settings = ترتیبات…
menu-services = خدمات
menu-hide = plaa چھپائیں
menu-hide-others = دیگر چھپائیں
menu-show-all = سب دکھائیں
menu-quit = plaa بند کریں
menu-file = فائل
menu-open = کھولیں…
menu-open-address = پتہ کھولیں…
menu-close = ونڈو بند کریں
menu-edit = ترمیم
menu-cut = کاٹیں
menu-copy = کاپی کریں
menu-paste = چسپاں کریں
menu-select-all = سب منتخب کریں
menu-undo = کالعدم کریں
menu-redo = دوبارہ کریں
menu-trim = تراشیں…
menu-split = کلپ تقسیم کریں
menu-rotate-left = بائیں گھمائیں
menu-rotate-right = دائیں گھمائیں
menu-flip-horizontal = افقی پلٹیں
menu-flip-vertical = عمودی پلٹیں
menu-revert = اصل پر بحال کریں
menu-export = برآمد کریں…
menu-view = منظر
menu-playback = پلے بیک
menu-play-pause = چلائیں یا موقوف کریں
menu-to-start = شروع پر جائیں
menu-previous-chapter = پچھلا باب
menu-next-chapter = اگلا باب
menu-faster = تیز
menu-slower = آہستہ
menu-normal-speed = عام رفتار
menu-ab-loop = دو نقطوں کے درمیان لوپ
menu-previous-frame = پچھلا فریم
menu-next-frame = اگلا فریم
menu-volume-up = آواز بلند کریں
menu-volume-down = آواز دھیمی کریں
menu-mute = آواز بند یا چالو کریں
menu-next-subtitles = اگلے سب ٹائٹلز
menu-next-audio = اگلا آڈیو ٹریک
menu-window = ونڈو
menu-minimize = چھوٹا کریں
menu-zoom = زوم
menu-bring-all-to-front = سب کو سامنے لائیں

## Editing

action-edit = ترمیم کریں
title-edited = { $name } (ترمیم شدہ)
edit-trim = تراشیں
edit-trim-apply = تراشیں
edit-split = کلپ تقسیم کریں
edit-remove-clip = کلپ ہٹائیں
edit-done = ہو گیا
edit-rotate-left = بائیں گھمائیں
edit-rotate-right = دائیں گھمائیں
edit-flip-horizontal = افقی پلٹیں
edit-flip-vertical = عمودی پلٹیں
edit-undo = کالعدم کریں
edit-redo = دوبارہ کریں
edit-revert = اصل پر بحال کریں
action-export = برآمد کریں

## Exporting

export-title = برآمد کریں
export-format = فارمیٹ
export-size = سائز
export-h264 = H.264
export-hevc = HEVC
export-av1 = AV1
export-gif = GIF
export-gif-note = آواز کے بغیر، فی سیکنڈ زیادہ سے زیادہ { $rate } تصاویر؛ لوپ میں چلتی ہے
export-audio-only = صرف آواز
export-size-original = { $lines }p، جیسا ہے ویسا
export-on-graphics-card = گرافکس کارڈ پر انکوڈ ہوتا ہے ({ $api })
export-on-processor = پروسیسر پر انکوڈ ہوتا ہے، جس میں زیادہ وقت لگتا ہے
export-no-encoder = اس فارمیٹ کا کوئی انکوڈر یہاں نہیں کھلتا
export-checking = انکوڈر تلاش کیا جا رہا ہے…
export-sound-format = آواز کا فارمیٹ
export-quality = معیار
export-aac = AAC
export-mp3 = MP3
export-opus = Opus
export-flac = FLAC
export-alac = ALAC
export-wav = WAV
export-aac-note = کمپریسڈ؛ تقریباً ہر جگہ چلتا ہے، Apple کے آلات سمیت
export-mp3-note = کمپریسڈ؛ ہر جگہ چلتا ہے
export-opus-note = کمپریسڈ؛ اپنے سائز کے لحاظ سے بہترین آواز، اگرچہ ہر پلیئر اسے نہیں چلاتا
export-flac-note = بغیر نقصان: آواز بالکل ویسی ہی جیسی ہے، ایک کھلے فارمیٹ میں
export-alac-note = بغیر نقصان: آواز بالکل ویسی ہی جیسی ہے، اس طرح جیسے Apple کے آلات اسے چلاتے ہیں
export-wav-note = غیر کمپریسڈ: آواز بالکل ویسی ہی جیسی ہے، سب سے بڑی فائلوں میں
export-kilobits = { $rate } kb/s
export-bits = { $bits } بٹ
export-rate-lower = { $rate } kHz پر محفوظ ہوتا ہے، فائل کے { $file } kHz سے کم
export-choose = برآمد کریں…
export-name = { $name } برآمد
export-name-edited = { $name } ترمیم شدہ
export-progress = “{ $name }” برآمد ہو رہا ہے
export-stop = برآمد کرنا روکیں
notice-exported = “{ $name }” برآمد ہو گیا
notice-export-stopped = برآمد کرنا رک گیا
notice-export-failed = برآمد نہیں کیا جا سکا: { $error }
close-title = برآمد کیے بغیر بند کریں؟
close-unexported = “{ $name }” میں کی گئی تبدیلیاں ضائع ہو جائیں گی، جب تک آپ انہیں برآمد نہ کریں۔
close-exporting = “{ $name }” کی برآمد رک جائے گی، اور اب تک جو لکھا گیا ہے وہ ضائع ہو جائے گا۔
close-anyway = بند کریں
close-quit-anyway = باہر نکلیں

## Recording

record-title = آواز کی ریکارڈنگ
record-file-name = آواز کی ریکارڈنگ
record-start = ریکارڈ کریں
record-stop = ریکارڈنگ روکیں
record-no-input = کوئی مائیکروفون نہیں
record-microphone = مائیکروفون
record-default-microphone = سسٹم کا ڈیفالٹ
record-playing = جو کمپیوٹر چلا رہا ہے
record-mono = مونو
record-stereo = اسٹیریو
record-channels = { $count } چینلز
# The input's sample rate and channels, as "48 kHz · stereo".
record-input-format = { $rate } kHz · { $channels }
record-input-format-lowered = { $rate } kHz · { $channels }، { $saved } kHz پر محفوظ
action-record-sound = آواز ریکارڈ کریں
open-record-sound = نئی آواز کی ریکارڈنگ
start-record-sound = آواز ریکارڈ کریں
menu-record-sound = نئی آواز کی ریکارڈنگ
record-screen-title = اسکرین ریکارڈنگ
record-screen-file-name = اسکرین ریکارڈنگ
record-screen-whole = اسکرین
record-screen-number = اسکرین { $number }
record-screen-main = اسکرین { $number } (مرکزی)
record-screens = اسکرینز
record-windows = ونڈوز
record-screen-what = کیا ریکارڈ کریں
# The most pictures a second a screen recording keeps, as "60 fps".
record-rate = { $rate } fps
record-rate-every = ہر تصویر
record-rate-tip = فی سیکنڈ تصاویر
# The recording's size, and the pictures it dropped as the encoder fell
# behind, as "12.3 MB · 4 dropped".
record-dropped = { $count ->
    [one] { $size } · { $count } چھوٹ گئی
   *[other] { $size } · { $count } چھوٹ گئیں
}
record-screen-window = ونڈو
# What is shared and its size, as "Whole screen · 3840 × 2160".
record-screen-size = { $what } · { $width } × { $height }
record-screen-ended = اب شیئر نہیں ہو رہا
record-screen-again = دوبارہ منتخب کریں
record-screen-failed = اسکرین ریکارڈ نہیں کی جا سکی
record-sound = آواز
record-no-sound = کوئی آواز نہیں
# How much louder the input is taken, for a quiet microphone.
record-gain = زیادہ بلند
record-gain-value = +{ $decibels } dB
record-level-automatically = سطح خود بخود برابر کریں
record-hide-title = ریکارڈنگ کے دوران plaa چھپ جاتا ہے
record-hide-tray = ریکارڈنگ روکنے کے لیے اس سرخ نقطے پر کلک کریں جو plaa ٹرے میں دکھاتا ہے، یا plaa دوبارہ کھولیں۔
record-hide-reopen = ریکارڈنگ روکنے کے لیے plaa دوبارہ کھولیں۔
record-hide-start = ریکارڈنگ شروع کریں
record-tray-title = plaa اسکرین ریکارڈ کر رہا ہے
record-tray-tip = ریکارڈنگ روکنے کے لیے کلک کریں
action-record-screen = اسکرین ریکارڈ کریں
open-record-screen = نئی اسکرین ریکارڈنگ
start-record-screen = اسکرین ریکارڈ کریں
menu-record-screen = نئی اسکرین ریکارڈنگ
record-camera-title = کیمرا ریکارڈنگ
record-camera-file-name = کیمرا ریکارڈنگ
record-camera = کیمرا
record-camera-failed = کیمرا نہیں کھولا جا سکا
record-name-title = ریکارڈنگ کا نام رکھیں
record-name-note = یہ { $folder } میں “{ $name }” کے نام سے محفوظ ہے۔
record-name-label = نام
record-name-keep = رہنے دیں
record-name-rename = نام بدلیں
record-name-taken = وہاں “{ $name }” نام کی فائل پہلے سے موجود ہے۔
record-name-invalid = نام میں ان میں سے کوئی نہیں ہو سکتا: / \ : * ? " < > |
record-name-failed = نام نہیں بدلا جا سکا: { $error }
action-record-camera = کیمرا ریکارڈ کریں
open-record-camera = نئی کیمرا ریکارڈنگ
start-record-camera = کیمرا ریکارڈ کریں
menu-record-camera = نئی کیمرا ریکارڈنگ
notice-no-camera = ریکارڈ کرنے کے لیے کوئی کیمرا نہیں ہے
notice-recorded = “{ $name }” { $folder } میں محفوظ ہو گیا
notice-record-failed = ریکارڈ نہیں کیا جا سکا: { $error }

## Outside control: AI agents, through plaa --mcp

settings-allow-outside-control = بیرونی کنٹرول کی اجازت دیں
settings-allow-outside-control-note = Claude Code جیسے AI ایجنٹ plaa --mcp کے ذریعے دیکھ سکتے ہیں کہ plaa میں کیا چل رہا ہے، اور اسے کنٹرول کر سکتے ہیں۔ ہر نئے ایجنٹ سے پہلے plaa پوچھتا ہے۔
# $agents is a list of agent names, such as claude-code.
settings-allowed-agents = اجازت یافتہ: { $agents }
settings-forget-agents = بھول جائیں
settings-ask-before-note = ایجنٹ کے یہ کام کرنے سے پہلے پوچھیں:
settings-ask-reading = جو چل رہا ہے یا تصویر دیکھنا
settings-ask-playing = پلے بیک، آواز یا پوری اسکرین کو کنٹرول کرنا
settings-ask-opening = فائل کھولنا یا ونڈو بند کرنا
settings-ask-editing = فائل میں ترمیم کرنا یا برآمد کرنا
# $agent is the agent's name, such as Claude Code.
agent-prompt-title = کیا { $agent } کو plaa کنٹرول کرنے کی اجازت دیں؟
agent-prompt-body = { $agent } plaa کا بیرونی کنٹرول استعمال کرنا چاہتا ہے، تاکہ دیکھ سکے کہ کیا چل رہا ہے اور اسے کنٹرول کر سکے۔ آپ بیرونی کنٹرول کو ترتیبات میں بند کر سکتے ہیں۔
agent-prompt-allow = اجازت دیں
agent-prompt-deny = اجازت نہ دیں
# The prompt before an agent's tool runs; $agent is the agent's name.
agent-ask-read = کیا { $agent } کو یہ دیکھنے دیں کہ یہاں کیا چل رہا ہے؟
agent-ask-play = کیا { $agent } کو یہاں پلے بیک کنٹرول کرنے دیں؟
agent-ask-open = کیا { $agent } کو ونڈو کھولنے یا بند کرنے دیں؟
agent-ask-edit = کیا { $agent } کو یہاں ترمیم یا برآمد کرنے دیں؟
agent-working = { $agent } کام کر رہا ہے…
# $tool is the name of what the agent asks to do, such as Seek.
agent-ask-body = { $agent } “{ $tool }” استعمال کرنا چاہتا ہے۔ plaa کن باتوں پر پوچھے، یہ ترتیبات میں منتخب کیا جاتا ہے۔

## Casting to a TV or speaker on the network

cast-looking = ٹی وی اور اسپیکرز تلاش کیے جا رہے ہیں…
cast-none = کوئی ٹی وی، اسپیکر یا Chromecast نہیں ملا۔
# $renderer is the TV's or speaker's name.
cast-stop = { $renderer } پر چلانا بند کریں
notice-casting = { $renderer } پر چل رہا ہے۔
notice-cast-failed = { $renderer } پر نہیں چلایا جا سکا: { $reason }
cast-web-page = ویب صفحات ابھی کاسٹ نہیں کیے جا سکتے: اس کے بجائے ویڈیو کا اپنا پتہ کھولیں۔

## The assistant panel, and its models in Settings

assistant-add-another = ماڈل شامل کریں…
assistant-add-model = اسسٹنٹ کو ایک ماڈل درکار ہے: اپنی API کلید کے ساتھ کلاؤڈ ماڈل، یا مقامی ماڈل۔
assistant-ask = جو چل رہا ہے اس کے بارے میں پوچھیں
# $model is the model's name, as in assistant-problem-context.
assistant-compacted = چیٹ اتنی لمبی ہو رہی تھی کہ { $model } اسے ایک ساتھ نہیں پڑھ سکتا، اس لیے اس کے پہلے حصے کا خلاصہ بنایا گیا۔ اسسٹنٹ جو دیکھ چکا ہے، اسے دوبارہ دیکھ سکتا ہے۔
assistant-compacting = پچھلی چیٹ کا خلاصہ بنایا جا رہا ہے
# A heading in the model menu for models on this computer; $provider is
# the server, such as Ollama.
assistant-group-local = اس کمپیوٹر پر { $provider }
# A heading for models on another computer; $host is its address, such
# as 192.168.4.61.
assistant-group-remote = { $host } پر { $provider }
assistant-new-chat = نئی چیٹ
assistant-no-model = پہلے ترتیبات میں ایک ماڈل شامل کریں۔
assistant-open-settings = ماڈل شامل کریں
# Why the assistant's model did not answer. $model is the model's name,
# such as qwen3.8; $provider is who serves it, such as Anthropic or Ollama.
assistant-problem-context = گفتگو اب اس سے بڑی ہو گئی ہے جتنا { $model } ایک ساتھ پڑھ سکتا ہے۔ نئی چیٹ شروع کریں، یا ایسا ماڈل چنیں جو زیادہ پڑھ سکے۔
assistant-problem-credit = { $provider } کے مطابق اکاؤنٹ میں کوئی کریڈٹ نہیں۔ نئے اکاؤنٹ کی کلید کام کرنے سے پہلے { $provider } کی سائٹ پر کچھ کریڈٹ خریدنا ضروری ہے؛ پھر دوبارہ کوشش کریں۔
assistant-problem-key = { $provider } نے API کلید قبول نہیں کی۔ اسے ترتیبات میں دیکھیں۔
assistant-problem-model = { $provider } کے پاس { $model } نام کا کوئی ماڈل نہیں۔ ترتیبات میں اس کا نام دیکھیں۔
# $message is what the provider said, untranslated.
assistant-problem-other = { $model } نے جواب نہیں دیا: { $message }
assistant-problem-rate = { $provider } رفتار کم کرنے کو کہہ رہا ہے۔ ذرا دیر بعد دوبارہ کوشش کریں۔
# $message is the provider's own words, untranslated, such as which limit
# was reached and when to try again.
assistant-problem-rate-said = { $provider } رفتار کم کرنے کو کہہ رہا ہے: { $message }
assistant-problem-refused = { $model } نے جواب دینے سے انکار کر دیا۔
assistant-problem-unavailable = { $provider } مصروف ہے یا اس میں کوئی مسئلہ ہے۔ ذرا دیر بعد دوبارہ کوشش کریں۔
assistant-problem-unreachable = plaa، { $provider } تک نہیں پہنچ سکا۔ اپنا کنکشن دیکھیں، یا یہ کہ سرور چل رہا ہے۔
assistant-running = چل رہا ہے…
assistant-send = بھیجیں
assistant-shortened = چیٹ اتنی لمبی تھی کہ { $model } اسے ایک ساتھ نہیں پڑھ سکتا، اس لیے پہلے کے ٹول نتائج چھوڑ دیے گئے۔ اسسٹنٹ جو دیکھ چکا ہے، اسے دوبارہ دیکھ سکتا ہے۔
assistant-stop = روکیں
assistant-stopped = روک دیا گیا۔
# $model is the model's name, such as claude-sonnet-5.
assistant-switched = اب { $model } سے بات ہو رہی ہے۔
assistant-thinking = سوچ رہا ہے…
# Folded away above a reply: what the model thought before it.
assistant-thoughts = خیالات
assistant-title = اسسٹنٹ
settings-assistant-add = ماڈل شامل کریں
settings-assistant-add-button = شامل کریں
# $model is the model's name.
settings-assistant-added = { $model } نے جواب دیا اور شامل ہو گیا۔
settings-assistant-added-tag = شامل
# $example is an address, such as http://localhost:11434.
settings-assistant-address = پتہ، جیسے { $example }
settings-assistant-change-key = کلید بدلیں
# The menu entry for a server that speaks OpenAI's API.
settings-assistant-compatible = OpenAI سے مطابقت رکھنے والا سرور
# The menu of how much a local model reads at once.
settings-assistant-context = سیاق
settings-assistant-context-note = زیادہ رکھنے سے اسسٹنٹ ایک چیٹ کا زیادہ حصہ یاد رکھ سکتا ہے، لیکن ماڈل زیادہ میموری لیتا ہے اور شاید آہستہ جواب دے۔
# $thousands is the size in thousands of tokens, such as 32.
settings-assistant-context-size = { $thousands }K ٹوکن
# Opens the provider's page that fixes the problem shown, such as billing.
settings-assistant-fix-it = صفحہ کھولیں
# $provider is a local server, such as Ollama; $address is where it answered.
settings-assistant-found-at = { $provider } { $address } پر چل رہا ہے۔
settings-assistant-found-none = { $provider } میں ابھی کوئی ماڈل نہیں۔ اس کے ذریعے ایک ڈاؤن لوڈ کریں، پھر دوبارہ تلاش کریں۔
settings-assistant-get-key = API کلید حاصل کریں
settings-assistant-get-server = { $provider } حاصل کریں
settings-assistant-in-use = زیرِ استعمال
settings-assistant-key = API کلید
# $error is what the keychain said.
settings-assistant-key-failed = کلید کی چین میں نہیں رکھی جا سکی: { $error }
settings-assistant-key-kept = آپ کی { $provider } کلید سسٹم کی کی چین میں رکھی گئی ہے۔
settings-assistant-key-needed = اس ماڈل کو API کلید درکار ہے۔
settings-assistant-key-refused = { $provider } نے یہ کلید قبول نہیں کی۔ دیکھیں کہ یہ پوری اور درست اکاؤنٹ سے کاپی کی گئی ہو۔
# $provider is a cloud provider, such as Anthropic.
settings-assistant-key-where = { $provider } کی سائٹ پر ایک کلید بنائیں اور اسے یہاں پیسٹ کریں۔
settings-assistant-look-again = دوبارہ تلاش کریں
settings-assistant-looking = ماڈل تلاش کیے جا رہے ہیں…
# $example is a model name, such as claude-sonnet-5-5.
settings-assistant-model = ماڈل، جیسے { $example }
settings-assistant-no-server = plaa کو اس کمپیوٹر پر کوئی { $provider } چلتا ہوا نہیں ملا۔ اسے شروع کریں، یا نیچے اس کا پتہ دیں۔
settings-assistant-https = Android پر plaa صرف https کے ذریعے { $provider } سے جڑتا ہے۔ نیچے https:// سے شروع ہونے والا پتہ دیں اور دیکھیں کہ سرور چل رہا ہے۔
settings-assistant-no-tools = ٹولز استعمال نہیں کر سکتا، جن کی اسسٹنٹ کو ضرورت ہے
settings-assistant-none = ابھی کوئی ماڈل نہیں۔ نیچے ایک شامل کریں: مقامی ماڈل، جیسے Ollama کا، اسی کمپیوٹر پر رہتا ہے؛ کلاؤڈ ماڈل کو اپنے فراہم کنندہ سے API کلید درکار ہوتی ہے۔
settings-assistant-note = وہ ماڈل جن سے اسسٹنٹ پینل بات کر سکتا ہے۔ کلیدیں سسٹم کی کی چین میں رکھی جاتی ہیں۔
# Shows the address field, to use a server on another computer.
settings-assistant-other-address = دوسرا پتہ استعمال کریں
settings-assistant-recommended = تجویز کردہ
settings-assistant-remove = ہٹائیں
settings-assistant-sees = تصویریں دیکھتا ہے
settings-assistant-trying = آزمایا جا رہا ہے…
settings-assistant-use = استعمال کریں
settings-assistant-use-key = جاری رکھیں
settings-assistant-uses-tools = ٹولز استعمال کرتا ہے
