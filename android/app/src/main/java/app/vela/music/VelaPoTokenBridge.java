package app.vela.music;

import android.annotation.SuppressLint;
import android.content.Context;
import android.os.Handler;
import android.os.Looper;
import android.webkit.WebView;
import android.webkit.WebViewClient;

/**
 * Loads the bundled `assets/cipher/po_token.html` inside a lightweight headless WebView
 * to execute BotGuard / PoToken generation on-device.
 */
public final class VelaPoTokenBridge {
    private final Context context;
    private WebView webView;
    private boolean ready = false;

    public VelaPoTokenBridge(Context context) {
        this.context = context.getApplicationContext();
    }

    @SuppressLint("SetJavaScriptEnabled")
    public void init() {
        new Handler(Looper.getMainLooper()).post(() -> {
            webView = new WebView(context);
            webView.getSettings().setJavaScriptEnabled(true);
            webView.setWebViewClient(new WebViewClient() {
                @Override
                public void onPageFinished(WebView view, String url) {
                    ready = true;
                }
            });
            webView.loadUrl("file:///android_asset/cipher/po_token.html");
        });
    }

    public boolean isReady() {
        return ready;
    }

    public void evalJs(String script, android.webkit.ValueCallback<String> callback) {
        new Handler(Looper.getMainLooper()).post(() -> {
            if (webView != null) {
                webView.evaluateJavascript(script, callback);
            } else if (callback != null) {
                callback.onReceiveValue("null");
            }
        });
    }

    public void release() {
        new Handler(Looper.getMainLooper()).post(() -> {
            if (webView != null) {
                webView.destroy();
                webView = null;
                ready = false;
            }
        });
    }
}
