// What:     `package dev.probe.files` groups the test document provider and its helpers.
// Why:      Android looks providers up by authority and class name declared in the manifest.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.probe.files;

// What:     `MatrixCursor` is an in-memory cursor that provider queries return.
// Why:      query methods answer with cursors built from rows.
//
// In TS you'd write (pseudocode):
// ```ts
// // MatrixCursor is like an array of row arrays returned from a query.
// ```
import android.database.MatrixCursor;

// What:     `DocumentsContract` supplies column names, MIME types and root flags.
// Why:      Android's picker and client expect those exact constants.
//
// In TS you'd write (pseudocode):
// ```ts
// // import constants from a library
// ```
import android.provider.DocumentsContract;

// What:     `Context` gives access to preferences and the external files directory.
// Why:      storage paths and mode settings depend on the context.
//
// In TS you'd write (pseudocode):
// ```ts
// // Context-like environment object.
// ```
import android.content.Context;

// What:     `Handler` runs callbacks on one chosen thread.
// Why:      the system calls a virtual file's methods through it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Like the event loop a worker's callbacks run on.
// ```
import android.os.Handler;

// What:     `HandlerThread` is a thread that waits for work handed to its `Handler`.
// Why:      the virtual file's calls must not wait on the thread that is opening it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Worker } from "node:worker_threads";
// ```
import android.os.HandlerThread;

// What:     `ParcelFileDescriptor` is a file handle that can be passed to another app.
// Why:      `openFullFile` returns one to the provider.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FileHandle } from "node:fs/promises";
// ```
import android.os.ParcelFileDescriptor;

// What:     `StorageManager` is Android's system service for storage.
// Why:      it makes a file handle whose calls this app answers.
//
// In TS you'd write (pseudocode):
// ```ts
// // Like mounting a virtual file through a file system library.
// ```
import android.os.storage.StorageManager;

// What:     `IOException` is the failure of an input or output call.
// Why:      making the virtual handle can fail that way.
//
// In TS you'd write (pseudocode):
// ```ts
// // A rejected fs call.
// ```
import java.io.IOException;

// What:     `SharedPreferences` stores each root's current mode across app restarts.
// Why:      the control broadcast switches a root between allow, refuse and hang modes.
//
// In TS you'd write (pseudocode):
// ```ts
// localStorage.setItem(key, value);
// ```
import android.content.SharedPreferences;

// What:     `Log` writes call lines to logcat for live observation.
// Why:      logcat lets the run see provider activity immediately.
//
// In TS you'd write (pseudocode):
// ```ts
// console.log(tag, message);
// ```
import android.util.Log;

// What:     `File` reads and writes paths inside this app's external files directory.
// Why:      test music and cache files live on shared storage where adb can push them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from "node:fs";
// ```
import java.io.File;

// What:     `FileNotFoundException` is the failure a provider throws for a refusal or absent file.
// Why:      the app maps it to its missing or refused write result codes.
//
// In TS you'd write (pseudocode):
// ```ts
// throw new FileNotFoundError("message");
// ```
import java.io.FileNotFoundException;

// What:     `FileOutputStream` appends one call log line to a file.
// Why:      a full log survives even when logcat's ring buffer drops old lines.
//
// In TS you'd write (pseudocode):
// ```ts
// fs.appendFileSync(logPath, line + "\n");
// ```
import java.io.FileOutputStream;

// What:     `SimpleDateFormat` formats a millisecond timestamp for each call log line.
// Why:      the brief asks each provider call to carry a time.
//
// In TS you'd write (pseudocode):
// ```ts
// new Date(ms).toISOString();
// ```
import java.text.SimpleDateFormat;

// What:     `Date` turns a millisecond clock value into a printable time.
// Why:      SimpleDateFormat formats a Date.
//
// In TS you'd write (pseudocode):
// ```ts
// new Date(ms);
// ```
import java.util.Date;

// What:     `Locale` makes the date format independent of the device language.
// Why:      log lines stay greppable with one fixed shape.
//
// In TS you'd write (pseudocode):
// ```ts
// // Locale.US
// ```
import java.util.Locale;

// What:     `ProbeSupport` holds constants, modes, logging, file mapping and cursor row helpers.
// Why:      both the provider and the control receiver share the same modes and call log.
//
// In TS you'd write (pseudocode):
// ```ts
// const ProbeSupport = { logCall, modeOf, physicalFileOf, addRow };
// ```
final class ProbeSupport {
    // What:     `AUTHORITY` is the authority string this provider is registered under.
    // Why:      document URIs built by createDocument and renameDocument need the same authority.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const AUTHORITY = "dev.probe.files.docs";
    // ```
    static final String AUTHORITY = "dev.probe.files.docs";

    // What:     `LOG_TAG` is the logcat tag for all provider lines.
    // Why:      logcat capture filters by one tag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const LOG_TAG = "ProbeProvider";
    // ```
    static final String LOG_TAG = "ProbeProvider";

    // What:     `ROOTS` lists the four root keys this provider exposes.
    // Why:      each case of the run chooses a different root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ROOTS = ["nocreate", "writable", "hang", "kill"];
    // ```
    static final String[] ROOTS = new String[] {"nocreate", "writable", "hang", "kill"};

    // What:     `MIME_DIR` is Android's MIME type for a folder document.
    // Why:      child rows must say a folder is a folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const MIME_DIR = "vnd.android.document/directory";
    // ```
    static final String MIME_DIR = DocumentsContract.Document.MIME_TYPE_DIR;

    // What:     `FLAGS_ROOT` sets Root.FLAG_SUPPORTS_IS_CHILD and Root.FLAG_LOCAL_ONLY.
    // Why:      DocumentsUI leaves out options without IS_CHILD for folder picking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const FLAGS_ROOT = 16 | 2;
    // ```
    static final int FLAGS_ROOT = DocumentsContract.Root.FLAG_SUPPORTS_IS_CHILD
        | DocumentsContract.Root.FLAG_LOCAL_ONLY;

    // What:     `FLAGS_CREATE_ROOT` adds Root.FLAG_SUPPORTS_CREATE.
    // Why:      a root that takes files advertises that at root level too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const FLAGS_CREATE_ROOT = FLAGS_ROOT | 1;
    // ```
    static final int FLAGS_CREATE_ROOT = FLAGS_ROOT | DocumentsContract.Root.FLAG_SUPPORTS_CREATE;

    // What:     `FLAGS_DIR_CREATE` is Document.FLAG_DIR_SUPPORTS_CREATE.
    // Why:      the app reads this flag to know whether a folder offers creating files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const FLAGS_DIR_CREATE = 8;
    // ```
    static final int FLAGS_DIR_CREATE = DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE;

    // What:     `FLAGS_FILE` marks files writable, deletable and renameable.
    // Why:      the app renames and deletes cache files it creates here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const FLAGS_FILE = 2 | 4 | 64;
    // ```
    static final int FLAGS_FILE = DocumentsContract.Document.FLAG_SUPPORTS_WRITE
        | DocumentsContract.Document.FLAG_SUPPORTS_DELETE
        | DocumentsContract.Document.FLAG_SUPPORTS_RENAME;

    // What:     `HANG_MILLISECONDS` is how long a hanging call waits before returning.
    // Why:      ten minutes is longer than any test and keeps a blocked thread out of the way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const HANG_MILLISECONDS = 600000;
    // ```
    static final long HANG_MILLISECONDS = 600000L;

    // What:     `dateFormat` formats each call's timestamp to millisecond precision.
    // Why:      logs need a comparable time column.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dateFormat = new Intl.DateTimeFormat(...);
    // ```
    private static final SimpleDateFormat DATE_FORMAT =
        new SimpleDateFormat("yyyy-MM-dd'T'HH:mm:ss.SSSXXX", Locale.US);

    // What:     `preferences` holds per-root modes set by the control receiver.
    // Why:      modes survive process restarts and are read before each call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const preferences = localStorage;
    // ```
    private static SharedPreferences preferences;

    // What:     the constructor is private because this class only holds static helpers.
    // Why:      no instance state is needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // module-level functions only
    // ```
    private ProbeSupport() {
    }

    // What:     `init` stores the preference object once when the provider starts.
    // Why:      every mode read and write needs it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function init(context: Context): void { preferences = ...; }
    // ```
    static void init(Context context) {
        preferences = context.getSharedPreferences("probe", Context.MODE_PRIVATE);
    }

    // What:     `modeOf` returns the stored mode of a root or "allow" when none was set.
    // Why:      tests toggle a root's behavior with a broadcast.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const modeOf = (root: string) => localStorage.getItem("mode_" + root) ?? "allow";
    // ```
    static String modeOf(String root) {
        // What:     `mode` is the stored string, possibly null.
        // Why:      a missing preference keeps the default.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mode = preferences.getString("mode_" + root, "allow");
        // ```
        String mode = preferences.getString("mode_" + root, "allow");
        return mode == null ? "allow" : mode;
    }

    // What:     `setMode` stores one root's mode.
    // Why:      the control receiver changes behavior between test steps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // localStorage.setItem("mode_" + root, mode);
    // ```
    static void setMode(String root, String mode) {
        preferences.edit().putString("mode_" + root, mode).commit();
    }

    // What:     `fullFileHandler` runs the calls on virtual full files. `private static` means one
    //           for the whole class, seen only inside it. `Handler`, not a bare thread, because the
    //           system takes a `Handler`.
    // Why:      one thread serves every such file for as long as the provider lives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let fullFileHandler: Handler | undefined;
    // ```
    private static Handler fullFileHandler;

    // What:     `openFullFile` makes a read-and-write handle backed by a `ProbeFullFile`.
    //           `synchronized` lets one thread at a time run it, because Android calls a provider
    //           from several threads. `throws FileNotFoundException` declares the only failure.
    // Why:      the provider answers a writing open with it while a root's mode is `full`.
    // Gotcha:   the handle is opened without waiting, but each write on it waits for the handler
    //           thread's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function openFullFile(context: Context): FileHandle { ... }
    // ```
    static synchronized ParcelFileDescriptor openFullFile(Context context) throws FileNotFoundException {
        if (fullFileHandler == null) {
            // What:     `new HandlerThread(name)` makes a thread; `start` runs it.
            // Why:      its loop is what the handler hands calls to.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const thread = new Worker("probe-full-files");
            // ```
            HandlerThread thread = new HandlerThread("probe-full-files");
            thread.start();
            fullFileHandler = new Handler(thread.getLooper());
        }
        // What:     `try` and `catch` as in TS. `getSystemService(StorageManager.class)` asks the
        //           context for the service of that type.
        // Why:      the provider's open can only report `FileNotFoundException`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { return storage.openProxy("rw", new ProbeFullFile()); } catch (e) { throw new FileNotFoundError(e.message); }
        // ```
        try {
            return context.getSystemService(StorageManager.class).openProxyFileDescriptor(
                ParcelFileDescriptor.MODE_READ_WRITE, new ProbeFullFile(), fullFileHandler);
        } catch (IOException ioFailure) {
            throw new FileNotFoundException("cannot open a full file: " + ioFailure.getMessage());
        }
    }

    // What:     `rootOf` extracts the root key before the first slash of a document id.
    // Why:      modes and virtual track rules belong to one root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rootOf = (id: string) => id.split("/")[0];
    // ```
    static String rootOf(String documentId) {
        // What:     `slash` is the first slash position, or -1.
        // Why:      a root id has no slash.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slash = documentId.indexOf("/");
        // ```
        int slash = documentId.indexOf('/');
        return slash < 0 ? documentId : documentId.substring(0, slash);
    }

    // What:     `logCall` appends one timestamped line to logcat and the provider's call log file.
    // Why:      the brief asks every provider call to be logged with a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function logCall(method: string, detail: string): void {
    //   const line = `${new Date().toISOString()} ${method} ${detail}`;
    //   console.log(line);
    // }
    // ```
    static void logCall(Context context, String method, String detail) {
        // What:     `line` is the timestamped call record.
        // Why:      both logcat and the file get the same text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = `${new Date().toISOString()} ${method} ${detail}`;
        // ```
        String line = DATE_FORMAT.format(new Date()) + " " + method + " " + detail;
        Log.i(LOG_TAG, line);
        try {
            // What:     `directory` is the external files directory holding the call log.
            // Why:      the log file is pulled with adb after each step.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const directory = baseDirectory(context);
            // ```
            File directory = baseDirectory(context);
            // What:     `stream` appends bytes to the call log file.
            // Why:      every call stays recorded until the test clears it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const stream = fs.openSync(logPath, "a");
            // ```
            FileOutputStream stream = new FileOutputStream(new File(directory, "probe-calls.log"), true);
            try {
                stream.write((line + "\n").getBytes("UTF-8"));
            } finally {
                stream.close();
            }
        } catch (Exception caught) {
            Log.w(LOG_TAG, "could not write call log", caught);
        }
    }

    // What:     `clearLog` truncates the provider call log file.
    // Why:      each test phase counts its own calls from an empty log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.unlinkSync(logPath);
    // ```
    static void clearLog(Context context) {
        try {
            File log = new File(baseDirectory(context), "probe-calls.log");
            if (log.exists()) {
                log.delete();
            }
        } catch (Exception caught) {
            Log.w(LOG_TAG, "could not clear call log", caught);
        }
    }

    // What:     `baseDirectory` returns the external files directory or throws.
    // Why:      storage is required to answer any document query.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function baseDirectory(): File { return context.getExternalFilesDir(null)!; }
    // ```
    static File baseDirectory(Context context) throws FileNotFoundException {
        // What:     `directory` is the app's external files directory.
        // Why:      adb can push files there and the provider owns it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const directory = context.getExternalFilesDir(null);
        // ```
        File directory = context.getExternalFilesDir(null);
        if (directory == null) {
            throw new FileNotFoundException("no external files directory");
        }
        return directory;
    }

    // What:     `ensureDirectories` creates the root folders under the external files directory.
    // Why:      adb pushes music into these paths and the provider reads them as documents.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function ensureDirectories(): void { for (const root of ROOTS) mkdir(base(root)); }
    // ```
    static void ensureDirectories(Context context) {
        try {
            // What:     `base` is the external files directory.
            // Why:      root folders live directly under it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const base = baseDirectory(context);
            // ```
            File base = baseDirectory(context);
            for (String root : ROOTS) {
                // What:     `directory` is one root's folder.
                // Why:      it must exist before files are listed or created.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const directory = new File(base, root);
                // ```
                File directory = new File(base, root);
                if (!directory.exists()) {
                    directory.mkdirs();
                }
            }
        } catch (FileNotFoundException missing) {
            Log.w(LOG_TAG, "no external files directory", missing);
        }
    }

    // What:     `physicalFileOf` maps a document id to a real file under the external files directory.
    // Why:      physical roots and the hidden cache folder are ordinary files on shared storage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function physicalFileOf(context, documentId): File { return new File(baseDirectory(context), documentId); }
    // ```
    static File physicalFileOf(Context context, String documentId) throws FileNotFoundException {
        return new File(baseDirectory(context), documentId);
    }

    // What:     `isRootKey` says whether a document id names a root folder itself.
    // Why:      root rows carry an invented title rather than the folder's physical name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const isRootKey = (id: string) => ROOTS.includes(id);
    // ```
    static boolean isRootKey(String documentId) {
        for (String root : ROOTS) {
            if (root.equals(documentId)) {
                return true;
            }
        }
        return false;
    }

    // What:     `rootTitle` returns the folder title shown for a root document.
    // Why:      the picker and app show a readable root name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function rootTitle(root: string): string { return titles[root] ?? root; }
    // ```
    static String rootTitle(String root) {
        if ("nocreate".equals(root)) {
            return "No-create music";
        }
        if ("writable".equals(root)) {
            return "Writable music";
        }
        if ("hang".equals(root)) {
            return "Hanging music";
        }
        return "Killing floor music";
    }

    // What:     `isKillVirtual` says whether a document id is one generated long track of the kill root.
    // Why:      thousands of virtual names point at one long file so measuring can outlast a minute.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const isKillVirtual = (id: string) => /^kill\/v\d+\.flac$/.test(id);
    // ```
    static boolean isKillVirtual(String documentId) {
        return documentId.matches("kill/v[0-9]+\\.flac");
    }

    // What:     `killCount` reads the virtual track count from kill/count.txt, defaulting to 4000.
    // Why:      the run can adjust the track count with adb push without rebuilding the APK.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function killCount(): number { return Number(readFile("kill/count.txt")) || 4000; }
    // ```
    static int killCount(Context context) {
        try {
            // What:     `file` is the count file inside the kill root.
            // Why:      changing its text changes the number of listed tracks.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const file = new File(baseDirectory(), "kill/count.txt");
            // ```
            File file = new File(baseDirectory(context), "kill/count.txt");
            if (!file.exists()) {
                return 4000;
            }
            // What:     `bytes` is the file's whole content.
            // Why:      the parsed integer is the virtual track count.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = fs.readFileSync(file, "utf8").trim();
            // ```
            byte[] bytes = java.nio.file.Files.readAllBytes(file.toPath());
            String text = new String(bytes, "UTF-8").trim();
            return Integer.parseInt(text);
        } catch (Exception caught) {
            return 4000;
        }
    }

    // What:     `mimeOf` picks an audio MIME type from a file extension.
    // Why:      the app only lists audio extensions and the picker shows file types.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function mimeOf(name: string): string { return name.endsWith(".flac") ? "audio/flac" : "audio/mpeg"; }
    // ```
    static String mimeOf(String name) {
        if (name.endsWith(".flac")) {
            return "audio/flac";
        }
        if (name.endsWith(".opus")) {
            return "audio/ogg";
        }
        if (name.endsWith(".wav")) {
            return "audio/wav";
        }
        if (name.endsWith(".mp3")) {
            return "audio/mpeg";
        }
        return "application/octet-stream";
    }

    // What:     `sleepForever` blocks a provider thread for the hang cases.
    // Why:      the app must keep responding while a provider call never answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function sleepForever(): void { while (true) {} }
    // ```
    static void sleepForever() {
        try {
            Thread.sleep(HANG_MILLISECONDS);
        } catch (InterruptedException interrupted) {
            Thread.currentThread().interrupt();
        }
    }

    // What:     `addRow` adds one document row with the columns a query asked for.
    // Why:      DocumentsUI and the app request different projection subsets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function addRow(cursor, projection, id, name, mime, flags, size, modified): void { ... }
    // ```
    static void addRow(MatrixCursor cursor, String[] projection, String documentId, String name,
            String mime, long flags, long size, long modified) {
        // What:     `row` holds one value per requested column.
        // Why:      MatrixCursor expects the row in projection order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = projection.map(col => values[col] ?? null);
        // ```
        Object[] row = new Object[projection.length];
        for (int index = 0; index < projection.length; index++) {
            String column = projection[index];
            if (DocumentsContract.Document.COLUMN_DOCUMENT_ID.equals(column)) {
                row[index] = documentId;
            } else if (DocumentsContract.Document.COLUMN_DISPLAY_NAME.equals(column)) {
                row[index] = name;
            } else if (DocumentsContract.Document.COLUMN_MIME_TYPE.equals(column)) {
                row[index] = mime;
            } else if (DocumentsContract.Document.COLUMN_FLAGS.equals(column)) {
                row[index] = flags;
            } else if (DocumentsContract.Document.COLUMN_SIZE.equals(column)) {
                row[index] = size;
            } else if (DocumentsContract.Document.COLUMN_LAST_MODIFIED.equals(column)) {
                row[index] = modified;
            } else {
                row[index] = null;
            }
        }
        cursor.addRow(row);
    }

    // What:     `addChild` adds one physical child file's row to a child cursor.
    // Why:      queryChildDocuments rows follow the same column shape as queryDocument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function addChild(cursor, projection, parentId, child): void { ... }
    // ```
    static void addChild(MatrixCursor cursor, String[] projection, String parentId, File child) {
        // What:     `documentId` is the child's id built from parent and name.
        // Why:      document ids are slash-separated paths under the external files directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const documentId = `${parentId}/${child.getName()}`;
        // ```
        String documentId = parentId + "/" + child.getName();
        boolean directory = child.isDirectory();
        String root = rootOf(documentId);
        long flags;
        if (directory) {
            flags = "nocreate".equals(root) ? 0 : FLAGS_DIR_CREATE;
        } else {
            flags = FLAGS_FILE;
        }
        addRow(cursor, projection, documentId, child.getName(),
            directory ? MIME_DIR : mimeOf(child.getName()), flags,
            directory ? 0L : child.length(), child.lastModified());
    }
}
