/**
 Naming and describing the conversation the finder read: the main one, or a
 subagent named by the description its sibling `.meta.json` file records.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';
import {
  hasErrorCode,
  isRecord,
} from '@monochromatic-dev/type-guard-core/ts';
import { readFile, } from 'node:fs/promises';
import {
  basename,
  dirname,
} from 'node:path';

import type { FoundCallingConversation, } from './calling-conversation-types.ts';

//region Constants

/**
 Folder name under a session folder that holds its subagent transcripts.
 */
const SUBAGENTS_FOLDER_NAME = 'subagents';

/**
 Extension of a transcript JSONL file.
 */
const TRANSCRIPT_EXTENSION = '.jsonl';

/**
 Extension of the metadata file written beside a subagent transcript.
 */
const SUBAGENT_META_EXTENSION = '.meta.json';

//endregion Constants

//region Types

/**
 Description read for one subagent transcript.
 */
type SubagentDescription =
  | Readonly<{
    /**
     The metadata file recorded a non-blank description.
     */
    readonly kind: 'described';
    /**
     One-line description from the metadata file.
     */
    readonly description: string;
  }>
    | Readonly<{
    /**
     No metadata file or no usable description was found.
     */
      readonly kind: 'no-description';
    }>;

//endregion Types

//region Helpers

/**
 Reports whether a transcript path sits directly inside a `subagents` folder.

 @param transcriptPath - session or subagent transcript path

 @returns whether the file is a subagent transcript

 @example
 ```ts
 isSubagentTranscriptPath({ transcriptPath: '/projects/p/abc/subagents/agent-a.jsonl' }); // true
 ```
 */
function isSubagentTranscriptPath({ transcriptPath, }: {
  readonly transcriptPath: string;
},): boolean {
  return basename(dirname(transcriptPath,),) === SUBAGENTS_FOLDER_NAME;
}

/**
 Path of the metadata file written beside one subagent transcript.

 @param transcriptPath - subagent transcript path

 @returns sibling path ending `.meta.json`

 @example
 ```ts
 subagentMetaPathOf({ transcriptPath: '/p/subagents/agent-a.jsonl' });
 ```
 */
function subagentMetaPathOf({ transcriptPath, }: {
  readonly transcriptPath: string;
},): string {
  /**
   Path without the transcript extension when it carries one.
   */
  const base = transcriptPath.endsWith(TRANSCRIPT_EXTENSION,)
    ? transcriptPath.slice(
      0,
      -TRANSCRIPT_EXTENSION.length,
    )
    : transcriptPath;
  return `${base}${SUBAGENT_META_EXTENSION}`;
}

/**
 Collapses whitespace in a description so it stays on one line of the answer.

 @param text - description text from the subagent metadata file

 @returns trimmed description with each whitespace run replaced by one space

 @example
 ```ts
 oneLineDescription('  fix\nbuild  '); // 'fix build'
 ```
 */
function oneLineDescription(text: string,): string {
  /**
   Trimmed description text.
   */
  const trimmed = text.trim();
  /* oxlint-disable no-restricted-syntax/no-regex -- one bounded whitespace split on a short description is clearer than a manual scanner. */
  /**
   Words of the description, split on whitespace.
   */
  const words = trimmed.split(/\s+/u,);
  /* oxlint-enable no-restricted-syntax/no-regex */
  return words.join(' ',);
}

//endregion Helpers

//region Public API

/**
 Reads the description a subagent transcript's metadata file records.

 @param transcriptPath - subagent transcript path

 @param logger - logger receiving absence, unreadable or description-less metadata

 @returns a described result with the one-line description, or no-description when the metadata file is absent or carries none

 @example
 ```ts
 await readSubagentDescription({ transcriptPath: '/p/subagents/agent-a.jsonl', logger });
 ```
 */
async function readSubagentDescription({
  transcriptPath,
  logger,
}: {
  readonly transcriptPath: string;
  readonly logger: Logger;
},): Promise<SubagentDescription> {
  /**
   Logger tagged for the metadata read.
   */
  const log = tagged({
    l: logger,
    tag: readSubagentDescription.name,
  },);
  /**
   Path of the metadata file beside the transcript.
   */
  const metaPath = subagentMetaPathOf({ transcriptPath, },);
  try {
    /**
     Raw metadata text.
     */
    const text = await readFile(
      metaPath,
      'utf8',
    );
    /**
     Parsed metadata value.
     */
    const parsed: unknown = JSON.parse(text,);
    if (!isRecord(parsed,)) {
      log.debug(`subagent metadata file ${metaPath} is not a JSON object`,);
      return { kind: 'no-description', };
    }
    /**
     Raw description field.
     */
    const { description, } = parsed;
    if ((typeof description) !== 'string') {
      log.debug(`subagent metadata file ${metaPath} carries no string description`,);
      return { kind: 'no-description', };
    }
    /**
     Description reduced to one line.
     */
    const oneLine = oneLineDescription(description,);
    if (oneLine.length === 0) {
      log.debug(`subagent metadata file ${metaPath} carries a blank description`,);
      return { kind: 'no-description', };
    }
    return {
      kind: 'described',
      description: oneLine,
    };
  }
  catch (error: unknown) {
    if (hasErrorCode({
      error,
      code: 'ENOENT',
    },)) {
      log.debug(`subagent metadata file ${metaPath} is absent`,);
      return { kind: 'no-description', };
    }
    log.debug(`subagent metadata file ${metaPath} could not be read: ${caughtValueText(error,)}`,);
    return { kind: 'no-description', };
  }
}

/**
 Names the conversation the finder read for the answer's status line.

 @param found - located conversation

 @returns `the main conversation`, a subagent named by its description, or the subagent path when no description was recorded

 @example
 ```ts
 callingConversationLabel({ found });
 ```
 */
function callingConversationLabel({ found, }: {
  readonly found: FoundCallingConversation;
},): string {
  if (found.conversationKind === 'main-conversation') return 'the main conversation';
  if (found.conversationDescription === undefined) {
    return `the subagent at ${found.transcriptPath} (its metadata file records no description)`;
  }
  return `the subagent "${found.conversationDescription}"`;
}

//endregion Public API

export type { SubagentDescription, };
export {
  callingConversationLabel,
  isSubagentTranscriptPath,
  oneLineDescription,
  readSubagentDescription,
  subagentMetaPathOf,
};
