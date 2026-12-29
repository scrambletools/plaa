package run.plaa;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.drawable.Icon;
import android.media.AudioAttributes;
import android.media.AudioFocusRequest;
import android.media.AudioManager;
import android.media.MediaMetadata;
import android.media.session.MediaSession;
import android.media.session.PlaybackState;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;

/**
 * What plays, told to Android: the controls in the notifications, on the
 * lock screen and on headphones, and the turn to make sound among other
 * apps. For crates/plaa/src/android_media.rs.
 *
 * Everything here runs on Android's main thread but update, which plaa
 * calls from its own.
 */
final class Playing {
    /** What is asked of the player; as crates/plaa/src/android_media.rs reads it. */
    private static final int PLAY = 0;
    private static final int PAUSE = 1;
    private static final int STOP = 2;
    private static final int NEXT = 3;
    private static final int PREVIOUS = 4;
    private static final int SEEK_TO = 5;

    static native void nativeCommand(int command, long milliseconds);

    static final int NOTIFICATION = 1;
    private static final String CHANNEL = "playing";
    /** The longest side of a cover, as larger ones cannot be handed over. */
    private static final int COVER = 512;

    /** Play, pause, and what Settings call the notification, in the user's
     * language. */
    private static String[] labels;

    private static Playing playing;

    private final Context context;
    private final MediaSession session;
    private final AudioManager audio;
    private final AudioFocusRequest focus;
    private boolean focused;
    /** Another app, such as a call, has the sound for a moment. */
    private boolean interrupted;
    private boolean on;
    private String title = "";
    private String artist;
    private String art;
    private Bitmap cover;

    private Playing(Context context) {
        this.context = context;
        session = new MediaSession(context, "plaa");
        session.setCallback(new MediaSession.Callback() {
            @Override
            public void onPlay() {
                interrupted = false;
                nativeCommand(PLAY, 0);
            }

            @Override
            public void onPause() {
                interrupted = false;
                nativeCommand(PAUSE, 0);
            }

            @Override
            public void onStop() {
                nativeCommand(STOP, 0);
            }

            @Override
            public void onSkipToNext() {
                nativeCommand(NEXT, 0);
            }

            @Override
            public void onSkipToPrevious() {
                nativeCommand(PREVIOUS, 0);
            }

            @Override
            public void onSeekTo(long position) {
                nativeCommand(SEEK_TO, position);
            }
        });
        session.setSessionActivity(opening());
        audio = context.getSystemService(AudioManager.class);
        AudioAttributes media = new AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_MEDIA)
                .setContentType(AudioAttributes.CONTENT_TYPE_MOVIE)
                .build();
        focus = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
                .setAudioAttributes(media)
                .setOnAudioFocusChangeListener(this::focusChanged)
                .build();
        // Headphones pulled out: not on through the speaker.
        context.registerReceiver(new BroadcastReceiver() {
            @Override
            public void onReceive(Context context, Intent intent) {
                if (on) {
                    nativeCommand(PAUSE, 0);
                }
            }
        }, new IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY));
        context.getSystemService(NotificationManager.class).createNotificationChannel(
                new NotificationChannel(CHANNEL, labels[2],
                        NotificationManager.IMPORTANCE_LOW));
    }

    private void focusChanged(int change) {
        switch (change) {
            case AudioManager.AUDIOFOCUS_LOSS:
                focused = false;
                interrupted = false;
                nativeCommand(PAUSE, 0);
                break;
            case AudioManager.AUDIOFOCUS_LOSS_TRANSIENT:
                interrupted = on;
                nativeCommand(PAUSE, 0);
                break;
            case AudioManager.AUDIOFOCUS_GAIN:
                if (interrupted) {
                    interrupted = false;
                    nativeCommand(PLAY, 0);
                }
                break;
            default:
                // Android itself turns plaa down under a short sound.
                break;
        }
    }

    private PendingIntent opening() {
        return PendingIntent.getActivity(context, 0,
                new Intent(context, PlaaActivity.class).setAction(Intent.ACTION_MAIN)
                        .addCategory(Intent.CATEGORY_LAUNCHER),
                PendingIntent.FLAG_IMMUTABLE);
    }

    static void label(String[] texts) {
        labels = texts;
    }

    /** What plays now, or nothing when stopped; called from plaa's thread. */
    static void update(Context context, boolean stopped, boolean on, String title, String artist,
            String album, long length, String art, long position, float rate, boolean previous,
            boolean next, boolean seek) {
        new Handler(Looper.getMainLooper()).post(() -> {
            if (playing == null) {
                if (stopped) {
                    return;
                }
                playing = new Playing(context);
            }
            playing.show(stopped, on, title, artist, album, length, art, position, rate, previous,
                    next, seek);
        });
    }

    private void show(boolean stopped, boolean on, String title, String artist, String album,
            long length, String art, long position, float rate, boolean previous, boolean next,
            boolean seek) {
        this.on = on;
        if (stopped) {
            session.setActive(false);
            PlaybackService.stop(context);
            if (focused) {
                audio.abandonAudioFocusRequest(focus);
                focused = false;
            }
            return;
        }
        if (on && !focused) {
            focused = audio.requestAudioFocus(focus) == AudioManager.AUDIOFOCUS_REQUEST_GRANTED;
            if (!focused) {
                // A call goes on.
                nativeCommand(PAUSE, 0);
            }
        }
        this.title = title;
        this.artist = artist;
        if (art == null ? this.art != null : !art.equals(this.art)) {
            this.art = art;
            cover = art == null ? null : cover(art);
        }
        MediaMetadata.Builder data = new MediaMetadata.Builder()
                .putString(MediaMetadata.METADATA_KEY_TITLE, title)
                .putString(MediaMetadata.METADATA_KEY_ARTIST, artist)
                .putString(MediaMetadata.METADATA_KEY_ALBUM, album)
                // -1 where it has no end.
                .putLong(MediaMetadata.METADATA_KEY_DURATION, length);
        if (cover != null) {
            data.putBitmap(MediaMetadata.METADATA_KEY_ALBUM_ART, cover);
        }
        session.setMetadata(data.build());
        long actions = PlaybackState.ACTION_PLAY | PlaybackState.ACTION_PAUSE
                | PlaybackState.ACTION_PLAY_PAUSE | PlaybackState.ACTION_STOP
                | (previous ? PlaybackState.ACTION_SKIP_TO_PREVIOUS : 0)
                | (next ? PlaybackState.ACTION_SKIP_TO_NEXT : 0)
                | (seek ? PlaybackState.ACTION_SEEK_TO : 0);
        session.setPlaybackState(new PlaybackState.Builder()
                .setActions(actions)
                .setState(on ? PlaybackState.STATE_PLAYING : PlaybackState.STATE_PAUSED,
                        position, on ? rate : 0)
                .build());
        session.setActive(true);
        PlaybackService.show(context, on);
    }

    private static Bitmap cover(String path) {
        BitmapFactory.Options options = new BitmapFactory.Options();
        options.inJustDecodeBounds = true;
        BitmapFactory.decodeFile(path, options);
        int longest = Math.max(options.outWidth, options.outHeight);
        options.inJustDecodeBounds = false;
        options.inSampleSize = Math.max(1, longest / COVER);
        return BitmapFactory.decodeFile(path, options);
    }

    /** The notification Android makes the controls of; null when none played. */
    static Notification notification() {
        return playing == null ? null : playing.made();
    }

    private Notification made() {
        // From Android 13 on, the buttons come from the session alone; 11
        // and 12 show these.
        Notification.Action toggle = new Notification.Action.Builder(
                Icon.createWithResource(context, on ? android.R.drawable.ic_media_pause
                        : android.R.drawable.ic_media_play),
                labels[on ? 1 : 0],
                PendingIntent.getService(context, on ? 1 : 2,
                        new Intent(context, PlaybackService.class)
                                .setAction(on ? PlaybackService.PAUSE : PlaybackService.PLAY),
                        PendingIntent.FLAG_IMMUTABLE)).build();
        return new Notification.Builder(context, CHANNEL)
                .setSmallIcon(R.drawable.ic_playing)
                .setContentTitle(title)
                .setContentText(artist)
                .setLargeIcon(cover)
                .setContentIntent(opening())
                .setVisibility(Notification.VISIBILITY_PUBLIC)
                .addAction(toggle)
                .setStyle(new Notification.MediaStyle()
                        .setMediaSession(session.getSessionToken())
                        .setShowActionsInCompactView(0))
                .build();
    }

    static void command(boolean play) {
        if (playing != null) {
            nativeCommand(play ? PLAY : PAUSE, 0);
        }
    }

    static void failed(RuntimeException error) {
        Log.w("plaa", "playing in the background", error);
    }
}
