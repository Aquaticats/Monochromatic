// What a chosen folder answers when asked about itself.
// A write that fails in a folder that is away says nothing about whether the folder can be written, so the answer is
// asked before any message is chosen. The desktop app tells the same failures apart in `drive_answer.rs`.

// What:     `package dev.monochromatic.musicplayer.core` names the namespace this type lives in.
// Why:      The decisions that read it are pure ones, in this package.
//
// In TS you'd write (pseudocode):
// ```ts
// // The file path is the module; there is no package line.
// ```
package dev.monochromatic.musicplayer.core

/**
 * What: `enum class` declares a value that is exactly one of the listed cases.
 * Why: only a folder that is [THERE] can be said to refuse a write.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type FolderAnswer = "THERE" | "GONE" | "SILENT" | "DENIED";
 * ```
 */
enum class FolderAnswer {
    /** The folder answers, also one on a drive that is mounted read only. */
    THERE,
    /** The drive is not mounted, or the folder is not on it any more. */
    GONE,
    /** No answer, so nothing is known. */
    SILENT,
    /** The system does not let the app read the folder. */
    DENIED,
}
