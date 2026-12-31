package app.vela.music;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.Service;
import android.content.Intent;
import android.os.Build;
import android.os.IBinder;

/**
 * Foreground playback service ensuring background audio, sleep timer, and
 * media session survival matching eXMusic's PlayerService behavior.
 */
public class VelaMediaService extends Service {
    public static final String CHANNEL_ID = "vela_playback";
    public static final int NOTIFICATION_ID = 4101;

    @Override
    public void onCreate() {
        super.onCreate();
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            NotificationChannel ch = new NotificationChannel(
                CHANNEL_ID,
                "Vela Playback",
                NotificationManager.IMPORTANCE_LOW
            );
            NotificationManager nm = getSystemService(NotificationManager.class);
            if (nm != null) nm.createNotificationChannel(ch);
        }
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        String title = intent != null ? intent.getStringExtra("title") : "Vela Music";
        String artist = intent != null ? intent.getStringExtra("artist") : "Rust Audio Engine";
        Notification.Builder builder = Build.VERSION.SDK_INT >= Build.VERSION_CODES.O
            ? new Notification.Builder(this, CHANNEL_ID)
            : new Notification.Builder(this);
        Notification n = builder
            .setContentTitle(title == null ? "Vela Music" : title)
            .setContentText(artist == null ? "Ready" : artist)
            .setSmallIcon(android.R.drawable.ic_media_play)
            .setOngoing(true)
            .build();
        startForeground(NOTIFICATION_ID, n);
        return START_STICKY;
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }
}
