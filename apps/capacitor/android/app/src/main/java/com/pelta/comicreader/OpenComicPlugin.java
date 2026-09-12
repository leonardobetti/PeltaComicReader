package com.pelta.comicreader;

import android.content.ContentResolver;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.provider.OpenableColumns;
import android.util.Log;
import android.webkit.MimeTypeMap;

import com.getcapacitor.JSObject;
import com.getcapacitor.Plugin;
import com.getcapacitor.PluginCall;
import com.getcapacitor.PluginMethod;
import com.getcapacitor.annotation.CapacitorPlugin;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.Locale;

/**
 * Receives ACTION_VIEW / ACTION_SEND comics (Open with… / Share) and streams the
 * content:// URI into app cache — chunked copy, no base64 — then notifies JS.
 */
@CapacitorPlugin(name = "OpenComic")
public class OpenComicPlugin extends Plugin {
    private static final String TAG = "OpenComic";
    private static final long MAX_BYTES = 800L * 1024L * 1024L;
    private static final int BUF_SIZE = 256 * 1024;

    private JSObject pending;

    @Override
    public void load() {
        JSObject comic = ingestIntent(getActivity().getIntent());
        if (comic != null) {
            pending = comic;
        }
    }

    @Override
    protected void handleOnNewIntent(Intent intent) {
        super.handleOnNewIntent(intent);
        getActivity().setIntent(intent);
        JSObject comic = ingestIntent(intent);
        if (comic != null) {
            pending = comic;
            notifyListeners("comicOpened", comic);
        }
    }

    @PluginMethod
    public void consumePending(PluginCall call) {
        if (pending != null) {
            JSObject out = pending;
            pending = null;
            call.resolve(out);
            return;
        }
        call.resolve(new JSObject());
    }

    private JSObject ingestIntent(Intent intent) {
        if (intent == null) return null;
        String action = intent.getAction();
        if (action == null) return null;

        Uri uri = null;
        if (Intent.ACTION_VIEW.equals(action)) {
            uri = intent.getData();
        } else if (Intent.ACTION_SEND.equals(action)) {
            uri = intent.getParcelableExtra(Intent.EXTRA_STREAM);
        }
        if (uri == null) return null;

        try {
            return copyUriToCache(uri);
        } catch (Exception e) {
            Log.e(TAG, "Failed to ingest comic from intent", e);
            return null;
        }
    }

    private JSObject copyUriToCache(Uri uri) throws Exception {
        ContentResolver cr = getContext().getContentResolver();
        String name = queryDisplayName(cr, uri);
        String mime = cr.getType(uri);
        if (name == null || name.isEmpty()) {
            name = "comic" + extensionForMime(mime);
        }
        if (!name.contains(".") && mime != null) {
            name = name + extensionForMime(mime);
        }

        File dir = new File(getContext().getCacheDir(), "incoming");
        if (!dir.exists() && !dir.mkdirs()) {
            throw new IllegalStateException("Cannot create cache dir");
        }
        clearDir(dir);

        File out = new File(dir, sanitize(name));
        try (InputStream in = cr.openInputStream(uri);
             OutputStream os = new FileOutputStream(out)) {
            if (in == null) {
                throw new IllegalStateException("Cannot open content uri");
            }
            byte[] buf = new byte[BUF_SIZE];
            int n;
            long total = 0;
            while ((n = in.read(buf)) != -1) {
                total += n;
                if (total > MAX_BYTES) {
                    out.delete();
                    throw new IllegalStateException("File exceeds 800 MB limit");
                }
                os.write(buf, 0, n);
            }
        }

        JSObject obj = new JSObject();
        obj.put("name", name);
        obj.put("path", out.getAbsolutePath());
        obj.put("size", out.length());
        obj.put("mimeType", mime != null ? mime : "application/octet-stream");
        return obj;
    }

    private static String queryDisplayName(ContentResolver cr, Uri uri) {
        if ("content".equals(uri.getScheme())) {
            try (Cursor cursor = cr.query(uri, new String[]{OpenableColumns.DISPLAY_NAME}, null, null, null)) {
                if (cursor != null && cursor.moveToFirst()) {
                    int idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                    if (idx >= 0) return cursor.getString(idx);
                }
            } catch (Exception ignored) {
                /* fall through */
            }
        }
        String last = uri.getLastPathSegment();
        return last != null ? last : null;
    }

    private static String extensionForMime(String mime) {
        if (mime == null) return "";
        String lower = mime.toLowerCase(Locale.US);
        if (lower.contains("pdf")) return ".pdf";
        if (lower.contains("rar") || lower.contains("cbr") || lower.contains("comicbook-rar")) return ".cbr";
        if (lower.contains("zip") || lower.contains("cbz") || lower.contains("comicbook")) return ".cbz";
        if (lower.contains("tar") || lower.contains("cbt")) return ".cbt";
        String fromMap = MimeTypeMap.getSingleton().getExtensionFromMimeType(mime);
        return fromMap != null ? "." + fromMap : "";
    }

    private static String sanitize(String name) {
        String clean = name.replaceAll("[\\\\/]+", "_").trim();
        if (clean.isEmpty()) return "comic";
        if (clean.length() > 180) {
            int dot = clean.lastIndexOf('.');
            String ext = dot > 0 ? clean.substring(dot) : "";
            clean = clean.substring(0, Math.min(180, clean.length() - ext.length())) + ext;
        }
        return clean;
    }

    private static void clearDir(File dir) {
        File[] files = dir.listFiles();
        if (files == null) return;
        for (File f : files) {
            //noinspection ResultOfMethodCallIgnored
            f.delete();
        }
    }
}
