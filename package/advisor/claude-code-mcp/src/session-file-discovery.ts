/**
 Discovery of the Claude Code session root files that belong to the calling
 process in one project folder.

 The folder name is the project folder with each character that is not a letter
 or digit replaced by a hyphen, as `probe-seven-server-source.txt` measured.
 Candidates are the file the environment's id names and every file whose records
 carry that id as `session_id`, newest modification time first.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';
import { readdir, } from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  basename,
  join,
  resolve,
} from 'node:path';

import type { CallingConversationFoundIn, } from './calling-conversation-types.ts';
import { readFileMetadata, } from './session-file-records.ts';
import type { TranscriptRecordReader, } from './session-file-tail-types.ts';

//region Constants

/**
 Folder name under the home folder that holds every project's session files.
 */
const CLAUDE_FOLDER_NAME = '.claude';

/**
 Folder name under `.claude` that holds one folder per project.
 */
const PROJECTS_FOLDER_NAME = 'projects';

/**
 Extension of session transcript files.
 */
const TRANSCRIPT_EXTENSION = '.jsonl';

/**
 Folder name under a session folder that holds subagent transcripts.
 */
const SUBAGENTS_FOLDER_NAME = 'subagents';

/**
 Characters kept unchanged in a project folder's session folder name.

 Probe seven's server source replaced every character outside `A-Za-z0-9` with
 a hyphen; the same set is listed here so the transformation needs no regex.
 */
const PROJECT_FOLDER_NAME_KEPT_CHARACTERS = '0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz';

//endregion Constants

//region Types

/**
 Location of the project folder's session folder under the user's home folder.
 */
type ProjectSessionFolder = Readonly<{
  /**
   Absolute path of `.claude/projects` under the home folder.
   */
  readonly projectsRoot: string;
  /**
   Folder name the project folder maps to.
   */
  readonly projectFolderName: string;
  /**
   Absolute path of the project's session folder.
   */
  readonly sessionFolder: string;
}>;

/**
 One session root file that belongs to the calling process.
 */
type SessionRootCandidate = Readonly<{
  /**
   Absolute path of the root session JSONL file.
   */
  readonly rootPath: string;
  /**
   How the file was tied to the calling process.
   */
  readonly foundIn: CallingConversationFoundIn;
  /**
   Modification time in milliseconds used to pick the file written last.
   */
  readonly mtimeMs: number;
}>;

/**
 Result of listing the `.jsonl` files inside one folder.
 */
type JsonlFolderListing =
  | Readonly<{
    /**
     The folder exists and its `.jsonl` file paths are listed.
     */
    readonly kind: 'found';
    /**
     Absolute paths of the `.jsonl` files directly inside the folder.
     */
    readonly files: readonly string[];
  }>
    | Readonly<{
    /**
     The folder does not exist.
     */
      readonly kind: 'absent';
    }>
    | Readonly<{
    /**
     The folder could not be listed for a reason other than absence.
     */
      readonly kind: 'unreadable';
    /**
     Plain text of the caught listing failure.
     */
      readonly reason: string;
    }>;

/**
 Result of discovering candidate session root files in the project folder.
 */
type CandidateDiscovery =
  | Readonly<{
    /**
     At least one candidate root file exists, newest modification time first.
     */
    readonly kind: 'found';
    /**
     Candidate root files in selection order.
     */
    readonly candidates: readonly SessionRootCandidate[];
  }>
    | Readonly<{
    /**
     The project's session folder does not exist.
     */
      readonly kind: 'session-folder-absent';
    /**
     Session folder path that was looked for.
     */
      readonly sessionFolder: string;
    }>
    | Readonly<{
    /**
     The project's session folder could not be listed.
     */
      readonly kind: 'session-folder-unreadable';
    /**
     Session folder path that was looked for.
     */
      readonly sessionFolder: string;
    /**
     Plain text of the caught listing failure.
     */
      readonly reason: string;
    }>
    | Readonly<{
    /**
     The folder exists but holds no file named by the id or naming it.
     */
      readonly kind: 'no-session-file';
    /**
     Session folder path that was searched.
     */
      readonly sessionFolder: string;
    }>
    | Readonly<{
    /**
     A recent session file was too large to decide membership within the tail
     search bound.
     */
      readonly kind: 'session-file-search-bound-reached';
    /**
     Session folder path that was searched.
     */
      readonly sessionFolder: string;
    /**
     Absolute path of the file whose earlier records were not read.
     */
      readonly transcriptPath: string;
    /**
     Bytes read from that file's end before stopping at the bound.
     */
      readonly searchedBytes: number;
    }>;

//endregion Types

//region Folder naming

/**
 Maps one project folder to the folder name Claude Code uses under
 `.claude/projects`.

 Every character outside ASCII letters and digits becomes a hyphen, following
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/probe-seven-server-source.txt`.

 @param projectFolder - caller's project folder

 @returns folder name with non-alphanumeric characters replaced by hyphens

 @example
 ```ts
 claudeProjectFolderNameOf({ projectFolder: '/home/user/My Project' }); // '-home-user-My-Project'
 ```
 */
function claudeProjectFolderNameOf({ projectFolder, }: {
  readonly projectFolder: string;
},): string {
  /**
   Resolved absolute project folder whose characters are mapped.
   */
  const resolved = resolve(projectFolder,);
  /**
   Mapped folder name characters in order.
   */
  const characters: string[] = [];
  for (let index = 0; index < resolved.length; index += 1) {
    /**
     One UTF-16 code unit of the folder path, matching the probe's global regex.
     */
    const character = resolved.charAt(index,);
    characters.push(
      PROJECT_FOLDER_NAME_KEPT_CHARACTERS.includes(character,)
        ? character
        : '-',
    );
  }
  return characters.join('',);
}

/**
 Resolves the project folder's session folder under the home folder.

 @param homeFolder - home folder holding `.claude/projects`

 @param projectFolder - caller's project folder

 @returns projects root, mapped folder name and session folder path

 @example
 ```ts
 sessionFolderOfProject({ homeFolder: '/home/user', projectFolder: '/repo' });
 ```
 */
function sessionFolderOfProject({
  homeFolder,
  projectFolder,
}: {
  readonly homeFolder: string;
  readonly projectFolder: string;
},): ProjectSessionFolder {
  /**
   Root folder holding every project's session files.
   */
  const projectsRoot = join(
    homeFolder,
    CLAUDE_FOLDER_NAME,
    PROJECTS_FOLDER_NAME,
  );
  /**
   Folder name this project maps to.
   */
  const projectFolderName = claudeProjectFolderNameOf({ projectFolder, },);
  return {
    projectsRoot,
    projectFolderName,
    sessionFolder: join(
      projectsRoot,
      projectFolderName,
    ),
  };
}

/**
 Resolves the home folder when the caller did not inject one.

 @param homeFolder - injected home folder, if any

 @returns injected home folder or the runtime's home folder

 @example
 ```ts
 homeFolderOfOption({ homeFolder: '/home/user' }); // '/home/user'
 ```
 */
function homeFolderOfOption({ homeFolder, }: {
  readonly homeFolder?: string;
},): string {
  return homeFolder ?? homedir();
}

//endregion Folder naming

//region Listing

/**
 Lists the `.jsonl` files directly inside one folder in name order.

 @param folder - folder to list

 @param logger - logger receiving absence and listing failures

 @returns listing result with sorted absolute file paths

 @example
 ```ts
 await listJsonlFilesInFolder({ folder: '/projects/abc', logger });
 ```
 */
async function listJsonlFilesInFolder({
  folder,
  logger,
}: {
  readonly folder: string;
  readonly logger: Logger;
},): Promise<JsonlFolderListing> {
  try {
    /**
     Directory entries of the folder.
     */
    const entries = await readdir(
      folder,
      { withFileTypes: true, },
    );
    /**
     `.jsonl` file paths directly inside the folder.
     */
    const files: string[] = [];
    for (const entry of entries) {
      if (entry.isFile()
        && entry.name
          .endsWith(TRANSCRIPT_EXTENSION,)) {
        files.push(join(
          folder,
          entry.name,
        ),);
      }
    }
    files.sort(function ascendingNames(
      left,
      right,
    ) {
      return left.localeCompare(right,);
    },);
    return {
      kind: 'found',
      files,
    };
  }
  catch (error: unknown) {
    if (hasErrorCode({
      error,
      code: 'ENOENT',
    },)) {
      logger.debug(`session folder is absent: ${folder}`,);
      return { kind: 'absent', };
    }
    /**
     Caught listing failure rendered for the caller's plain message.
     */
    const reason = caughtValueText(error,);
    logger.error(`could not list session folder ${folder}: ${reason}`,);
    return {
      kind: 'unreadable',
      reason,
    };
  }
}

/**
 Folder that holds a root session file's subagent transcripts.

 @param rootPath - root session JSONL path

 @returns absolute subagents folder path

 @example
 ```ts
 subagentsFolderOfRoot({ rootPath: '/projects/abc/session.jsonl' }); // '/projects/abc/session/subagents'
 ```
 */
function subagentsFolderOfRoot({ rootPath, }: {
  readonly rootPath: string;
},): string {
  /**
   Session folder named after the root file without its extension.
   */
  const sessionFolder = rootPath.endsWith(TRANSCRIPT_EXTENSION,)
    ? rootPath.slice(
      0,
      -TRANSCRIPT_EXTENSION.length,
    )
    : rootPath;
  return join(
    sessionFolder,
    SUBAGENTS_FOLDER_NAME,
  );
}

/**
 Lists the subagent transcript files of one root session in name order.

 @param rootPath - root session JSONL path

 @param logger - logger receiving absence and listing failures

 @returns absolute subagent JSONL paths, empty when the folder is absent or unreadable

 @example
 ```ts
 await subagentFilesOfRoot({ rootPath: '/projects/abc/session.jsonl', logger });
 ```
 */
async function subagentFilesOfRoot({
  rootPath,
  logger,
}: {
  readonly rootPath: string;
  readonly logger: Logger;
},): Promise<readonly string[]> {
  /**
   Listing of the session's subagents folder.
   */
  const listing = await listJsonlFilesInFolder({
    folder: subagentsFolderOfRoot({ rootPath, },),
    logger,
  },);
  if (listing.kind === 'found') return listing.files;
  return [];
}

//endregion Listing

//region Candidate discovery

/**
 Sorts candidate root files with the one written last first.

 Modification time decides; equal times fall back to path order so selection is
 deterministic.

 @param candidates - candidates to sort

 @returns sorted copy

 @example
 ```ts
 newestCandidateFirst([older, newer]);
 ```
 */
function newestCandidateFirst({
  candidates,
}: {
  readonly candidates: readonly SessionRootCandidate[];
},): readonly SessionRootCandidate[] {
  return candidates.toSorted(function compare(
    left,
    right,
  ) {
    /**
     Difference between the two modification times.
     */
    const timeDifference = right.mtimeMs - left.mtimeMs;
    if (timeDifference !== 0) return timeDifference;
    return left
      .rootPath
      .localeCompare(right.rootPath,);
  },);
}

/**
 Discovers the session root files tied to the calling process in the project
 folder.

 The environment-named file is a candidate by its name; every other `.jsonl`
 file is read through the session-transcript record layer and is a candidate
 when a record carries the environment's id as `session_id`.

 @param sessionFolder - project's session folder

 @param sessionId - environment's session id

 @param reader - cached transcript record reader

 @param logger - logger receiving read diagnostics

 @returns candidates or the reason none were found

 @example
 ```ts
 await discoverSessionRootCandidates({ sessionFolder, sessionId, reader, logger });
 ```
 */
async function discoverSessionRootCandidates({
  sessionFolder,
  sessionId,
  reader,
  logger,
}: {
  readonly sessionFolder: string;
  readonly sessionId: string;
  readonly reader: TranscriptRecordReader;
  readonly logger: Logger;
},): Promise<CandidateDiscovery> {
  /**
   Listing of the project's session folder.
   */
  const listing = await listJsonlFilesInFolder({
    folder: sessionFolder,
    logger,
  },);
  if (listing.kind === 'absent') {
    return {
      kind: 'session-folder-absent',
      sessionFolder,
    };
  }
  if (listing.kind === 'unreadable') {
    return {
      kind: 'session-folder-unreadable',
      sessionFolder,
      reason: listing.reason,
    };
  }
  /**
   Environment-named file name.
   */
  const environmentFileName = `${sessionId}${TRANSCRIPT_EXTENSION}`;
  /**
   Session root candidates found so far.
   */
  const candidates: SessionRootCandidate[] = [];
  for (const rootPath of listing.files) {
    /**
     Current metadata of this file, or absence when it vanished.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- candidate files are read one by one so each cached read and candidate order stay deterministic. */
    const metadata = await readFileMetadata({
      transcriptPath: rootPath,
      logger,
    },);
    if (metadata.kind === 'absent') continue;
    /**
     Whether the file's own name names the environment's session id.
     */
    const namedByEnvironment = basename(rootPath,) === environmentFileName;
    if (namedByEnvironment) {
      candidates.push({
        rootPath,
        foundIn: 'environment-named-file',
        mtimeMs: metadata.mtimeMs,
      },);
      continue;
    }
    /**
     Bounded tail read of this file used to check its `session_id` fields;
     a stale file returns without being opened.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- one tail read per recent file, sequential so the cache fills in file order. */
    const membership = await reader.sessionIdMembership({
      transcriptPath: rootPath,
      metadata,
    },);
    if ((membership.kind === 'present') && membership.reachedSearchLimit) {
      return {
        kind: 'session-file-search-bound-reached',
        sessionFolder,
        transcriptPath: rootPath,
        searchedBytes: membership.searchedBytes,
      };
    }
    if ((membership.kind === 'present') && membership.names) {
      candidates.push({
        rootPath,
        foundIn: 'environment-naming-file',
        mtimeMs: metadata.mtimeMs,
      },);
    }
  }
  if (candidates.length === 0) {
    return {
      kind: 'no-session-file',
      sessionFolder,
    };
  }
  return {
    kind: 'found',
    candidates: newestCandidateFirst({ candidates, },),
  };
}

//endregion Candidate discovery

export type {
  CandidateDiscovery,
  JsonlFolderListing,
  ProjectSessionFolder,
  SessionRootCandidate,
};

export {
  claudeProjectFolderNameOf,
  discoverSessionRootCandidates,
  homeFolderOfOption,
  listJsonlFilesInFolder,
  newestCandidateFirst,
  sessionFolderOfProject,
  subagentFilesOfRoot,
  subagentsFolderOfRoot,
};
