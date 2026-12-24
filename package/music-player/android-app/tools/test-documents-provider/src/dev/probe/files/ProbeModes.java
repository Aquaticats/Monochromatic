// What:     `package dev.probe.files` groups this file with the provider that uses it.
// Why:      The provider calls these helpers by class name alone.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.probe.files;

// What:     `DocumentsContract` holds the column names of a document row.
// Why:      The `bare` mode drops three of those columns by name.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Columns } from "android-documents";
// ```
import android.provider.DocumentsContract;

// What:     `ArrayList` is a growable list, like a TS array; `new String[0]` below turns it
//           into a fixed-size array, which is what a projection is.
// Why:      The filtered projection has a length known only after filtering.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: const kept: string[] = [];
// ```
import java.util.ArrayList;

// What:     `StandardCharsets.UTF_8` names the text encoding.
// Why:      Track names are turned into bytes and back for opaque ids.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: new TextEncoder()
// ```
import java.nio.charset.StandardCharsets;

/**
 * What:
 *     Three provider behaviours a run switches on by a root's mode:
 *     `opaque` answers ids that do not spell the file's path,
 *     `bare` leaves out the size, time and type columns (`sizeless` keeps the type),
 *     and `mute` never answers a query while every open fails at once.
 * Why:
 *     Real providers do each of these,
 *     and the player is tried against them.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * export const probeModes = { idOf, plainOf, columnsAnswered };
 * ```
 */
final class ProbeModes {
    /**
     * What:
     *     The text that marks an opaque part of an id.
     * Why:
     *     Decoding has to tell an opaque id from a plain path.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const MARK = "/~";
     * ```
     */
    private static final String MARK = "/~";

    /**
     * What:
     *     The id the provider hands out for the plain path `root/rest`:
     *     the path itself, or in mode `opaque` the root followed by `rest` as hexadecimal.
     * Why:
     *     An app that guesses file names from ids then finds nothing to guess.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function idOf(plain: string): string
     * ```
     */
    static String idOf(String plain) {
        String root = ProbeSupport.rootOf(plain);
        // What:     `equals` compares text; `==` in Java compares object identity.
        // Why:      Only a root in mode `opaque` hides paths, and the root's own id stays.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (modeOf(root) !== "opaque" || plain === root) return plain;
        // ```
        if (!"opaque".equals(ProbeSupport.modeOf(root)) || plain.equals(root)) {
            return plain;
        }
        // What:     `StringBuilder` is a text buffer that grows.
        // Why:      The hexadecimal is built byte by byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let id = root + MARK;
        // ```
        StringBuilder id = new StringBuilder(root).append(MARK);
        byte[] rest = plain.substring(root.length() + 1).getBytes(StandardCharsets.UTF_8);
        for (byte one : rest) {
            // What:     `%02x` writes the byte as two hexadecimal digits; `& 0xff` drops its sign.
            // Why:      Java bytes are signed, TS has no such type.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // id += one.toString(16).padStart(2, "0");
            // ```
            id.append(String.format("%02x", one & 0xff));
        }
        return id.toString();
    }

    /**
     * What:
     *     The plain path an id stands for.
     * Why:
     *     Files are found by path, whatever id the app was given.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function plainOf(id: string): string
     * ```
     */
    static String plainOf(String id) {
        int mark = id.indexOf(MARK);
        if (mark < 0) {
            return id;
        }
        String hex = id.substring(mark + MARK.length());
        // What:     `byte[]` is a fixed array of bytes, like `Uint8Array`.
        // Why:      Two hexadecimal digits make one byte of the UTF-8 name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rest = new Uint8Array(hex.length / 2);
        // ```
        byte[] rest = new byte[hex.length() / 2];
        for (int index = 0; index < rest.length; index++) {
            rest[index] = (byte) Integer.parseInt(hex.substring(index * 2, index * 2 + 2), 16);
        }
        return id.substring(0, mark) + "/" + new String(rest, StandardCharsets.UTF_8);
    }

    /**
     * What:
     *     The columns a query of `root` answers:
     *     the ones asked for, without size and time in mode `sizeless`,
     *     and without size, time and type in mode `bare`.
     * Why:
     *     A provider may leave columns out of its answer altogether.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function columnsAnswered(root: string, asked: string[]): string[]
     * ```
     */
    static String[] columnsAnswered(String root, String[] asked) {
        String mode = ProbeSupport.modeOf(root);
        boolean typeToo = "bare".equals(mode);
        if (!typeToo && !"sizeless".equals(mode)) {
            return asked;
        }
        // What:     `ArrayList<String>` is a list of text.
        // Why:      Kept columns are collected one by one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kept: string[] = [];
        // ```
        ArrayList<String> kept = new ArrayList<>();
        for (String column : asked) {
            boolean dropped = DocumentsContract.Document.COLUMN_SIZE.equals(column)
                    || DocumentsContract.Document.COLUMN_LAST_MODIFIED.equals(column)
                    || (typeToo && DocumentsContract.Document.COLUMN_MIME_TYPE.equals(column));
            if (!dropped) {
                kept.add(column);
            }
        }
        return kept.toArray(new String[0]);
    }
}
