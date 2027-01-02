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
language-name = Deutsch

## Common

app-name = plaa
common-cancel = Abbrechen
common-close = Schließen
common-more = Mehr

## Command line

usage-help =
    Aufruf: plaa [DATEI ODER ADRESSE]...

    Video- und Audiodateien sowie Streams unter Adressen wie
    https://example.com/live.m3u8 abspielen. Jede Datei und jeder Stream
    öffnet sich in einem Fenster des laufenden plaa; läuft plaa noch nicht,
    wird es gestartet.

    Optionen:
      -h, --help        Diese Hilfe anzeigen
      -V, --version     Die Version anzeigen
          --interfaces  Die kabelgebundenen Schnittstellen anzeigen und ob plaa
                        darauf AVB-Streams senden kann
          --mcp         MCP über stdin und stdout anbieten, damit KI-Agenten
                        sehen, was das laufende plaa abspielt, und es steuern

## Start window

start-hint = Öffnen Sie eine Video- oder Audiodatei, einen Stream oder ein Webvideo.
start-open = Öffnen
start-open-address = Adresse öffnen
# Opens a list of the talkers on the AVB network to listen to.
start-connect = Verbinden

## Actions, as buttons, tooltips and menus name them

action-open = Öffnen
action-open-address = Adresse öffnen
open-file = Datei öffnen …
open-address = Adresse öffnen …
action-settings = Einstellungen
action-info = Informationen
action-loop = Schleife
action-screenshot = Frame als Bild speichern
action-play = Abspielen
action-pause = Pause
# $seconds is how far the button moves, such as 10.
action-back = { $seconds ->
    [one] { $seconds } Sekunde zurück
   *[other] { $seconds } Sekunden zurück
}
action-forward = { $seconds ->
    [one] { $seconds } Sekunde vor
   *[other] { $seconds } Sekunden vor
}
action-mute = Stummschalten
action-unmute = Ton einschalten
action-speed = Geschwindigkeit
action-tracks = Audio und Untertitel
action-full-screen = Vollbild
action-playlist = Wiedergabeliste
action-chapters = Kapitel
action-picture-in-picture = Bild-in-Bild
action-previous = Vorheriges
action-next = Nächstes
action-exit-full-screen = Vollbild beenden
action-quality = Qualität
action-visualizer = Visualisierung
action-network = Netzwerk-Audio
action-cast = Streamen
action-connect = Verbinden
action-assistant = Assistent

## What a sound file shows under its cover

visualizer-spectrum = Spektrum
visualizer-waveform = Wellenform
visualizer-prism = Prisma
visualizer-cover = Nur Cover

## The floating controls

overlay-keep-shown = Steuerelemente angedockt lassen
overlay-auto-hide = Steuerelemente über dem Bild schweben lassen

## Audio and subtitle tracks

tracks-audio = Audio
tracks-subtitles = Untertitel
tracks-off = Aus
# A track the file gives no name or language, by its number.
tracks-numbered = Spur { $number }

## The qualities a stream or a web video comes in

# A picture's height in lines, as qualities are named: 1080p.
quality-lines = { $lines }p
quality-audio-only = Nur Audio

## Inspector

info-title = Informationen
playlist-title = Wiedergabeliste
chapters-numbered = Kapitel { $number }
info-file = Datei
info-name = Name
info-address = Adresse
info-folder = Ordner
info-size = Größe
info-format = Format
info-duration = Dauer
info-bit-rate = Bitrate
info-video = Video
info-audio = Audio
info-codec = Codec
info-dimensions = Abmessungen
info-frame-rate = Bildrate
info-frames-per-second = { $rate } Bilder pro Sekunde
info-pixel-format = Pixelformat
info-decoding = Decodierung
# $api is the graphics card interface, such as vaapi or d3d11va.
info-decoding-hardware = Grafikkarte ({ $api })
info-decoding-software = Prozessor
info-sample-rate = Abtastrate
info-hertz = { $rate } Hz
info-channels = Kanäle
info-language = Sprache
info-no-sound = Kein Ton
info-tags = Tags
# For a stream plaa listens to on the network: the talker sending it, and
# the stream as it comes.
info-talker = Talker
info-stream = Stream
# The talker's listeners other than plaa.
info-other-listeners = Andere Listener
# The stream's SR class, A or B, by how often its frames come.
info-sr-class = SR-Klasse
# Over the talker's formats to change to: its other listeners do not take
# the new one.
info-format-cuts-off = Bei einem neuen Format { $count ->
        [one] wird der andere Listener des Talkers getrennt.
       *[other] werden die { $count } anderen Listener des Talkers getrennt.
    }

## Dialogs

dialog-open = Öffnen
dialog-filter-media = Video und Audio
dialog-filter-all = Alle Dateien
open-from-library = Fotomediathek
open-from-files = Dateien

address-title = Adresse öffnen
address-note = Eine Webseite mit einem Video, etwa einem YouTube-Video, oder ein Stream oder eine Datei im Netzwerk, etwa https://example.com/live.m3u8.
address-label = Adresse
address-open = Öffnen
address-recent = Zuletzt verwendet
address-forget = Aus „Zuletzt verwendet“ entfernen

## Notices

notice-dialog-failed = Der Dateidialog konnte nicht geöffnet werden: { $error }
notice-screenshot-saved = „{ $name }“ gespeichert.
notice-screenshot-failed = Das Bild konnte nicht gespeichert werden: { $error }
notice-no-sound = Wiedergabe ohne Ton: { $reason }
notice-loop-from = Schleife ab { $time }. Drücken Sie erneut an der Stelle, an der sie enden soll.
notice-loop-between = Schleife von { $from } bis { $to }.
notice-loop-off = Schleife aus.

## Errors, shown in place of what could not play

error-needs-yt-dlp = Dies scheint eine Webseite zu sein. plaa spielt Videos auf Webseiten mit yt-dlp ab, das nicht installiert ist.
error-empty-list = Diese Liste enthält nichts zum Abspielen.

## Settings

settings-title = Einstellungen
settings-tab-appearance = Erscheinungsbild
settings-tab-playback = Wiedergabe
settings-tab-storage = Speicher
settings-tab-network = Netzwerk
settings-tab-language = Sprache
settings-tab-general = Allgemein
settings-tab-agents = Agenten
settings-tab-assistant = Assistent
settings-version = plaa { $version } ({ $build })
settings-version-development = plaa { $version } (Entwicklungsversion, { $build })
settings-privacy = Datenschutzerklärung
settings-choose = Auswählen …

settings-appearance-system = Wie im System
settings-appearance-light = Hell
settings-appearance-dark = Dunkel
settings-colors = Farben
settings-system-accent = Akzentfarbe des Systems verwenden
settings-omarchy-note = Die Farben werden aus der Akzentfarbe von „{ $theme }“ abgeleitet.
settings-system-accent-note = Die Farben werden aus der Akzentfarbe des Systems abgeleitet.
settings-system-accent-none = Das System hat keine Akzentfarbe, daher verwendet plaa die unten gewählte.
settings-accent-chosen-note = Die Farben werden aus der unten gewählten Farbe abgeleitet.
settings-controls = Steuerelemente
settings-overlay = Schwebende Steuerelemente
settings-overlay-note = Symbolleiste und Wiedergabesteuerung schweben über dem Bild oder dem Cover und gleiten weg, solange der Zeiger ruht oder außerhalb des Fensters ist.
settings-overlay-delay = Ausblenden nach
settings-overlay-delay-note = Wie lange der Zeiger über der Wiedergabe ruht, bevor die Steuerelemente weggleiten.
settings-seconds = { $seconds } s
settings-transparency = Transparenz
settings-transparency-note = Wie viel vom Bild durch die schwebenden Steuerelemente scheint.
settings-percent = { $percent } %
settings-corner-radius = Eckenradius
settings-corner-radius-note = Für Dialoge und die schwebenden Steuerelemente.
settings-pixels = { $pixels } px
settings-animations = Animationen
settings-animations-note = Gleitende Leisten und Bereiche, wachsende Dialoge und federnde Schaltflächen.
settings-animations-reduced = Aus, solange im System „Bewegung reduzieren“ aktiv ist.

settings-hardware = Grafikkarte verwenden
settings-hardware-note = Decodiert Videos und codiert Exporte auf der Grafikkarte: Das braucht weniger Strom, spielt große Videos flüssig ab und exportiert schneller. Gilt für danach geöffnete Dateien.
settings-audio-device = Tonausgabe
settings-audio-device-system = Systemstandard
settings-microphone-note = Tonaufnahmen nehmen ihren Ton davon auf, ebenso Bildschirm- und Kameraaufnahmen, wenn sie Ton aufnehmen.
settings-camera-note = Kameraaufnahmen nehmen ihre Bilder davon.
settings-camera-full = In voller Auflösung aufnehmen
settings-camera-full-note = Nimmt so groß auf, wie die Kamera es kann, bis 4K, statt mit höchstens 1080p. Die Dateien werden größer, und ein langsames Gerät lässt eventuell Bilder aus.
settings-resume = Dort fortsetzen, wo Sie aufgehört haben
settings-resume-note = Dateien beginnen dort, wo sie zuletzt geschlossen wurden.
settings-folder-playlists = Weitere Dateien im Ordner abspielen
settings-folder-playlists-note = Beim Öffnen einer Datei werden die anderen in ihrem Ordner aufgelistet und danach abgespielt.
settings-streams = Streams und Webvideos
settings-stream-quality = Qualität
settings-stream-quality-note = Für Streams und Webvideos, die es in mehreren Qualitäten gibt. Gilt für alles, was danach geöffnet wird.
settings-quality-auto = Automatisch, so hoch wie der Bildschirm
settings-quality-best = Beste
settings-web-pages = Webvideos mit yt-dlp abspielen
settings-web-pages-found = yt-dlp findet das Video auf Seiten wie denen von YouTube.
settings-web-pages-missing = yt-dlp ist nicht installiert. Installieren Sie es, um Videos auf Seiten wie denen von YouTube abzuspielen.
settings-default-app = Standard-App
settings-default-app-label = Dateien mit plaa öffnen
settings-default-app-note = plaa zur App machen, die Video- und Tondateien öffnet.
settings-default-app-note-windows = Windows lässt Standard-Apps nur in seinen eigenen Einstellungen wählen. Dies öffnet dort die Seite von plaa.
settings-default-app-note-macos = macOS fragt bei jedem Typ nach: MP4, MOV, MKV, WebM, MP3, M4A, FLAC und WAV.
settings-default-app-status = { $set } von { $total } Dateitypen werden mit plaa geöffnet.
settings-default-app-button = Als Standard festlegen
settings-default-app-button-windows = Einstellungen öffnen
settings-default-app-no-entry = Der Desktop-Eintrag von plaa ist nicht installiert, daher kann das System keine Dateien damit öffnen. Installieren Sie plaa aus einem Paket.
settings-default-app-no-bundle = Öffnen Sie plaa aus plaa.app, um es als Standard festzulegen.
settings-default-app-failed = plaa konnte nicht als Standard festgelegt werden: { $error }
settings-folders = Ordner
settings-sound-recordings = Tonaufnahmen
settings-video-recordings = Videoaufnahmen
settings-screenshots = Gespeicherte Frames
settings-phone = Vom Smartphone
settings-phone-sending = Vom Smartphone senden
settings-phone-sending-note = Solange plaa geöffnet ist, kann ein Smartphone in diesem Netzwerk über eine Webseite Videos und Ton an plaa senden. Videos kommen in den Ordner für Videoaufnahmen, Ton in den Ordner für Tonaufnahmen. Jede Datei wird abgespielt, sobald sie ankommt.
settings-phone-open = Öffnen Sie eine dieser Adressen auf dem Smartphone oder richten Sie seine Kamera auf den Code.
settings-phone-copy = Kopieren
settings-phone-certificate = Der Browser des Smartphones warnt, dass das Zertifikat der Seite nicht vertrauenswürdig ist, weil plaa es selbst erstellt hat. Rufen Sie die Seite trotzdem auf und setzen Sie ein Lesezeichen, um wiederzukommen.
# Keep the command as it is.
settings-phone-firewall = Die Firewall dieses Computers sperrt Port { $port } für Smartphones. Um ihn freizugeben, führen Sie aus: sudo ufw allow { $port }/tcp
# Keep phone-port and plaa.toml as they are.
settings-phone-not-started = plaa konnte die Seite nicht auf Port { $port } bereitstellen: { $reason }. Wenn ein anderes Programm diesen Port belegt, setzen Sie phone-port in plaa.toml auf einen anderen.
settings-phone-receiving = { $name } wird empfangen: { $percent } %
settings-phone-received = { $name } empfangen
settings-phone-incomplete = { $name } ist nicht vollständig angekommen.
settings-phone-new-address = Neue Adresse
settings-phone-new-address-note = Mit einer neuen Adresse funktioniert die alte auf keinem Smartphone mehr, das sie gespeichert hat.
# The page the phone opens. Short, since phone screens are narrow.
phone-page-title = An plaa senden
phone-page-intro = Wählen Sie Videos oder Ton zum Senden aus. plaa spielt sie auf dem Computer ab, sobald sie ankommen.
phone-page-pick = Dateien auswählen
phone-page-waiting = Wartet
# $done and $total are sizes such as 12 MB.
phone-page-sending = Wird gesendet: { $done } von { $total }
phone-page-sent = Gesendet
phone-page-keep-open = Lassen Sie diese Seite geöffnet, bis alle Dateien gesendet sind.
phone-page-all-sent = Alles gesendet.
phone-page-not-media = plaa spielt diese Art von Datei nicht ab.
phone-page-too-big = Diese Datei ist zu groß zum Senden.
phone-page-incomplete = Die Datei ist nicht vollständig angekommen. Senden Sie sie erneut.
phone-page-unreachable = Der Computer ist nicht erreichbar. Prüfen Sie, ob das Smartphone im selben Netzwerk ist und plaa geöffnet ist.
phone-page-not-saved = Der Computer konnte die Datei nicht speichern: { $reason }
phone-page-wrong-key = Diese Adresse ist veraltet. Öffnen Sie die Adresse, die plaa unter Einstellungen, Speicher anzeigt.
# The name a received file gets when the phone sent none.
phone-file-name = Vom Smartphone

settings-interface-language = Sprache der Oberfläche
# The first entry of the language list.
settings-language-system = Wie im System
settings-track-languages = Sprachen der Spuren
settings-track-languages-note = Sprachcodes wie en oder fra, die bevorzugte zuerst, durch Kommas getrennt. plaa wählt Audio und Untertitel in diesen Sprachen, wenn eine Datei sie enthält.
settings-audio-languages = Audio
settings-subtitle-languages = Untertitel
settings-update-held = Das Update wartet, bis die Aufnahme beendet ist.

## The AVB network, in Settings and the Network Audio sheet

settings-avb-interface = AVB-Schnittstelle
settings-avb-interface-note = Der kabelgebundene Port, an dem plaa AVB- und Milan-Talker und -Listener findet. Zum Senden ist ein Port mit PTP-Hardwareuhr nötig, etwa der eines Intel I210.
settings-avb-missing = AVB ist aus, da avb-endpointd und gptpd, die es benötigt, nicht installiert sind. Alles andere in plaa funktioniert ohne sie. Beide gibt es auf plaa.run; sobald sie installiert sind, erscheinen hier die AVB-Einstellungen.
settings-avb-off = Aus
# An interface plaa can list streams on but not send from.
settings-avb-no-clock = { $interface } (nur Auflisten: keine PTP-Uhr)
settings-avb-off-mac = { $interface } (nur Auflisten: AVB ist aus)
settings-avb-interface-note-mac = Der kabelgebundene Port, an dem plaa AVB- und Milan-Talker und -Listener findet. Gesendet wird über die eigene AVB-Entität dieses Mac; dafür muss AVB für den Port im Netzwerkgeräte-Browser von Audio-MIDI-Setup eingeschaltet sein.
settings-avb-talker-note-mac = plaa sendet den Ton des zuletzt abgespielten Fensters über die eigene AVB-Entität dieses Mac an die damit verbundenen Listener.
settings-avb-talker = Wiedergabe senden
settings-avb-talker-note = plaa wird zu einem Milan-Talker und sendet den Ton des zuletzt abgespielten Fensters an die damit verbundenen Listener.
settings-avb-video-input = Hierher gesendetes Video zeigen
settings-avb-video-input-note = Dieser Computer erhält einen Videoeingang im Netzwerk. Verbindet ein Controller eine Kamera damit, zeigt plaa sie in einem Fenster, und das Schließen des Fensters trennt die Verbindung.
settings-avb-wake = Öffnen, wenn ein Stream verbunden wird
settings-avb-wake-note = Verbindet ein Controller einen Stream mit diesem Computer, während plaa geschlossen ist, öffnet sich plaa und spielt ihn ab: Ton, wenn „Wiedergabe senden“ an ist, Video, wenn „Hierher gesendetes Video zeigen“ an ist.
# $stream is the stream's name, as "Call"; $error is the sound
# device's own words, as avb-endpointd gives them, often in English.
settings-avb-audio-error-output = { $stream } sendet Stille: { $error }
settings-avb-audio-error-input = { $stream } wird nirgends wiedergegeben: { $error }
settings-camera-sharing = Kamerafreigabe
settings-camera-sharing-note = Solange die Freigabe an ist, können sich andere Geräte im Netzwerk mit der Kamera dieses Computers verbinden. Schaltest du die Kamera in einem Anruf aus, endet auch die Freigabe, bis der Anruf vorbei ist.
settings-camera-share = Meine Kamera freigeben
settings-camera-share-off = Aus. Anrufe können die Kamera weiter nutzen.
settings-camera-share-on = An. Niemand sieht zu.
settings-camera-share-watched = An. Gesehen von { $names }.
settings-camera-share-held = Pausiert, solange ein Anruf die Kamera aus hat.
settings-camera-sharing-unplugged = Eine nicht angeschlossene Kamera
settings-camera-sharing-none = Keine Kamera angeschlossen.
settings-camera-sharing-old = avb-endpointd auf { $interface } ist zu alt, um eine Kamera freizugeben. Aktualisiere es, um eine freizugeben.
settings-mic-sharing = Mikrofonfreigabe
settings-mic-sharing-note = Solange die Freigabe an ist, können andere Geräte im Netzwerk das Mikrofon dieses Computers hören. Schaltest du dich in einem Anruf stumm, verstummt auch die Freigabe, bis der Anruf vorbei ist.
settings-mic-share = Mein Mikrofon freigeben
settings-mic-share-off = Aus. Anrufe können das Mikrofon weiter nutzen.
settings-mic-share-on = An. Niemand hört zu.
settings-mic-share-heard = An. Gehört von { $names }.
settings-mic-share-held = Pausiert, solange du in einem Anruf stummgeschaltet bist.
settings-mic-sharing-unplugged = Ein nicht angeschlossenes Mikrofon
settings-mic-sharing-old = avb-endpointd auf { $interface } ist zu alt, um ein Mikrofon freizugeben. Aktualisiere es, um eines freizugeben.
settings-sharing-no-interface = Wähle oben eine AVB-Schnittstelle, um freizugeben.
settings-sharing-not-running = avb-endpointd läuft nicht auf { $interface }. „Wiedergabe senden“ einzuschalten startet es.
# plaa's name as a Milan entity, by default.
avb-could-not-start = { $interface } konnte nicht verwendet werden: { $error }
network-title = Netzwerk-Audio
network-off = Schalten Sie in den Einstellungen „Wiedergabe senden“ ein, um im Netzwerk abzuspielen.
network-blocked = Es wird nicht gesendet: { $reason }
network-waiting = Bereit zum Senden, es wird auf die Verbindung eines Listeners gewartet.
network-sending = Wird an die verbundenen Listener gesendet.
network-looking = Listener werden gesucht …
# gptpd keeps the network's time, which plaa's stream is sent by and
# listeners play it by. It is a program of its own, which plaa's and
# triib's releases offer.
network-ptp-starting = gptpd wird gestartet, das die Netzwerkzeit bereitstellt, nach der plaa seinen Stream sendet …
network-ptp-missing = gptpd läuft nicht, daher hat der Stream von plaa keine Netzwerkzeit, und Listener können ihn möglicherweise nicht abspielen. Installieren Sie gptpd aus den Releases von plaa oder triib.
network-ptp-failed = gptpd läuft nicht, daher hat der Stream von plaa keine Netzwerkzeit, und Listener können ihn möglicherweise nicht abspielen: { $reason }
network-ptp-watching = gptpd läuft nicht, daher hat plaa keine Netzwerkzeit und zeigt Video aus dem Netzwerk möglicherweise nicht rechtzeitig an. Installieren Sie gptpd aus den Releases von plaa oder triib.
# This computer's clock as the network's grandmaster, the clock every
# other one follows, as gptpd ranks it: $priority1 is its priority1, a
# number from 0 to 254 where lower ranks higher, and $config the file
# that sets it.
network-clock-grandmaster = Dieser Computer stellt die Zeit des Netzwerks bereit, als dessen Grandmaster (priority1 { $priority1 }, festgelegt in { $config }).
network-clock-capable = Dieser Computer kann die Zeit des Netzwerks bereitstellen, sollte er an erster Stelle stehen (priority1 { $priority1 }, festgelegt in { $config }).
network-clock-never = Dieser Computer stellt die Zeit des Netzwerks nie bereit (priority1 255, festgelegt in { $config }).
network-no-listeners = Kein Listener im Netzwerk kann den Ton von plaa abspielen.
network-no-video-listeners = Kein Video-Listener im Netzwerk kann die Kamera von plaa zeigen.
avb-pipewire-alsa = Installiere pipewire-alsa, damit AVB-Streams Mikrofon und Lautsprecher des Soundservers nutzen können.
# A listener with several inputs: its name and the input's.
network-stream = { $entity }: { $stream }
network-play-on = Auf { $listener } abspielen
network-stop-on = Wiedergabe auf { $listener } beenden
network-choose-format = Format für die Wiedergabe auf { $listener } wählen
network-failed = Verbindung fehlgeschlagen: { $reason }
# Under a listener on this computer, such as one of triib's entities, while
# triib's entity service is too old to pass plaa's stream to it.
network-choose = Wählen Sie einen Listener, um zu sehen, wie er seinen Stream empfängt.
network-no-sources = Kein Talker im Netzwerk sendet in einem Format, das plaa abspielt, oder kann auf eines umstellen.
# $talker is a talker's name, or its name and its output's.
network-listen-stop = { $talker } nicht mehr hören
network-listen-lite = Der Port nutzt AVB Lite, das keine Streams reserviert: plaa spielt nur ab, was ohnehin bei diesem Computer ankommt.

# The Connect menu: the talkers on the AVB network plaa can listen to,
# those sending in a format it plays, then those that change format.
connect-looking = Talker werden gesucht …
# plaa listens through its entity, which exists only while it sends.
connect-off = Schalten Sie in den Einstellungen „Wiedergabe senden“ ein, um hier Talker zu hören.
# $reason is why plaa's entity cannot run, as network-blocked gives it.
connect-blocked = plaa kann hier nicht hören: { $reason }
connect-sending = Senden in einem Format, das plaa abspielt
connect-changing = Wechseln zu einem Format, das plaa abspielt
connect-video = Video
connect-watch = { $talker } ({ $codec })
watch-finding = Stream von { $talker } wird gesucht …
watch-reserving = Warten, bis { $talker } sendet …
watch-failed = Der Stream von { $talker } kann nicht reserviert werden: { $reason }
watch-blocked = plaa kann { $talker } nicht ansehen: { $reason }
# A talker that changes to $format for plaa, under connect-changing.
connect-change = { $talker }, in { $format }
connect-change-cuts-off = { $talker }, in { $format }, wodurch { $count ->
        [one] sein anderer Listener getrennt wird
       *[other] seine { $count } anderen Listener getrennt werden
    }

# The listener chosen: how its input takes its stream. A reservation is
# the bandwidth the network sets aside for a stream.
network-status = Status
network-not-connected = Nicht verbunden
network-from = Von { $stream }
network-from-receiving = Von { $stream }, Empfang läuft
network-from-waiting = Von { $stream }, wartet auf den Talker
network-from-failed = Von { $stream }, die Reservierung des Talkers ist fehlgeschlagen: { $reason }
# Whether the listener's media clock follows the stream's.
network-media-clock = Medientakt
network-locked = Auf den Stream synchronisiert
network-not-locked = Nicht synchronisiert
network-format = Format
# The formats both the listener and plaa's stream can be in.
network-formats = Formate, die er von plaa empfangen kann
# A stream's ID, as in 0xd111e597f5440000.
network-stream-id = Stream-ID
# The MAC address the stream is sent to.
network-destination = Ziel
# How long the stream's frames take to reach the listener, as the
# switches on the way add it up.
network-latency = Latenz
network-microseconds = { $time } µs
network-frames = Empfangene Frames
# Frames that came with a sequence number other than the next, as when
# some were lost.
network-out-of-sequence = Frames außer der Reihe
# How often the stream stopped coming while it was taken.
network-interrupted = Unterbrechungen
# Frames that came after, or long before, their time to be played.
network-late = Verspätete Frames
network-early = Verfrühte Frames
network-entity-id = Entitäts-ID

# Why a stream's reservation failed, by the MSRP failure codes of IEEE
# 802.1Q (35.2.2.8.7). A bridge is an AVB switch; the egress port is the
# port a stream leaves a bridge by.
msrp-failure-1 = unzureichende Bandbreite
msrp-failure-2 = unzureichende Bridge-Ressourcen
msrp-failure-3 = unzureichende Bandbreite für die Verkehrsklasse
msrp-failure-4 = Stream-ID wird von einem anderen Talker verwendet
msrp-failure-5 = Zieladresse wird bereits verwendet
msrp-failure-6 = von einem Stream mit höherem Rang verdrängt
msrp-failure-7 = gemeldete Latenz hat sich geändert
msrp-failure-8 = Ausgangsport ist nicht AVB-fähig
msrp-failure-9 = eine andere Zieladresse verwenden
msrp-failure-10 = keine MSRP-Ressourcen mehr
msrp-failure-11 = keine MMRP-Ressourcen mehr
msrp-failure-12 = Zieladresse kann nicht gespeichert werden
msrp-failure-13 = Priorität ist keine SR-Klassen-Priorität
msrp-failure-14 = Frames zu groß für das Medium
msrp-failure-15 = Fan-in-Port-Limit erreicht
msrp-failure-16 = erster Wert für einen registrierten Stream geändert
msrp-failure-17 = VLAN am Ausgangsport blockiert
msrp-failure-18 = VLAN-Tagging am Ausgangsport deaktiviert
msrp-failure-19 = SR-Klassen-Priorität stimmt nicht überein
msrp-failure-unknown = unbekannter Grund
# $bridge is the MAC address of the bridge reporting the failure.
msrp-failure-at = { $reason }, an der Bridge { $bridge }

## The macOS menu bar

menu-about = Über plaa
menu-settings = Einstellungen …
menu-services = Dienste
menu-hide = plaa ausblenden
menu-hide-others = Andere ausblenden
menu-show-all = Alle einblenden
menu-quit = plaa beenden
menu-file = Ablage
menu-open = Öffnen …
menu-open-address = Adresse öffnen …
menu-close = Fenster schließen
menu-edit = Bearbeiten
menu-cut = Ausschneiden
menu-copy = Kopieren
menu-paste = Einsetzen
menu-select-all = Alles auswählen
menu-undo = Widerrufen
menu-redo = Wiederholen
menu-trim = Trimmen …
menu-split = Clip teilen
menu-rotate-left = Nach links drehen
menu-rotate-right = Nach rechts drehen
menu-flip-horizontal = Horizontal spiegeln
menu-flip-vertical = Vertikal spiegeln
menu-revert = Auf Original zurücksetzen
menu-export = Exportieren …
menu-view = Darstellung
menu-playback = Wiedergabe
menu-play-pause = Abspielen oder pausieren
menu-to-start = Zum Anfang
menu-previous-chapter = Vorheriges Kapitel
menu-next-chapter = Nächstes Kapitel
menu-faster = Schneller
menu-slower = Langsamer
menu-normal-speed = Normale Geschwindigkeit
menu-ab-loop = Schleife zwischen zwei Punkten
menu-previous-frame = Vorheriges Einzelbild
menu-next-frame = Nächstes Einzelbild
menu-volume-up = Lauter
menu-volume-down = Leiser
menu-mute = Stummschalten oder Ton einschalten
menu-next-subtitles = Nächste Untertitel
menu-next-audio = Nächste Audiospur
menu-window = Fenster
menu-minimize = Im Dock ablegen
menu-zoom = Zoomen
menu-bring-all-to-front = Alle nach vorne bringen

## Editing

action-edit = Bearbeiten
title-edited = { $name } (bearbeitet)
edit-trim = Trimmen
edit-trim-apply = Trimmen
edit-split = Clip teilen
edit-remove-clip = Clip entfernen
edit-done = Fertig
edit-rotate-left = Nach links drehen
edit-rotate-right = Nach rechts drehen
edit-flip-horizontal = Horizontal spiegeln
edit-flip-vertical = Vertikal spiegeln
edit-undo = Rückgängig
edit-redo = Wiederholen
edit-revert = Auf Original zurücksetzen
action-export = Exportieren

## Exporting

export-title = Exportieren
export-format = Format
export-size = Größe
export-h264 = H.264
export-hevc = HEVC
export-av1 = AV1
export-gif = GIF
export-gif-note = Ohne Ton, höchstens { $rate } Bilder pro Sekunde; läuft in einer Schleife
export-audio-only = Nur Ton
export-size-original = { $lines }p, unverändert
export-on-graphics-card = Auf der Grafikkarte codiert ({ $api })
export-on-processor = Auf dem Prozessor codiert, was länger dauert
export-no-encoder = Für dieses Format lässt sich hier kein Encoder öffnen
export-checking = Encoder wird gesucht …
export-sound-format = Tonformat
export-quality = Qualität
export-aac = AAC
export-mp3 = MP3
export-opus = Opus
export-flac = FLAC
export-alac = ALAC
export-wav = WAV
export-aac-note = Komprimiert; läuft fast überall, auch auf Geräten von Apple
export-mp3-note = Komprimiert; läuft überall
export-opus-note = Komprimiert; der beste Klang für seine Größe, aber nicht jeder Player spielt es ab
export-flac-note = Verlustfrei: der Ton genau so, wie er ist, in einem offenen Format
export-alac-note = Verlustfrei: der Ton genau so, wie er ist, so wie Geräte von Apple ihn abspielen
export-wav-note = Unkomprimiert: der Ton genau so, wie er ist, in den größten Dateien
export-kilobits = { $rate } kb/s
export-bits = { $bits } Bit
export-rate-lower = Mit { $rate } kHz gespeichert, unter den { $file } kHz der Datei
export-choose = Exportieren …
export-name = { $name } Export
export-name-edited = { $name } bearbeitet
export-progress = „{ $name }“ wird exportiert
export-stop = Export abbrechen
notice-exported = „{ $name }“ exportiert
notice-export-stopped = Export abgebrochen
notice-export-failed = Export fehlgeschlagen: { $error }
close-title = Schließen, ohne zu exportieren?
close-unexported = Die Änderungen an „{ $name }“ gehen verloren, wenn Sie sie nicht exportieren.
close-exporting = Der Export von „{ $name }“ wird abgebrochen, und was bisher geschrieben wurde, geht verloren.
close-anyway = Schließen
close-quit-anyway = Beenden

## Recording

record-title = Tonaufnahme
record-file-name = Tonaufnahme
record-start = Aufnehmen
record-stop = Aufnahme beenden
record-no-input = Kein Mikrofon
record-microphone = Mikrofon
record-default-microphone = Systemstandard
record-playing = Was der Computer abspielt
record-mono = Mono
record-stereo = Stereo
record-channels = { $count ->
    [one] { $count } Kanal
   *[other] { $count } Kanäle
}
# The input's sample rate and channels, as "48 kHz · stereo".
record-input-format = { $rate } kHz · { $channels }
record-input-format-lowered = { $rate } kHz · { $channels }, mit { $saved } kHz gespeichert
action-record-sound = Ton aufnehmen
open-record-sound = Neue Tonaufnahme
start-record-sound = Ton aufnehmen
menu-record-sound = Neue Tonaufnahme
record-screen-title = Bildschirmaufnahme
record-screen-file-name = Bildschirmaufnahme
record-screen-whole = Bildschirm
record-screen-number = Bildschirm { $number }
record-screen-main = Bildschirm { $number } (Hauptbildschirm)
record-screens = Bildschirme
record-windows = Fenster
record-screen-what = Was aufgenommen wird
# The most pictures a second a screen recording keeps, as "60 fps".
record-rate = { $rate } fps
record-rate-every = Jedes Bild
record-rate-tip = Bilder pro Sekunde
# The recording's size, and the pictures it dropped as the encoder fell
# behind, as "12.3 MB · 4 dropped".
record-dropped = { $size } · { $count } verworfen
record-screen-window = Fenster
# What is shared and its size, as "Whole screen · 3840 × 2160".
record-screen-size = { $what } · { $width } × { $height }
record-screen-ended = Nicht mehr freigegeben
record-screen-again = Neu wählen
record-screen-failed = Der Bildschirm konnte nicht aufgenommen werden
record-sound = Ton
record-no-sound = Kein Ton
# How much louder the input is taken, for a quiet microphone.
record-gain = Lauter
record-gain-value = +{ $decibels } dB
record-level-automatically = Pegel automatisch anpassen
record-hide-title = plaa wird während der Aufnahme ausgeblendet
record-hide-tray = Um die Aufnahme zu beenden, klicken Sie auf den roten Punkt, den plaa im Infobereich anzeigt, oder öffnen Sie plaa erneut.
record-hide-reopen = Um die Aufnahme zu beenden, öffnen Sie plaa erneut.
record-hide-start = Aufnahme starten
record-tray-title = plaa nimmt den Bildschirm auf
record-tray-tip = Klicken, um die Aufnahme zu beenden
action-record-screen = Bildschirm aufnehmen
open-record-screen = Neue Bildschirmaufnahme
start-record-screen = Bildschirm aufnehmen
menu-record-screen = Neue Bildschirmaufnahme
record-camera-title = Kameraaufnahme
record-camera-file-name = Kameraaufnahme
record-camera = Kamera
record-camera-failed = Die Kamera konnte nicht geöffnet werden
record-name-title = Aufnahme benennen
record-name-note = Sie ist als „{ $name }“ in { $folder } gespeichert.
record-name-label = Name
record-name-keep = Behalten
record-name-rename = Umbenennen
record-name-taken = Dort gibt es schon eine Datei namens „{ $name }“.
record-name-invalid = Ein Name darf keines dieser Zeichen enthalten: / \ : * ? " < > |
record-name-failed = Umbenennen fehlgeschlagen: { $error }
action-record-camera = Kamera aufnehmen
open-record-camera = Neue Kameraaufnahme
start-record-camera = Kamera aufnehmen
menu-record-camera = Neue Kameraaufnahme
notice-no-camera = Es gibt keine Kamera zum Aufnehmen
notice-recorded = „{ $name }“ in { $folder } gespeichert
notice-record-failed = Aufnahme fehlgeschlagen: { $error }

## Outside control: AI agents, through plaa --mcp

settings-allow-outside-control = Steuerung von außen erlauben
settings-allow-outside-control-note = KI-Agenten wie Claude Code können über plaa --mcp sehen, was in plaa läuft, und es steuern. plaa fragt vor jedem neuen Agenten nach.
# $agents is a list of agent names, such as claude-code.
settings-allowed-agents = Erlaubt: { $agents }
settings-forget-agents = Vergessen
settings-ask-before-note = Vor diesen Aktionen eines Agenten nachfragen:
settings-ask-reading = Wiedergabe oder Bild ansehen
settings-ask-playing = Wiedergabe, Ton oder Vollbild steuern
settings-ask-opening = Datei öffnen oder Fenster schließen
settings-ask-editing = Datei bearbeiten oder exportieren
# $agent is the agent's name, such as Claude Code.
agent-prompt-title = { $agent } erlauben, plaa zu steuern?
agent-prompt-body = { $agent } möchte die Steuerung von außen in plaa nutzen, um zu sehen, was läuft, und es zu steuern. Sie können die Steuerung von außen in den Einstellungen ausschalten.
agent-prompt-allow = Erlauben
agent-prompt-deny = Nicht erlauben
# The prompt before an agent's tool runs; $agent is the agent's name.
agent-ask-read = { $agent } erlauben, zu sehen, was hier läuft?
agent-ask-play = { $agent } erlauben, die Wiedergabe hier zu steuern?
agent-ask-open = { $agent } erlauben, ein Fenster zu öffnen oder zu schließen?
agent-ask-edit = { $agent } erlauben, hier zu bearbeiten oder zu exportieren?
agent-working = { $agent } arbeitet…
# $tool is the name of what the agent asks to do, such as Seek.
agent-ask-body = { $agent } möchte „{ $tool }“ verwenden. In den Einstellungen legen Sie fest, wonach plaa fragt.

## Casting to a TV or speaker on the network

cast-looking = Fernseher und Lautsprecher werden gesucht …
cast-none = Es wurde kein Fernseher, Lautsprecher oder Chromecast gefunden.
# $renderer is the TV's or speaker's name.
cast-stop = Wiedergabe auf { $renderer } beenden
notice-casting = Wiedergabe auf { $renderer }.
notice-cast-failed = Wiedergabe auf { $renderer } fehlgeschlagen: { $reason }
cast-web-page = Webseiten lassen sich noch nicht streamen: Öffnen Sie stattdessen die Adresse des Videos selbst.

## The assistant panel, and its models in Settings

assistant-add-another = Modell hinzufügen …
assistant-add-model = Der Assistent braucht ein Modell: ein Cloud-Modell mit seinem API-Schlüssel oder ein lokales Modell.
assistant-ask = Fragen zur Wiedergabe
# $model is the model's name, as in assistant-problem-context.
assistant-compacted = Der Chat wurde zu lang, als dass { $model } ihn auf einmal lesen könnte, daher wurde sein früherer Teil zusammengefasst. Der Assistent sieht sich vielleicht noch einmal an, was er gesehen hat.
assistant-compacting = Der bisherige Chat wird zusammengefasst
# A heading in the model menu for models on this computer; $provider is
# the server, such as Ollama.
assistant-group-local = { $provider } auf diesem Computer
# A heading for models on another computer; $host is its address, such
# as 192.168.4.61.
assistant-group-remote = { $provider } auf { $host }
assistant-new-chat = Neuer Chat
assistant-no-model = Fügen Sie zuerst in den Einstellungen ein Modell hinzu.
assistant-open-settings = Modell hinzufügen
# Why the assistant's model did not answer. $model is the model's name,
# such as qwen3.8; $provider is who serves it, such as Anthropic or Ollama.
assistant-problem-context = Das Gespräch passt nicht mehr in das, was { $model } auf einmal lesen kann. Beginnen Sie einen neuen Chat oder wählen Sie ein Modell, das mehr lesen kann.
assistant-problem-credit = { $provider } meldet, dass das Konto kein Guthaben hat. Für ein neues Konto muss erst Guthaben auf der Website von { $provider } gekauft werden, bevor der Schlüssel funktioniert; versuchen Sie es dann erneut.
assistant-problem-key = { $provider } hat den API-Schlüssel abgelehnt. Prüfen Sie ihn in den Einstellungen.
assistant-problem-model = { $provider } hat kein Modell namens { $model }. Prüfen Sie den Namen in den Einstellungen.
# $message is what the provider said, untranslated.
assistant-problem-other = { $model } hat nicht geantwortet: { $message }
assistant-problem-rate = { $provider } bittet darum, langsamer zu machen. Versuchen Sie es gleich noch einmal.
# $message is the provider's own words, untranslated, such as which limit
# was reached and when to try again.
assistant-problem-rate-said = { $provider } bittet darum, langsamer zu machen: { $message }
assistant-problem-refused = { $model } hat eine Antwort abgelehnt.
assistant-problem-unavailable = { $provider } ist ausgelastet oder hat Probleme. Versuchen Sie es gleich noch einmal.
assistant-problem-unreachable = plaa konnte { $provider } nicht erreichen. Prüfen Sie Ihre Verbindung oder ob der Server läuft.
assistant-running = Läuft …
assistant-send = Senden
assistant-shortened = Der Chat war zu lang, als dass { $model } ihn auf einmal lesen könnte, daher wurden frühere Tool-Ergebnisse weggelassen. Der Assistent sieht sich vielleicht noch einmal an, was er gesehen hat.
assistant-stop = Stoppen
assistant-stopped = Gestoppt.
# $model is the model's name, such as claude-sonnet-5.
assistant-switched = Jetzt im Gespräch mit { $model }.
assistant-thinking = Denkt nach …
# Folded away above a reply: what the model thought before it.
assistant-thoughts = Gedanken
assistant-title = Assistent
settings-assistant-add = Modell hinzufügen
settings-assistant-add-button = Hinzufügen
# $model is the model's name.
settings-assistant-added = { $model } hat geantwortet und wurde hinzugefügt.
settings-assistant-added-tag = Hinzugefügt
# $example is an address, such as http://localhost:11434.
settings-assistant-address = Adresse, etwa { $example }
settings-assistant-change-key = Schlüssel ändern
# The menu entry for a server that speaks OpenAI's API.
settings-assistant-compatible = OpenAI-kompatibler Server
# The menu of how much a local model reads at once.
settings-assistant-context = Kontext
settings-assistant-context-note = Mit mehr kann der Assistent mehr von einem Chat im Blick behalten, aber das Modell braucht mehr Arbeitsspeicher und antwortet womöglich langsamer.
# $thousands is the size in thousands of tokens, such as 32.
settings-assistant-context-size = { $thousands }K Tokens
# Opens the provider's page that fixes the problem shown, such as billing.
settings-assistant-fix-it = Seite öffnen
# $provider is a local server, such as Ollama; $address is where it answered.
settings-assistant-found-at = { $provider } läuft unter { $address }.
settings-assistant-found-none = { $provider } hat noch keine Modelle. Laden Sie damit eines herunter und suchen Sie dann erneut.
settings-assistant-get-key = API-Schlüssel holen
settings-assistant-get-server = { $provider } herunterladen
settings-assistant-in-use = Wird verwendet
settings-assistant-key = API-Schlüssel
# $error is what the keychain said.
settings-assistant-key-failed = Der Schlüssel konnte nicht im Schlüsselbund gespeichert werden: { $error }
settings-assistant-key-kept = Ihr Schlüssel für { $provider } wird im Schlüsselbund des Systems aufbewahrt.
settings-assistant-key-needed = Dieses Modell braucht einen API-Schlüssel.
settings-assistant-key-refused = { $provider } hat diesen Schlüssel abgelehnt. Prüfen Sie, ob er vollständig und aus dem richtigen Konto kopiert wurde.
# $provider is a cloud provider, such as Anthropic.
settings-assistant-key-where = Erstellen Sie auf der Website von { $provider } einen Schlüssel und fügen Sie ihn hier ein.
settings-assistant-look-again = Erneut suchen
settings-assistant-looking = Modelle werden gesucht …
# $example is a model name, such as claude-sonnet-5-5.
settings-assistant-model = Modell, etwa { $example }
settings-assistant-no-server = plaa hat auf diesem Computer kein laufendes { $provider } gefunden. Starten Sie es oder geben Sie unten seine Adresse an.
settings-assistant-https = Auf Android verbindet sich plaa mit { $provider } nur über https. Geben Sie unten eine Adresse an, die mit https:// beginnt, und prüfen Sie, ob der Server läuft.
settings-assistant-no-tools = Kann keine Tools nutzen, die der Assistent braucht
settings-assistant-none = Noch keine Modelle. Fügen Sie unten eines hinzu: Ein lokales Modell, etwa das von Ollama, bleibt auf diesem Computer; ein Cloud-Modell braucht einen API-Schlüssel seines Anbieters.
settings-assistant-note = Die Modelle, mit denen der Assistent sprechen kann. Schlüssel werden im Schlüsselbund des Systems aufbewahrt.
# Shows the address field, to use a server on another computer.
settings-assistant-other-address = Andere Adresse verwenden
settings-assistant-recommended = Empfohlen
settings-assistant-remove = Entfernen
settings-assistant-sees = Erkennt Bilder
settings-assistant-trying = Wird getestet …
settings-assistant-use = Verwenden
settings-assistant-use-key = Weiter
settings-assistant-uses-tools = Nutzt Tools
