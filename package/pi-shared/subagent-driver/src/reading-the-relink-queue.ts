/**
 Reads the queue records of a worktree's relink and the names of the records each state folder holds.

 `the-queue-state-of-a-worktrees-relink.ts` re-exports the queue constants and this module's readings at the path callers knew.

 @module
 */

import {
  readdir,
  readFile,
  realpath,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { isRecord, } from './read-pi-fields.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';

//region Constants

/**
 The folder under the common Git directory that holds the queue's state folders, which the wrapper's README names as
 `<git-common-dir>/monochromatic-git-policy-cli/work/{pending,claimed,done,failed}`
 (`package/git-policy/cli/README.md`, "What the hand-over costs you").
 */
export const QUEUE_WORK_DIRECTORY: string = 'monochromatic-git-policy-cli/work';

/**
 The kind of work a relink's record asks for, which every relink record's file name starts with because the name is built from the
 kind's name and the object's (`package/git-policy/cli/src/native/landing/work_item_kinds_and_their_names.rs`, `WorkKind::Relink`;
 `work_item_record.rs`, `WorkItem::id`).
 */
export const RELINK_KIND: string = 'relink';

/**
 The four state folders a record moves through, in the order the wrapper's success line names them
 (`package/git-policy/cli/src/native/landing/work_item_state_directories_and_claim_names.rs`, `PENDING`, `CLAIMED`, `DONE` and
 `FAILED`).
 */
export const QUEUE_STATES = [
  'pending',
  'claimed',
  'done',
  'failed',
] as const;

/**
 One of the four state folders, which is also the word a line prints for a record found in it.
 */
export type QueueState = (typeof QUEUE_STATES)[number];

/**
 The end of the second field of a path in a record: the field holding the path's own bytes, which a reader prefers to the text field
 beside it because text can lose a byte a path holds (`package/git-policy/cli/src/native/foundation/path_bytes_in_records.rs`,
 `HEX_SUFFIX`).
 */
export const PATH_BYTES_FIELD_SUFFIX: string = 'Hex';

/**
 The field of a record that names the kind of work it asks for.
 */
const KIND_FIELD = 'kind';

/**
 The field of a record that names the worktree it was handed over for.
 */
const REPOSITORY_FIELD = 'repository';

/**
 The field of a record that holds the moment its work was queued, which tells two records of one worktree apart in the order they
 were written.
 */
const CREATED_FIELD = 'created';

/**
 The codes the operating system gives a path that is not there, which is the answer of a state folder an older queue never made: it
 has the two folders a record moves through and may hold neither of the two it ends in.
 */
const MISSING_PATH_CODES: ReadonlySet<string> = new Set([
  'ENOENT',
  'ENOTDIR',
],);

//endregion Constants

/**
 One record of the queue this reader has yet to read: the state folder holding it, and its file.
 */
export type QueueEntry = {
  readonly state: QueueState;
  readonly file: string;
};

/**
 A relink record this reader read, as the two fields that answer for a worktree.
 */
type QueuedRelink = {
  readonly state: QueueState;
  readonly created: string;
};

/**
 What this reader made of one record's file.
 */
type ReadRecord =
  | {
    readonly answer: 'read';
    readonly record: Readonly<Record<string, unknown>>;
  }
    | {
      readonly answer: 'unreadable';
      readonly reason: string;
    };

/**
 The path one record names under a field, or that it names none this reader can read.
 */
type PathOfARecord =
  | {
    readonly answer: 'named';
    readonly path: string;
  }
    | {
      readonly answer: 'unnamed';
    };

/**
 What the names one state folder holds came to.
 */
type ListingOfAState =
  | {
    readonly answer: 'listed';
    readonly state: QueueState;
    readonly names: readonly string[];
  }
    | {
      readonly answer: 'failed';
      readonly reason: string;
    };

/**
 What the records of the queue made of this worktree.
 */
type WhatTheRecordsSay =
  | {
    readonly answer: 'newest';
    readonly record: QueuedRelink;
    readonly unreadable: readonly string[];
  }
    | {
      readonly answer: 'none';
      readonly unreadable: readonly string[];
    };

//region Reading the queue

/**
 The names one state folder holds.

 @param workFolder - the queue's work folder

 @param state - the state whose folder is listed

 @returns the names the folder holds, which is none for a folder that is not there, or the reason it could not be listed

 @example
 ```ts
 const listing = await listingOf({ workFolder, state: 'pending', });
 ```
 */
export async function listingOf({
  workFolder,
  state,
}: {
  readonly workFolder: string;
  readonly state: QueueState;
},): Promise<ListingOfAState> {
  /**
   The folder of this state.
   */
  const folder = join(
    workFolder,
    state,
  );
  try {
    return {
      answer: 'listed',
      state,
      names: await readdir(folder,),
    };
  }
  catch (error) {
    /**
     The code the operating system gave, which tells a folder the queue never made from one it refuses to list.
     */
    const code = errorCodeOf(error,);
    if (MISSING_PATH_CODES.has(code,)) {
      return {
        answer: 'listed',
        state,
        names: [],
      };
    }
    return {
      answer: 'failed',
      reason: `${folder} could not be listed (${code === '' ? String(error,) : code})`,
    };
  }
}

/**
 Reads the field of one record that holds a path, preferring the bytes the record wrote beside the text.

 @param record - the record's fields

 @param field - the name of the field holding the path as text

 @returns the path the record names, or that it names none this reader can read

 @example
 ```ts
 const worktree = pathInTheRecord({ record, field: 'repository', });
 ```
 */
function pathInTheRecord({
  record,
  field,
}: {
  readonly record: Readonly<Record<string, unknown>>;
  readonly field: string;
},): PathOfARecord {
  /**
   The same field holding the path's bytes, which a record of this release writes beside the text.
   */
  const bytes = record[`${field}${PATH_BYTES_FIELD_SUFFIX}`];
  if ((typeof bytes) === 'string') {
    /**
     The bytes as the operating system's own buffer, and the path they spell.
     */
    const buffer = Buffer.from(
      bytes,
      'hex',
    );
    return {
      answer: 'named',
      path: buffer.toString(),
    };
  }
  /**
   The field as text, which a record of an earlier release holds alone.
   */
  const text = record[field];
  return ((typeof text) === 'string')
    ? {
      answer: 'named',
      path: text,
    }
    : { answer: 'unnamed', };
}

/**
 Reads the fields of one record.

 @param file - the record's file

 @returns the fields it holds, or the reason this reader could not read it

 @example
 ```ts
 const read = await recordAt('/repo/.git/monochromatic-git-policy-cli/work/done/relink-00');
 ```
 */
async function recordAt(file: string,): Promise<ReadRecord> {
  try {
    /**
     What the record's text parsed to.
     */
    const parsed: unknown = JSON.parse(await readFile(
      file,
      'utf8',
    ),);
    return isRecord(parsed,)
      ? {
        answer: 'read',
        record: parsed,
      }
      : {
        answer: 'unreadable',
        reason: `${file} is not a JSON object`,
      };
  }
  catch (error) {
    return {
      answer: 'unreadable',
      reason: `${file} could not be read (${errorCodeOf(error,) || String(error,)})`,
    };
  }
}

/**
 The spellings of one worktree's path this reader compares a record's own against.

 Git records a worktree's destination as the real path of its folder with its last name, so a launcher that names the folder through a
 symbolic link holds the same worktree by another spelling: the path as given, and the path the file system resolves it to.

 @param worktree - the worktree's path as the launcher holds it

 @returns every spelling a record could name this worktree by

 @example
 ```ts
 const spellings = await spellingsOf('/repo/.claude/worktrees/pi-a');
 ```
 */
export async function spellingsOf(worktree: string,): Promise<ReadonlySet<string>> {
  /**
   The spellings found so far, which start with the path as the caller gave it.
   */
  const spellings = new Set([worktree,],);
  try {
    spellings.add(await realpath(worktree,),);
  }
  catch (error) {
    // A worktree whose own path cannot be resolved has the one spelling it was given, which is the spelling a record of an add at
    // that path holds. The reason is read and dropped, because no answer here may rest on it.
    errorCodeOf(error,);
  }
  return spellings;
}

/**
 Reads every relink record of the queue and answers the newest one naming this worktree.

 The newest record decides because a worktree removed and added again at the same path is two records, and the queue keeps both: the
 later one is the relink the worktree standing there now needs. The order is the record's own `created` field, which the wrapper
 writes as `Date.prototype.toISOString` text (`package/git-policy/cli/src/native/foundation/iso_time.rs`), so comparing the text of
 two of them compares the moments.

 A record this reader cannot read is counted rather than guessed at: a state is printed only from a record it read, and the line says
 how many records it could not read beside the one it could.

 @param entries - the relink records of every state, in the order the folders hold them

 @param spellings - every spelling of the worktree's path

 @returns the newest record naming this worktree beside the reasons records could not be read, or that none names it

 @example
 ```ts
 const said = await newestRelinkNaming({ entries, spellings });
 ```
 */
export async function newestRelinkNaming({
  entries,
  spellings,
}: {
  readonly entries: readonly QueueEntry[];
  readonly spellings: ReadonlySet<string>;
},): Promise<WhatTheRecordsSay> {
  /**
   The relink records naming this worktree, found so far.
   */
  const naming: QueuedRelink[] = [];
  /**
   The records this reader could not read, each with the reason it could not, in the order they were met.
   */
  const unreadable: string[] = [];
  for (const entry of entries) {
    /* oxlint-disable eslint/no-await-in-loop -- one record is read after the one before it, so this reader holds one open file at a
       time rather than the thousands a queue of this repository holds. See doc/lint/sequential-awaits.md. */
    /**
     What this reader made of the record's file.
     */
    const read = await recordAt(entry.file,);
    /* oxlint-enable eslint/no-await-in-loop */
    if (read.answer === 'unreadable') {
      unreadable.push(read.reason,);
      continue;
    }
    /**
     Whether this record asks for a relink, which every record of the four state folders does not: the queue carries pushes,
     removals and the rest beside them, and only a relink says anything about a worktree's `node_modules`.
     */
    const isARelink = read.record[KIND_FIELD] === RELINK_KIND;
    /**
     The moment the record was queued.
     */
    const created = read.record[CREATED_FIELD];
    /**
     The worktree the record was handed over for.
     */
    const worktree = pathInTheRecord({
      record: read.record,
      field: REPOSITORY_FIELD,
    },);
    /**
     Whether this record says which worktree it is about and when it was queued.
     */
    const isReadable = isARelink
      && ((typeof created) === 'string')
      && (worktree.answer === 'named');
    if (!isReadable) {
      unreadable.push(`${entry.file} names no ${CREATED_FIELD} or no ${REPOSITORY_FIELD} of a relink`,);
      continue;
    }
    if (spellings.has(worktree.path,)) {
      naming.push({
        state: entry.state,
        created,
      },);
    }
  }
  if (naming.length === 0) {
    return {
      answer: 'none',
      unreadable,
    };
  }
  return {
    answer: 'newest',
    record: naming.reduce(function fresher(
      left,
      right,
    ) {
      return (right.created > left.created) ? right : left;
    },),
    unreadable,
  };
}
