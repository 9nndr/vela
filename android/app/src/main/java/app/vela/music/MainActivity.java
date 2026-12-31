package app.vela.music;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.content.ContentValues;
import android.content.Intent;
import android.database.Cursor;
import android.database.sqlite.SQLiteDatabase;
import android.graphics.Color;
import android.media.AudioAttributes;
import android.media.MediaPlayer;
import android.media.PlaybackParams;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.view.Window;
import android.view.WindowManager;
import android.webkit.JavascriptInterface;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import java.io.BufferedReader;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import org.json.JSONArray;
import org.json.JSONObject;

/**
 * Real Android host connecting the Obsidian Aurora UI to:
 * 1) `libvela_core.so` (Rust core engine via JNI)
 * 2) Live TLS HTTPS transport (`HttpURLConnection` GET/POST for InnerTube, Lyrics, SponsorBlock, Piped)
 * 3) Real `MediaPlayer` audio streaming with speed/volume/seek/completion callbacks
 * 4) Real `SQLiteDatabase` persistence (all 14 eXMusic v32 tables)
 */
public class MainActivity extends Activity {
    private WebView webView;
    private MediaPlayer mediaPlayer;
    private VelaDatabase database;
    private VelaPoTokenBridge poTokenBridge;
    private final Handler mainHandler = new Handler(Looper.getMainLooper());
    private boolean playerPrepared = false;
    private int currentDurationMs = 0;

    @SuppressLint("SetJavaScriptEnabled")
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        database = new VelaDatabase(this);
        database.getWritableDatabase();

        poTokenBridge = new VelaPoTokenBridge(this);
        poTokenBridge.init();

        Window w = getWindow();
        w.setStatusBarColor(Color.parseColor("#06070B"));
        w.setNavigationBarColor(Color.parseColor("#06070B"));
        w.addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS);

        webView = new WebView(this);
        webView.setBackgroundColor(Color.parseColor("#06070B"));
        WebSettings s = webView.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setDatabaseEnabled(true);
        s.setMediaPlaybackRequiresUserGesture(false);
        s.setMixedContentMode(WebSettings.MIXED_CONTENT_ALWAYS_ALLOW);
        webView.setWebViewClient(new WebViewClient());
        webView.addJavascriptInterface(new Bridge(), "VelaHost");
        webView.loadUrl("file:///android_asset/web/index.html");
        setContentView(webView);
    }

    private void notifyJs(String js) {
        mainHandler.post(() -> {
            if (webView != null) {
                webView.evaluateJavascript(js, null);
            }
        });
    }

    private void startForegroundMeta(String title, String artist) {
        try {
            Intent svc = new Intent(this, VelaMediaService.class);
            svc.putExtra("title", title);
            svc.putExtra("artist", artist);
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                startForegroundService(svc);
            } else {
                startService(svc);
            }
        } catch (Exception ignored) {}
    }

    private void ensurePlayer() {
        if (mediaPlayer == null) {
            mediaPlayer = new MediaPlayer();
            mediaPlayer.setAudioAttributes(
                new AudioAttributes.Builder()
                    .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .build()
            );
            mediaPlayer.setOnPreparedListener(mp -> {
                playerPrepared = true;
                currentDurationMs = Math.max(0, mp.getDuration());
                mp.start();
                notifyJs("window.__velaOnPrepared && window.__velaOnPrepared(" + currentDurationMs + ")");
            });
            mediaPlayer.setOnCompletionListener(mp -> {
                notifyJs("window.__velaOnEnded && window.__velaOnEnded()");
            });
            mediaPlayer.setOnErrorListener((mp, what, extra) -> {
                playerPrepared = false;
                notifyJs("window.__velaOnError && window.__velaOnError(" + what + "," + extra + ")");
                return true;
            });
        }
    }

    private String readStream(InputStream is) throws Exception {
        if (is == null) return "";
        BufferedReader br = new BufferedReader(new InputStreamReader(is, StandardCharsets.UTF_8));
        StringBuilder sb = new StringBuilder();
        String line;
        while ((line = br.readLine()) != null) {
            sb.append(line).append('\n');
        }
        br.close();
        return sb.toString();
    }

    public final class Bridge {
        @JavascriptInterface
        public String dispatch(String requestJson) {
            if (VelaNative.isLoaded()) {
                return VelaNative.dispatchJson(requestJson);
            }
            return "{\"ok\":false,\"error\":\"native library not loaded\"}";
        }

        @JavascriptInterface
        public boolean isNativeReady() {
            return VelaNative.isLoaded();
        }

        @JavascriptInterface
        public String httpGet(String urlStr) {
            HttpURLConnection conn = null;
            try {
                URL url = new URL(urlStr);
                conn = (HttpURLConnection) url.openConnection();
                conn.setRequestMethod("GET");
                conn.setConnectTimeout(10000);
                conn.setReadTimeout(12000);
                conn.setRequestProperty("User-Agent", "Vela/1.0 (Android; Rust)");
                conn.setRequestProperty("Accept", "application/json, text/plain, */*");
                int code = conn.getResponseCode();
                InputStream is = (code >= 200 && code < 300) ? conn.getInputStream() : conn.getErrorStream();
                String body = readStream(is);
                if (code < 200 || code >= 300) {
                    JSONObject err = new JSONObject();
                    err.put("ok", false);
                    err.put("status", code);
                    err.put("error", "HTTP " + code);
                    return err.toString();
                }
                return body;
            } catch (Exception e) {
                try {
                    JSONObject err = new JSONObject();
                    err.put("ok", false);
                    err.put("error", String.valueOf(e.getMessage()));
                    return err.toString();
                } catch (Exception ignored) {
                    return "{\"ok\":false,\"error\":\"httpGet failed\"}";
                }
            } finally {
                if (conn != null) conn.disconnect();
            }
        }

        @JavascriptInterface
        public String httpPost(String urlStr, String jsonBody, String userAgent) {
            HttpURLConnection conn = null;
            try {
                URL url = new URL(urlStr);
                conn = (HttpURLConnection) url.openConnection();
                conn.setRequestMethod("POST");
                conn.setDoOutput(true);
                conn.setConnectTimeout(10000);
                conn.setReadTimeout(14000);
                conn.setRequestProperty("Content-Type", "application/json; charset=UTF-8");
                conn.setRequestProperty("Origin", "https://music.youtube.com");
                conn.setRequestProperty("Referer", "https://music.youtube.com/");
                conn.setRequestProperty("X-YouTube-Client-Name", "67");
                conn.setRequestProperty("X-YouTube-Client-Version", "1.20250101.01.00");
                conn.setRequestProperty(
                    "User-Agent",
                    (userAgent != null && !userAgent.isEmpty())
                        ? userAgent
                        : "Mozilla/5.0 (Linux; Android 13) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36"
                );
                byte[] bytes = (jsonBody == null ? "{}" : jsonBody).getBytes(StandardCharsets.UTF_8);
                try (OutputStream os = conn.getOutputStream()) {
                    os.write(bytes);
                }
                int code = conn.getResponseCode();
                InputStream is = (code >= 200 && code < 300) ? conn.getInputStream() : conn.getErrorStream();
                String body = readStream(is);
                if (code < 200 || code >= 300) {
                    JSONObject err = new JSONObject();
                    err.put("ok", false);
                    err.put("status", code);
                    err.put("error", "HTTP " + code);
                    return err.toString();
                }
                return body;
            } catch (Exception e) {
                try {
                    JSONObject err = new JSONObject();
                    err.put("ok", false);
                    err.put("error", String.valueOf(e.getMessage()));
                    return err.toString();
                } catch (Exception ignored) {
                    return "{\"ok\":false,\"error\":\"httpPost failed\"}";
                }
            } finally {
                if (conn != null) conn.disconnect();
            }
        }

        @JavascriptInterface
        public boolean playUrl(String streamUrl, String title, String artist) {
            try {
                playerPrepared = false;
                currentDurationMs = 0;
                ensurePlayer();
                mediaPlayer.reset();
                mediaPlayer.setDataSource(streamUrl);
                mediaPlayer.prepareAsync();
                startForegroundMeta(title == null ? "Vela" : title, artist == null ? "" : artist);
                return true;
            } catch (Exception e) {
                notifyJs("window.__velaOnError && window.__velaOnError(-1,0)");
                return false;
            }
        }

        @JavascriptInterface
        public void pause() {
            if (mediaPlayer != null && playerPrepared && mediaPlayer.isPlaying()) {
                mediaPlayer.pause();
            }
        }

        @JavascriptInterface
        public void resume() {
            if (mediaPlayer != null && playerPrepared && !mediaPlayer.isPlaying()) {
                mediaPlayer.start();
            }
        }

        @JavascriptInterface
        public void seekTo(int positionMs) {
            if (mediaPlayer != null && playerPrepared) {
                mediaPlayer.seekTo(Math.max(0, positionMs));
            }
        }

        @JavascriptInterface
        public int getPositionMs() {
            if (mediaPlayer != null && playerPrepared) {
                try { return mediaPlayer.getCurrentPosition(); } catch (Exception ignored) {}
            }
            return 0;
        }

        @JavascriptInterface
        public int getDurationMs() {
            return currentDurationMs;
        }

        @JavascriptInterface
        public boolean isPlaying() {
            if (mediaPlayer != null && playerPrepared) {
                try { return mediaPlayer.isPlaying(); } catch (Exception ignored) {}
            }
            return false;
        }

        @JavascriptInterface
        public void setSpeed(float speed) {
            if (mediaPlayer != null && playerPrepared && Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
                try {
                    PlaybackParams p = mediaPlayer.getPlaybackParams();
                    p.setSpeed(Math.max(0.5f, Math.min(2.0f, speed)));
                    mediaPlayer.setPlaybackParams(p);
                } catch (Exception ignored) {}
            }
        }

        @JavascriptInterface
        public boolean dbToggleLike(String id, String title, String artist, String thumb, String durText) {
            SQLiteDatabase db = database.getWritableDatabase();
            Cursor c = db.rawQuery("SELECT likedAt FROM Song WHERE id = ?", new String[]{id});
            boolean currentlyLiked = false;
            boolean exists = false;
            if (c.moveToFirst()) {
                exists = true;
                currentlyLiked = !c.isNull(0);
            }
            c.close();

            ContentValues cv = new ContentValues();
            cv.put("id", id);
            cv.put("title", title == null ? "" : title);
            cv.put("artistsText", artist == null ? "" : artist);
            cv.put("thumbnailUrl", thumb == null ? "" : thumb);
            cv.put("durationText", durText == null ? "" : durText);
            if (currentlyLiked) {
                cv.putNull("likedAt");
            } else {
                cv.put("likedAt", System.currentTimeMillis());
            }
            if (exists) {
                db.update("Song", cv, "id = ?", new String[]{id});
            } else {
                db.insert("Song", null, cv);
            }
            return !currentlyLiked;
        }

        @JavascriptInterface
        public String dbGetLiked() {
            JSONArray arr = new JSONArray();
            SQLiteDatabase db = database.getReadableDatabase();
            Cursor c = db.rawQuery(
                "SELECT id, title, artistsText, thumbnailUrl, durationText FROM Song WHERE likedAt IS NOT NULL ORDER BY likedAt DESC",
                null
            );
            while (c.moveToNext()) {
                try {
                    JSONObject o = new JSONObject();
                    o.put("id", c.getString(0));
                    o.put("title", c.getString(1));
                    o.put("artist", c.getString(2));
                    o.put("thumb", c.getString(3));
                    o.put("dur", c.getString(4));
                    arr.put(o);
                } catch (Exception ignored) {}
            }
            c.close();
            return arr.toString();
        }

        @JavascriptInterface
        public void dbSaveSearch(String query) {
            if (query == null || query.trim().isEmpty()) return;
            SQLiteDatabase db = database.getWritableDatabase();
            ContentValues cv = new ContentValues();
            cv.put("query", query.trim());
            db.insertWithOnConflict("SearchQuery", null, cv, SQLiteDatabase.CONFLICT_REPLACE);
        }

        @JavascriptInterface
        public String dbGetSearches() {
            JSONArray arr = new JSONArray();
            SQLiteDatabase db = database.getReadableDatabase();
            Cursor c = db.rawQuery("SELECT query FROM SearchQuery ORDER BY id DESC LIMIT 15", null);
            while (c.moveToNext()) {
                arr.put(c.getString(0));
            }
            c.close();
            return arr.toString();
        }

        @JavascriptInterface
        public String createBackup() {
            try {
                java.io.File f = VelaAutoBackup.createBackup(MainActivity.this, 10);
                return f != null ? f.getAbsolutePath() : "";
            } catch (Exception e) {
                return "";
            }
        }
    }

    @Override
    protected void onDestroy() {
        if (poTokenBridge != null) {
            poTokenBridge.release();
        }
        if (mediaPlayer != null) {
            mediaPlayer.release();
            mediaPlayer = null;
        }
        if (webView != null) {
            webView.destroy();
        }
        super.onDestroy();
    }
}
