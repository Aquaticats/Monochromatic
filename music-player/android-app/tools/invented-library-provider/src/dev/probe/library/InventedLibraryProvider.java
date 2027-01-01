// What:     the namespace of this test app.
// Why:      the manifest names the class below inside it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.probe.library;

// What:     `Context` is Android's handle on the running app: its files and its settings.
// Why:      the settings holding the song counts hang off it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android";
// ```
import android.content.Context;
// What:     `SharedPreferences` is a small key and value store the app keeps on disk.
// Why:      the counts must outlive a restart of this process.
//
// In TS you'd write (pseudocode):
// ```ts
// localStorage
// ```
import android.content.SharedPreferences;
// What:     `Cursor` is a table of result rows.
// Why:      every query of a provider returns one.
//
// In TS you'd write (pseudocode):
// ```ts
// type Cursor = Record<string, unknown>[];
// ```
import android.database.Cursor;
// What:     `MatrixCursor` is a `Cursor` built in memory, row by row.
// Why:      the invented rows are made on demand.
//
// In TS you'd write (pseudocode):
// ```ts
// const rows: unknown[][] = [];
// ```
import android.database.MatrixCursor;
// What:     `Bundle` is a map from names to values that crosses processes.
// Why:      the control calls carry the counts in one.
//
// In TS you'd write (pseudocode):
// ```ts
// new Map<string, number>()
// ```
import android.os.Bundle;
// What:     `CancellationSignal` lets a caller give up on a call.
// Why:      `openDocument` is declared with one.
//
// In TS you'd write (pseudocode):
// ```ts
// AbortSignal
// ```
import android.os.CancellationSignal;
// What:     `ParcelFileDescriptor` is an open file handle that can be passed to another process.
// Why:      the player reads a song's bytes through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { open } from "node:fs/promises";
// ```
import android.os.ParcelFileDescriptor;
// What:     `Document` holds the column names of a file row (from `DocumentsContract`).
// Why:      the player and the system picker ask for these names.
//
// In TS you'd write (pseudocode):
// ```ts
// const COLUMN_DISPLAY_NAME = "_display_name";
// ```
import android.provider.DocumentsContract.Document;
// What:     `Root` holds the column names of a root row, a top entry of the picker.
// Why:      the picker lists the two libraries as roots.
//
// In TS you'd write (pseudocode):
// ```ts
// const COLUMN_TITLE = "title";
// ```
import android.provider.DocumentsContract.Root;
// What:     `DocumentsProvider` is the class Android's file framework calls to list and open documents.
// Why:      extending it makes the invented library a folder the picker can grant.
//
// In TS you'd write (pseudocode):
// ```ts
// class Provider extends DocumentsProvider {}
// ```
import android.provider.DocumentsProvider;
// What:     `File` is a path on disk.
// Why:      the one real song and the files the player writes are ordinary files.
//
// In TS you'd write (pseudocode):
// ```ts
// import path from "node:path";
// ```
import java.io.File;
// What:     `FileNotFoundException` is the failure a provider throws for a document it has not got.
// Why:      Android hands it to the caller as a refusal.
//
// In TS you'd write (pseudocode):
// ```ts
// class FileNotFoundError extends Error {}
// ```
import java.io.FileNotFoundException;
// What:     `FileOutputStream` writes bytes into a file.
// Why:      the one song is written once.
//
// In TS you'd write (pseudocode):
// ```ts
// import { writeFile } from "node:fs/promises";
// ```
import java.io.FileOutputStream;
// What:     `IOException` is the failure of reading or writing.
// Why:      writing the song or a new file can fail.
//
// In TS you'd write (pseudocode):
// ```ts
// class IOError extends Error {}
// ```
import java.io.IOException;
// What:     `ByteBuffer` is a block of bytes that numbers can be written into.
// Why:      the header of a sound file is numbers at fixed places.
//
// In TS you'd write (pseudocode):
// ```ts
// new DataView(new ArrayBuffer(n))
// ```
import java.nio.ByteBuffer;
// What:     `ByteOrder` says which byte of a number comes first.
// Why:      a WAV file wants the lowest byte first.
//
// In TS you'd write (pseudocode):
// ```ts
// view.setUint32(0, n, true)
// ```
import java.nio.ByteOrder;
// What:     `StandardCharsets` names the ways text becomes bytes.
// Why:      the four-letter tags of a WAV file are ASCII.
//
// In TS you'd write (pseudocode):
// ```ts
// new TextEncoder()
// ```
import java.nio.charset.StandardCharsets;

/**
 * What:     `class InventedLibraryProvider extends DocumentsProvider` is our provider; Android makes
 *           the object and calls the methods marked `@Override`.
 * Why:      a million songs are served without storing a million files: names, sizes and times are
 *           invented from each song's number, and every song is the same half second of sound.
 *           A document id is `a`, `a/t3`, `a/t3/l2` or `a/t3/l2/s385`; `x` in place of `s` is a song added later.
 *           Files the player creates (its cache folder) are real files under the app's own folder.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * export class InventedLibraryProvider extends DocumentsProvider {}
 * ```
 */
public class InventedLibraryProvider extends DocumentsProvider {
    /** Name of the settings file that holds the counts. */
    private static final String SETTINGS = "counts";

    /** Sound samples in the one song: half a second at 8000 a second, one byte each. */
    private static final int SAMPLES = 4_000;

    /** Bytes of a WAV header before the samples. */
    private static final int HEADER_BYTES = 44;

    /**
     * What:     `long` is a 64-bit whole number (`int` has 32); the `L` marks the literal as one.
     * Why:      a time in milliseconds does not fit in 32 bits.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const MODIFIED_MS = 1_700_000_000_000;
     * ```
     */
    private static final long MODIFIED_MS = 1_700_000_000_000L;

    /**
     * What:     `String[]` is a fixed-length array of texts (its sibling `List<String>` can grow).
     * Why:      the columns answered when a caller names none never change.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const COLUMNS: readonly string[] = [...];
     * ```
     */
    private static final String[] COLUMNS = {
        Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE,
        Document.COLUMN_FLAGS, Document.COLUMN_SIZE, Document.COLUMN_LAST_MODIFIED,
    };

    /**
     * What:     `@Override` says this method replaces one of the base class; `boolean` is true or false.
     * Why:      Android calls it once; the one song is written here if it is missing.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * onCreate(): boolean
     * ```
     */
    @Override
    public boolean onCreate() {
        // What:     `new File(folder, name)` is a path; nothing is created yet.
        // Why:      the song lives beside the app's other files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tone = path.join(filesDir, 'tone.wav');
        // ```
        File tone = tone();
        if (!tone.exists()) {
            // What:     `try (x) { } catch (E e) { }` closes `x` by itself when the block ends,
            //           and runs the `catch` block if an `IOException` is thrown.
            // Why:      the file must be closed before anybody reads it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { writeFileSync(tone, toneBytes()); } catch (failure) { throw new Error(..., { cause: failure }); }
            // ```
            try (FileOutputStream out = new FileOutputStream(tone)) {
                out.write(toneBytes());
            } catch (IOException failure) {
                throw new IllegalStateException("cannot write " + tone, failure);
            }
        }
        return true;
    }

    /**
     * What:     `Bundle call(...)` is the provider's door for calls of its own, reached from a shell with
     *           `content call --uri content://dev.probe.library.docs --method set --arg a --extra count:i:100`.
     * Why:      the measurement sets how many songs library `a` or `b` holds, and how many were added.
     *           The method `set` takes `count` or `extra`; the answer says both as they stand.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * call(method: string, arg: string, extras: Map<string, number>): Map<string, number>
     * ```
     */
    @Override
    public Bundle call(String method, String arg, Bundle extras) {
        if (!"set".equals(method)) {
            // What:     `super.call` runs the base class's version of this method.
            // Why:      the system picker's own calls come through here too.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return super.call(method, arg, extras);
            // ```
            return super.call(method, arg, extras);
        }
        // What:     `.edit()` opens the settings for writing; `.commit()` puts them on disk before returning.
        // Why:      the next query may come from a restarted process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const key of ['count', 'extra']) if (extras.has(key)) localStorage.setItem(`${key}-${arg}`, ...);
        // ```
        SharedPreferences.Editor editor = settings().edit();
        // What:     `for (String key : new String[] {...})` loops over the values of an array.
        // Why:      both settings are written the same way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const key of ['count', 'extra'])
        // ```
        for (String key : new String[] {"count", "extra"}) {
            if (extras != null && extras.containsKey(key)) {
                editor.putInt(key + "-" + arg, extras.getInt(key));
            }
        }
        editor.commit();
        Bundle answer = new Bundle();
        answer.putInt("count", count(arg));
        answer.putInt("extra", extra(arg));
        return answer;
    }

    /** Lists the two libraries as roots of the picker. */
    @Override
    public Cursor queryRoots(String[] projection) {
        // What:     `MatrixCursor` with its column names; `addRow` appends one row of values in that order.
        // Why:      the picker reads the roots as a table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rows = [['a', 'a', 'Invented library a', flags]];
        // ```
        MatrixCursor cursor = new MatrixCursor(new String[] {
            Root.COLUMN_ROOT_ID, Root.COLUMN_DOCUMENT_ID, Root.COLUMN_TITLE, Root.COLUMN_FLAGS, Root.COLUMN_MIME_TYPES,
        });
        // What:     `|` joins two flags, each one bit of a number, into one number holding both.
        // Why:      a root must say it supports choosing a folder, and new files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const flags = FLAG_SUPPORTS_IS_CHILD | FLAG_SUPPORTS_CREATE;
        // ```
        int flags = Root.FLAG_SUPPORTS_IS_CHILD | Root.FLAG_SUPPORTS_CREATE | Root.FLAG_LOCAL_ONLY;
        cursor.addRow(new Object[] {"a", "a", "Invented library a", flags, "audio/*"});
        cursor.addRow(new Object[] {"b", "b", "Invented library b", flags, "audio/*"});
        return cursor;
    }

    /** True when `documentId` is the parent or lies below it; an id spells its own path. */
    @Override
    public boolean isChildDocument(String parentDocumentId, String documentId) {
        return documentId.equals(parentDocumentId) || documentId.startsWith(parentDocumentId + "/");
    }

    /**
     * What:     `throws FileNotFoundException` warns the caller that this method may fail that way;
     *           the compiler makes every caller deal with it.
     * Why:      one document's row: its name, kind, size and time.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * queryDocument(documentId: string, projection?: string[]): Cursor
     * ```
     */
    @Override
    public Cursor queryDocument(String documentId, String[] projection) throws FileNotFoundException {
        MatrixCursor cursor = new MatrixCursor(projection == null ? COLUMNS : projection);
        // What:     `.split("/")` cuts the id into its parts; `parts.length` counts them.
        // Why:      the number of parts says what kind of document it is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parts = documentId.split('/');
        // ```
        String[] parts = documentId.split("/");
        String library = parts[0];
        String last = parts[parts.length - 1];
        File physical = physical(documentId);
        if (physical.exists() && parts.length > 1) {
            addFile(cursor, documentId, physical);
        } else if (parts.length == 1) {
            addFolder(cursor, documentId, "Invented library " + library);
        } else if (parts.length == 2 && last.startsWith("t")) {
            addFolder(cursor, documentId, InventedNames.topFolder(library, number(last)));
        } else if (parts.length == 3 && last.startsWith("l")) {
            addFolder(cursor, documentId, InventedNames.albumFolder(number(last)));
        } else if (parts.length == 4) {
            addSong(cursor, documentId, library, last);
        } else {
            throw new FileNotFoundException("no such document " + documentId);
        }
        return cursor;
    }

    /** Lists a folder: its invented children, then any real files the player made in it. */
    @Override
    public Cursor queryChildDocuments(String parentDocumentId, String[] projection, String sortOrder)
            throws FileNotFoundException {
        MatrixCursor cursor = new MatrixCursor(projection == null ? COLUMNS : projection);
        String[] parts = parentDocumentId.split("/");
        String library = parts[0];
        int songs = count(library);
        int perTop = InventedNames.SONGS_PER_ALBUM * InventedNames.ALBUMS_PER_TOP;
        if (parts.length == 1) {
            // What:     `(songs + perTop - 1) / perTop` divides whole numbers rounding up; `/` on
            //           two `int`s drops the remainder.
            // Why:      a last top folder that is not full still exists.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const tops = Math.ceil(songs / perTop);
            // ```
            int tops = (songs + perTop - 1) / perTop;
            for (int top = 0; top < tops; top++) {
                addFolder(cursor, library + "/t" + top, InventedNames.topFolder(library, top));
            }
        } else if (parts.length == 2 && parts[1].startsWith("t")) {
            int first = number(parts[1]) * perTop;
            for (int album = 0; album < InventedNames.ALBUMS_PER_TOP
                    && first + album * InventedNames.SONGS_PER_ALBUM < songs; album++) {
                addFolder(cursor, parentDocumentId + "/l" + album, InventedNames.albumFolder(album));
            }
        } else if (parts.length == 3 && parts[2].startsWith("l")) {
            int first = number(parts[1]) * perTop + number(parts[2]) * InventedNames.SONGS_PER_ALBUM;
            // What:     `Math.min` is the smaller of two numbers.
            // Why:      the last album of the library may hold fewer than twelve.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const end = Math.min(first + 12, songs);
            // ```
            int end = Math.min(first + InventedNames.SONGS_PER_ALBUM, songs);
            for (int song = first; song < end; song++) {
                addSong(cursor, parentDocumentId + "/s" + song, library, "s" + song);
            }
            // Songs added later sit in the first album.
            if (number(parts[1]) == 0 && number(parts[2]) == 0) {
                for (int added = 0; added < extra(library); added++) {
                    addSong(cursor, parentDocumentId + "/x" + added, library, "x" + added);
                }
            }
        }
        // What:     `listFiles()` returns the entries of a real folder, or `null` (Java's "nothing")
        //           when there is no such folder.
        // Why:      the player's cache folder must be found again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const children = existsSync(folder) ? readdirSync(folder) : [];
        // ```
        File[] children = physical(parentDocumentId).listFiles();
        if (children != null) {
            for (File child : children) {
                String id = parentDocumentId + "/" + child.getName();
                // A folder that only holds what the player made below an invented folder is listed already.
                if (!child.getName().matches("[tl][0-9]+")) {
                    addFile(cursor, id, child);
                }
            }
        }
        return cursor;
    }

    /** Creates a real file or folder below `parentDocumentId`. */
    @Override
    public String createDocument(String parentDocumentId, String mimeType, String displayName)
            throws FileNotFoundException {
        File child = new File(physical(parentDocumentId), displayName);
        // What:     `mkdirs` makes a folder and every missing folder above it.
        // Why:      an invented folder has no folder on disk until something is made in it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(path, { recursive: true });
        // ```
        child.getParentFile().mkdirs();
        try {
            boolean made = Document.MIME_TYPE_DIR.equals(mimeType) ? child.mkdir() : child.createNewFile();
            if (!made) {
                throw new FileNotFoundException("cannot create " + displayName);
            }
        } catch (IOException failure) {
            throw new FileNotFoundException("cannot create " + displayName + ": " + failure.getMessage());
        }
        return parentDocumentId + "/" + displayName;
    }

    /** Renames a real file, which the player does when it has finished writing one. */
    @Override
    public String renameDocument(String documentId, String displayName) throws FileNotFoundException {
        // What:     `substring(0, lastIndexOf('/'))` is the text before the last slash.
        // Why:      the new name stays in the same folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = documentId.slice(0, documentId.lastIndexOf('/'));
        // ```
        String renamed = documentId.substring(0, documentId.lastIndexOf('/')) + "/" + displayName;
        if (!physical(documentId).renameTo(physical(renamed))) {
            throw new FileNotFoundException("cannot rename " + documentId);
        }
        return renamed;
    }

    /** Deletes a real file or empty folder. */
    @Override
    public void deleteDocument(String documentId) throws FileNotFoundException {
        if (!physical(documentId).delete()) {
            throw new FileNotFoundException("cannot delete " + documentId);
        }
    }

    /** Opens a document: a real file as asked, an invented song as the one song, for reading only. */
    @Override
    public ParcelFileDescriptor openDocument(String documentId, String mode, CancellationSignal signal)
            throws FileNotFoundException {
        File physical = physical(documentId);
        if (physical.exists()) {
            // What:     `parseMode` turns the text `"r"`, `"rw"` or `"wt"` into the flags `open` takes.
            // Why:      the player says how it means to use the file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return open(physical, mode);
            // ```
            return ParcelFileDescriptor.open(physical, ParcelFileDescriptor.parseMode(mode));
        }
        if (!"r".equals(mode)) {
            throw new FileNotFoundException("an invented song cannot be written: " + documentId);
        }
        return ParcelFileDescriptor.open(tone(), ParcelFileDescriptor.MODE_READ_ONLY);
    }

    /** The one real song. */
    private File tone() {
        return new File(getContext().getFilesDir(), "tone.wav");
    }

    /** Where a real file of this id would be. */
    private File physical(String documentId) {
        return new File(new File(getContext().getFilesDir(), "made"), documentId);
    }

    /** The settings holding the counts. */
    private SharedPreferences settings() {
        return getContext().getSharedPreferences(SETTINGS, Context.MODE_PRIVATE);
    }

    /** Songs of a library; none until a count is set. */
    private int count(String library) {
        return settings().getInt("count-" + library, 0);
    }

    /** Songs added to a library after its count. */
    private int extra(String library) {
        return settings().getInt("extra-" + library, 0);
    }

    /**
     * What:     `Integer.parseInt` reads a number from text; `substring(1)` drops the first letter.
     * Why:      `t3`, `l2` and `s385` carry their number after a letter.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const n = Number(part.slice(1));
     * ```
     */
    private static int number(String part) {
        return Integer.parseInt(part.substring(1));
    }

    /** Appends a row, giving each asked column its value and `null` for one we do not know. */
    private static void addRow(MatrixCursor cursor, String id, String name, String mime, int flags, long size) {
        // What:     `cursor.newRow().add(column, value)` fills one row by column name; a column the
        //           caller did not ask for is ignored.
        // Why:      callers ask for different columns in different orders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rows.push({ document_id: id, ... });
        // ```
        cursor.newRow()
            .add(Document.COLUMN_DOCUMENT_ID, id)
            .add(Document.COLUMN_DISPLAY_NAME, name)
            .add(Document.COLUMN_MIME_TYPE, mime)
            .add(Document.COLUMN_FLAGS, flags)
            .add(Document.COLUMN_SIZE, size)
            .add(Document.COLUMN_LAST_MODIFIED, MODIFIED_MS);
    }

    /** A folder row that takes new files. */
    private static void addFolder(MatrixCursor cursor, String id, String name) {
        addRow(cursor, id, name, Document.MIME_TYPE_DIR, Document.FLAG_DIR_SUPPORTS_CREATE, 0L);
    }

    /** An invented song's row; `x` songs are named past every counted one. */
    private static void addSong(MatrixCursor cursor, String id, String library, String part) {
        int song = part.startsWith("x") ? 9_000_000 + number(part) : number(part);
        addRow(cursor, id, InventedNames.song(library, song), "audio/x-wav", 0, HEADER_BYTES + SAMPLES);
    }

    /** A real file's or folder's row. */
    private static void addFile(MatrixCursor cursor, String id, File file) {
        if (file.isDirectory()) {
            addFolder(cursor, id, file.getName());
        } else {
            int flags = Document.FLAG_SUPPORTS_WRITE | Document.FLAG_SUPPORTS_DELETE | Document.FLAG_SUPPORTS_RENAME;
            addRow(cursor, id, file.getName(), "application/octet-stream", flags, file.length());
        }
    }

    /**
     * What:     `byte[]` is an array of 8-bit numbers (TS: `Uint8Array`).
     * Why:      a WAV file is a 44-byte header and then the samples: half a second of a square wave,
     *           which every player can decode and measure.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function toneBytes(): Uint8Array
     * ```
     */
    private static byte[] toneBytes() {
        ByteBuffer bytes = ByteBuffer.allocate(HEADER_BYTES + SAMPLES).order(ByteOrder.LITTLE_ENDIAN);
        // What:     `.put` writes bytes, `.putInt` four bytes, `.putShort` two, each after the last.
        //           `(short) 1` is the number 1 as a 16-bit value.
        // Why:      these are the fields of the WAV format, in its order: the file's length, one
        //           channel of 8-bit samples at 8000 a second, and the length of the samples.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // view.setUint32(4, 36 + SAMPLES, true); // and so on, offset by offset
        // ```
        bytes.put("RIFF".getBytes(StandardCharsets.US_ASCII)).putInt(HEADER_BYTES - 8 + SAMPLES);
        bytes.put("WAVEfmt ".getBytes(StandardCharsets.US_ASCII)).putInt(16).putShort((short) 1).putShort((short) 1);
        bytes.putInt(8_000).putInt(8_000).putShort((short) 1).putShort((short) 8);
        bytes.put("data".getBytes(StandardCharsets.US_ASCII)).putInt(SAMPLES);
        for (int sample = 0; sample < SAMPLES; sample++) {
            // Eight samples high, eight low: a tone of 500 Hz at half scale.
            bytes.put((byte) (sample / 8 % 2 == 0 ? 192 : 64));
        }
        return bytes.array();
    }
}
