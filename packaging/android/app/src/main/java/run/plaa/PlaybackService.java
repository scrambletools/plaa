package run.plaa;

import android.app.Notification;
import android.app.NotificationManager;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.os.IBinder;

/** Keeps plaa playing while another app shows or the screen is off. */
public class PlaybackService extends Service {
    static final String PLAY = "run.plaa.PLAY";
    static final String PAUSE = "run.plaa.PAUSE";

    /** The service while it runs, on the main thread as everything here. */
    private static PlaybackService running;
    private boolean foreground;

    /** Shows what plays, and holds plaa up while it does. */
    static void show(Context context, boolean on) {
        if (running != null) {
            running.show(on);
        } else if (on) {
            try {
                context.startForegroundService(new Intent(context, PlaybackService.class));
            } catch (RuntimeException error) {
                // Android refuses one started from behind another app.
                Playing.failed(error);
            }
        }
    }

    static void stop(Context context) {
        if (running != null) {
            running.stopForeground(STOP_FOREGROUND_REMOVE);
            running.stopSelf();
        }
    }

    private void show(boolean on) {
        Notification notification = Playing.notification();
        if (notification == null) {
            return;
        }
        if (on && !foreground) {
            try {
                startForeground(Playing.NOTIFICATION, notification,
                        ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK);
                foreground = true;
                return;
            } catch (RuntimeException error) {
                Playing.failed(error);
            }
        }
        getSystemService(NotificationManager.class).notify(Playing.NOTIFICATION, notification);
        if (!on && foreground) {
            // It can be swiped away while nothing plays.
            stopForeground(STOP_FOREGROUND_DETACH);
            foreground = false;
        }
    }

    @Override
    public void onCreate() {
        super.onCreate();
        running = this;
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int id) {
        String action = intent == null ? null : intent.getAction();
        if (PLAY.equals(action) || PAUSE.equals(action)) {
            Playing.command(PLAY.equals(action));
        } else {
            // Started to hold plaa up, it must show within seconds, even
            // if the playing ended meanwhile.
            show(true);
        }
        return START_NOT_STICKY;
    }

    @Override
    public void onTaskRemoved(Intent root) {
        // Swiped away while paused, plaa is done; while it plays, it goes on.
        if (!foreground) {
            getSystemService(NotificationManager.class).cancel(Playing.NOTIFICATION);
            stopSelf();
        }
    }

    @Override
    public void onDestroy() {
        running = null;
        super.onDestroy();
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }
}
