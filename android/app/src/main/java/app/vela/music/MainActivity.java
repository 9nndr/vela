package app.vela.music;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.graphics.Color;
import android.media.AudioAttributes;
import android.media.MediaPlayer;
import android.os.Bundle;
import android.view.Window;
import android.view.WindowManager;
import android.webkit.JavascriptInterface;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.net.HttpURLConnection;
import java.net.URL;

/**
 * Thin Android host rendering the Obsidian-Aurora UI shell and forwarding every
 * state/engine call to the Rust core library (`libvela_core.so`), plus native
 * HTTPS transport and MediaPlayer audio streaming.
 */
public class MainActivity extends Activity {
    private WebView webView;
    private MediaPlayer mediaPlayer;
    private VelaDatabase database;

    @SuppressLint("SetJavaScriptEnabled")
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        database = new VelaDatabase(this);
        database.getWritableDatabase();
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
        webView.setWebViewClient(new WebViewClient());
        webView.addJavascriptInterface(new Bridge(), "VelaHost");
        webView.loadUrl("file:///android_asset/web/index.html");
        setContentView(webView);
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
        }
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
                conn.setConnectTimeout(8000);
                conn.setReadTimeout(10000);
                conn.setRequestProperty("User-Agent", "Vela/1.0 (Android; Rust)");
                int code = conn.getResponseCode();
                if (code < 200 || code >= 300) {
                    return "{\"ok\":false,\"status\":" + code + "}";
                }
                BufferedReader br = new BufferedReader(new InputStreamReader(conn.getInputStream()));
                StringBuilder sb = new StringBuilder();
                String line;
                while ((line = br.readLine()) != null) {
                    sb.append(line).append('\n');
                }
                br.close();
                return sb.toString();
            } catch (Exception e) {
                return "{\"ok\":false,\"error\":\"" + e.getMessage() + "\"}";
            } finally {
                if (conn != null) conn.disconnect();
            }
        }

        @JavascriptInterface
        public boolean playUrl(String streamUrl) {
            try {
                ensurePlayer();
                mediaPlayer.reset();
                mediaPlayer.setDataSource(streamUrl);
                mediaPlayer.prepareAsync();
                mediaPlayer.setOnPreparedListener(MediaPlayer::start);
                return true;
            } catch (Exception e) {
                return false;
            }
        }

        @JavascriptInterface
        public void pause() {
            if (mediaPlayer != null && mediaPlayer.isPlaying()) mediaPlayer.pause();
        }

        @JavascriptInterface
        public void resume() {
            if (mediaPlayer != null && !mediaPlayer.isPlaying()) mediaPlayer.start();
        }

        @JavascriptInterface
        public void seekTo(int positionMs) {
            if (mediaPlayer != null) mediaPlayer.seekTo(Math.max(0, positionMs));
        }

        @JavascriptInterface
        public int getPositionMs() {
            return mediaPlayer != null ? mediaPlayer.getCurrentPosition() : 0;
        }
    }

    @Override
    protected void onDestroy() {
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
