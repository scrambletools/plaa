package run.plaa;

import android.app.Notification;
import android.app.NotificationManager;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.os.IBinder;

public class PlaybackService extends Service {
    static final String PLAY = "run.plaa.PLAY";
    static final String PAUSE = "run.plaa.PAUSE";

    private static PlaybackService running;
    private boolean foreground;

    static void show(Context context, boolean on) {
        if (running != null) {
            running.show(on);
        } else if (on) {
            try {
                context.startForegroundService(new Intent(context, PlaybackService.class));
            } catch (RuntimeException error) {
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
            // Android ends plaa if this does not show within seconds.
            show(true);
        }
        return START_NOT_STICKY;
    }

    @Override
    public void onTaskRemoved(Intent root) {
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
