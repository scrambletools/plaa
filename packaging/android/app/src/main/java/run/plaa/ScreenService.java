package run.plaa;

import android.app.Activity;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.graphics.PixelFormat;
import android.graphics.Point;
import android.graphics.drawable.Icon;
import android.hardware.display.DisplayManager;
import android.hardware.display.VirtualDisplay;
import android.media.Image;
import android.media.ImageReader;
import android.media.projection.MediaProjection;
import android.media.projection.MediaProjectionManager;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.IBinder;
import android.util.Log;
import android.view.Display;

import java.nio.ByteBuffer;

/** Shares the screen with plaa's recorder, for as long as Android shows its notification. */
public class ScreenService extends Service {
    /** What the encoders of most phones take. */
    private static final int SHORT_SIDE_MOST = 1080;
    private static final int NOTIFICATION = 2;
    private static final String CHANNEL = "recording";
    private static final String STOP = "run.plaa.STOP";

    static native void nativePicture(ByteBuffer pixels, int stride, int width, int height);

    static native void nativeShared(boolean shared);

    private static ScreenService running;
    private static String[] labels;

    private boolean letGo;
    private MediaProjection projection;
    private VirtualDisplay display;
    private ImageReader reader;
    private HandlerThread thread;

    static void start(Context context, Intent granted, boolean sound, String[] labels) {
        ScreenService.labels = labels;
        try {
            context.startForegroundService(new Intent(context, ScreenService.class)
                    .putExtra("granted", granted)
                    .putExtra("sound", sound));
        } catch (RuntimeException error) {
            failed(error);
        }
    }

    static void stop() {
        ScreenService service = running;
        if (service != null) {
            service.mainHandler().post(service::stopSelf);
        }
    }

    /** Stops for plaa, which may already ask to share again. */
    static void letGo() {
        ScreenService service = running;
        if (service != null) {
            service.mainHandler().post(() -> {
                service.letGo = true;
                service.stopSelf();
            });
        }
    }

    /** Lets plaa use the microphone behind other apps too. */
    static void listen() {
        ScreenService service = running;
        if (service != null) {
            service.mainHandler().post(() -> {
                try {
                    service.startForeground(NOTIFICATION, service.notification(),
                            ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION
                                    | ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE);
                } catch (RuntimeException error) {
                    Log.w("plaa", "the microphone behind other apps", error);
                }
            });
        }
    }

    private static void failed(RuntimeException error) {
        Log.w("plaa", "sharing the screen", error);
        nativeShared(false);
    }

    private Handler mainHandler() {
        return new Handler(getMainLooper());
    }

    @Override
    public void onCreate() {
        super.onCreate();
        running = this;
    }

    @Override
    @SuppressWarnings("deprecation")
    public int onStartCommand(Intent intent, int flags, int id) {
        Intent granted = intent == null ? null : intent.getParcelableExtra("granted");
        if (granted == null || projection != null) {
            stopSelf();
            return START_NOT_STICKY;
        }
        try {
            int types = ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION;
            if (intent.getBooleanExtra("sound", false)) {
                types |= ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE;
            }
            startForeground(NOTIFICATION, notification(), types);
            share(granted);
            nativeShared(true);
        } catch (RuntimeException error) {
            failed(error);
            stopSelf();
        }
        return START_NOT_STICKY;
    }

    @SuppressWarnings("deprecation")
    private void share(Intent granted) {
        Point size = new Point();
        getSystemService(DisplayManager.class).getDisplay(Display.DEFAULT_DISPLAY)
                .getRealSize(size);
        float scale = Math.min(1f, (float) SHORT_SIDE_MOST / Math.min(size.x, size.y));
        int width = Math.round(size.x * scale / 2) * 2;
        int height = Math.round(size.y * scale / 2) * 2;
        thread = new HandlerThread("plaa-screen");
        thread.start();
        Handler handler = new Handler(thread.getLooper());
        projection = getSystemService(MediaProjectionManager.class)
                .getMediaProjection(Activity.RESULT_OK, granted);
        projection.registerCallback(new MediaProjection.Callback() {
            @Override
            public void onStop() {
                stopSelf();
            }
        }, mainHandler());
        reader = ImageReader.newInstance(width, height, PixelFormat.RGBA_8888, 3);
        reader.setOnImageAvailableListener(ScreenService::taken, handler);
        display = projection.createVirtualDisplay("plaa", width, height,
                getResources().getConfiguration().densityDpi,
                DisplayManager.VIRTUAL_DISPLAY_FLAG_AUTO_MIRROR, reader.getSurface(), null,
                handler);
    }

    private static void taken(ImageReader reader) {
        try (Image image = reader.acquireLatestImage()) {
            if (image != null) {
                Image.Plane plane = image.getPlanes()[0];
                nativePicture(plane.getBuffer(), plane.getRowStride(), image.getWidth(),
                        image.getHeight());
            }
        } catch (IllegalStateException ignored) {
            // The reader closed meanwhile.
        }
    }

    private Notification notification() {
        getSystemService(NotificationManager.class).createNotificationChannel(
                new NotificationChannel(CHANNEL, labels[0], NotificationManager.IMPORTANCE_LOW));
        PendingIntent opening = PendingIntent.getActivity(this, 0,
                new Intent(this, PlaaActivity.class).setAction(Intent.ACTION_MAIN)
                        .addCategory(Intent.CATEGORY_LAUNCHER),
                PendingIntent.FLAG_IMMUTABLE);
        Notification.Builder builder = new Notification.Builder(this, CHANNEL)
                .setSmallIcon(R.drawable.ic_playing)
                .setContentTitle(labels[0])
                .setContentIntent(opening)
                .setOngoing(true)
                .addAction(new Notification.Action.Builder(
                        Icon.createWithResource(this, R.drawable.ic_playing), labels[1],
                        PendingIntent.getBroadcast(this, 0,
                                new Intent(this, Stopping.class).setAction(STOP),
                                PendingIntent.FLAG_IMMUTABLE)).build());
        if (android.os.Build.VERSION.SDK_INT >= android.os.Build.VERSION_CODES.S) {
            builder.setForegroundServiceBehavior(Notification.FOREGROUND_SERVICE_IMMEDIATE);
        }
        return builder.build();
    }

    public static class Stopping extends android.content.BroadcastReceiver {
        @Override
        public void onReceive(Context context, Intent intent) {
            ScreenService.stop();
        }
    }

    @Override
    public void onDestroy() {
        running = null;
        if (display != null) {
            display.release();
        }
        if (reader != null) {
            reader.close();
        }
        if (projection != null) {
            projection.stop();
        }
        if (thread != null) {
            thread.quitSafely();
        }
        if (!letGo) {
            nativeShared(false);
        }
        super.onDestroy();
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }
}
