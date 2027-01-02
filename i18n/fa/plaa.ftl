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
language-name = فارسی

## Common

app-name = plaa
common-cancel = لغو
common-close = بستن
common-more = بیشتر

## Command line

usage-help =
    کاربرد: plaa [پرونده یا نشانی]...

    پخش پرونده‌های ویدیو و صدا، و جریان‌ها در نشانی‌هایی مانند
    https://example.com/live.m3u8. هر کدام در پنجره‌ای از plaa در حال اجرا
    باز می‌شود و اگر plaa در حال اجرا نباشد، اجرا می‌شود.

    گزینه‌ها:
      -h, --help        نمایش این راهنما
      -V, --version     نمایش نسخه
          --interfaces  نمایش رابط‌های سیمی و اینکه plaa می‌تواند
                        جریان‌های AVB را روی آن‌ها بفرستد یا نه
          --mcp         ارائهٔ MCP روی stdin و stdout تا عامل‌های هوش مصنوعی
                        ببینند plaa در حال اجرا چه پخش می‌کند و آن را کنترل کنند

## Start window

start-hint = یک پروندهٔ ویدیو یا صدا، یک جریان یا یک ویدیوی وب را باز کنید.
start-open = باز کردن
start-open-address = باز کردن نشانی
# Opens a list of the talkers on the AVB network to listen to.
start-connect = اتصال

## Actions, as buttons, tooltips and menus name them

action-open = باز کردن
action-open-address = باز کردن نشانی
open-file = باز کردن پرونده…
open-address = باز کردن نشانی…
action-settings = تنظیمات
action-info = بازرس
action-loop = تکرار
action-screenshot = ذخیرهٔ فریم به‌صورت تصویر
action-play = پخش
action-pause = مکث
# $seconds is how far the button moves, such as 10.
action-back = { $seconds } ثانیه عقب
action-forward = { $seconds } ثانیه جلو
action-mute = قطع صدا
action-unmute = وصل صدا
action-speed = سرعت
action-tracks = صدا و زیرنویس
action-full-screen = تمام‌صفحه
action-playlist = فهرست پخش
action-chapters = فصل‌ها
action-picture-in-picture = تصویر در تصویر
action-previous = قبلی
action-next = بعدی
action-exit-full-screen = خروج از حالت تمام‌صفحه
action-quality = کیفیت
action-visualizer = نمایش بصری
action-network = صدای شبکه
action-cast = ارسال محتوا
action-connect = اتصال
action-assistant = دستیار

## What a sound file shows under its cover

visualizer-spectrum = طیف
visualizer-waveform = شکل موج
visualizer-prism = منشور
visualizer-cover = فقط جلد

## The floating controls

overlay-keep-shown = ثابت نگه‌داشتن کنترل‌ها
overlay-auto-hide = شناور کردن کنترل‌ها روی تصویر

## Audio and subtitle tracks

tracks-audio = صدا
tracks-subtitles = زیرنویس‌ها
tracks-off = خاموش
# A track the file gives no name or language, by its number.
tracks-numbered = ترک { $number }

## The qualities a stream or a web video comes in

# A picture's height in lines, as qualities are named: 1080p.
quality-lines = { $lines }p
quality-audio-only = فقط صدا

## Inspector

info-title = بازرس
playlist-title = فهرست پخش
chapters-numbered = فصل { $number }
info-file = پرونده
info-name = نام
info-address = نشانی
info-folder = پوشه
info-size = اندازه
info-format = قالب
info-duration = مدت
info-bit-rate = نرخ بیت
info-video = ویدیو
info-audio = صدا
info-codec = کدک
info-dimensions = ابعاد
info-frame-rate = نرخ فریم
info-frames-per-second = { $rate } فریم در ثانیه
info-pixel-format = قالب پیکسل
info-decoding = کدگشایی
# $api is the graphics card interface, such as vaapi or d3d11va.
info-decoding-hardware = کارت گرافیک ({ $api })
info-decoding-software = پردازنده
info-sample-rate = نرخ نمونه‌برداری
info-hertz = { $rate } Hz
info-channels = کانال‌ها
info-language = زبان
info-no-sound = بدون صدا
info-tags = برچسب‌ها
# For a stream plaa listens to on the network: the talker sending it, and
# the stream as it comes.
info-talker = فرستنده
info-stream = جریان
# The talker's listeners other than plaa.
info-other-listeners = گیرنده‌های دیگر
# The stream's SR class, A or B, by how often its frames come.
info-sr-class = کلاس SR
# Over the talker's formats to change to: its other listeners do not take
# the new one.
info-format-cuts-off = قالب جدید { $count ->
        [one] گیرندهٔ دیگر فرستنده را قطع می‌کند.
       *[other] { $count } گیرندهٔ دیگر فرستنده را قطع می‌کند.
    }

## Dialogs

dialog-open = باز کردن
dialog-filter-media = ویدیو و صدا
dialog-filter-all = همهٔ پرونده‌ها
open-from-library = کتابخانهٔ عکس‌ها
open-from-files = پرونده‌ها

address-title = باز کردن نشانی
address-note = صفحهٔ وبی دارای ویدیو، مانند صفحهٔ یک ویدیوی YouTube، یا جریان یا پرونده‌ای روی شبکه، مانند https://example.com/live.m3u8.
address-label = نشانی
address-open = باز کردن
address-recent = موارد اخیر
address-forget = حذف از موارد اخیر

## Notices

notice-dialog-failed = پنجرهٔ انتخاب پرونده باز نشد: { $error }
notice-screenshot-saved = «{ $name }» ذخیره شد.
notice-screenshot-failed = ذخیرهٔ تصویر ممکن نشد: { $error }
notice-no-sound = پخش بدون صدا: { $reason }
notice-loop-from = تکرار از { $time }. در جایی که باید تمام شود، دوباره فشار دهید.
notice-loop-between = تکرار از { $from } تا { $to }.
notice-loop-off = تکرار خاموش شد.

## Errors, shown in place of what could not play

error-needs-yt-dlp = به نظر می‌رسد این یک صفحهٔ وب است. plaa ویدیوهای صفحه‌های وب را با yt-dlp پخش می‌کند که نصب نشده است.
error-empty-list = این فهرست چیزی برای پخش ندارد.

## Settings

settings-title = تنظیمات
settings-tab-appearance = ظاهر
settings-tab-playback = پخش
settings-tab-storage = ذخیره‌سازی
settings-tab-network = شبکه
settings-tab-language = زبان
settings-tab-general = عمومی
settings-tab-agents = عامل‌ها
settings-tab-assistant = دستیار
settings-version = plaa { $version } ({ $build })
settings-version-development = plaa { $version } (نسخهٔ توسعه، { $build })
settings-privacy = سیاست حفظ حریم خصوصی
settings-choose = انتخاب…

settings-appearance-system = پیروی از سیستم
settings-appearance-light = روشن
settings-appearance-dark = تیره
settings-colors = رنگ‌ها
settings-system-accent = استفاده از رنگ تأکیدی سیستم
settings-omarchy-note = رنگ‌ها از رنگ تأکیدی پوستهٔ «{ $theme }» ساخته می‌شوند.
settings-system-accent-note = رنگ‌ها از رنگ تأکیدی سیستم ساخته می‌شوند.
settings-system-accent-none = سیستم رنگ تأکیدی ندارد، پس plaa از رنگ انتخاب‌شده در پایین استفاده می‌کند.
settings-accent-chosen-note = رنگ‌ها از رنگ انتخاب‌شده در پایین ساخته می‌شوند.
settings-controls = کنترل‌ها
settings-overlay = کنترل‌های شناور
settings-overlay-note = نوار ابزار و کنترل‌های پخش روی تصویر یا جلد شناور می‌شوند و وقتی نشانگر بی‌حرکت بماند یا بیرون از پنجره باشد، کنار می‌روند.
settings-overlay-delay = پنهان شدن پس از
settings-overlay-delay-note = مدتی که نشانگر باید روی محتوای در حال پخش بی‌حرکت بماند تا کنترل‌ها کنار بروند.
settings-seconds = { $seconds } ثانیه
settings-transparency = شفافیت
settings-transparency-note = چه مقدار از تصویر از پشت کنترل‌های شناور دیده شود.
settings-percent = { $percent }%
settings-corner-radius = شعاع گوشه‌ها
settings-corner-radius-note = برای پنجره‌های گفتگو و کنترل‌های شناور.
settings-pixels = { $pixels } پیکسل
settings-animations = پویانمایی‌ها
settings-animations-note = نوارها و پنل‌های لغزان، پنجره‌های گفتگوی بازشونده و دکمه‌های فنری.
settings-animations-reduced = وقتی سیستم کاهش حرکت را درخواست کند، خاموش است.

settings-hardware = استفاده از کارت گرافیک
settings-hardware-note = کدگشایی ویدیو و کدگذاری خروجی‌ها روی کارت گرافیک انجام می‌شود: انرژی کمتری مصرف می‌شود، ویدیوهای بزرگ روان پخش می‌شوند و صادر کردن سریع‌تر است. برای پرونده‌هایی که از این پس باز می‌شوند اعمال می‌شود.
settings-audio-device = خروجی صدا
settings-audio-device-system = پیش‌فرض سیستم
settings-microphone-note = ضبط‌های صدا صدای خود را از آن می‌گیرند، و ضبط‌های صفحه و دوربین نیز وقتی صدا ضبط می‌کنند.
settings-camera-note = ضبط‌های دوربین تصویر خود را از آن می‌گیرند.
settings-camera-full = ضبط با وضوح کامل
settings-camera-full-note = به‌جای حداکثر 1080p، با بزرگ‌ترین اندازه‌ای که دوربین می‌دهد، تا 4K، ضبط می‌کند. پرونده‌ها بزرگ‌تر می‌شوند و دستگاه کند ممکن است برخی تصویرها را جا بیندازد.
settings-resume = ادامه از جای قبلی
settings-resume-note = پرونده‌ها از جایی شروع می‌شوند که آخرین بار بسته شدند.
settings-folder-playlists = پخش دیگر پرونده‌های پوشه
settings-folder-playlists-note = با باز کردن یک پرونده، دیگر پرونده‌های پوشه‌اش فهرست می‌شوند و پس از آن پخش می‌شوند.
settings-streams = جریان‌ها و ویدیوهای وب
settings-stream-quality = کیفیت
settings-stream-quality-note = برای جریان‌ها و ویدیوهای وب که با چند کیفیت عرضه می‌شوند. برای مواردی که از این پس باز می‌شوند اعمال می‌شود.
settings-quality-auto = خودکار، هم‌ارتفاع با صفحه‌نمایش
settings-quality-best = بهترین
settings-web-pages = پخش ویدیوهای وب با yt-dlp
settings-web-pages-found = yt-dlp ویدیو را در صفحه‌هایی مانند صفحه‌های YouTube پیدا می‌کند.
settings-web-pages-missing = yt-dlp نصب نشده است. برای پخش ویدیوهای صفحه‌هایی مانند صفحه‌های YouTube، آن را نصب کنید.
settings-default-app = برنامهٔ پیش‌فرض
settings-default-app-label = باز کردن فایل‌ها با plaa
settings-default-app-note = plaa را برنامه‌ای کنید که فایل‌های ویدیو و صدا را باز می‌کند.
settings-default-app-note-windows = Windows انتخاب برنامه‌های پیش‌فرض را فقط در تنظیمات خودش ممکن می‌کند. این کار صفحهٔ plaa را آنجا باز می‌کند.
settings-default-app-note-macos = macOS برای هر نوع تأیید می‌خواهد: MP4، MOV، MKV، WebM، MP3، M4A، FLAC و WAV.
settings-default-app-status = { $set } از { $total } نوع فایل با plaa باز می‌شوند.
settings-default-app-button = پیش‌فرض کردن
settings-default-app-button-windows = باز کردن تنظیمات
settings-default-app-no-entry = ورودی میزکار plaa نصب نشده است، پس سیستم نمی‌تواند فایل‌ها را با آن باز کند. plaa را از یک بسته نصب کنید.
settings-default-app-no-bundle = برای پیش‌فرض کردن plaa، آن را از plaa.app باز کنید.
settings-default-app-failed = نمی‌توان plaa را پیش‌فرض کرد: { $error }
settings-folders = پوشه‌ها
settings-sound-recordings = ضبط‌های صدا
settings-video-recordings = ضبط‌های ویدیو
settings-screenshots = فریم‌های ذخیره‌شده
settings-phone = از گوشی
settings-phone-sending = ارسال از گوشی
settings-phone-sending-note = تا وقتی plaa باز است، هر گوشی روی این شبکه می‌تواند از یک صفحهٔ وب برایش ویدیو و صدا بفرستد. ویدیوها به پوشهٔ ضبط‌های ویدیو می‌روند و صداها به پوشهٔ ضبط‌های صدا. هر پرونده همین که برسد پخش می‌شود.
settings-phone-open = یکی از این نشانی‌ها را در گوشی باز کنید، یا دوربین گوشی را رو به کد بگیرید.
settings-phone-copy = کپی
settings-phone-certificate = مرورگر گوشی هشدار می‌دهد که گواهی صفحه مورد اعتماد نیست، چون plaa خودش آن را ساخته است. وارد صفحه شوید و آن را نشانک‌گذاری کنید تا بتوانید به آن برگردید.
# Keep the command as it is.
settings-phone-firewall = دیوار آتش این رایانه نمی‌گذارد گوشی‌ها به درگاه { $port } وصل شوند. برای اجازه دادن، این را اجرا کنید: sudo ufw allow { $port }/tcp
# Keep phone-port and plaa.toml as they are.
settings-phone-not-started = plaa نتوانست صفحه را روی درگاه { $port } ارائه کند: { $reason }. اگر برنامهٔ دیگری از این درگاه استفاده می‌کند، phone-port را در plaa.toml روی درگاه دیگری بگذارید.
settings-phone-receiving = در حال دریافت { $name }: { $percent }%
settings-phone-received = { $name } دریافت شد
settings-phone-incomplete = { $name } کامل نرسید.
settings-phone-new-address = نشانی جدید
settings-phone-new-address-note = با نشانی جدید، نشانی قبلی در هر گوشی‌ای که آن را ذخیره کرده است دیگر کار نمی‌کند.
# The page the phone opens. Short, since phone screens are narrow.
phone-page-title = ارسال به plaa
phone-page-intro = ویدیو یا صدا برای ارسال انتخاب کنید. همین که برسند، در plaa روی رایانه پخش می‌شوند.
phone-page-pick = انتخاب پرونده‌ها
phone-page-waiting = در انتظار
# $done and $total are sizes such as 12 MB.
phone-page-sending = در حال ارسال: { $done } از { $total }
phone-page-sent = ارسال شد
phone-page-keep-open = تا ارسال همهٔ پرونده‌ها این صفحه را باز نگه دارید.
phone-page-all-sent = همه ارسال شد.
phone-page-not-media = plaa این نوع پرونده را پخش نمی‌کند.
phone-page-too-big = این پرونده برای ارسال خیلی بزرگ است.
phone-page-incomplete = کامل نرسید. دوباره بفرستید.
phone-page-unreachable = دسترسی به رایانه ممکن نیست. بررسی کنید که گوشی روی همان شبکه باشد و plaa باز باشد.
phone-page-not-saved = رایانه نتوانست آن را ذخیره کند: { $reason }
phone-page-wrong-key = این نشانی قدیمی شده است. نشانی‌ای را باز کنید که plaa در تنظیمات، ذخیره‌سازی نشان می‌دهد.
# The name a received file gets when the phone sent none.
phone-file-name = از گوشی

settings-interface-language = زبان رابط کاربری
# The first entry of the language list.
settings-language-system = پیروی از سیستم
settings-track-languages = زبان ترک‌ها
settings-track-languages-note = کدهای زبان مانند en یا fra، به ترتیب اولویت و جداشده با ویرگول. وقتی پرونده‌ای صدا و زیرنویس به این زبان‌ها داشته باشد، plaa همان‌ها را انتخاب می‌کند.
settings-audio-languages = صدا
settings-subtitle-languages = زیرنویس‌ها
settings-update-held = به‌روزرسانی تا پایان ضبط صبر می‌کند.

## The AVB network, in Settings and the Network Audio sheet

settings-avb-interface = رابط AVB
settings-avb-interface-note = درگاه سیمی‌ای که plaa فرستنده‌ها و گیرنده‌های AVB و Milan را روی آن پیدا می‌کند. ارسال به درگاهی با ساعت سخت‌افزاری PTP نیاز دارد، مانند درگاه Intel I210.
settings-avb-missing = AVB خاموش است، چون avb-endpointd و gptpd که به آن‌ها نیاز دارد نصب نیستند. بقیهٔ plaa بدون آن‌ها کار می‌کند. هر دو را از plaa.run بگیرید؛ پس از نصب، تنظیمات AVB اینجا نشان داده می‌شود.
settings-avb-off = خاموش
# An interface plaa can list streams on but not send from.
settings-avb-no-clock = { $interface } (فقط فهرست: بدون ساعت PTP)
settings-avb-off-mac = { $interface } (فقط فهرست: AVB خاموش است)
settings-avb-interface-note-mac = درگاه سیمی‌ای که plaa فرستنده‌ها و گیرنده‌های AVB و Milan را روی آن پیدا می‌کند. ارسال از راه موجودیت AVB خود این Mac انجام می‌شود و برای آن باید AVB برای این درگاه در Network Device Browser برنامهٔ Audio MIDI Setup روشن باشد.
settings-avb-talker-note-mac = plaa صدای پنجره‌ای را که آخرین بار پخش شده، از راه موجودیت AVB خود این Mac به گیرنده‌های متصل به آن می‌فرستد.
settings-avb-talker = ارسال آنچه پخش می‌شود
settings-avb-talker-note = plaa یک فرستندهٔ Milan می‌شود و صدای پنجره‌ای را که آخرین بار پخش شده، به گیرنده‌های متصل به آن می‌فرستد.
settings-avb-video-input = نمایش ویدیوی ارسال‌شده به اینجا
settings-avb-video-input-note = این رایانه یک ورودی ویدیو در شبکه می‌گیرد. وقتی یک کنترلر دوربینی را به آن وصل کند، plaa دوربین را در یک پنجره نشان می‌دهد و بستن پنجره اتصال را قطع می‌کند.
settings-avb-wake = باز شدن هنگام اتصال یک جریان
settings-avb-wake-note = وقتی یک کنترلر جریانی را به این رایانه وصل کند و plaa بسته باشد، plaa برای پخش آن باز می‌شود: صدا وقتی «ارسال آنچه پخش می‌شود» روشن است و ویدیو وقتی «نمایش ویدیوی ارسال‌شده به اینجا» روشن است.
# $stream is the stream's name, as "Call"; $error is the sound
# device's own words, as avb-endpointd gives them, often in English.
settings-avb-audio-error-output = { $stream } سکوت می‌فرستد: { $error }
settings-avb-audio-error-input = { $stream } هیچ جا پخش نمی‌شود: { $error }
settings-camera-sharing = اشتراک دوربین
settings-camera-sharing-note = تا وقتی اشتراک روشن است، دستگاه‌های دیگر شبکه می‌توانند به دوربین این رایانه وصل شوند. خاموش کردن دوربین در تماس، اشتراک را هم تا پایان تماس متوقف می‌کند.
settings-camera-share = اشتراک دوربین من
settings-camera-share-off = خاموش. تماس‌ها همچنان می‌توانند از دوربین استفاده کنند.
settings-camera-share-on = روشن. کسی تماشا نمی‌کند.
settings-camera-share-watched = روشن. در حال تماشا: { $names }.
settings-camera-share-held = تا وقتی دوربین در تماس خاموش است، متوقف است.
settings-camera-sharing-unplugged = دوربینی که وصل نیست
settings-camera-sharing-none = هیچ دوربینی وصل نیست.
settings-camera-sharing-old = avb-endpointd روی { $interface } برای اشتراک دوربین خیلی قدیمی است. برای اشتراک، آن را به‌روز کنید.
settings-mic-sharing = اشتراک میکروفون
settings-mic-sharing-note = تا وقتی اشتراک روشن است، دستگاه‌های دیگر شبکه می‌توانند میکروفون این رایانه را بشنوند. بی‌صدا کردن خودتان در تماس، اشتراک را هم تا پایان تماس بی‌صدا می‌کند.
settings-mic-share = اشتراک میکروفون من
settings-mic-share-off = خاموش. تماس‌ها همچنان می‌توانند از میکروفون استفاده کنند.
settings-mic-share-on = روشن. کسی گوش نمی‌دهد.
settings-mic-share-heard = روشن. در حال شنیدن: { $names }.
settings-mic-share-held = تا وقتی در تماس بی‌صدا هستید، متوقف است.
settings-mic-sharing-unplugged = میکروفونی که وصل نیست
settings-mic-sharing-old = avb-endpointd روی { $interface } برای اشتراک میکروفون خیلی قدیمی است. برای اشتراک، آن را به‌روز کنید.
settings-sharing-no-interface = برای اشتراک، یک رابط AVB را در بالا انتخاب کنید.
settings-sharing-not-running = avb-endpointd روی { $interface } اجرا نمی‌شود. روشن کردن «ارسال آنچه پخش می‌شود» آن را اجرا می‌کند.
# plaa's name as a Milan entity, by default.
avb-could-not-start = استفاده از { $interface } ممکن نشد: { $error }
network-title = صدای شبکه
network-off = برای پخش روی شبکه، «ارسال آنچه پخش می‌شود» را در تنظیمات روشن کنید.
network-blocked = ارسال انجام نمی‌شود: { $reason }
network-waiting = آمادهٔ ارسال، در انتظار اتصال یک گیرنده.
network-sending = در حال ارسال به گیرنده‌های متصل.
network-looking = در حال جستجوی گیرنده‌ها…
# gptpd keeps the network's time, which plaa's stream is sent by and
# listeners play it by. It is a program of its own, which plaa's and
# triib's releases offer.
network-ptp-starting = در حال اجرای gptpd، که زمان شبکه را برای ارسال جریان plaa نگه می‌دارد…
network-ptp-missing = gptpd در حال اجرا نیست، پس جریان plaa از زمان شبکه پیروی نمی‌کند و ممکن است گیرنده‌ها آن را پخش نکنند. gptpd را از نسخه‌های plaa یا triib نصب کنید.
network-ptp-failed = gptpd در حال اجرا نیست، پس جریان plaa از زمان شبکه پیروی نمی‌کند و ممکن است گیرنده‌ها آن را پخش نکنند: { $reason }
network-ptp-watching = gptpd در حال اجرا نیست، پس plaa زمان شبکه ندارد و ممکن است ویدیوی شبکه را به‌موقع نشان ندهد. gptpd را از نسخه‌های plaa یا triib نصب کنید.
# This computer's clock as the network's grandmaster, the clock every
# other one follows, as gptpd ranks it: $priority1 is its priority1, a
# number from 0 to 254 where lower ranks higher, and $config the file
# that sets it.
network-clock-grandmaster = این رایانه زمان شبکه را نگه می‌دارد، به‌عنوان ساعت اصلی آن (priority1 { $priority1 }، تنظیم‌شده در { $config }).
network-clock-capable = این رایانه می‌تواند زمان شبکه را نگه دارد، اگر در جایگاه نخست قرار گیرد (priority1 { $priority1 }، تنظیم‌شده در { $config }).
network-clock-never = این رایانه هرگز زمان شبکه را نگه نمی‌دارد (priority1 255، تنظیم‌شده در { $config }).
network-no-listeners = هیچ گیرنده‌ای روی شبکه نمی‌تواند صدای plaa را پخش کند.
network-no-video-listeners = هیچ گیرنده‌ی ویدیویی در شبکه نمی‌تواند دوربین plaa را نشان دهد.
avb-pipewire-alsa = pipewire-alsa را نصب کنید تا جریان‌های AVB بتوانند از میکروفون و بلندگوهای سرور صدا استفاده کنند.
# A listener with several inputs: its name and the input's.
network-stream = { $entity }: { $stream }
network-play-on = پخش روی { $listener }
network-stop-on = توقف پخش روی { $listener }
network-choose-format = قالبی برای پخش روی { $listener } انتخاب کنید
network-failed = اتصال ممکن نشد: { $reason }
# Under a listener on this computer, such as one of triib's entities, while
# triib's entity service is too old to pass plaa's stream to it.
network-choose = یک گیرنده انتخاب کنید تا ببینید جریانش را چگونه دریافت می‌کند.
network-no-sources = هیچ فرستنده‌ای روی شبکه با قالبی که plaa پخش می‌کند ارسال نمی‌کند و نمی‌تواند به چنین قالبی تغییر کند.
# $talker is a talker's name, or its name and its output's.
network-listen-stop = توقف گوش دادن به { $talker }
network-listen-lite = درگاه با AVB Lite کار می‌کند که هیچ جریانی را رزرو نمی‌کند: plaa فقط چیزی را پخش می‌کند که در هر صورت به این رایانه می‌رسد.

# The Connect menu: the talkers on the AVB network plaa can listen to,
# those sending in a format it plays, then those that change format.
connect-looking = در حال جستجوی فرستنده‌ها…
# plaa listens through its entity, which exists only while it sends.
connect-off = برای گوش دادن به فرستنده‌ها در اینجا، «ارسال آنچه پخش می‌شود» را در تنظیمات روشن کنید.
# $reason is why plaa's entity cannot run, as network-blocked gives it.
connect-blocked = plaa نمی‌تواند در اینجا گوش دهد: { $reason }
connect-sending = ارسال با قالبی که plaa پخش می‌کند
connect-changing = تغییر به قالبی که plaa پخش می‌کند
connect-video = ویدیو
connect-watch = { $talker } ({ $codec })
watch-finding = در حال جستجوی جریان { $talker }…
watch-reserving = در انتظار ارسال { $talker }…
watch-failed = جریان { $talker } قابل رزرو نیست: { $reason }
watch-blocked = plaa نمی‌تواند { $talker } را تماشا کند: { $reason }
# A talker that changes to $format for plaa, under connect-changing.
connect-change = { $talker }، با قالب { $format }
connect-change-cuts-off = { $talker }، با قالب { $format }، با قطع { $count ->
        [one] گیرندهٔ دیگرش
       *[other] { $count } گیرندهٔ دیگرش
    }

# The listener chosen: how its input takes its stream. A reservation is
# the bandwidth the network sets aside for a stream.
network-status = وضعیت
network-not-connected = متصل نیست
network-from = از { $stream }
network-from-receiving = از { $stream }، در حال دریافت
network-from-waiting = از { $stream }، در انتظار فرستنده
network-from-failed = از { $stream }، رزرو فرستنده ناموفق بود: { $reason }
# Whether the listener's media clock follows the stream's.
network-media-clock = ساعت رسانه
network-locked = قفل‌شده به جریان
network-not-locked = قفل نشده
network-format = قالب
# The formats both the listener and plaa's stream can be in.
network-formats = قالب‌هایی که می‌تواند از plaa بگیرد
# A stream's ID, as in 0xd111e597f5440000.
network-stream-id = شناسهٔ جریان
# The MAC address the stream is sent to.
network-destination = مقصد
# How long the stream's frames take to reach the listener, as the
# switches on the way add it up.
network-latency = تأخیر
network-microseconds = { $time } µs
network-frames = فریم‌های دریافت‌شده
# Frames that came with a sequence number other than the next, as when
# some were lost.
network-out-of-sequence = فریم‌های خارج از ترتیب
# How often the stream stopped coming while it was taken.
network-interrupted = وقفه‌ها
# Frames that came after, or long before, their time to be played.
network-late = فریم‌های دیررس
network-early = فریم‌های زودرس
network-entity-id = شناسهٔ موجودیت

# Why a stream's reservation failed, by the MSRP failure codes of IEEE
# 802.1Q (35.2.2.8.7). A bridge is an AVB switch; the egress port is the
# port a stream leaves a bridge by.
msrp-failure-1 = پهنای باند ناکافی
msrp-failure-2 = منابع ناکافی در پل
msrp-failure-3 = پهنای باند ناکافی برای کلاس ترافیک
msrp-failure-4 = فرستندهٔ دیگری از این شناسهٔ جریان استفاده می‌کند
msrp-failure-5 = نشانی مقصد از قبل در حال استفاده است
msrp-failure-6 = جریانی با رتبهٔ بالاتر جای آن را گرفت
msrp-failure-7 = تأخیر گزارش‌شده تغییر کرده است
msrp-failure-8 = درگاه خروجی از AVB پشتیبانی نمی‌کند
msrp-failure-9 = از نشانی مقصد دیگری استفاده کنید
msrp-failure-10 = منابع MSRP تمام شده است
msrp-failure-11 = منابع MMRP تمام شده است
msrp-failure-12 = نمی‌توان نشانی مقصد را ذخیره کرد
msrp-failure-13 = اولویت، اولویت کلاس SR نیست
msrp-failure-14 = فریم‌ها برای رسانهٔ انتقال بیش از حد بزرگ‌اند
msrp-failure-15 = به حد درگاه‌های ورودی هم‌گرا رسیده است
msrp-failure-16 = مقدار نخست برای جریانی ثبت‌شده تغییر کرد
msrp-failure-17 = VLAN روی درگاه خروجی مسدود است
msrp-failure-18 = برچسب‌گذاری VLAN روی درگاه خروجی غیرفعال است
msrp-failure-19 = ناهمخوانی اولویت کلاس SR
msrp-failure-unknown = دلیل نامشخص
# $bridge is the MAC address of the bridge reporting the failure.
msrp-failure-at = { $reason }، در پل { $bridge }

## The macOS menu bar

menu-about = دربارهٔ plaa
menu-settings = تنظیمات…
menu-services = خدمات
menu-hide = پنهان کردن plaa
menu-hide-others = پنهان کردن بقیه
menu-show-all = نمایش همه
menu-quit = خروج از plaa
menu-file = پرونده
menu-open = باز کردن…
menu-open-address = باز کردن نشانی…
menu-close = بستن پنجره
menu-edit = ویرایش
menu-cut = بریدن
menu-copy = کپی
menu-paste = چسباندن
menu-select-all = انتخاب همه
menu-undo = واگرد
menu-redo = ازنو
menu-trim = کوتاه کردن…
menu-split = تقسیم کلیپ
menu-rotate-left = چرخش به چپ
menu-rotate-right = چرخش به راست
menu-flip-horizontal = قرینهٔ افقی
menu-flip-vertical = قرینهٔ عمودی
menu-revert = بازگشت به نسخهٔ اصلی
menu-export = صادر کردن…
menu-view = نما
menu-playback = پخش
menu-play-pause = پخش یا مکث
menu-to-start = رفتن به ابتدا
menu-previous-chapter = فصل قبلی
menu-next-chapter = فصل بعدی
menu-faster = سریع‌تر
menu-slower = آهسته‌تر
menu-normal-speed = سرعت عادی
menu-ab-loop = تکرار بین دو نقطه
menu-previous-frame = فریم قبلی
menu-next-frame = فریم بعدی
menu-volume-up = افزایش صدا
menu-volume-down = کاهش صدا
menu-mute = قطع یا وصل صدا
menu-next-subtitles = زیرنویس بعدی
menu-next-audio = ترک صوتی بعدی
menu-window = پنجره
menu-minimize = کمینه کردن
menu-zoom = بزرگ/کوچک کردن
menu-bring-all-to-front = آوردن همه به جلو

## Editing

action-edit = ویرایش
title-edited = { $name } (ویرایش‌شده)
edit-trim = کوتاه کردن
edit-trim-apply = کوتاه کردن
edit-split = تقسیم کلیپ
edit-remove-clip = حذف کلیپ
edit-done = انجام شد
edit-rotate-left = چرخش به چپ
edit-rotate-right = چرخش به راست
edit-flip-horizontal = قرینهٔ افقی
edit-flip-vertical = قرینهٔ عمودی
edit-undo = واگرد
edit-redo = ازنو
edit-revert = بازگشت به نسخهٔ اصلی
action-export = صادر کردن

## Exporting

export-title = صادر کردن
export-format = قالب
export-size = اندازه
export-h264 = H.264
export-hevc = HEVC
export-av1 = AV1
export-gif = GIF
export-gif-note = بدون صدا، حداکثر { $rate } فریم در ثانیه؛ پشت سر هم تکرار می‌شود
export-audio-only = فقط صدا
export-size-original = { $lines }p، بدون تغییر
export-on-graphics-card = کدگذاری روی کارت گرافیک ({ $api })
export-on-processor = کدگذاری روی پردازنده، که بیشتر طول می‌کشد
export-no-encoder = هیچ کدگذاری برای این قالب اینجا در دسترس نیست
export-checking = در حال جستجوی کدگذار…
export-sound-format = قالب صدا
export-quality = کیفیت
export-aac = AAC
export-mp3 = MP3
export-opus = Opus
export-flac = FLAC
export-alac = ALAC
export-wav = WAV
export-aac-note = فشرده؛ تقریباً همه‌جا پخش می‌شود، از جمله در دستگاه‌های Apple
export-mp3-note = فشرده؛ همه‌جا پخش می‌شود
export-opus-note = فشرده؛ بهترین صدا نسبت به حجم، هرچند همهٔ پخش‌کننده‌ها آن را نمی‌پذیرند
export-flac-note = بدون افت کیفیت: صدا دقیقاً همان‌طور که هست، در قالبی باز
export-alac-note = بدون افت کیفیت: صدا دقیقاً همان‌طور که هست، به شکلی که دستگاه‌های Apple پخش می‌کنند
export-wav-note = بدون فشرده‌سازی: صدا دقیقاً همان‌طور که هست، با بزرگ‌ترین حجم پرونده
export-kilobits = { $rate } kb/s
export-bits = { $bits } بیتی
export-rate-lower = ذخیره با { $rate } kHz، کمتر از { $file } kHz پرونده
export-choose = صادر کردن…
export-name = { $name } صادرشده
export-name-edited = { $name } ویرایش‌شده
export-progress = در حال صادر کردن «{ $name }»
export-stop = توقف صادر کردن
notice-exported = «{ $name }» صادر شد
notice-export-stopped = صادر کردن متوقف شد
notice-export-failed = صادر کردن ممکن نشد: { $error }
close-title = بدون صادر کردن بسته شود؟
close-unexported = تغییرات «{ $name }» از دست می‌روند، مگر اینکه آن‌ها را صادر کنید.
close-exporting = صادر کردن «{ $name }» متوقف می‌شود و آنچه تاکنون نوشته شده از دست می‌رود.
close-anyway = بستن
close-quit-anyway = خروج

## Recording

record-title = ضبط صدا
record-file-name = ضبط صدا
record-start = ضبط
record-stop = توقف ضبط
record-no-input = بدون میکروفون
record-microphone = میکروفون
record-default-microphone = پیش‌فرض سیستم
record-playing = آنچه رایانه پخش می‌کند
record-mono = مونو
record-stereo = استریو
record-channels = { $count } کانال
# The input's sample rate and channels, as "48 kHz · stereo".
record-input-format = { $rate } kHz · { $channels }
record-input-format-lowered = { $rate } kHz · { $channels }، ذخیره با { $saved } kHz
action-record-sound = ضبط صدا
open-record-sound = ضبط صدای جدید
start-record-sound = ضبط صدا
menu-record-sound = ضبط صدای جدید
record-screen-title = ضبط صفحه
record-screen-file-name = ضبط صفحه
record-screen-whole = صفحه‌نمایش
record-screen-number = صفحه‌نمایش { $number }
record-screen-main = صفحه‌نمایش { $number } (اصلی)
record-screens = صفحه‌نمایش‌ها
record-windows = پنجره‌ها
record-screen-what = چه چیزی ضبط شود
# The most pictures a second a screen recording keeps, as "60 fps".
record-rate = { $rate } fps
record-rate-every = همهٔ فریم‌ها
record-rate-tip = فریم در ثانیه
# The recording's size, and the pictures it dropped as the encoder fell
# behind, as "12.3 MB · 4 dropped".
record-dropped = { $size } · { $count } فریم جاافتاده
record-screen-window = پنجره
# What is shared and its size, as "Whole screen · 3840 × 2160".
record-screen-size = { $what } · { $width } × { $height }
record-screen-ended = دیگر به اشتراک گذاشته نمی‌شود
record-screen-again = انتخاب دوباره
record-screen-failed = ضبط صفحه ممکن نشد
record-sound = صدا
record-no-sound = بدون صدا
# How much louder the input is taken, for a quiet microphone.
record-gain = تقویت
record-gain-value = +{ $decibels } dB
record-level-automatically = تنظیم خودکار سطح صدا
record-hide-title = plaa هنگام ضبط پنهان می‌شود
record-hide-tray = برای توقف ضبط، روی نقطهٔ قرمزی که plaa در سینی سیستم می‌گذارد کلیک کنید، یا plaa را دوباره باز کنید.
record-hide-reopen = برای توقف ضبط، plaa را دوباره باز کنید.
record-hide-start = شروع ضبط
record-tray-title = plaa در حال ضبط صفحه است
record-tray-tip = برای توقف ضبط کلیک کنید
action-record-screen = ضبط صفحه
open-record-screen = ضبط صفحهٔ جدید
start-record-screen = ضبط صفحه
menu-record-screen = ضبط صفحهٔ جدید
record-camera-title = ضبط دوربین
record-camera-file-name = ضبط دوربین
record-camera = دوربین
record-camera-failed = باز کردن دوربین ممکن نشد
record-name-title = نام‌گذاری ضبط
record-name-note = با نام «{ $name }» در { $folder } ذخیره شده است.
record-name-label = نام
record-name-keep = نگه داشتن
record-name-rename = تغییر نام
record-name-taken = از قبل فایلی با نام «{ $name }» آنجا هست.
record-name-invalid = نام نمی‌تواند هیچ‌یک از این‌ها را داشته باشد: / \ : * ? " < > |
record-name-failed = تغییر نام ممکن نشد: { $error }
action-record-camera = ضبط دوربین
open-record-camera = ضبط دوربین جدید
start-record-camera = ضبط دوربین
menu-record-camera = ضبط دوربین جدید
notice-no-camera = دوربینی برای ضبط وجود ندارد
notice-recorded = «{ $name }» در { $folder } ذخیره شد
notice-record-failed = ضبط ممکن نشد: { $error }

## Outside control: AI agents, through plaa --mcp

settings-allow-outside-control = اجازهٔ کنترل از بیرون
settings-allow-outside-control-note = عامل‌های هوش مصنوعی مانند Claude Code می‌توانند از راه plaa --mcp ببینند در plaa چه پخش می‌شود و آن را کنترل کنند. plaa پیش از هر عامل تازه می‌پرسد.
# $agents is a list of agent names, such as claude-code.
settings-allowed-agents = مجاز: { $agents }
settings-forget-agents = فراموش کردن
settings-ask-before-note = پرسیدن پیش از این کارهای عامل:
settings-ask-reading = دیدن آنچه پخش می‌شود، یا تصویر
settings-ask-playing = کنترل پخش، صدا یا حالت تمام‌صفحه
settings-ask-opening = باز کردن پرونده یا بستن پنجره
settings-ask-editing = ویرایش یا صادر کردن پرونده
# $agent is the agent's name, such as Claude Code.
agent-prompt-title = به { $agent } اجازهٔ کنترل plaa داده شود؟
agent-prompt-body = { $agent } می‌خواهد از کنترل از بیرون plaa استفاده کند تا ببیند چه پخش می‌شود و آن را کنترل کند. می‌توانید کنترل از بیرون را در تنظیمات خاموش کنید.
agent-prompt-allow = اجازه دادن
agent-prompt-deny = اجازه ندادن
# The prompt before an agent's tool runs; $agent is the agent's name.
agent-ask-read = به { $agent } اجازه داده شود ببیند اینجا چه پخش می‌شود؟
agent-ask-play = به { $agent } اجازهٔ کنترل پخش در اینجا داده شود؟
agent-ask-open = به { $agent } اجازهٔ باز کردن یا بستن پنجره داده شود؟
agent-ask-edit = به { $agent } اجازهٔ ویرایش یا صادر کردن در اینجا داده شود؟
agent-working = { $agent } در حال کار است…
# $tool is the name of what the agent asks to do, such as Seek.
agent-ask-body = { $agent } می‌خواهد از «{ $tool }» استفاده کند. در تنظیمات انتخاب می‌کنید plaa دربارهٔ چه چیزهایی بپرسد.

## Casting to a TV or speaker on the network

cast-looking = در حال جستجوی تلویزیون‌ها و بلندگوها…
cast-none = هیچ تلویزیون، بلندگو یا Chromecast پیدا نشد.
# $renderer is the TV's or speaker's name.
cast-stop = توقف پخش روی { $renderer }
notice-casting = در حال پخش روی { $renderer }.
notice-cast-failed = پخش روی { $renderer } ممکن نشد: { $reason }
cast-web-page = ارسال محتوای صفحه‌های وب هنوز ممکن نیست: به‌جای آن نشانی خود ویدیو را باز کنید.

## The assistant panel, and its models in Settings

assistant-add-another = افزودن مدل…
assistant-add-model = دستیار به یک مدل نیاز دارد: مدلی ابری با کلید API آن، یا مدلی محلی.
assistant-ask = دربارهٔ آنچه پخش می‌شود بپرسید
# $model is the model's name, as in assistant-problem-context.
assistant-compacted = گفتگو برای اینکه { $model } یک‌جا بخواند بیش از حد طولانی می‌شد، پس بخش قبلی آن خلاصه شد. ممکن است دستیار دوباره به آنچه دیده نگاهی بیندازد.
assistant-compacting = در حال خلاصه کردن بخش قبلی گفتگو
# A heading in the model menu for models on this computer; $provider is
# the server, such as Ollama.
assistant-group-local = { $provider } روی این رایانه
# A heading for models on another computer; $host is its address, such
# as 192.168.4.61.
assistant-group-remote = { $provider } در { $host }
assistant-new-chat = گفتگوی تازه
assistant-no-model = اول در تنظیمات یک مدل اضافه کنید.
assistant-open-settings = افزودن مدل
# Why the assistant's model did not answer. $model is the model's name,
# such as qwen3.8; $provider is who serves it, such as Anthropic or Ollama.
assistant-problem-context = گفتگو از آنچه { $model } می‌تواند یک‌جا بخواند بزرگ‌تر شده است. گفتگوی تازه‌ای شروع کنید، یا مدلی را انتخاب کنید که بیشتر می‌خواند.
assistant-problem-credit = { $provider } می‌گوید حساب اعتباری ندارد. برای حساب تازه باید پیش از کار کردن کلیدش مقداری اعتبار از سایت { $provider } خرید؛ سپس دوباره امتحان کنید.
assistant-problem-key = { $provider } کلید API را نپذیرفت. آن را در تنظیمات بررسی کنید.
assistant-problem-model = { $provider } مدلی به نام { $model } ندارد. نام آن را در تنظیمات بررسی کنید.
# $message is what the provider said, untranslated.
assistant-problem-other = { $model } پاسخ نداد: { $message }
assistant-problem-rate = { $provider } می‌خواهد درخواست‌ها آهسته‌تر باشند. کمی بعد دوباره امتحان کنید.
# $message is the provider's own words, untranslated, such as which limit
# was reached and when to try again.
assistant-problem-rate-said = { $provider } می‌خواهد درخواست‌ها آهسته‌تر باشند: { $message }
assistant-problem-refused = { $model } از پاسخ دادن خودداری کرد.
assistant-problem-unavailable = { $provider } مشغول است یا مشکلی دارد. کمی بعد دوباره امتحان کنید.
assistant-problem-unreachable = plaa نتوانست به { $provider } دسترسی پیدا کند. اتصال خود را بررسی کنید، یا اینکه سرور در حال اجرا باشد.
assistant-running = در حال اجرا…
assistant-send = ارسال
assistant-shortened = گفتگو برای اینکه { $model } یک‌جا بخواند بیش از حد طولانی بود، پس نتیجه‌های قبلی ابزارها کنار گذاشته شد. ممکن است دستیار دوباره به آنچه دیده نگاهی بیندازد.
assistant-stop = توقف
assistant-stopped = متوقف شد.
# $model is the model's name, such as claude-sonnet-5.
assistant-switched = اکنون در گفتگو با { $model }.
assistant-thinking = در حال فکر کردن…
# Folded away above a reply: what the model thought before it.
assistant-thoughts = افکار
assistant-title = دستیار
settings-assistant-add = افزودن مدل
settings-assistant-add-button = افزودن
# $model is the model's name.
settings-assistant-added = { $model } پاسخ داد و افزوده شد.
settings-assistant-added-tag = افزوده شد
# $example is an address, such as http://localhost:11434.
settings-assistant-address = نشانی، مانند { $example }
settings-assistant-change-key = تغییر کلید
# The menu entry for a server that speaks OpenAI's API.
settings-assistant-compatible = سرور سازگار با OpenAI
# The menu of how much a local model reads at once.
settings-assistant-context = زمینه
settings-assistant-context-note = مقدار بیشتر به دستیار امکان می‌دهد بخش بیشتری از یک گفتگو را در ذهن نگه دارد، اما مدل حافظهٔ بیشتری می‌گیرد و ممکن است کندتر پاسخ دهد.
# $thousands is the size in thousands of tokens, such as 32.
settings-assistant-context-size = { $thousands } هزار توکن
# Opens the provider's page that fixes the problem shown, such as billing.
settings-assistant-fix-it = باز کردن صفحه
# $provider is a local server, such as Ollama; $address is where it answered.
settings-assistant-found-at = { $provider } در { $address } در حال اجراست.
settings-assistant-found-none = { $provider } هنوز مدلی ندارد. با آن یک مدل بارگیری کنید، سپس دوباره جستجو کنید.
settings-assistant-get-key = گرفتن کلید API
settings-assistant-get-server = دریافت { $provider }
settings-assistant-in-use = در حال استفاده
settings-assistant-key = کلید API
# $error is what the keychain said.
settings-assistant-key-failed = کلید در جاکلیدی نگه داشته نشد: { $error }
settings-assistant-key-kept = کلید { $provider } شما در جاکلیدی سیستم نگه داشته می‌شود.
settings-assistant-key-needed = این مدل به کلید API نیاز دارد.
settings-assistant-key-refused = { $provider } این کلید را نپذیرفت. بررسی کنید که کامل و از حساب درست کپی شده باشد.
# $provider is a cloud provider, such as Anthropic.
settings-assistant-key-where = در سایت { $provider } یک کلید بسازید و آن را اینجا بچسبانید.
settings-assistant-look-again = جستجوی دوباره
settings-assistant-looking = در حال جستجوی مدل‌ها…
# $example is a model name, such as claude-sonnet-5-5.
settings-assistant-model = مدل، مانند { $example }
settings-assistant-no-server = plaa هیچ { $provider } در حال اجرایی روی این رایانه پیدا نکرد. آن را اجرا کنید، یا نشانی‌اش را در پایین وارد کنید.
settings-assistant-https = در اندروید، plaa فقط از راه https به { $provider } وصل می‌شود. در زیر نشانی‌ای بنویسید که با https:// آغاز شود و مطمئن شوید سرور در حال اجراست.
settings-assistant-no-tools = نمی‌تواند از ابزارها استفاده کند، که دستیار به آن‌ها نیاز دارد
settings-assistant-none = هنوز مدلی نیست. یکی را در پایین اضافه کنید: مدل محلی، مانند مدل‌های Ollama، روی همین رایانه می‌ماند؛ مدل ابری به کلید API از ارائه‌دهندهٔ خود نیاز دارد.
settings-assistant-note = مدل‌هایی که پنل دستیار می‌تواند با آن‌ها گفتگو کند. کلیدها در جاکلیدی سیستم نگه داشته می‌شوند.
# Shows the address field, to use a server on another computer.
settings-assistant-other-address = استفاده از نشانی دیگر
settings-assistant-recommended = پیشنهادی
settings-assistant-remove = حذف
settings-assistant-sees = تصویر می‌بیند
settings-assistant-trying = در حال امتحان…
settings-assistant-use = استفاده
settings-assistant-use-key = ادامه
settings-assistant-uses-tools = از ابزارها استفاده می‌کند
