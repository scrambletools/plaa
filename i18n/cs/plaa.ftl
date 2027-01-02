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
language-name = Čeština

## Common

app-name = plaa
common-cancel = Zrušit
common-close = Zavřít
common-more = Další

## Command line

usage-help =
    Použití: plaa [SOUBOR NEBO ADRESA]...

    Přehrávání videí, zvukových souborů a streamů z adres, jako je
    https://example.com/live.m3u8. Každý se otevře v okně spuštěné
    aplikace plaa, která se v případě potřeby spustí.

    Možnosti:
      -h, --help        Zobrazí tuto nápovědu
      -V, --version     Zobrazí verzi
          --interfaces  Zobrazí kabelová síťová rozhraní a to, zda na nich
                        plaa může odesílat streamy AVB
          --mcp         Poskytuje MCP přes stdin a stdout, aby agenti AI viděli,
                        co spuštěná aplikace plaa přehrává, a mohli ji ovládat

## Start window

start-hint = Otevřete video, zvukový soubor, stream nebo video z webu.
start-open = Otevřít
start-open-address = Otevřít adresu
# Opens a list of the talkers on the AVB network to listen to.
start-connect = Připojit

## Actions, as buttons, tooltips and menus name them

action-open = Otevřít
action-open-address = Otevřít adresu
open-file = Otevřít soubor…
open-address = Otevřít adresu…
action-settings = Nastavení
action-info = Inspektor
action-loop = Smyčka
action-screenshot = Uložit snímek jako obrázek
action-play = Přehrát
action-pause = Pozastavit
# $seconds is how far the button moves, such as 10.
action-back = { $seconds ->
    [one] Zpět o { $seconds } sekundu
    [few] Zpět o { $seconds } sekundy
    [many] Zpět o { $seconds } sekundy
   *[other] Zpět o { $seconds } sekund
}
action-forward = { $seconds ->
    [one] Vpřed o { $seconds } sekundu
    [few] Vpřed o { $seconds } sekundy
    [many] Vpřed o { $seconds } sekundy
   *[other] Vpřed o { $seconds } sekund
}
action-mute = Ztlumit
action-unmute = Zrušit ztlumení
action-speed = Rychlost
action-tracks = Zvuk a titulky
action-full-screen = Celá obrazovka
action-playlist = Playlist
action-chapters = Kapitoly
action-picture-in-picture = Obraz v obraze
action-previous = Předchozí
action-next = Další
action-exit-full-screen = Ukončit režim celé obrazovky
action-quality = Kvalita
action-visualizer = Vizualizace
action-network = Síťový zvuk
action-cast = Odeslat
action-connect = Připojit
action-assistant = Asistent

## What a sound file shows under its cover

visualizer-spectrum = Spektrum
visualizer-waveform = Vlnový průběh
visualizer-prism = Hranol
visualizer-cover = Jen obal

## The floating controls

overlay-keep-shown = Ukotvit ovládací prvky
overlay-auto-hide = Zobrazovat ovládací prvky nad obrazem

## Audio and subtitle tracks

tracks-audio = Zvuk
tracks-subtitles = Titulky
tracks-off = Vypnuto
# A track the file gives no name or language, by its number.
tracks-numbered = Stopa { $number }

## The qualities a stream or a web video comes in

# A picture's height in lines, as qualities are named: 1080p.
quality-lines = { $lines }p
quality-audio-only = Jen zvuk

## Inspector

info-title = Inspektor
playlist-title = Playlist
chapters-numbered = Kapitola { $number }
info-file = Soubor
info-name = Název
info-address = Adresa
info-folder = Složka
info-size = Velikost
info-format = Formát
info-duration = Délka
info-bit-rate = Datový tok
info-video = Video
info-audio = Zvuk
info-codec = Kodek
info-dimensions = Rozměry
info-frame-rate = Snímková frekvence
info-frames-per-second = { $rate } snímků/s
info-pixel-format = Formát pixelů
info-decoding = Dekódování
# $api is the graphics card interface, such as vaapi or d3d11va.
info-decoding-hardware = Grafická karta ({ $api })
info-decoding-software = Procesor
info-sample-rate = Vzorkovací frekvence
info-hertz = { $rate } Hz
info-channels = Kanály
info-language = Jazyk
info-no-sound = Bez zvuku
info-tags = Štítky
# For a stream plaa listens to on the network: the talker sending it, and
# the stream as it comes.
info-talker = Vysílač
info-stream = Stream
# The talker's listeners other than plaa.
info-other-listeners = Další přijímače
# The stream's SR class, A or B, by how often its frames come.
info-sr-class = Třída SR
# Over the talker's formats to change to: its other listeners do not take
# the new one.
info-format-cuts-off = Nový formát odpojí { $count ->
        [one] další přijímač vysílače.
        [few] { $count } další přijímače vysílače.
        [many] { $count } dalšího přijímače vysílače.
       *[other] { $count } dalších přijímačů vysílače.
    }

## Dialogs

dialog-open = Otevřít
dialog-filter-media = Video a zvuk
dialog-filter-all = Všechny soubory
open-from-library = Knihovna fotek
open-from-files = Soubory

address-title = Otevřít adresu
address-note = Webová stránka s videem, například stránka videa na YouTube, nebo stream či soubor v síti, například https://example.com/live.m3u8.
address-label = Adresa
address-open = Otevřít
address-recent = Nedávné
address-forget = Odebrat z nedávných

## Notices

notice-dialog-failed = Dialog souborů se nepodařilo zobrazit: { $error }
notice-screenshot-saved = Soubor „{ $name }“ byl uložen.
notice-screenshot-failed = Obrázek se nepodařilo uložit: { $error }
notice-no-sound = Přehrávání bez zvuku: { $reason }
notice-loop-from = Smyčka od { $time }. Stiskněte znovu v místě, kde má skončit.
notice-loop-between = Přehrává se ve smyčce od { $from } do { $to }.
notice-loop-off = Smyčka vypnuta.

## Errors, shown in place of what could not play

error-needs-yt-dlp = Toto vypadá jako webová stránka. plaa přehrává videa z webových stránek pomocí nástroje yt-dlp, který není nainstalovaný.
error-empty-list = V tomto seznamu není nic k přehrání.

## Settings

settings-title = Nastavení
settings-tab-appearance = Vzhled
settings-tab-playback = Přehrávání
settings-tab-storage = Úložiště
settings-tab-network = Síť
settings-tab-language = Jazyk
settings-tab-general = Obecné
settings-tab-agents = Agenti
settings-tab-assistant = Asistent
settings-version = plaa { $version } ({ $build })
settings-version-development = plaa { $version } (vývojové sestavení, { $build })
settings-privacy = Zásady ochrany osobních údajů
settings-choose = Vybrat…

settings-appearance-system = Podle systému
settings-appearance-light = Světlý
settings-appearance-dark = Tmavý
settings-colors = Barvy
settings-system-accent = Použít zvýrazňující barvu systému
settings-omarchy-note = Barvy vycházejí ze zvýrazňující barvy motivu „{ $theme }“.
settings-system-accent-note = Barvy vycházejí ze zvýrazňující barvy systému.
settings-system-accent-none = Systém nemá žádnou zvýrazňující barvu, proto plaa používá barvu vybranou níže.
settings-accent-chosen-note = Barvy vycházejí z barvy vybrané níže.
settings-controls = Ovládací prvky
settings-overlay = Plovoucí ovládací prvky
settings-overlay-note = Panel nástrojů a ovládání přehrávání se vznášejí nad obrazem nebo obalem a zasunou se, když se ukazatel nehýbe nebo je mimo okno.
settings-overlay-delay = Skrýt po
settings-overlay-delay-note = Jak dlouho musí ukazatel nehybně zůstat nad přehrávaným obsahem, než se ovládací prvky zasunou.
settings-seconds = { $seconds } s
settings-transparency = Průhlednost
settings-transparency-note = Nakolik obraz prosvítá plovoucími ovládacími prvky.
settings-percent = { $percent } %
settings-corner-radius = Zaoblení rohů
settings-corner-radius-note = Pro dialogy a plovoucí ovládací prvky.
settings-pixels = { $pixels } px
settings-animations = Animace
settings-animations-note = Vysouvací lišty a panely, zvětšující se dialogy a pružná tlačítka.
settings-animations-reduced = Vypnuto, dokud systém požaduje omezení pohybu.

settings-hardware = Používat grafickou kartu
settings-hardware-note = Video se dekóduje a exporty kódují na grafické kartě: spotřebuje se méně energie, velká videa se přehrávají plynule a export je rychlejší. Projeví se u souborů otevřených poté.
settings-audio-device = Zvukový výstup
settings-audio-device-system = Výchozí systémové zařízení
settings-microphone-note = Zvukové nahrávky z něj berou zvuk, stejně jako nahrávky obrazovky a kamery, když nahrávají zvuk.
settings-camera-note = Nahrávky z kamery z ní berou obraz.
settings-camera-full = Nahrávat v plném rozlišení
settings-camera-full-note = Nahrává v největším rozlišení, které kamera umí, až 4K, místo nejvýše 1080p. Soubory jsou větší a pomalé zařízení může některé snímky vynechat.
settings-resume = Pokračovat tam, kde jste skončili
settings-resume-note = Soubory se spustí od místa, kde byly naposledy zavřeny.
settings-folder-playlists = Přehrát ostatní soubory ve složce
settings-folder-playlists-note = Po otevření souboru se zobrazí i ostatní soubory z jeho složky a přehrají se po něm.
settings-streams = Streamy a webová videa
settings-stream-quality = Kvalita
settings-stream-quality-note = Pro streamy a webová videa dostupná ve více kvalitách. Projeví se u toho, co otevřete poté.
settings-quality-auto = Automaticky, podle výšky obrazovky
settings-quality-best = Nejlepší
settings-web-pages = Přehrávat webová videa pomocí yt-dlp
settings-web-pages-found = yt-dlp najde video na stránkách, jako je YouTube.
settings-web-pages-missing = yt-dlp není nainstalovaný. Nainstalujte ho, abyste mohli přehrávat videa ze stránek, jako je YouTube.
settings-default-app = Výchozí aplikace
settings-default-app-label = Otevírat soubory v plaa
settings-default-app-note = Nastavit plaa jako aplikaci, která otevírá video a zvukové soubory.
settings-default-app-note-windows = Windows umožňují vybrat výchozí aplikace jen ve vlastním Nastavení. Tímto tam otevřete stránku aplikace plaa.
settings-default-app-note-macos = macOS vás požádá o potvrzení každého typu: MP4, MOV, MKV, WebM, MP3, M4A, FLAC a WAV.
settings-default-app-status = V plaa se otevírá { $set } z { $total } typů souborů.
settings-default-app-button = Nastavit jako výchozí
settings-default-app-button-windows = Otevřít Nastavení
settings-default-app-no-entry = Soubor .desktop aplikace plaa není nainstalovaný, proto v ní systém nemůže otevírat soubory. Nainstalujte plaa z balíčku.
settings-default-app-no-bundle = Chcete-li plaa nastavit jako výchozí, spusťte jej z plaa.app.
settings-default-app-failed = plaa se nepodařilo nastavit jako výchozí: { $error }
settings-folders = Složky
settings-sound-recordings = Zvukové nahrávky
settings-video-recordings = Videonahrávky
settings-screenshots = Uložené snímky
settings-phone = Z telefonu
settings-phone-sending = Odesílání z telefonu
settings-phone-sending-note = Dokud je aplikace plaa otevřená, může jí telefon v této síti posílat videa a zvuk z webové stránky. Videa se ukládají do složky Videonahrávky a zvuk do složky Zvukové nahrávky. Každý soubor se přehraje, jakmile dorazí.
settings-phone-open = Otevřete v telefonu jednu z těchto adres, nebo namiřte fotoaparát telefonu na kód.
settings-phone-copy = Kopírovat
settings-phone-certificate = Prohlížeč v telefonu upozorní, že certifikát stránky není důvěryhodný, protože si ho aplikace plaa vytvořila sama. Pokračujte na stránku a uložte si ji do záložek, abyste se na ni mohli vrátit.
# Keep the command as it is.
settings-phone-firewall = Firewall tohoto počítače nepouští telefony na port { $port }. Chcete-li je pustit, spusťte: sudo ufw allow { $port }/tcp
# Keep phone-port and plaa.toml as they are.
settings-phone-not-started = plaa se nepodařilo zpřístupnit stránku na portu { $port }: { $reason }. Pokud tento port používá jiný program, nastavte v plaa.toml jinou hodnotu phone-port.
settings-phone-receiving = Přijímá se soubor { $name }: { $percent } %
settings-phone-received = Soubor { $name } byl přijat
settings-phone-incomplete = Soubor { $name } nedorazil celý.
settings-phone-new-address = Nová adresa
settings-phone-new-address-note = S novou adresou přestane stará fungovat ve všech telefonech, které si ji uložily.
# The page the phone opens. Short, since phone screens are narrow.
phone-page-title = Odeslat do plaa
phone-page-intro = Vyberte videa nebo zvuk k odeslání. Přehrají se v plaa na počítači, jakmile dorazí.
phone-page-pick = Vybrat soubory
phone-page-waiting = Čeká
# $done and $total are sizes such as 12 MB.
phone-page-sending = Odesílání: { $done } z { $total }
phone-page-sent = Odesláno
phone-page-keep-open = Nechte tuto stránku otevřenou, dokud se neodešlou všechny soubory.
phone-page-all-sent = Vše odesláno.
phone-page-not-media = Tento typ souboru plaa nepřehrává.
phone-page-too-big = Tento soubor je příliš velký na odeslání.
phone-page-incomplete = Soubor nedorazil celý. Odešlete ho znovu.
phone-page-unreachable = Počítač není dostupný. Zkontrolujte, že je telefon ve stejné síti a že plaa běží.
phone-page-not-saved = Počítač soubor nemohl uložit: { $reason }
phone-page-wrong-key = Tato adresa už neplatí. Otevřete tu, kterou plaa zobrazuje v Nastavení na kartě Úložiště.
# The name a received file gets when the phone sent none.
phone-file-name = Z telefonu

settings-interface-language = Jazyk rozhraní
# The first entry of the language list.
settings-language-system = Podle systému
settings-track-languages = Jazyky stop
settings-track-languages-note = Kódy jazyků, například en nebo fra, seřazené od nejžádanějšího a oddělené čárkami. plaa vybere zvuk a titulky v těchto jazycích, pokud je soubor obsahuje.
settings-audio-languages = Zvuk
settings-subtitle-languages = Titulky
settings-update-held = Aktualizace počká, až nahrávání skončí.

## The AVB network, in Settings and the Network Audio sheet

settings-avb-interface = Rozhraní AVB
settings-avb-interface-note = Kabelový port, na kterém plaa hledá vysílače a přijímače AVB a Milan. Odesílání vyžaduje port s hardwarovými hodinami PTP, například port karty Intel I210.
settings-avb-missing = AVB je vypnuté, protože avb-endpointd a gptpd, které potřebuje, nejsou nainstalované. Vše ostatní v plaa funguje i bez nich. Oba získáte na plaa.run a po instalaci se zde zobrazí nastavení AVB.
settings-avb-off = Vypnuto
# An interface plaa can list streams on but not send from.
settings-avb-no-clock = { $interface } (jen výpis: bez hodin PTP)
settings-avb-off-mac = { $interface } (jen výpis: AVB je vypnuté)
settings-avb-interface-note-mac = Kabelový port, na kterém plaa hledá vysílače a přijímače AVB a Milan. Odesílá se přes vlastní entitu AVB tohoto Macu, která vyžaduje zapnout AVB pro daný port v Prohlížeči síťových zařízení v aplikaci Nastavení Audio MIDI.
settings-avb-talker-note-mac = plaa odesílá zvuk okna, které přehrávalo naposledy, přes vlastní entitu AVB tohoto Macu přijímačům, které jsou k ní připojené.
settings-avb-talker = Odesílat přehrávaný zvuk
settings-avb-talker-note = plaa se stane vysílačem Milan a odesílá zvuk okna, které přehrávalo naposledy, přijímačům, které jsou k němu připojené.
settings-avb-video-input = Zobrazovat video odeslané sem
settings-avb-video-input-note = Tento počítač získá v síti video vstup. Když k němu ovladač připojí kameru, plaa ji zobrazí v okně a zavřením okna se odpojí.
settings-avb-wake = Otevřít při připojení streamu
settings-avb-wake-note = Když ovladač připojí k tomuto počítači stream, zatímco je plaa zavřené, plaa se otevře a přehraje ho: zvuk, když je zapnuto „Odesílat přehrávaný zvuk“, video, když je zapnuto „Zobrazovat video odeslané sem“.
# $stream is the stream's name, as "Call"; $error is the sound
# device's own words, as avb-endpointd gives them, often in English.
settings-avb-audio-error-output = { $stream } posílá ticho: { $error }
settings-avb-audio-error-input = { $stream } nehraje nikde: { $error }
settings-camera-sharing = Sdílení kamery
settings-camera-sharing-note = Když je sdílení zapnuté, mohou se ke kameře tohoto počítače připojit jiná zařízení v síti. Vypnutí kamery během hovoru zastaví i sdílení, dokud hovor neskončí.
settings-camera-share = Sdílet moji kameru
settings-camera-share-off = Vypnuto. Hovory kameru používat mohou.
settings-camera-share-on = Zapnuto. Nikdo se nedívá.
settings-camera-share-watched = Zapnuto. Dívá se { $names }.
settings-camera-share-held = Pozastaveno, dokud má hovor vypnutou kameru.
settings-camera-sharing-unplugged = Kamera, která není připojená
settings-camera-sharing-none = Není připojená žádná kamera.
settings-camera-sharing-old = avb-endpointd na { $interface } je příliš starý na sdílení kamery. Pro sdílení ho aktualizujte.
settings-mic-sharing = Sdílení mikrofonu
settings-mic-sharing-note = Když je sdílení zapnuté, mohou jiná zařízení v síti poslouchat mikrofon tohoto počítače. Ztlumení během hovoru ztiší i sdílení, dokud hovor neskončí.
settings-mic-share = Sdílet můj mikrofon
settings-mic-share-off = Vypnuto. Hovory mikrofon používat mohou.
settings-mic-share-on = Zapnuto. Nikdo neposlouchá.
settings-mic-share-heard = Zapnuto. Poslouchá { $names }.
settings-mic-share-held = Pozastaveno, dokud jste v hovoru ztlumeni.
settings-mic-sharing-unplugged = Mikrofon, který není připojený
settings-mic-sharing-old = avb-endpointd na { $interface } je příliš starý na sdílení mikrofonu. Pro sdílení ho aktualizujte.
settings-sharing-no-interface = Pro sdílení vyberte výše rozhraní AVB.
settings-sharing-not-running = avb-endpointd na { $interface } neběží. Zapnutím „Odesílat přehrávaný zvuk“ se spustí.
# plaa's name as a Milan entity, by default.
avb-could-not-start = Rozhraní { $interface } se nepodařilo použít: { $error }
network-title = Síťový zvuk
network-off = Chcete-li přehrávat v síti, zapněte v Nastavení volbu Odesílat přehrávaný zvuk.
network-blocked = Neodesílá se: { $reason }
network-waiting = Připraveno k odesílání, čeká se na připojení přijímače.
network-sending = Odesílá se připojeným přijímačům.
network-looking = Hledání přijímačů…
# gptpd keeps the network's time, which plaa's stream is sent by and
# listeners play it by. It is a program of its own, which plaa's and
# triib's releases offer.
network-ptp-starting = Spouští se gptpd, který udržuje síťový čas, podle kterého se odesílá stream plaa…
network-ptp-missing = gptpd neběží, takže stream plaa neudržuje síťový čas a přijímače ho nemusí přehrát. Nainstalujte gptpd z vydání plaa nebo triib.
network-ptp-failed = gptpd neběží, takže stream plaa neudržuje síťový čas a přijímače ho nemusí přehrát: { $reason }
network-ptp-watching = gptpd neběží, takže plaa neudržuje síťový čas a video ze sítě nemusí zobrazit včas. Nainstalujte gptpd z vydání plaa nebo triib.
# This computer's clock as the network's grandmaster, the clock every
# other one follows, as gptpd ranks it: $priority1 is its priority1, a
# number from 0 to 254 where lower ranks higher, and $config the file
# that sets it.
network-clock-grandmaster = Tento počítač udržuje čas sítě jako její hlavní hodiny (priority1 { $priority1 }, nastaveno v { $config }).
network-clock-capable = Tento počítač může udržovat čas sítě, pokud bude v pořadí první (priority1 { $priority1 }, nastaveno v { $config }).
network-clock-never = Tento počítač nikdy neudržuje čas sítě (priority1 255, nastaveno v { $config }).
network-no-listeners = Žádný přijímač v síti nemůže přehrát zvuk z plaa.
network-no-video-listeners = Žádný video přijímač v síti nedokáže zobrazit kameru z plaa.
avb-pipewire-alsa = Nainstalujte pipewire-alsa, aby proudy AVB mohly používat mikrofon a reproduktory zvukového serveru.
# A listener with several inputs: its name and the input's.
network-stream = { $entity }: { $stream }
network-play-on = Přehrát na přijímači { $listener }
network-stop-on = Zastavit přehrávání na přijímači { $listener }
network-choose-format = Vyberte formát pro přehrávání na přijímači { $listener }
network-failed = Nepodařilo se připojit: { $reason }
# Under a listener on this computer, such as one of triib's entities, while
# triib's entity service is too old to pass plaa's stream to it.
network-choose = Vyberte přijímač a uvidíte, jak přijímá svůj stream.
network-no-sources = Žádný vysílač v síti neodesílá ve formátu, který plaa přehrává, ani na takový formát nemůže přejít.
# $talker is a talker's name, or its name and its output's.
network-listen-stop = Přestat poslouchat vysílač { $talker }
network-listen-lite = Port používá AVB Lite, který nerezervuje žádné streamy: plaa přehrává jen to, co k tomuto počítači dorazí i tak.

# The Connect menu: the talkers on the AVB network plaa can listen to,
# those sending in a format it plays, then those that change format.
connect-looking = Hledání vysílačů…
# plaa listens through its entity, which exists only while it sends.
connect-off = Chcete-li zde poslouchat vysílače, zapněte v Nastavení volbu Odesílat přehrávaný zvuk.
# $reason is why plaa's entity cannot run, as network-blocked gives it.
connect-blocked = plaa zde nemůže poslouchat: { $reason }
connect-sending = Odesílají ve formátu, který plaa přehrává
connect-changing = Přepnou na formát, který plaa přehrává
connect-video = Video
connect-watch = { $talker } ({ $codec })
watch-finding = Hledání streamu vysílače { $talker }…
watch-reserving = Čekání, až vysílač { $talker } začne vysílat…
watch-failed = Stream vysílače { $talker } nelze rezervovat: { $reason }
watch-blocked = plaa nemůže sledovat vysílač { $talker }: { $reason }
# A talker that changes to $format for plaa, under connect-changing.
connect-change = { $talker }, ve formátu { $format }
connect-change-cuts-off = { $talker }, ve formátu { $format }, s odpojením { $count ->
        [one] jeho dalšího přijímače
        [few] jeho { $count } dalších přijímačů
        [many] jeho { $count } dalšího přijímače
       *[other] jeho { $count } dalších přijímačů
    }

# The listener chosen: how its input takes its stream. A reservation is
# the bandwidth the network sets aside for a stream.
network-status = Stav
network-not-connected = Nepřipojeno
network-from = Zdroj: { $stream }
network-from-receiving = Zdroj: { $stream }, příjem probíhá
network-from-waiting = Zdroj: { $stream }, čeká se na vysílač
network-from-failed = Zdroj: { $stream }, rezervace vysílače selhala: { $reason }
# Whether the listener's media clock follows the stream's.
network-media-clock = Mediální hodiny
network-locked = Synchronizováno se streamem
network-not-locked = Nesynchronizováno
network-format = Formát
# The formats both the listener and plaa's stream can be in.
network-formats = Formáty, které může přijímat z plaa
# A stream's ID, as in 0xd111e597f5440000.
network-stream-id = ID streamu
# The MAC address the stream is sent to.
network-destination = Cíl
# How long the stream's frames take to reach the listener, as the
# switches on the way add it up.
network-latency = Latence
network-microseconds = { $time } µs
network-frames = Přijaté rámce
# Frames that came with a sequence number other than the next, as when
# some were lost.
network-out-of-sequence = Rámce mimo pořadí
# How often the stream stopped coming while it was taken.
network-interrupted = Přerušení
# Frames that came after, or long before, their time to be played.
network-late = Opožděné rámce
network-early = Předčasné rámce
network-entity-id = ID entity

# Why a stream's reservation failed, by the MSRP failure codes of IEEE
# 802.1Q (35.2.2.8.7). A bridge is an AVB switch; the egress port is the
# port a stream leaves a bridge by.
msrp-failure-1 = nedostatečná šířka pásma
msrp-failure-2 = nedostatečné prostředky mostu
msrp-failure-3 = nedostatečná šířka pásma pro třídu provozu
msrp-failure-4 = ID streamu používá jiný vysílač
msrp-failure-5 = cílová adresa se již používá
msrp-failure-6 = vytlačeno streamem s vyšší prioritou
msrp-failure-7 = hlášená latence se změnila
msrp-failure-8 = výstupní port nepodporuje AVB
msrp-failure-9 = použijte jinou cílovou adresu
msrp-failure-10 = došly prostředky MSRP
msrp-failure-11 = došly prostředky MMRP
msrp-failure-12 = cílovou adresu nelze uložit
msrp-failure-13 = priorita není prioritou třídy SR
msrp-failure-14 = rámce jsou pro médium příliš velké
msrp-failure-15 = dosažen limit vstupních portů (fan-in)
msrp-failure-16 = u registrovaného streamu se změnila první hodnota
msrp-failure-17 = síť VLAN je na výstupním portu blokována
msrp-failure-18 = značkování VLAN je na výstupním portu vypnuté
msrp-failure-19 = neshoda priority třídy SR
msrp-failure-unknown = neznámý důvod
# $bridge is the MAC address of the bridge reporting the failure.
msrp-failure-at = { $reason }, na mostu { $bridge }

## The macOS menu bar

menu-about = O aplikaci plaa
menu-settings = Nastavení…
menu-services = Služby
menu-hide = Skrýt plaa
menu-hide-others = Skrýt ostatní
menu-show-all = Zobrazit vše
menu-quit = Ukončit plaa
menu-file = Soubor
menu-open = Otevřít…
menu-open-address = Otevřít adresu…
menu-close = Zavřít okno
menu-edit = Úpravy
menu-cut = Vyjmout
menu-copy = Kopírovat
menu-paste = Vložit
menu-select-all = Vybrat vše
menu-undo = Zpět
menu-redo = Znovu
menu-trim = Oříznout…
menu-split = Rozdělit klip
menu-rotate-left = Otočit doleva
menu-rotate-right = Otočit doprava
menu-flip-horizontal = Převrátit vodorovně
menu-flip-vertical = Převrátit svisle
menu-revert = Vrátit k originálu
menu-export = Exportovat…
menu-view = Zobrazení
menu-playback = Přehrávání
menu-play-pause = Přehrát nebo pozastavit
menu-to-start = Přejít na začátek
menu-previous-chapter = Předchozí kapitola
menu-next-chapter = Další kapitola
menu-faster = Rychleji
menu-slower = Pomaleji
menu-normal-speed = Normální rychlost
menu-ab-loop = Smyčka mezi dvěma body
menu-previous-frame = Předchozí snímek
menu-next-frame = Další snímek
menu-volume-up = Hlasitěji
menu-volume-down = Tišeji
menu-mute = Ztlumit nebo zrušit ztlumení
menu-next-subtitles = Další titulky
menu-next-audio = Další zvuková stopa
menu-window = Okno
menu-minimize = Minimalizovat
menu-zoom = Zvětšit/zmenšit
menu-bring-all-to-front = Přenést vše do popředí

## Editing

action-edit = Upravit
title-edited = { $name } (upraveno)
edit-trim = Oříznout
edit-trim-apply = Oříznout
edit-split = Rozdělit klip
edit-remove-clip = Odstranit klip
edit-done = Hotovo
edit-rotate-left = Otočit doleva
edit-rotate-right = Otočit doprava
edit-flip-horizontal = Převrátit vodorovně
edit-flip-vertical = Převrátit svisle
edit-undo = Zpět
edit-redo = Znovu
edit-revert = Vrátit k originálu
action-export = Exportovat

## Exporting

export-title = Exportovat
export-format = Formát
export-size = Velikost
export-h264 = H.264
export-hevc = HEVC
export-av1 = AV1
export-gif = GIF
export-gif-note = Bez zvuku, nejvýše { $rate } snímků za sekundu; přehrává se ve smyčce
export-audio-only = Jen zvuk
export-size-original = { $lines }p, beze změny
export-on-graphics-card = Kóduje se na grafické kartě ({ $api })
export-on-processor = Kóduje se na procesoru, což trvá déle
export-no-encoder = Pro tento formát zde není dostupný žádný kodér
export-checking = Hledání kodéru…
export-sound-format = Formát zvuku
export-quality = Kvalita
export-aac = AAC
export-mp3 = MP3
export-opus = Opus
export-flac = FLAC
export-alac = ALAC
export-wav = WAV
export-aac-note = Komprimovaný; přehraje se téměř všude, včetně zařízení Apple
export-mp3-note = Komprimovaný; přehraje se všude
export-opus-note = Komprimovaný; nejlepší zvuk vzhledem k velikosti, ale ne každý přehrávač ho podporuje
export-flac-note = Bezeztrátový: zvuk přesně takový, jaký je, v otevřeném formátu
export-alac-note = Bezeztrátový: zvuk přesně takový, jaký je, ve formátu zařízení Apple
export-wav-note = Nekomprimovaný: zvuk přesně takový, jaký je, v největších souborech
export-kilobits = { $rate } kb/s
export-bits = { $bits } bitů
export-rate-lower = Uloží se se vzorkovací frekvencí { $rate } kHz, nižší než původních { $file } kHz
export-choose = Exportovat…
export-name = { $name } (export)
export-name-edited = { $name } (upraveno)
export-progress = Exportování souboru „{ $name }“
export-stop = Zastavit export
notice-exported = Soubor „{ $name }“ byl exportován
notice-export-stopped = Export byl zastaven
notice-export-failed = Nepodařilo se exportovat: { $error }
close-title = Zavřít bez exportu?
close-unexported = Změny souboru „{ $name }“ budou ztraceny, pokud je neexportujete.
close-exporting = Export souboru „{ $name }“ se zastaví a to, co se dosud zapsalo, bude ztraceno.
close-anyway = Zavřít
close-quit-anyway = Ukončit

## Recording

record-title = Nahrávání zvuku
record-file-name = Zvuková nahrávka
record-start = Nahrávat
record-stop = Zastavit nahrávání
record-no-input = Žádný mikrofon
record-microphone = Mikrofon
record-default-microphone = Výchozí mikrofon systému
record-playing = Zvuk přehrávaný počítačem
record-mono = mono
record-stereo = stereo
record-channels = { $count ->
    [one] { $count } kanál
    [few] { $count } kanály
    [many] { $count } kanálu
   *[other] { $count } kanálů
}
# The input's sample rate and channels, as "48 kHz · stereo".
record-input-format = { $rate } kHz · { $channels }
record-input-format-lowered = { $rate } kHz · { $channels }, ukládá se jako { $saved } kHz
action-record-sound = Nahrát zvuk
open-record-sound = Nová zvuková nahrávka
start-record-sound = Nahrát zvuk
menu-record-sound = Nová zvuková nahrávka
record-screen-title = Nahrávání obrazovky
record-screen-file-name = Záznam obrazovky
record-screen-whole = Obrazovka
record-screen-number = Obrazovka { $number }
record-screen-main = Obrazovka { $number } (hlavní)
record-screens = Obrazovky
record-windows = Okna
record-screen-what = Co nahrávat
# The most pictures a second a screen recording keeps, as "60 fps".
record-rate = { $rate } fps
record-rate-every = Každý snímek
record-rate-tip = Snímky za sekundu
# The recording's size, and the pictures it dropped as the encoder fell
# behind, as "12.3 MB · 4 dropped".
record-dropped = { $size } · { $count ->
        [one] { $count } zahozený snímek
        [few] { $count } zahozené snímky
        [many] { $count } zahozeného snímku
       *[other] { $count } zahozených snímků
    }
record-screen-window = Okno
# What is shared and its size, as "Whole screen · 3840 × 2160".
record-screen-size = { $what } · { $width } × { $height }
record-screen-ended = Již se nesdílí
record-screen-again = Vybrat znovu
record-screen-failed = Obrazovku se nepodařilo nahrát
record-sound = Zvuk
record-no-sound = Bez zvuku
# How much louder the input is taken, for a quiet microphone.
record-gain = Zesílení
record-gain-value = +{ $decibels } dB
record-level-automatically = Automaticky upravovat úroveň
record-hide-title = plaa se během nahrávání skryje
record-hide-tray = Chcete-li nahrávání zastavit, klikněte na červenou tečku, kterou plaa zobrazí v oznamovací oblasti, nebo plaa znovu otevřete.
record-hide-reopen = Chcete-li nahrávání zastavit, znovu otevřete plaa.
record-hide-start = Spustit nahrávání
record-tray-title = plaa nahrává obrazovku
record-tray-tip = Kliknutím zastavíte nahrávání
action-record-screen = Nahrát obrazovku
open-record-screen = Nový záznam obrazovky
start-record-screen = Nahrát obrazovku
menu-record-screen = Nový záznam obrazovky
record-camera-title = Nahrávání z kamery
record-camera-file-name = Záznam z kamery
record-camera = Kamera
record-camera-failed = Kameru se nepodařilo otevřít
record-name-title = Pojmenujte nahrávku
record-name-note = Je uložena jako „{ $name }“ ve složce { $folder }.
record-name-label = Název
record-name-keep = Ponechat
record-name-rename = Přejmenovat
record-name-taken = Soubor s názvem „{ $name }“ už tam je.
record-name-invalid = Název nesmí obsahovat žádný z těchto znaků: / \ : * ? " < > |
record-name-failed = Přejmenování se nezdařilo: { $error }
action-record-camera = Nahrát z kamery
open-record-camera = Nový záznam z kamery
start-record-camera = Nahrát z kamery
menu-record-camera = Nový záznam z kamery
notice-no-camera = Není k dispozici žádná kamera, ze které by šlo nahrávat
notice-recorded = Soubor „{ $name }“ byl uložen do složky { $folder }
notice-record-failed = Nahrávání se nezdařilo: { $error }

## Outside control: AI agents, through plaa --mcp

settings-allow-outside-control = Povolit vnější ovládání
settings-allow-outside-control-note = Agenti AI, například Claude Code, mohou přes plaa --mcp vidět, co plaa přehrává, a ovládat ho. Před každým novým agentem se plaa zeptá.
# $agents is a list of agent names, such as claude-code.
settings-allowed-agents = Povoleno: { $agents }
settings-forget-agents = Zapomenout
settings-ask-before-note = Zeptat se, než agent:
settings-ask-reading = Uvidí, co se přehrává, nebo obraz
settings-ask-playing = Bude ovládat přehrávání, zvuk nebo režim celé obrazovky
settings-ask-opening = Otevře soubor nebo zavře okno
settings-ask-editing = Upraví soubor nebo ho exportuje
# $agent is the agent's name, such as Claude Code.
agent-prompt-title = Povolit agentovi { $agent } ovládat plaa?
agent-prompt-body = { $agent } žádá o použití vnějšího ovládání plaa, aby viděl, co plaa přehrává, a mohl ho ovládat. Vnější ovládání můžete vypnout v Nastavení.
agent-prompt-allow = Povolit
agent-prompt-deny = Nepovolit
# The prompt before an agent's tool runs; $agent is the agent's name.
agent-ask-read = Povolit agentovi { $agent } vidět, co se zde přehrává?
agent-ask-play = Povolit agentovi { $agent } ovládat zde přehrávání?
agent-ask-open = Povolit agentovi { $agent } otevřít nebo zavřít okno?
agent-ask-edit = Povolit agentovi { $agent } zde upravovat nebo exportovat?
agent-working = { $agent } pracuje…
# $tool is the name of what the agent asks to do, such as Seek.
agent-ask-body = { $agent } žádá o použití nástroje „{ $tool }“. V Nastavení zvolíte, na co se plaa ptá.

## Casting to a TV or speaker on the network

cast-looking = Hledání televizorů a reproduktorů…
cast-none = Nebyl nalezen žádný televizor, reproduktor ani Chromecast.
# $renderer is the TV's or speaker's name.
cast-stop = Zastavit přehrávání na zařízení { $renderer }
notice-casting = Přehrávání na zařízení { $renderer }.
notice-cast-failed = Na zařízení { $renderer } se nepodařilo přehrát: { $reason }
cast-web-page = Webové stránky zatím nelze odesílat: otevřete místo toho vlastní adresu videa.

## The assistant panel, and its models in Settings

assistant-add-another = Přidat model…
assistant-add-model = Asistent potřebuje model: cloudový model s klíčem API, nebo místní model.
assistant-ask = Zeptejte se na to, co se přehrává
# $model is the model's name, as in assistant-problem-context.
assistant-compacted = Chat začínal být příliš dlouhý, aby ho { $model } přečetl najednou, proto byla jeho dřívější část shrnuta. Asistent se může znovu podívat na to, co viděl.
assistant-compacting = Shrnuje se dřívější část chatu
# A heading in the model menu for models on this computer; $provider is
# the server, such as Ollama.
assistant-group-local = { $provider } na tomto počítači
# A heading for models on another computer; $host is its address, such
# as 192.168.4.61.
assistant-group-remote = { $provider } na adrese { $host }
assistant-new-chat = Nová konverzace
assistant-no-model = Nejprve přidejte model v Nastavení.
assistant-open-settings = Přidat model
# Why the assistant's model did not answer. $model is the model's name,
# such as qwen3.8; $provider is who serves it, such as Anthropic or Ollama.
assistant-problem-context = Konverzace se už nevejde do toho, co model { $model } dokáže přečíst najednou. Začněte novou konverzaci, nebo zvolte model, který přečte více.
assistant-problem-credit = Poskytovatel { $provider } hlásí, že účet nemá žádný kredit. U nového účtu je třeba nejprve koupit kredit na webu poskytovatele { $provider }, teprve pak bude klíč fungovat. Potom to zkuste znovu.
assistant-problem-key = Poskytovatel { $provider } odmítl klíč API. Zkontrolujte ho v Nastavení.
assistant-problem-model = Poskytovatel { $provider } nemá model s názvem { $model }. Zkontrolujte jeho název v Nastavení.
# $message is what the provider said, untranslated.
assistant-problem-other = Model { $model } neodpověděl: { $message }
assistant-problem-rate = Poskytovatel { $provider } žádá o zpomalení. Zkuste to za chvíli znovu.
# $message is the provider's own words, untranslated, such as which limit
# was reached and when to try again.
assistant-problem-rate-said = Poskytovatel { $provider } žádá o zpomalení: { $message }
assistant-problem-refused = Model { $model } odmítl odpovědět.
assistant-problem-unavailable = Poskytovatel { $provider } je přetížený nebo má potíže. Zkuste to za chvíli znovu.
assistant-problem-unreachable = plaa se nepodařilo spojit s poskytovatelem { $provider }. Zkontrolujte připojení, nebo zda server běží.
assistant-running = Probíhá…
assistant-send = Odeslat
assistant-shortened = Chat byl příliš dlouhý, aby ho { $model } přečetl najednou, proto byly vynechány dřívější výsledky nástrojů. Asistent se může znovu podívat na to, co viděl.
assistant-stop = Zastavit
assistant-stopped = Zastaveno.
# $model is the model's name, such as claude-sonnet-5.
assistant-switched = Nyní mluvíte s modelem { $model }.
assistant-thinking = Přemýšlí…
# Folded away above a reply: what the model thought before it.
assistant-thoughts = Úvahy
assistant-title = Asistent
settings-assistant-add = Přidat model
settings-assistant-add-button = Přidat
# $model is the model's name.
settings-assistant-added = Model { $model } odpověděl a byl přidán.
settings-assistant-added-tag = Přidáno
# $example is an address, such as http://localhost:11434.
settings-assistant-address = Adresa, například { $example }
settings-assistant-change-key = Změnit klíč
# The menu entry for a server that speaks OpenAI's API.
settings-assistant-compatible = Server kompatibilní s OpenAI
# The menu of how much a local model reads at once.
settings-assistant-context = Kontext
settings-assistant-context-note = Větší kontext umožní asistentovi mít na zřeteli větší část konverzace, model ale zabere více paměti a může odpovídat pomaleji.
# $thousands is the size in thousands of tokens, such as 32.
settings-assistant-context-size = { $thousands } tis. tokenů
# Opens the provider's page that fixes the problem shown, such as billing.
settings-assistant-fix-it = Otevřít stránku
# $provider is a local server, such as Ollama; $address is where it answered.
settings-assistant-found-at = Server { $provider } běží na adrese { $address }.
settings-assistant-found-none = Server { $provider } zatím nemá žádné modely. Stáhněte si v něm některý a pak hledejte znovu.
settings-assistant-get-key = Získat klíč API
settings-assistant-get-server = Stáhnout { $provider }
settings-assistant-in-use = Používá se
settings-assistant-key = Klíč API
# $error is what the keychain said.
settings-assistant-key-failed = Klíč se nepodařilo uložit do klíčenky: { $error }
settings-assistant-key-kept = Váš klíč pro poskytovatele { $provider } je uložen v systémové klíčence.
settings-assistant-key-needed = Tento model potřebuje klíč API.
settings-assistant-key-refused = Poskytovatel { $provider } tento klíč odmítl. Zkontrolujte, zda byl zkopírován celý a ze správného účtu.
# $provider is a cloud provider, such as Anthropic.
settings-assistant-key-where = Vytvořte klíč na webu poskytovatele { $provider } a vložte ho sem.
settings-assistant-look-again = Hledat znovu
settings-assistant-looking = Hledání modelů…
# $example is a model name, such as claude-sonnet-5-5.
settings-assistant-model = Model, například { $example }
settings-assistant-no-server = Na tomto počítači nebyl nalezen spuštěný server { $provider }. Spusťte ho, nebo níže zadejte jeho adresu.
settings-assistant-https = V Androidu se plaa připojuje k { $provider } jen přes https. Zadejte níže adresu začínající na https:// a ověřte, že server běží.
settings-assistant-no-tools = Neumí používat nástroje, které asistent potřebuje
settings-assistant-none = Zatím žádné modely. Přidejte model níže: místní model, například v Ollama, zůstává v tomto počítači; cloudový model potřebuje klíč API od svého poskytovatele.
settings-assistant-note = Modely, se kterými může panel asistenta mluvit. Klíče jsou uloženy v systémové klíčence.
# Shows the address field, to use a server on another computer.
settings-assistant-other-address = Použít jinou adresu
settings-assistant-recommended = Doporučeno
settings-assistant-remove = Odebrat
settings-assistant-sees = Rozpozná obrázky
settings-assistant-trying = Zkouší se…
settings-assistant-use = Použít
settings-assistant-use-key = Pokračovat
settings-assistant-uses-tools = Používá nástroje
