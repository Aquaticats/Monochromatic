// What:     `package dev.probe.files` groups the test document provider and its control receiver.
// Why:      Android looks providers up by authority and class name declared in the manifest.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.probe.files;

// What:     `MatrixCursor` is an in-memory cursor that provider queries return.
// Why:      a document provider answers queryRoots, queryDocument and queryChildDocuments with cursors.
//
// In TS you'd write (pseudocode):
// ```ts
// // MatrixCursor is like an array of row arrays returned from a query.
// ```
import android.database.MatrixCursor;

// What:     `Cursor` is the cursor interface the base class's query methods return.
// Why:      every query method signature asks for a Cursor.
//
// In TS you'd write (pseudocode):
// ```ts
// // Result rows from a query.
// ```
import android.database.Cursor;

// What:     `Uri` parses and builds content addresses.
// Why:      document ids travel inside content URIs between the app and this provider.
//
// In TS you'd write (pseudocode):
// ```ts
// // URL
// ```
import android.net.Uri;

// What:     `ParcelFileDescriptor` is the readable/writable file handle the provider hands back.
// Why:      openDocument returns one so the caller can read or write the underlying file.
//
// In TS you'd write (pseudocode):
// ```ts
// // A file descriptor wraps an open file handle.
// ```
import android.os.ParcelFileDescriptor;

// What:     `DocumentsContract` supplies column names, MIME types and root flags.
// Why:      Android's picker and client expect those exact constants.
//
// In TS you'd write (pseudocode):
// ```ts
// // import constants from a library
// ```
import android.provider.DocumentsContract;

// What:     `DocumentsProvider` is the base class Android's document framework calls.
// Why:      implementing its query and create methods makes this an ACTION_OPEN_DOCUMENT_TREE provider.
//
// In TS you'd write (pseudocode):
// ```ts
// class ProbeProvider extends DocumentsProvider { }
// ```
import android.provider.DocumentsProvider;

// What:     `FileNotFoundException` is the failure a provider throws for a refusal or absent file.
// Why:      the app maps it to its missing or refused write result codes.
//
// In TS you'd write (pseudocode):
// ```ts
// throw new FileNotFoundError("message");
// ```
import java.io.FileNotFoundException;

// What:     `File` reads and writes paths inside this app's external files directory.
// Why:      test music and cache files live on shared storage where adb can push them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from "node:fs";
// ```
import java.io.File;

// What:     `Locale` formats virtual track names with fixed-width numbers.
// Why:      names sort and count the same in every device language.
//
// In TS you'd write (pseudocode):
// ```ts
// // Locale.US
// ```
import java.util.Locale;

// What:     `ProbeProvider` serves four invented music folders and logs every call it receives.
// Why:      the run studies read-only, refusing, full and hanging folders through a real provider.
//
// In TS you'd write (pseudocode):
// ```ts
// class ProbeProvider {
//   queryRoots(); queryDocument(); queryChildDocuments(); createDocument(); openDocument();
// }
// ```
public class ProbeProvider extends DocumentsProvider {
    // What:     `onCreate` initializes the provider when Android starts it.
    // Why:      DocumentsProvider requires this hook and it is where directories are made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function onCreate(): boolean { ensureDirs(); return true; }
    // ```
    @Override
    public boolean onCreate() {
        ProbeSupport.init(getContext());
        ProbeSupport.ensureDirectories(getContext());
        return true;
    }

    // What:     `log` appends one timestamped provider call line.
    // Why:      every case counts provider calls and opened files from this log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = (method, detail) => ProbeSupport.logCall(getContext(), method, detail);
    // ```
    private void log(String method, String detail) {
        ProbeSupport.logCall(getContext(), method, detail);
    }

    // What:     `queryRoots` lists the four roots the picker may offer.
    // Why:      each root sets IS_CHILD and LOCAL_ONLY so DocumentsUI shows it for folder picking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // queryRoots(projection) { return cursorWithRoots(); }
    // ```
    @Override
    public Cursor queryRoots(String[] projection) {
        log("queryRoots", "");
        if (projection == null) {
            projection = new String[] {
                DocumentsContract.Root.COLUMN_ROOT_ID,
                DocumentsContract.Root.COLUMN_DOCUMENT_ID,
                DocumentsContract.Root.COLUMN_TITLE,
                DocumentsContract.Root.COLUMN_FLAGS,
                DocumentsContract.Root.COLUMN_MIME_TYPES,
            };
        }
        MatrixCursor cursor = new MatrixCursor(projection);
        addRoot(cursor, projection, "nocreate", ProbeSupport.FLAGS_ROOT);
        addRoot(cursor, projection, "writable", ProbeSupport.FLAGS_CREATE_ROOT);
        addRoot(cursor, projection, "hang", ProbeSupport.FLAGS_CREATE_ROOT);
        addRoot(cursor, projection, "kill", ProbeSupport.FLAGS_CREATE_ROOT);
        return cursor;
    }

    // What:     `addRoot` adds one root row to the roots cursor.
    // Why:      one helper keeps the four roots' shape identical.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function addRoot(cursor, projection, key, flags): void { ... }
    // ```
    private static void addRoot(MatrixCursor cursor, String[] projection, String key, int flags) {
        // What:     `row` holds one value per requested root column.
        // Why:      MatrixCursor expects values in projection order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = projection.map(col => values[col] ?? null);
        // ```
        Object[] row = new Object[projection.length];
        for (int index = 0; index < projection.length; index++) {
            String column = projection[index];
            if (DocumentsContract.Root.COLUMN_ROOT_ID.equals(column)) {
                row[index] = key;
            } else if (DocumentsContract.Root.COLUMN_DOCUMENT_ID.equals(column)) {
                row[index] = key;
            } else if (DocumentsContract.Root.COLUMN_TITLE.equals(column)) {
                row[index] = ProbeSupport.rootTitle(key);
            } else if (DocumentsContract.Root.COLUMN_FLAGS.equals(column)) {
                row[index] = flags;
            } else if (DocumentsContract.Root.COLUMN_MIME_TYPES.equals(column)) {
                row[index] = "audio/*";
            } else if (DocumentsContract.Root.COLUMN_ICON.equals(column)) {
                row[index] = android.R.drawable.ic_media_play;
            } else if (DocumentsContract.Root.COLUMN_SUMMARY.equals(column)) {
                row[index] = ProbeSupport.rootTitle(key);
            } else if (DocumentsContract.Root.COLUMN_AVAILABLE_BYTES.equals(column)) {
                row[index] = 0L;
            } else {
                row[index] = null;
            }
        }
        cursor.addRow(row);
    }

    // What:     `isChildDocument` tells whether one document id lies below another.
    // Why:      DocumentsUI requires it for a root that supports folder picking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function isChildDocument(parentId, documentId): boolean {
    //   return documentId === parentId || documentId.startsWith(parentId + "/");
    // }
    // ```
    @Override
    public boolean isChildDocument(String parentDocumentId, String documentId) {
        log("isChildDocument", parentDocumentId + " -> " + documentId);
        // Opaque ids spell no path, so compare what they stand for.
        String parent = ProbeModes.plainOf(parentDocumentId);
        String child = ProbeModes.plainOf(documentId);
        return child.equals(parent) || child.startsWith(parent + "/");
    }

    // What:     `queryDocument` returns one document row, or hangs for the size-blocked track.
    // Why:      the app reads names, sizes, times and flags through this call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // queryDocument(documentId, projection): Cursor { ... }
    // ```
    @Override
    public Cursor queryDocument(String documentId, String[] projection) throws FileNotFoundException {
        log("queryDocument", documentId + " base=" + ProbeSupport.baseDirectory(getContext()) + " exists=" + ProbeSupport.physicalFileOf(getContext(), documentId).exists());
        // What:     `root` is the root key this document belongs to.
        // Why:      mode checks and titles depend on the root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = rootOf(documentId);
        // ```
        String root = ProbeSupport.rootOf(documentId);
        if ("hang".equals(root) && "size".equals(ProbeSupport.modeOf(root))
                && "hang/track-blocked.flac".equals(documentId)) {
            ProbeSupport.sleepForever();
        }
        if (projection == null) {
            projection = new String[] {
                DocumentsContract.Document.COLUMN_DOCUMENT_ID,
                DocumentsContract.Document.COLUMN_DISPLAY_NAME,
                DocumentsContract.Document.COLUMN_MIME_TYPE,
                DocumentsContract.Document.COLUMN_FLAGS,
                DocumentsContract.Document.COLUMN_SIZE,
                DocumentsContract.Document.COLUMN_LAST_MODIFIED,
            };
        }
        // Mode `bare` leaves columns out of the answer.
        projection = ProbeModes.columnsAnswered(root, projection);
        // Mode `mute` never answers a query.
        if ("mute".equals(ProbeSupport.modeOf(root))) {
            ProbeSupport.sleepForever();
        }
        MatrixCursor cursor = new MatrixCursor(projection);
        if (ProbeSupport.isKillVirtual(documentId)) {
            // What:     `source` is the one long file all virtual kill tracks read.
            // Why:      every virtual track has the same bytes but a different path below the root.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const source = new File(baseDirectory(), "kill/long.flac");
            // ```
            File source = ProbeSupport.physicalFileOf(getContext(), "kill/long.flac");
            if (!source.exists()) {
                throw new FileNotFoundException("kill source is absent");
            }
            ProbeSupport.addRow(cursor, projection, documentId, new File(documentId).getName(),
                "audio/flac", ProbeSupport.FLAGS_FILE, source.length(), source.lastModified());
            return cursor;
        }
        // What:     `file` is the physical file this document id names.
        // Why:      physical roots, cache folders and audio files are ordinary files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = physicalFileOf(documentId);
        // ```
        File file = ProbeSupport.physicalFileOf(getContext(), documentId);
        if (!file.exists()) {
            throw new FileNotFoundException("no such document " + documentId);
        }
        // What:     `name` is the displayed name, or the root's invented title.
        // Why:      root folders show a readable title in the picker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = isRootKey(documentId) ? rootTitle(documentId) : file.getName();
        // ```
        String name = ProbeSupport.isRootKey(documentId) ? ProbeSupport.rootTitle(documentId) : file.getName();
        boolean directory = file.isDirectory();
        long flags;
        if (directory) {
            flags = "nocreate".equals(root) ? 0 : ProbeSupport.FLAGS_DIR_CREATE;
        } else {
            flags = ProbeSupport.FLAGS_FILE;
        }
        ProbeSupport.addRow(cursor, projection, documentId, name,
            directory ? ProbeSupport.MIME_DIR : ProbeSupport.mimeOf(name), flags,
            directory ? 0L : file.length(), file.lastModified());
        return cursor;
    }

    // What:     `queryChildDocuments` lists a folder's children, or hangs for the hang root's list mode.
    // Why:      the app's walk and cache resolution read folders through this call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // queryChildDocuments(parentId, projection, sortOrder): Cursor { ... }
    // ```
    @Override
    public Cursor queryChildDocuments(String parentDocumentId, String[] projection, String sortOrder)
            throws FileNotFoundException {
        log("queryChildDocuments", parentDocumentId + " base=" + ProbeSupport.baseDirectory(getContext()) + " exists=" + ProbeSupport.physicalFileOf(getContext(), parentDocumentId).exists());
        // What:     `root` is the root key of the parent folder.
        // Why:      mode checks depend on which root is being listed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = rootOf(parentDocumentId);
        // ```
        String root = ProbeSupport.rootOf(parentDocumentId);
        if ("hang".equals(root) && "list".equals(ProbeSupport.modeOf(root))
                && "hang".equals(parentDocumentId) && asksForFileSize(projection)) {
            ProbeSupport.sleepForever();
        }
        if (projection == null) {
            projection = new String[] {
                DocumentsContract.Document.COLUMN_DOCUMENT_ID,
                DocumentsContract.Document.COLUMN_DISPLAY_NAME,
                DocumentsContract.Document.COLUMN_MIME_TYPE,
                DocumentsContract.Document.COLUMN_FLAGS,
                DocumentsContract.Document.COLUMN_SIZE,
                DocumentsContract.Document.COLUMN_LAST_MODIFIED,
            };
        }
        // Mode `bare` leaves columns out of the answer.
        projection = ProbeModes.columnsAnswered(root, projection);
        // Mode `mute` never answers a query.
        if ("mute".equals(ProbeSupport.modeOf(root))) {
            ProbeSupport.sleepForever();
        }
        MatrixCursor cursor = new MatrixCursor(projection);
        // What:     `directory` is the physical folder whose children are listed.
        // Why:      physical roots, hidden cache folders and their files are real files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const directory = physicalFileOf(parentId);
        // ```
        File directory = ProbeSupport.physicalFileOf(getContext(), parentDocumentId);
        if ("kill".equals(parentDocumentId)) {
            if (directory.exists()) {
                // What:     `physical` lists the real entries in the kill folder.
                // Why:      the cache folder appears beside the virtual tracks.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const physical = directory.listFiles();
                // ```
                File[] physical = directory.listFiles();
                if (physical != null) {
                    for (File child : physical) {
                        if ("long.flac".equals(child.getName()) || "count.txt".equals(child.getName())) {
                            continue;
                        }
                        ProbeSupport.addChild(cursor, projection, parentDocumentId, child);
                    }
                }
            }
            // What:     `count` is the number of virtual long tracks to list.
            // Why:      enough tracks make measuring last a minute so a kill lands mid-measure.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const count = killCount();
            // ```
            int count = ProbeSupport.killCount(getContext());
            // What:     `source` is the underlying long audio file for every virtual track.
            // Why:      one file backs all virtual names without copying gigabytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const source = new File(directory, "long.flac");
            // ```
            File source = new File(directory, "long.flac");
            long size = source.exists() ? source.length() : 0L;
            long modified = source.exists() ? source.lastModified() : 0L;
            for (int number = 1; number <= count; number++) {
                // What:     `name` is this virtual track's invented file name.
                // Why:      the app lists each name as a separate track to measure.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const name = `v${String(number).padStart(4, "0")}.flac`;
                // ```
                String name = String.format(Locale.US, "v%04d.flac", number);
                // What:     `documentId` is the virtual track's id below the kill root.
                // Why:      opening it later resolves to the shared long file.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const documentId = `kill/${name}`;
                // ```
                String documentId = "kill/" + name;
                ProbeSupport.addRow(cursor, projection, documentId, name, "audio/flac",
                    ProbeSupport.FLAGS_FILE, size, modified);
            }
            return cursor;
        }
        if (!directory.exists() || !directory.isDirectory()) {
            throw new FileNotFoundException("no folder " + parentDocumentId);
        }
        // What:     `children` lists the real entries of a normal root or cache folder.
        // Why:      those folders hold ordinary files pushed with adb and cache files written by the app.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const children = directory.listFiles();
        // ```
        File[] children = directory.listFiles();
        if (children != null) {
            for (File child : children) {
                ProbeSupport.addChild(cursor, projection, parentDocumentId, child);
            }
        }
        return cursor;
    }

    // What:     `asksForFileSize` says whether a child query asks for file size or time columns.
    // Why:      the app's folder walk asks for them while its cache lookup asks only id, name and type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function asksForFileSize(projection: string[] | null): boolean {
    //   return projection?.some(c => c === COLUMN_SIZE || c === COLUMN_LAST_MODIFIED) ?? false;
    // }
    // ```
    private static boolean asksForFileSize(String[] projection) {
        if (projection == null) {
            return false;
        }
        for (String column : projection) {
            if (DocumentsContract.Document.COLUMN_SIZE.equals(column)
                    || DocumentsContract.Document.COLUMN_LAST_MODIFIED.equals(column)) {
                return true;
            }
        }
        return false;
    }

    // What:     `createDocument` creates a folder or file, refusing for nocreate and refuse modes.
    // Why:      the app tries to write its cache folder and files through this call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // createDocument(parentId, mime, displayName): Uri { ... }
    // ```
    @Override
    public String createDocument(String parentDocumentId, String mimeType, String displayName)
            throws FileNotFoundException {
        log("createDocument", parentDocumentId + " " + mimeType + " " + displayName);
        // What:     `root` is the parent folder's root key.
        // Why:      refusal checks depend on the root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = rootOf(parentDocumentId);
        // ```
        String root = ProbeSupport.rootOf(parentDocumentId);
        if ("nocreate".equals(root)) {
            throw new FileNotFoundException("Probe provider takes no new files");
        }
        if ("refuse".equals(ProbeSupport.modeOf(root))) {
            throw new FileNotFoundException("Probe provider is now read-only");
        }
        // What:     `parent` is the physical folder receiving the new document.
        // Why:      the provider stores created folders and files on shared storage.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = physicalFileOf(parentDocumentId);
        // ```
        File parent = ProbeSupport.physicalFileOf(getContext(), parentDocumentId);
        if (!parent.exists() || !parent.isDirectory()) {
            throw new FileNotFoundException("no parent " + parentDocumentId);
        }
        // What:     `child` is the new file or directory to create.
        // Why:      the requested display name and MIME decide what gets made.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = new File(parent, displayName);
        // ```
        File child = new File(parent, displayName);
        boolean made;
        if (ProbeSupport.MIME_DIR.equals(mimeType)) {
            made = child.mkdir();
        } else {
            try {
                made = child.createNewFile();
            } catch (java.io.IOException ioFailure) {
                throw new FileNotFoundException("cannot create " + displayName + ": " + ioFailure.getMessage());
            }
        }
        if (!made) {
            throw new FileNotFoundException("cannot create " + displayName);
        }
        // What:     `documentId` is the new document's path id.
        // Why:      the returned URI must let the caller query and open the new document.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const documentId = `${parentDocumentId}/${displayName}`;
        // ```
        String documentId = ProbeModes.idOf(ProbeModes.plainOf(parentDocumentId) + "/" + displayName);
        return documentId;
    }

    // What:     `openDocument` opens a file for reading or writing, or hangs for the open-blocked track.
    // Why:      playback and measuring read audio, and cache writes open their files here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // openDocument(documentId, mode, signal): ParcelFileDescriptor { ... }
    // ```
    @Override
    public ParcelFileDescriptor openDocument(String documentId, String mode,
            android.os.CancellationSignal signal) throws FileNotFoundException {
        log("openDocument", documentId + " mode=" + mode);
        // What:     `root` is the document's root key.
        // Why:      refusal and hang checks depend on the root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = rootOf(documentId);
        // ```
        String root = ProbeSupport.rootOf(documentId);
        if ("hang".equals(root) && "open".equals(ProbeSupport.modeOf(root))
                && "hang/track-blocked.flac".equals(documentId)) {
            ProbeSupport.sleepForever();
        }
        // Mode `mute` fails every open at once, while its queries never answer.
        if ("mute".equals(ProbeSupport.modeOf(root))) {
            throw new FileNotFoundException("Probe provider does not open files");
        }
        boolean writing = mode != null && !"r".equals(mode);
        if ("nocreate".equals(root) && writing) {
            throw new FileNotFoundException("Probe provider takes no new files");
        }
        if ("refuse".equals(ProbeSupport.modeOf(root)) && writing) {
            throw new FileNotFoundException("Probe provider became read-only");
        }
        // Refuse a writing open as a full drive does.
        ProbeSupport.refuseWriteWhenFull(ProbeSupport.modeOf(root), writing);
        // What:     `file` is the physical file this document id names.
        // Why:      even a virtual kill track opens the shared long file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let file = physicalFileOf(documentId);
        // ```
        File file;
        if (ProbeSupport.isKillVirtual(documentId)) {
            file = ProbeSupport.physicalFileOf(getContext(), "kill/long.flac");
        } else {
            file = ProbeSupport.physicalFileOf(getContext(), documentId);
        }
        if (!file.exists()) {
            throw new FileNotFoundException("no such file " + documentId);
        }
        // What:     `flags` are the open mode flags for the descriptor.
        // Why:      Android's "rw", "wa", "wt" and "rwt" map to distinct flag combinations.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let flags: number;
        // ```
        int flags;
        if ("r".equals(mode)) {
            flags = ParcelFileDescriptor.MODE_READ_ONLY;
        } else if ("w".equals(mode) || "wt".equals(mode)) {
            flags = ParcelFileDescriptor.MODE_WRITE_ONLY | ParcelFileDescriptor.MODE_CREATE
                | ParcelFileDescriptor.MODE_TRUNCATE;
        } else if ("rwt".equals(mode)) {
            flags = ParcelFileDescriptor.MODE_READ_WRITE | ParcelFileDescriptor.MODE_CREATE
                | ParcelFileDescriptor.MODE_TRUNCATE;
        } else if ("wa".equals(mode)) {
            flags = ParcelFileDescriptor.MODE_WRITE_ONLY | ParcelFileDescriptor.MODE_CREATE
                | ParcelFileDescriptor.MODE_APPEND;
        } else {
            flags = ParcelFileDescriptor.MODE_READ_WRITE | ParcelFileDescriptor.MODE_CREATE;
        }
        return ParcelFileDescriptor.open(file, flags);
    }

    // What:     `renameDocument` renames one document, refusing in nocreate and refuse modes.
    // Why:      the app renames its temporary cache file to its final numbered name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renameDocument(documentId, displayName): Uri { ... }
    // ```
    @Override
    public String renameDocument(String documentId, String displayName) throws FileNotFoundException {
        log("renameDocument", documentId + " -> " + displayName);
        // What:     `root` is the document's root key.
        // Why:      refusal checks depend on it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = rootOf(documentId);
        // ```
        String root = ProbeSupport.rootOf(documentId);
        if ("nocreate".equals(root)) {
            throw new FileNotFoundException("Probe provider takes no new files");
        }
        if ("refuse".equals(ProbeSupport.modeOf(root))) {
            throw new FileNotFoundException("Probe provider is now read-only");
        }
        // What:     `source` is the file being renamed.
        // Why:      rename must move the physical file under its new name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const source = physicalFileOf(documentId);
        // ```
        File source = ProbeSupport.physicalFileOf(getContext(), documentId);
        if (!source.exists()) {
            throw new FileNotFoundException("no such document " + documentId);
        }
        // What:     `target` is the new path beside the source.
        // Why:      the app uses a new unused name in the same folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = new File(source.getParentFile(), displayName);
        // ```
        File target = new File(source.getParentFile(), displayName);
        if (target.exists()) {
            throw new FileNotFoundException("target exists " + displayName);
        }
        if (!source.renameTo(target)) {
            throw new FileNotFoundException("rename failed " + documentId);
        }
        // What:     `parentId` is the folder id before the last slash.
        // Why:      the renamed document id is parent plus the new name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parentId = documentId.substring(0, documentId.lastIndexOf("/"));
        // ```
        // The id may be opaque, so the folder is taken from the path it stands for.
        String plain = ProbeModes.plainOf(documentId);
        String parentId = plain.substring(0, plain.lastIndexOf('/'));
        // What:     `newId` is the renamed document's path id.
        // Why:      the caller looks the renamed file up by its returned URI.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const newId = `${parentId}/${displayName}`;
        // ```
        String newId = ProbeModes.idOf(parentId + "/" + displayName);
        return newId;
    }

    // What:     `deleteDocument` deletes one file, refusing in nocreate and refuse modes.
    // Why:      the app deletes an older cache generation after the new one reads back whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // deleteDocument(documentId): boolean { ... }
    // ```
    @Override
    public void deleteDocument(String documentId) throws FileNotFoundException {
        log("deleteDocument", documentId);
        // What:     `root` is the document's root key.
        // Why:      refusal checks depend on it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = rootOf(documentId);
        // ```
        String root = ProbeSupport.rootOf(documentId);
        if ("nocreate".equals(root)) {
            throw new FileNotFoundException("Probe provider takes no new files");
        }
        if ("refuse".equals(ProbeSupport.modeOf(root))) {
            throw new FileNotFoundException("Probe provider is now read-only");
        }
        // What:     `file` is the physical file being removed.
        // Why:      the provider owns files under its external folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = physicalFileOf(documentId);
        // ```
        File file = ProbeSupport.physicalFileOf(getContext(), documentId);
        if (file.exists()) {
            file.delete();
        }
    }

    // What:     `querySearchDocuments` answers empty search results.
    // Why:      the base class declares it and some pickers call it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // querySearchDocuments(rootId, query, projection): Cursor { return emptyCursor(projection); }
    // ```
    @Override
    public Cursor querySearchDocuments(String rootId, String query, String[] projection) {
        log("querySearchDocuments", rootId + " " + query);
        if (projection == null) {
            projection = new String[] {DocumentsContract.Document.COLUMN_DOCUMENT_ID};
        }
        return new MatrixCursor(projection);
    }
}
