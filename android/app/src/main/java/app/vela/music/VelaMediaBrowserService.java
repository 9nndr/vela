package app.vela.music;

import android.media.MediaDescription;
import android.media.browse.MediaBrowser;
import android.os.Bundle;
import android.service.media.MediaBrowserService;
import java.util.ArrayList;
import java.util.List;

/**
 * Android Auto & Android TV MediaBrowserService matching eXMusic's PlayerMediaBrowserService.
 */
public class VelaMediaBrowserService extends MediaBrowserService {
    private static final String ROOT_ID = "vela_root";
    private static final String FAVORITES_ID = "vela_favorites";
    private static final String QUICK_PICKS_ID = "vela_quick_picks";
    private static final String PLAYLISTS_ID = "vela_playlists";

    @Override
    public BrowserRoot onGetRoot(String clientPackageName, int clientUid, Bundle rootHints) {
        return new BrowserRoot(ROOT_ID, null);
    }

    @Override
    public void onLoadChildren(String parentId, Result<List<MediaBrowser.MediaItem>> result) {
        List<MediaBrowser.MediaItem> items = new ArrayList<>();
        if (ROOT_ID.equals(parentId)) {
            items.add(browsable(QUICK_PICKS_ID, "Quick Picks", "Recommended tracks"));
            items.add(browsable(FAVORITES_ID, "Favorites", "Liked songs"));
            items.add(browsable(PLAYLISTS_ID, "Playlists", "Local & synced playlists"));
        }
        result.sendResult(items);
    }

    private MediaBrowser.MediaItem browsable(String id, String title, String subtitle) {
        MediaDescription desc = new MediaDescription.Builder()
            .setMediaId(id)
            .setTitle(title)
            .setSubtitle(subtitle)
            .build();
        return new MediaBrowser.MediaItem(desc, MediaBrowser.MediaItem.FLAG_BROWSABLE);
    }
}
