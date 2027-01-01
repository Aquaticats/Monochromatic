// What:     `package dev.probe.library` is the namespace both files of this test app belong to.
// Why:      Android finds the provider by this name plus the class name the manifest declares.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.probe.library;

// What:     `Locale` says which language's rules format a number; `Locale.US` is the plain one.
// Why:      names must be the same whatever language the device is set to.
//
// In TS you'd write (pseudocode):
// ```ts
// n.toLocaleString('en-US')
// ```
import java.util.Locale;

/**
 * What:     `final class InventedNames` is a box of functions that nobody can subclass.
 *           Every member is `static`: it is called on the class, not on an object.
 * Why:      a song's folder and file name are computed from its number, so nothing is stored per song.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * export const InventedNames = { topFolder, albumFolder, song };
 * ```
 */
final class InventedNames {
    /**
     * What:     `static final int` is a class-wide constant; `int` is a 32-bit whole number
     *           (its siblings are `long`, 64 bits, and `double`, a fraction).
     * Why:      an album holds twelve songs, and no count here nears two thousand million.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const SONGS_PER_ALBUM = 12;
     * ```
     */
    static final int SONGS_PER_ALBUM = 12;

    /** Albums in one top folder, so a top folder holds a hundred and twenty songs. */
    static final int ALBUMS_PER_TOP = 10;

    /** Letters the top folders are spread over, as a real library's artists are. */
    private static final int LETTERS = 26;

    /**
     * What:     a `private` constructor with an empty body.
     * Why:      it stops anybody from making an object of this box of functions.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * // A plain object literal has no constructor to hide.
     * ```
     */
    private InventedNames() {
    }

    /**
     * What:     `String topFolder(String library, int top)` returns the name of top folder number `top`.
     *           `String` is Java's text type.
     * Why:      the first letter goes round the alphabet, and library `b` says other words than `a`,
     *           so a second folder of as many songs shares no name with the first.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function topFolder(library: string, top: number): string
     * ```
     */
    static String topFolder(String library, int top) {
        // What:     `(char) ('A' + top % LETTERS)`: a `char` is one UTF-16 unit, a number that prints
        //           as a letter; `(char)` converts the `int` sum back into one.
        // Why:      top folders 0 to 25 begin with A to Z, then the alphabet starts again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const letter = String.fromCharCode(65 + (top % 26));
        // ```
        char letter = (char) ('A' + top % LETTERS);
        // What:     `"a".equals(library)` compares the text of two strings; `==` would ask whether
        //           they are the same object. `?:` picks one of two values.
        // Why:      each library has its own word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const word = library === 'a' ? 'artist' : 'ensemble';
        // ```
        String word = "a".equals(library) ? "artist" : "ensemble";
        // What:     `String.format` fills the `%c` and `%05d` places; `%05d` pads a number to five digits.
        // Why:      a fixed width keeps names of equal length, as the heap tests assume.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${letter} ${word} ${String(top).padStart(5, '0')}`;
        // ```
        return String.format(Locale.US, "%c %s %05d", letter, word, top);
    }

    /** Name of album number `album` inside its top folder. */
    static String albumFolder(int album) {
        return String.format(Locale.US, "Album %02d", album);
    }

    /** File name of song number `song` of a library: its place in the album, then its number. */
    static String song(String library, int song) {
        // The same choice of word as for folders, for the title.
        String word = "a".equals(library) ? "Invented" : "Another";
        return String.format(Locale.US, "%02d %s title %07d.wav", song % SONGS_PER_ALBUM + 1, word, song);
    }
}
