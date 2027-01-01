// Chooses the folder whose hidden cache serves one opened music folder among the persisted folder grants.

// What:     `package dev.monochromatic.musicplayer` places this resolver beside the cache facade that calls it.
// Why:      only the cache facade writes the resolved base into the provider store after this choice.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.net.Uri` is the framework value naming a document tree grant.
// Why:      every candidate and the opened folder is held as a tree URI whose document id names a folder.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Uri } from "android/net";
// ```
import android.net.Uri

// What:     `import android.provider.DocumentsContract` reads the document id out of a tree URI.
// Why:      comparing volume and folder segments needs the document id, never the full encoded URI text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DocumentsContract } from "android/provider";
// ```
import android.provider.DocumentsContract

// What:     `import ...EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY` names the provider whose document ids are paths.
// Why:      grants of other providers cannot be compared as paths and never stand in for an opened folder.
//
// In TS you'd write (pseudocode):
// ```ts
// import { EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY } from "./core/FolderIndexPath";
// ```
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY

// What:     `import ...isUnderFolder` compares folder segment lists without a text prefix.
// Why:      a grant for `Music/Albums2` must not count as the opened `Music/Albums` library.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isUnderFolder } from "./core/FolderIndexPath";
// ```
import dev.monochromatic.musicplayer.core.isUnderFolder

// What:     `import ...treeDocumentPathOf` splits a document id into its volume and folder segments.
// Why:      only grants on the same volume may contain the opened folder.
//
// In TS you'd write (pseudocode):
// ```ts
// import { treeDocumentPathOf } from "./core/FolderIndexPath";
// ```
import dev.monochromatic.musicplayer.core.treeDocumentPathOf

/**
 * One persisted folder grant and whether it allows writing.
 *
 * What:
 * `class TreeGrant(val treeUri: Uri, val canWrite: Boolean)` records a grant URI and its write permission bit.
 * Why:
 * a read-only ancestor must not hide an opened writable folder's own cache, while it still serves a read-only call.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class TreeGrant {
 *   constructor(readonly treeUri: Uri, readonly canWrite: boolean) {}
 * }
 * ```
 */
class TreeGrant(
    /** Tree URI of the granted folder. */
    val treeUri: Uri,
    /** Whether the persisted grant allows writing through this folder. */
    val canWrite: Boolean,
)

/**
 * The folder and hidden cache chosen for one opened folder.
 *
 * What:
 * `class ResolvedCacheBase` holds the base tree URI, its document id and the existing hidden cache id or null.
 * Why:
 * the cache facade stores all three values in one assignment after resolution.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class ResolvedCacheBase {
 *   constructor(
 *     readonly treeUri: Uri,
 *     readonly baseDocumentId: string,
 *     readonly cacheDocumentId: string | null,
 *   ) {}
 * }
 * ```
 */
internal class ResolvedCacheBase(
    /** Tree URI of the folder the cache is resolved under. */
    val treeUri: Uri,
    /** Document id of the folder the cache is resolved under. */
    val baseDocumentId: String,
    /** Document id of the existing hidden cache folder, or null when absent. */
    val cacheDocumentId: String?,
)

/**
 * Resolves the base folder and its existing hidden cache folder, topmost usable grant first.
 *
 * What:
 * `resolveCacheBase` walks the opened folder and its persisted ancestor grants, topmost first, and asks
 * `findCache` whether each folder holds the hidden cache folder.
 * Why:
 * a folder inside a library with a cache uses that cache, while a read-only ancestor never shadows an opened
 * writable folder because writing is what the cache exists for.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function resolveCacheBase(opened: Uri, grants: TreeGrant[], findCache: (uri: Uri, id: string) => string | null) {
 *   const openedId = DocumentsContract.getTreeDocumentId(opened);
 *   const openedPath = treeDocumentPathOf(openedId);
 *   const candidates: Candidate[] = [];
 *   const seen = new Set<string>();
 *   if (opened.authority !== EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY) {
 *     candidates.push({ grant: new TreeGrant(opened, true), id: openedId, depth: openedPath.folderParts.length });
 *   } else {
 *     for (const grant of grants) {
 *       if (grant.treeUri.authority !== EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY) continue;
 *       const grantId = DocumentsContract.getTreeDocumentId(grant.treeUri);
 *       const grantPath = treeDocumentPathOf(grantId);
 *       if (grantPath.documentVolume !== openedPath.documentVolume) continue;
 *       if (!isUnderFolder(openedPath.folderParts, grantPath.folderParts)) continue;
 *       if (seen.add(grantId)) candidates.push({ grant, id: grantId, depth: grantPath.folderParts.length });
 *     }
 *     if (seen.add(openedId)) {
 *       candidates.push({ grant: new TreeGrant(opened, true), id: openedId, depth: openedPath.folderParts.length });
 *     }
 *     candidates.sort((a, b) => a.depth - b.depth);
 *   }
 *   const writable = candidates.filter((candidate) => candidate.grant.canWrite);
 *   const considered = writable.length > 0 ? writable : candidates;
 *   for (const candidate of considered) {
 *     const cache = findCache(candidate.grant.treeUri, candidate.id);
 *     if (cache !== null) return new ResolvedCacheBase(candidate.grant.treeUri, candidate.id, cache);
 *   }
 *   return new ResolvedCacheBase(opened, openedId, null);
 * }
 * ```
 *
 * @param openedTreeUri tree URI of the folder the app remembered choosing
 * @param grants persisted folder grants with their write permission bits
 * @param findCache returns the hidden cache folder id under a folder, or null
 */
internal fun resolveCacheBase(
    openedTreeUri: Uri,
    grants: List<TreeGrant>,
    findCache: (Uri, String) -> String?,
): ResolvedCacheBase {
    /** Document id of the opened folder. */
    val openedId: String = DocumentsContract.getTreeDocumentId(openedTreeUri)
    /** Volume and folder segments of the opened folder. */
    val openedPath = treeDocumentPathOf(openedId)
    /** Candidate folders in the order they are checked for an existing cache. */
    val candidates: MutableList<CandidateFolder> = mutableListOf()
    if (openedTreeUri.authority != EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY) {
        candidates.add(CandidateFolder(TreeGrant(openedTreeUri, true), openedId, openedPath.folderParts.size))
    } else {
        /** Document ids already added, so one folder appears once even with repeated or opened grants. */
        val seen: MutableSet<String> = mutableSetOf()
        for (grant in grants) {
            if (grant.treeUri.authority == EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY) {
                /** Document id of this grant's folder. */
                val grantId: String = DocumentsContract.getTreeDocumentId(grant.treeUri)
                /** Volume and folder segments of this grant's folder. */
                val grantPath = treeDocumentPathOf(grantId)
                if (grantPath.documentVolume == openedPath.documentVolume
                    && isUnderFolder(openedPath.folderParts, grantPath.folderParts)
                    && seen.add(grantId)
                ) {
                    candidates.add(CandidateFolder(grant, grantId, grantPath.folderParts.size))
                }
            }
        }
        if (seen.add(openedId)) {
            candidates.add(CandidateFolder(TreeGrant(openedTreeUri, true), openedId, openedPath.folderParts.size))
        }
        candidates.sortBy { candidate -> candidate.depth }
    }
    /** Candidates that allow writing, which take precedence over read-only ancestors. */
    val writable: List<CandidateFolder> = candidates.filter { candidate -> candidate.grant.canWrite }
    /** Candidates checked for an existing cache: writable ones when any exist, else all of them. */
    val considered: List<CandidateFolder> = if (writable.isNotEmpty()) writable else candidates
    for (candidate in considered) {
        /** Existing hidden cache folder id under this candidate, or null. */
        val cache: String? = findCache(candidate.grant.treeUri, candidate.documentId)
        if (cache != null) {
            return ResolvedCacheBase(candidate.grant.treeUri, candidate.documentId, cache)
        }
    }
    return ResolvedCacheBase(openedTreeUri, openedId, null)
}

/**
 * One candidate folder with its tree grant, document id and folder depth.
 *
 * What:
 * `class CandidateFolder` keeps the values resolution sorts and checks without reparsing the URI.
 * Why:
 * sorting topmost first compares only the stored depth.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class CandidateFolder {
 *   constructor(readonly grant: TreeGrant, readonly documentId: string, readonly depth: number) {}
 * }
 * ```
 */
private class CandidateFolder(
    /** Grant whose tree URI addresses this folder. */
    val grant: TreeGrant,
    /** Document id of this candidate folder. */
    val documentId: String,
    /** Number of folder segments below the volume root. */
    val depth: Int,
)
