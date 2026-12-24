// What a person is told the chosen folder is called: the name its provider gives it, kept beside the folder.
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` is Android's handle on the app: its settings, files and providers.
// Why:      The kept name lies in the app's settings, and a provider is asked through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import android.net.Uri` is Android's parsed URI, like the web's `URL`.
// Why:      A chosen folder and its document are each named by one.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in, so there is nothing to import: new URL(text)
// ```
import android.net.Uri

// What:     `import android.provider.DocumentsContract` holds the rules of Android's document providers: how a
//           document is addressed and which columns describe it.
// Why:      The folder's own document is asked for its display name.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DocumentsContract } from "android/provider";
// ```
import android.provider.DocumentsContract

// What:     `import android.util.Log` writes lines to the device's log.
// Why:      A provider that did not answer leaves a line.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in, so there is nothing to import: console.warn(text)
// ```
import android.util.Log

// What:     the authority (the name in a content URI that picks the provider) of the phone's own storage provider.
// Why:      That provider's ids are paths, so they already hold the folder's name.
//
// In TS you'd write (pseudocode):
// ```ts
// import { EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY } from "./core/FolderIndexPath";
// ```
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY

// What:     the pure rule that picks the name from what is known.
// Why:      The rule is tested without Android; this file does the reading and asking.
//
// In TS you'd write (pseudocode):
// ```ts
// import { shownFolderName } from "./core/FolderDisplayName";
// ```
import dev.monochromatic.musicplayer.core.shownFolderName

/** Names this file's lines in the log. */
private const val FOLDER_NAME_LOG_TAG: String = "ChosenFolderName"

/** Whether the ids of [treeUri]'s provider are paths, as the phone's own storage gives them. */
private fun idsSpellPaths(treeUri: Uri): Boolean = treeUri.authority == EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY

/**
 * What the folder that [treeUri] grants is called, from what is known now.
 * No provider is asked, so it answers at once, also for a folder that is gone or may no longer be read.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function shownFolderNameOf(app: App, treeUri: URL): string
 * ```
 */
internal fun shownFolderNameOf(context: Context, treeUri: Uri): String = shownFolderName(
    idSpellsPath = idsSpellPaths(treeUri),
    documentId = DocumentsContract.getTreeDocumentId(treeUri),
    answered = LibraryRoot.keptFolderName(context, treeUri),
)

/**
 * Asks the folder's provider what the folder is called, keeps the answer beside the folder, and returns
 * what the folder is called then.
 * It waits for the provider, at most the limit of [LimitedProviderCalls], so never call it on the main thread.
 * Without an answer the name kept before stays.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * async function askedFolderNameOf(app: App, treeUri: URL): Promise<string>
 * ```
 */
internal fun askedFolderNameOf(context: Context, treeUri: Uri): String {
    // The phone's storage is not asked: it answers a folder's path name, and a number at a volume's top.
    if (!idsSpellPaths(treeUri)) {
        // What:     `buildDocumentUriUsingTree` writes the address of one document inside the granted tree.
        // Why:      The tree's own id addresses the chosen folder itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = documentUriIn(treeUri, treeDocumentId(treeUri));
        // ```
        /** The chosen folder's own document. */
        val folder: Uri = DocumentsContract.buildDocumentUriUsingTree(
            treeUri,
            DocumentsContract.getTreeDocumentId(treeUri),
        )
        // What:     `String?` is text or `null`; `try` is used as a value, so each branch gives the variable its
        //           content. The braces after `call` are the function it runs under its time limit.
        // Why:      A provider that hangs or refuses must not hold the caller, and says nothing about the name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let answered: string | null;
        // try { answered = await limited(folder, () => nameInProvider(app, folder)); } catch { answered = null; }
        // ```
        /** The provider's name for the folder, or null when it gave no answer. */
        val answered: String? = try {
            LimitedProviderCalls.call(folder.toString()) { nameInProvider(context, folder) }
        } catch (unreached: FileNotReached) {
            Log.w(FOLDER_NAME_LOG_TAG, "the chosen folder's provider did not say its name", unreached)
            null
        }
        if (answered != null) {
            LibraryRoot.keepFolderName(context, treeUri, answered)
        }
    }
    return shownFolderNameOf(context, treeUri)
}

/**
 * The display name in the row of [folder]: empty when the row leaves it out or gives null, and null when the
 * provider answers no row at all, as for a folder that is gone.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function nameInProvider(app: App, folder: URL): string | null
 * ```
 */
private fun nameInProvider(context: Context, folder: Uri): String? {
    // What:     `arrayOf(...)` is an array literal, the columns asked for; the two `null`s are no query arguments
    //           and no way to cancel. `?: return null` leaves when the query gives no cursor (result set).
    // Why:      Only the name is needed. A document provider takes this form of query; the older one with five
    //           arguments reaches it only through Android's translation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows = app.query(folder, ["_display_name"]); if (rows === null) return null;
    // ```
    /** The provider's answer about the folder. */
    val cursor = context.contentResolver.query(
        folder,
        arrayOf(DocumentsContract.Document.COLUMN_DISPLAY_NAME),
        null,
        null,
    ) ?: return null
    // What:     `use { row -> ... }` runs the block and closes the cursor afterwards, also on a throw; the block's
    //           last value is the result.
    // Why:      An unclosed cursor leaks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { ... } finally { cursor.close(); }
    // ```
    return cursor.use { row ->
        if (!row.moveToFirst()) {
            null
        } else {
            // What:     `getColumnIndex` finds a column by its name, or answers -1 when the row has none.
            // Why:      A provider may leave a column out, or order them its own way.
            /** Where the name stands in the row. */
            val column: Int = row.getColumnIndex(DocumentsContract.Document.COLUMN_DISPLAY_NAME)
            if (column < 0 || row.isNull(column)) "" else row.getString(column)
        }
    }
}
