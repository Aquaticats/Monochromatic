// Randomized display paths for the library build tests: small vocabularies so names collide and tie,
// plus accents, compatibility forms, combining marks, separators, dot segments, supplementary and lone surrogates.
// This helper was kept when the Search fuzz parity test that shared it went with the Kotlin index.

// What:     `package dev.monochromatic.musicplayer.core` places the generator beside the test that uses it.
// Why:      `LibraryBuildTest` reaches the generator through the same package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import java.util.Random` brings in the seeded generator so every build test sees the same paths.
// Why:      A fixed seed makes the awkward path cases reproducible across runs.
//
// In TS you'd write (pseudocode):
// ```ts
// import seedrandom from "seedrandom";
// ```
import java.util.Random

/** Word pieces that names are built from: plain letters, accents, compatibility forms, kana, Han and Cyrillic. */
private val WORDS: List<String> = listOf(
    "a", "ab", "abc", "camellia", "cam", "scamper", "live", "at", "the", "lin", "ka", "kalo", "Ka", "KA", "éa",
    "école", "Ångström", "naïve", "ñandú", "ßeta", "ﬁne", "Ⅳ", "ｶﾞ", "が", "か", "ア", "夜光", "ма", "Σίσυφος", "İstanbul",
    "éclair", "ö", "x", "y", "zz", "1", "2024", "00", "😀smile", "😀", "z​z",
)

/** Separators and odd joiners between the words of a name. */
private val JOINERS: List<String> = listOf(" ", " ", " ", "-", "_", ".", "(", "[", "  ", " ", "\t", "--", " - ")

/** Segments that make a path odd: dots, empties, the root-group lookalike and lone surrogates. */
private val ODD_SEGMENTS: List<String> = listOf(".", "..", "", "Unfiled", "unfiled", "Unfiled ", "\uD800x", "\uDC00y")

/** File extensions, including none and a hidden-file shape. */
private val EXTENSIONS: List<String> = listOf(".flac", ".opus", ".mp3", ".m4a", "", ".", ".tar.gz")

/** Builds one random word-and-joiner phrase of one to four words. */
private fun phrase(random: Random): String {
    /** Words in this phrase. */
    val count: Int = 1 + random.nextInt(4)
    val builder = StringBuilder()
    for (position in 0 until count) {
        if (position > 0) {
            builder.append(JOINERS[random.nextInt(JOINERS.size)])
        }
        builder.append(WORDS[random.nextInt(WORDS.size)])
    }
    return builder.toString()
}

/** Paths that decide which virtual letter folder a loose track sits in, and folders named like the old group. */
private val UNFILED_PATHS: List<String> = listOf(
    "Unfiled/", "Unfiled/.", "Unfiled//", "./Unfiled/x.flac", "Unfiled/x.flac", "Unfiled/a/b.flac", "Unfiled/..",
    "unfiled/x.flac", "x.flac", "Unfiled", "\u00c9milie.flac", "\u00e9lan.flac", "\u00f1and\u00fa.flac",
    "\u521d\u97f3.flac", "1 song.flac", "\u00d8.flac", "\u00df.flac", "E/x.flac", "Eno.flac",
)

/** One path in this many is drawn from the Unfiled lookalikes. */
private const val UNFILED_ONE_IN: Int = 30

/** Builds one random display path: zero to three folder segments, then a file name. */
internal fun randomPath(random: Random): String {
    if (random.nextInt(UNFILED_ONE_IN) == 0) {
        return UNFILED_PATHS[random.nextInt(UNFILED_PATHS.size)]
    }
    /** Number of folder segments, mostly one or two. */
    val depth: Int = random.nextInt(4)
    val builder = StringBuilder()
    for (level in 0 until depth) {
        if (random.nextInt(12) == 0) {
            builder.append(ODD_SEGMENTS[random.nextInt(ODD_SEGMENTS.size)])
        } else {
            builder.append(phrase(random))
        }
        builder.append('/')
    }
    /** Optional leading space or dot to exercise trimming and hidden files. */
    val lead: String = if (random.nextInt(15) == 0) JOINERS[random.nextInt(JOINERS.size)] else ""
    builder.append(lead).append(phrase(random)).append(EXTENSIONS[random.nextInt(EXTENSIONS.size)])
    return builder.toString()
}
