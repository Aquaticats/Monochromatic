// What:     `package dev.monochromatic.musicplayer.core` places the pure rules of the read-only folder notification
//           beside the notice wording they deliver.
// Why:      The folder fingerprint, the change rule and the delivery guards need no Android type, so JVM tests reach
//           every branch without a device.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import java.security.MessageDigest` brings in Java's hash factory, which has `SHA-256`.
// Why:      The remembered state names a folder by a one-way digest instead of a readable path; `MessageDigest` is in
//           the standard library, so no new dependency is needed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createHash } from "node:crypto";
// ```
import java.security.MessageDigest

// What:     `private const val READ_ONLY_FOLDER_HEX_DIGITS` lists the lowercase characters of one hexadecimal digit.
// Why:      The digest is formatted by hand so its result does not depend on the default locale.
//
// In TS you'd write (pseudocode):
// ```ts
// const HEX_DIGITS = "0123456789abcdef";
// ```
/** Lowercase hexadecimal digits, one character per nibble of a hash byte. */
private const val READ_ONLY_FOLDER_HEX_DIGITS: String = "0123456789abcdef"

// What:     `fun readOnlyFolderFingerprint(folder: String): String` hashes one folder identity to SHA-256 hex text.
// Why:      D147 remembers a folder without a readable path, and the same folder must find the same entry after a
//           restart; a stable digest gives both without keeping the path.
//
// In TS you'd write (pseudocode):
// ```ts
// function readOnlyFolderFingerprint(folder: string): string {
//   if (folder.length === 0) throw new Error("the folder must not be empty");
//   return createHash("sha256").update(folder, "utf8").digest("hex");
// }
// ```
/**
 * Returns the stable SHA-256 fingerprint of a folder identity.
 *
 * @param folder stable identifier of the folder, such as its tree URI or path; never stored itself
 * @return 64 lowercase hexadecimal characters
 * @throws IllegalArgumentException when [folder] is empty
 */
fun readOnlyFolderFingerprint(folder: String): String {
    // What:     `require(folder.isNotEmpty())` refuses an empty identity before it can become a shared key.
    // Why:      Every folder has an identity, and an empty string would merge unrelated folders into one memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (folder.length === 0) throw new Error("the folder must not be empty");
    // ```
    require(folder.isNotEmpty()) { "the folder must not be empty" }
    // What:     `MessageDigest.getInstance("SHA-256")` returns a fresh digest object, and `.digest(bytes)` hashes the
    //           folder identity's UTF-8 bytes into a 32-byte array. `Charsets.UTF_8` is the explicit byte encoding.
    // Why:      The same folder text always yields the same bytes and so the same stored key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = createHash("sha256").update(folder, "utf8").digest();
    // ```
    /** The 32 hash bytes of the folder identity. */
    val bytes: ByteArray = MessageDigest.getInstance("SHA-256").digest(folder.toByteArray(Charsets.UTF_8))
    // What:     `buildString` appends two hexadecimal characters for each byte: the high nibble then the low nibble.
    //           `b.toInt() and 0xff` treats the signed Kotlin byte as an unsigned value from 0 to 255.
    // Why:      Hand formatting keeps the key lowercase and locale-independent, while `String.format` can pick
    //           locale-specific digits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hex = "";
    // for (const b of bytes) hex += HEX_DIGITS[b >> 4] + HEX_DIGITS[b & 0x0f];
    // return hex;
    // ```
    /** The digest as 64 lowercase hexadecimal characters. */
    val hex: String = buildString(bytes.size * 2) {
        // What:     `for (byte in bytes)` visits each of the 32 hash bytes once, in order.
        // Why:      The output form must cover every byte so two different hashes never collapse to one key.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const byte of bytes) { /* append two digits */ }
        // ```
        for (byte in bytes) {
            // What:     `value` is the byte as an unsigned whole number from 0 to 255.
            // Why:      Kotlin bytes are signed, so masking with `0xff` keeps the high bit from turning negative.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const value = byte & 0xff;
            // ```
            /** Unsigned value of the current hash byte. */
            val value: Int = byte.toInt() and 0xff
            // What:     `append(READ_ONLY_FOLDER_HEX_DIGITS[value ushr 4])` writes the high four bits as one hex digit.
            // Why:      Each byte becomes exactly two characters, high digit first.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // hex += HEX_DIGITS[value >> 4];
            // ```
            append(READ_ONLY_FOLDER_HEX_DIGITS[value ushr 4])
            // What:     `append(READ_ONLY_FOLDER_HEX_DIGITS[value and 0x0f])` writes the low four bits as the second
            //           digit.
            // Why:      Together with the high digit it encodes the byte without losing any bit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // hex += HEX_DIGITS[value & 0x0f];
            // ```
            append(READ_ONLY_FOLDER_HEX_DIGITS[value and 0x0f])
        }
    }
    // What:     The tail expression hands the finished 64-character hex text to the caller.
    // Why:      The caller stores it as the folder's remembered key and never keeps the readable folder text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return hex;
    // ```
    return hex
}

// What:     `fun isReadOnlyFolderChangeSituation(situation)` says whether one situation is one of the three changes.
// Why:      D147 posts the three change messages with default importance and the others low; because importance
//           belongs to the channel, the poster selects the channel from this one rule.
//
// In TS you'd write (pseudocode):
// ```ts
// function isReadOnlyFolderChangeSituation(situation: ReadOnlyFolderSituation): boolean {
//   return situation === "DRIVE_BECAME_READ_ONLY"
//     || situation === "FOLDER_COULD_BE_WRITTEN_BEFORE"
//     || situation === "FULL_DRIVE";
// }
// ```
/**
 * Returns whether [situation] is one of the three messages about a change.
 *
 * @param situation the recognized read-only folder situation
 * @return true for a drive that just became read-only, a folder that could be written before, and a full drive
 */
fun isReadOnlyFolderChangeSituation(situation: ReadOnlyFolderSituation): Boolean = when (situation) {
    // What:     `DRIVE_BECAME_READ_ONLY` is a drive that turned read-only while in use.
    // Why:      This change may be news to the person and gets the normal channel weight.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // case "DRIVE_BECAME_READ_ONLY": return true;
    // ```
    ReadOnlyFolderSituation.DRIVE_BECAME_READ_ONLY -> true
    // What:     `FOLDER_COULD_BE_WRITTEN_BEFORE` is a folder that took writes from this installation before.
    // Why:      Losing write access to a known folder is a change and gets the normal channel weight.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // case "FOLDER_COULD_BE_WRITTEN_BEFORE": return true;
    // ```
    ReadOnlyFolderSituation.FOLDER_COULD_BE_WRITTEN_BEFORE -> true
    // What:     `FULL_DRIVE` is a drive whose storage just ran out or exceeded its quota.
    // Why:      A newly full drive is a change and gets the normal channel weight.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // case "FULL_DRIVE": return true;
    // ```
    ReadOnlyFolderSituation.FULL_DRIVE -> true
    // What:     Every other situation is a steady state the person may already know.
    // Why:      D147 keeps the ordinary messages quiet on the low-importance channel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // default: return false;
    // ```
    ReadOnlyFolderSituation.MEDIA_LIBRARY,
    ReadOnlyFolderSituation.APP_TAKES_NO_FILES,
    ReadOnlyFolderSituation.SHARED_FOLDER,
    ReadOnlyFolderSituation.CARD_WRITE_PROTECTED,
    ReadOnlyFolderSituation.ANYTHING_ELSE,
    -> false
}

// What:     `fun deliverReadOnlyFolderNotice(...)` decides whether one situation still needs a post, asks the
//           platform verdict, posts once and remembers the situation only after a successful post.
// Why:      D147 has no in-window fallback: every refusal and failure becomes one warning with its cause and never
//           escapes to the caller; the remembered state holds the situation, never the folder text.
//
// In TS you'd write (pseudocode):
// ```ts
// function deliver(a): boolean {
//   if (a.remembered() === a.situation) return false;
//   try {
//     if (a.verdict() !== "POST") { a.warn("...", null); return false; }
//   } catch (e) { a.warn("...", e); return false; }
//   const notice = a.noticeFor(a.situation);
//   try { a.post(notice); } catch (e) { a.warn("...", e); return false; }
//   try { a.remember(a.situation); } catch (e) { a.warn("...", e); return false; }
//   return true;
// }
// ```
/**
 * Posts one read-only folder notice when its situation is new for that folder and the platform allows it.
 *
 * Every step that throws is caught, logged through [warn] with its cause, and reported as no post; no exception
 * reaches the caller.
 *
 * @param situation the situation of the folder being reported
 * @param remembered reads the situation remembered for that folder, or null when none was posted
 * @param verdict reads the platform notification state and decides whether posting is allowed
 * @param noticeFor builds the wording and help address for [situation]
 * @param post posts the notice as one system notification
 * @param remember stores [situation] for that folder after a successful post
 * @param warn writes one warning line, with the failure that caused it when there is one
 * @return true only when [post] and [remember] both returned without throwing
 */
fun deliverReadOnlyFolderNotice(
    situation: ReadOnlyFolderSituation,
    remembered: () -> ReadOnlyFolderSituation?,
    verdict: () -> NotificationPostVerdict,
    noticeFor: (ReadOnlyFolderSituation) -> ReadOnlyFolderNotice,
    post: (ReadOnlyFolderNotice) -> Unit,
    remember: (ReadOnlyFolderSituation) -> Unit,
    warn: (message: String, cause: Throwable?) -> Unit,
): Boolean {
    // What:     `val previous` reads what was stored for this folder, or null when this folder has no memory.
    // Why:      A repeat of the same situation must post nothing, while a changed situation posts again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const previous = remembered();
    // ```
    /** The situation remembered for this folder, or null when none was posted. */
    val previous: ReadOnlyFolderSituation? = try {
        remembered()
    } catch (expectedFailure: RuntimeException) {
        // What:     `catch (expectedFailure: RuntimeException)` catches the checked-in-Kotlin runtime failures of
        //           reading storage, then logs the failure through `warn` with its cause and returns false.
        // Why:      A broken preference read must not escape into the worker and must not be swallowed silently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // } catch (expectedFailure) { warn("...", expectedFailure); return false; }
        // ```
        warn("read-only folder notification not posted: the remembered state could not be read", expectedFailure)
        return false
    }
    // What:     `if (previous == situation) return false` is the once-per-folder-and-situation guard.
    // Why:      D147 posts once for a folder and a situation and stays quiet until that folder's situation changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (previous === situation) return false;
    // ```
    if (previous == situation) {
        return false
    }
    // What:     `val decided` asks the platform whether notifications can be posted right now.
    // Why:      The pure decision keeps permission, app switch and channel switch in one testable place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decided = verdict();
    // ```
    /** Whether the platform allows the post now, or the first condition that stops it. */
    val decided: NotificationPostVerdict = try {
        verdict()
    } catch (expectedFailure: RuntimeException) {
        // What:     A thrown platform-state read is logged with its cause and ends the attempt without posting.
        // Why:      A SecurityException or broken service must become the one warning line D147 asks for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // } catch (expectedFailure) { warn("...", expectedFailure); return false; }
        // ```
        warn("read-only folder notification not posted: the notification state could not be read", expectedFailure)
        return false
    }
    // What:     `if (decided != NotificationPostVerdict.POST)` checks the refusal reasons before posting.
    // Why:      A refused post logs one line naming the reason and remembers nothing, so a later allowed report can
    //           still post.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (decided !== "POST") { warn(`... ${decided.name}`, null); return false; }
    // ```
    if (decided != NotificationPostVerdict.POST) {
        warn("read-only folder notification not posted: ${decided.name}", null)
        return false
    }
    // What:     `val notice` builds the design's bold line, paragraph and help address for this situation.
    // Why:      The wording and help link come from the one notice builder, so the notification cannot drift from
    //           the design text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notice = noticeFor(situation);
    // ```
    /** The decided notice wording and help address to post. */
    val notice: ReadOnlyFolderNotice = try {
        noticeFor(situation)
    } catch (expectedFailure: RuntimeException) {
        // What:     A thrown wording step is logged with its cause and stops before posting.
        // Why:      A missing app name, blank system reason or missing version must not escape the worker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // } catch (expectedFailure) { warn("...", expectedFailure); return false; }
        // ```
        warn("read-only folder notification not posted: the notice text could not be built", expectedFailure)
        return false
    }
    try {
        // What:     `post(notice)` hands the notice to the system notification service.
        // Why:      This is the only place the notification reaches the platform.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // post(notice);
        // ```
        post(notice)
    } catch (expectedFailure: RuntimeException) {
        // What:     A thrown post is caught, logged with its cause, and leaves the folder unremembered.
        // Why:      D147 has no in-window fallback, and a failed post must not stop a later attempt from working.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // } catch (expectedFailure) {
        //   warn("read-only folder notification could not be posted", expectedFailure); return false;
        // }
        // ```
        warn("read-only folder notification could not be posted", expectedFailure)
        return false
    }
    try {
        // What:     `remember(situation)` stores this situation as the folder's last posted one.
        // Why:      It runs only after the post returned, so a refused or failed post is not remembered as shown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // remember(situation);
        // ```
        remember(situation)
    } catch (expectedFailure: RuntimeException) {
        // What:     A failed memory write is logged with its cause and reported as no completed post.
        // Why:      The notification was posted, but the state is not saved; the caller learns the step failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // } catch (expectedFailure) { warn("...", expectedFailure); return false; }
        // ```
        warn("read-only folder notification was posted but its state could not be saved", expectedFailure)
        return false
    }
    // What:     The tail expression returns true after the notification was posted and the situation remembered.
    // Why:      The Android poster logs its success line only when this returns true.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return true
}
