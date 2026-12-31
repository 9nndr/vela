package app.vela.music;

import android.content.Context;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.util.Arrays;
import java.util.Comparator;

/**
 * Scheduled SQLite backup & retention manager matching eXMusic's AutoBackup.kt.
 */
public final class VelaAutoBackup {
    private VelaAutoBackup() {}

    public static File createBackup(Context context, int maxKeep) throws IOException {
        File dbFile = context.getDatabasePath(VelaDatabase.DB_NAME);
        if (!dbFile.exists()) {
            return null;
        }
        File dir = new File(context.getFilesDir(), "backups");
        if (!dir.exists() && !dir.mkdirs()) {
            throw new IOException("Cannot create backups directory");
        }
        File out = new File(dir, "vela_backup_" + System.currentTimeMillis() + ".db");
        try (FileInputStream in = new FileInputStream(dbFile);
             FileOutputStream fos = new FileOutputStream(out)) {
            byte[] buf = new byte[8192];
            int n;
            while ((n = in.read(buf)) > 0) {
                fos.write(buf, 0, n);
            }
        }
        pruneOldBackups(dir, Math.max(1, maxKeep));
        return out;
    }

    private static void pruneOldBackups(File dir, int maxKeep) {
        File[] files = dir.listFiles((d, name) -> name.endsWith(".db"));
        if (files == null || files.length <= maxKeep) {
            return;
        }
        Arrays.sort(files, Comparator.comparingLong(File::lastModified));
        int toDelete = files.length - maxKeep;
        for (int i = 0; i < toDelete; i++) {
            files[i].delete();
        }
    }
}
