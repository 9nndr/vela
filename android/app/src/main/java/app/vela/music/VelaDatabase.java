package app.vela.music;

import android.content.Context;
import android.database.sqlite.SQLiteDatabase;
import android.database.sqlite.SQLiteOpenHelper;

/**
 * Real on-device SQLite database hosting all 14 relational tables & indexes
 * matching eXMusic Room schema v32.
 */
public final class VelaDatabase extends SQLiteOpenHelper {
    public static final String DB_NAME = "vela_music.db";
    public static final int DB_VERSION = 32;

    public VelaDatabase(Context context) {
        super(context, DB_NAME, null, DB_VERSION);
    }

    @Override
    public void onConfigure(SQLiteDatabase db) {
        super.onConfigure(db);
        db.setForeignKeyConstraintsEnabled(true);
    }

    @Override
    public void onCreate(SQLiteDatabase db) {
        db.execSQL("CREATE TABLE IF NOT EXISTS Song (id TEXT PRIMARY KEY NOT NULL, title TEXT NOT NULL, artistsText TEXT, durationText TEXT, thumbnailUrl TEXT, likedAt INTEGER, totalPlayTimeMs INTEGER NOT NULL DEFAULT 0, loudnessBoost REAL, blacklisted INTEGER NOT NULL DEFAULT 0, explicit INTEGER NOT NULL DEFAULT 0)");
        db.execSQL("CREATE TABLE IF NOT EXISTS Album (id TEXT PRIMARY KEY NOT NULL, title TEXT, description TEXT, thumbnailUrl TEXT, year TEXT, authorsText TEXT, shareUrl TEXT, timestamp INTEGER, bookmarkedAt INTEGER, otherInfo TEXT)");
        db.execSQL("CREATE TABLE IF NOT EXISTS Artist (id TEXT PRIMARY KEY NOT NULL, name TEXT, thumbnailUrl TEXT, timestamp INTEGER, bookmarkedAt INTEGER)");
        db.execSQL("CREATE TABLE IF NOT EXISTS Playlist (id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, name TEXT NOT NULL, browseId TEXT, thumbnail TEXT)");
        db.execSQL("CREATE TABLE IF NOT EXISTS SongPlaylistMap (songId TEXT NOT NULL, playlistId INTEGER NOT NULL, position INTEGER NOT NULL, PRIMARY KEY(songId, playlistId), FOREIGN KEY(songId) REFERENCES Song(id) ON DELETE CASCADE, FOREIGN KEY(playlistId) REFERENCES Playlist(id) ON DELETE CASCADE)");
        db.execSQL("CREATE TABLE IF NOT EXISTS SongArtistMap (songId TEXT NOT NULL, artistId TEXT NOT NULL, PRIMARY KEY(songId, artistId), FOREIGN KEY(songId) REFERENCES Song(id) ON DELETE CASCADE, FOREIGN KEY(artistId) REFERENCES Artist(id) ON DELETE CASCADE)");
        db.execSQL("CREATE TABLE IF NOT EXISTS SongAlbumMap (songId TEXT NOT NULL, albumId TEXT NOT NULL, position INTEGER, PRIMARY KEY(songId, albumId), FOREIGN KEY(songId) REFERENCES Song(id) ON DELETE CASCADE, FOREIGN KEY(albumId) REFERENCES Album(id) ON DELETE CASCADE)");
        db.execSQL("CREATE TABLE IF NOT EXISTS SearchQuery (id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, query TEXT NOT NULL)");
        db.execSQL("CREATE UNIQUE INDEX IF NOT EXISTS index_SearchQuery_query ON SearchQuery(query)");
        db.execSQL("CREATE TABLE IF NOT EXISTS QueuedMediaItem (id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, mediaItem BLOB NOT NULL, position INTEGER)");
        db.execSQL("CREATE TABLE IF NOT EXISTS Format (songId TEXT PRIMARY KEY NOT NULL, itag INTEGER, mimeType TEXT, bitrate INTEGER, contentLength INTEGER, lastModified INTEGER, loudnessDb REAL, FOREIGN KEY(songId) REFERENCES Song(id) ON DELETE CASCADE)");
        db.execSQL("CREATE TABLE IF NOT EXISTS Event (id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, songId TEXT NOT NULL, timestamp INTEGER NOT NULL, playTime INTEGER NOT NULL, FOREIGN KEY(songId) REFERENCES Song(id) ON DELETE CASCADE)");
        db.execSQL("CREATE TABLE IF NOT EXISTS Lyrics (songId TEXT PRIMARY KEY NOT NULL, fixed TEXT, synced TEXT, startTime INTEGER, FOREIGN KEY(songId) REFERENCES Song(id) ON DELETE CASCADE)");
        db.execSQL("CREATE TABLE IF NOT EXISTS PipedSession (id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, apiBaseUrl TEXT NOT NULL, token TEXT NOT NULL, username TEXT NOT NULL)");
        db.execSQL("CREATE TABLE IF NOT EXISTS RelatedSongMap (songId TEXT NOT NULL, relatedSongId TEXT NOT NULL, PRIMARY KEY(songId, relatedSongId), FOREIGN KEY(songId) REFERENCES Song(id) ON DELETE CASCADE, FOREIGN KEY(relatedSongId) REFERENCES Song(id) ON DELETE CASCADE)");
    }

    @Override
    public void onUpgrade(SQLiteDatabase db, int oldVersion, int newVersion) {
        onCreate(db);
    }
}
