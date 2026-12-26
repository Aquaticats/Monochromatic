/**
 Detection of host evidence that the current turn waits on a live peer session.

 A judge can read a final message as `waits_on_background_work` when the wait is on another
 Claude Code session rather than this session's own task list. The Stop event carries only
 this session's `background_tasks`, so without another signal the hook blocked with a claim
 that nothing would resume the turn. The peer's report arrived four minutes later as a new
 turn. On 2026-12-15 the owner chose proof in the transcript: a current-turn `ListAgents`
 result that lists a busy peer session, or a message received from a peer, releases the wait.

 On 2026-12-26 the owner narrowed it: the reply must also speak of that session. A turn had received a peer's
 message about something else, its reply waited on a run that had never started, and the hook released it.

 Only host-written records count. An assistant message that quotes a listing or a
 `<cross-session-message>` tag is not evidence.

 The supported listing shape is the Code Mode result captured from Claude Code 2.1.347:
 a virtual assistant `ListAgents` call answered by a virtual user record whose
 `toolUseResult.sections` holds a `sessions` section with rows. A direct `ListAgents` call
 outside Code Mode was not captured and is not read; the README states this limit.

 @module
 */

import type {
  TranscriptContentBlock,
  TranscriptRecord,
} from '@monochromatic-dev/claude-code-plugin-hook-type/ts';

import {
  isHumanTurnRecord,
  mentionsTurnBoundary,
  parseRecord,
  UNPARSABLE,
} from './continuation-depth.ts';

//region Record shapes

/**
 Tool name of the peer-session listing call.
 */
const LIST_AGENTS_TOOL_NAME = 'ListAgents' as const;

/**
 Section kind that lists peer sessions in a `ListAgents` result.
 */
const SESSIONS_SECTION_KIND = 'sessions' as const;

/**
 Row status that proves a listed peer session is live.
 */
const BUSY_SESSION_STATUS = 'busy' as const;

/**
 Record kind Claude Code uses for changes to its pending-input queue.
 */
const QUEUE_OPERATION_TYPE = 'queue-operation' as const;

/**
 Queue action that adds a received peer message.
 */
const ENQUEUE_OPERATION = 'enqueue' as const;

/**
 Opening text of a message Claude Code received from another session.
 */
const CROSS_SESSION_MESSAGE_OPEN = '<cross-session-message' as const;

/**
 Closing tag of a message Claude Code received from another session.
 */
const CROSS_SESSION_MESSAGE_CLOSE = '</cross-session-message>' as const;

//endregion Record shapes

//region Record readers

/**
 Reports whether a value is a non-array object whose fields can be narrowed.

 @param value - parsed JSON field

 @returns whether the value is an object record

 @example
 ```ts
 isObjectRecord({ status: 'busy' }); // true
 ```
 */
function isObjectRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Reports whether a `ListAgents` result holds a busy row in its `sessions` section.

 @param record - parsed transcription record

 @returns whether the result lists at least one busy peer session

 @example
 ```ts
 listsBusyPeerSession({ type: 'user', toolUseResult: { sections: [{ kind: 'sessions', rows: [{ status: 'busy' }] }] } }); // true
 ```
 */
function listsBusyPeerSession(record: TranscriptRecord,): boolean {
  /**
   Structured sections of the listing result, left unknown until checked.
   */
  const sections: unknown = record.toolUseResult
    ?.sections;
  if (!Array.isArray(sections,))
    return false;
  return sections.some(function sectionHasBusyPeer(section,) {
    if ((!isObjectRecord(section,)) || (section.kind !== SESSIONS_SECTION_KIND))
      return false;
    /**
     Rows of the sessions section, left unknown until checked.
     */
    const rows: unknown = section.rows;
    if (!Array.isArray(rows,))
      return false;
    return rows.some(function rowIsBusy(row,) {
      return isObjectRecord(row,) && (row.status === BUSY_SESSION_STATUS);
    },);
  },);
}

/**
 `tool_use` identifiers of `ListAgents` calls in one virtual assistant record.

 @param record - parsed transcript record

 @returns identifiers of the listing calls the record carries

 @example
 ```ts
 listAgentsCallIds({ type: 'assistant', isVirtual: true, message: { content: [{ type: 'tool_use', name: 'ListAgents', id: 'repl_1' }] } }); // ['repl_1']
 ```
 */
function listAgentsCallIds(record: TranscriptRecord,): readonly string[] {
  if ((record.type !== 'assistant') || (record.isVirtual !== true))
    return [];
  /**
   Content blocks of the assistant message.
   */
  const content = record.message
    ?.content;
  if ((content === undefined) || ((typeof content) === 'string'))
    return [];
  return (content as readonly TranscriptContentBlock[]).flatMap(function call(block,): readonly string[] {
    if ((block.type !== 'tool_use')
      || (block.name !== LIST_AGENTS_TOOL_NAME)
      || ((typeof block.id) !== 'string'))
      return [];
    return [block.id as string,];
  },);
}

/**
 Reports whether one record is the virtual result answering a `ListAgents` call and lists a busy peer.

 @param record - parsed transcript record

 @param callIds - `ListAgents` call identifiers in the current turn

 @returns whether this result proves a live peer session

 @example
 ```ts
 isBusyListAgentsResult({ record, callIds: new Set(['repl_1']) }); // true
 ```
 */
function isBusyListAgentsResult(
  {
    record,
    callIds,
  }: {
    readonly record: TranscriptRecord;
    readonly callIds: ReadonlySet<string>;
  },
): boolean {
  if ((record.type !== 'user') || (record.isVirtual !== true))
    return false;
  /**
   Content blocks of the user record.
   */
  const content = record.message
    ?.content;
  if ((content === undefined) || ((typeof content) === 'string'))
    return false;
  /**
   Whether a successful tool result in this record answers a `ListAgents` call from this turn.
   */
  const answersListing = (content as readonly TranscriptContentBlock[]).some(function answers(block,) {
    return (block.type === 'tool_result')
      && (block.is_error !== true)
      && ((typeof block.tool_use_id) === 'string')
      && callIds.has(block.tool_use_id as string);
  },);
  return answersListing && listsBusyPeerSession(record,);
}

/**
 Reports whether queued text is a whole cross-session message from another session.

 @param content - queued text

 @returns whether the text opens and closes as a cross-session message

 @example
 ```ts
 isCrossSessionMessage('<cross-session-message from="a">\nhi\n</cross-session-message>'); // true
 ```
 */
function isCrossSessionMessage(content: string,): boolean {
  if (!content.startsWith(CROSS_SESSION_MESSAGE_OPEN,))
    return false;
  /**
   Character immediately after the tag name, checking the name is whole.
   */
  const afterName = content.charAt(CROSS_SESSION_MESSAGE_OPEN.length,);
  if ((afterName !== ' ') && (afterName !== '>'))
    return false;
  if (!content.includes('>',))
    return false;
  return content.trimEnd()
    .endsWith(CROSS_SESSION_MESSAGE_CLOSE,);
}

/**
 Reports whether one record is a queued message received from a peer session.

 @param record - parsed transcript record

 @returns whether the record carries a peer message

 @example
 ```ts
 isPeerMessage({ type: 'queue-operation', operation: 'enqueue', content: '<cross-session-message from="a">\nhi\n</cross-session-message>' }); // true
 ```
 */
function isPeerMessage(record: TranscriptRecord,): boolean {
  if ((record.type !== QUEUE_OPERATION_TYPE)
    || (record.operation !== ENQUEUE_OPERATION)
    || ((typeof record.content) !== 'string'))
    return false;
  return isCrossSessionMessage(record.content as string,);
}

/**
 Cheap pre-filter for lines that could carry a listing, a peer message, or a turn boundary.

 @param line - raw transcript line

 @returns whether parsing the line might change the answer

 @example
 ```ts
 mentionsPeerSessionEvidence('{"type":"queue-operation","content":"<cross-session-message from=\\"a\\">"}'); // true
 ```
 */
function mentionsPeerSessionEvidence(line: string,): boolean {
  return line.includes(LIST_AGENTS_TOOL_NAME,)
    || line.includes('"sections"',)
    || line.includes(CROSS_SESSION_MESSAGE_OPEN,);
}

//endregion Record readers

//region Names

/**
 Opening text of the attribute that carries the sending session's name.
 */
const FROM_NAME_OPEN = ' from-name="' as const;

/**
 The word that readers and the owner use for another Claude Code window, in both numbers.
 */
const SESSION_WORDS: ReadonlySet<string> = new Set([
  'session',
  'sessions',
],);

/**
 Words in front of it that mean the session which writes the reply, never the one it waits on.
 */
const OWN_WORDS: ReadonlySet<string> = new Set([
  'this',
  'my',
  'our',
  'own',
  'current',
],);

/**
 Words of a text in lower case, without punctuation and spaces.

 @param prose - text to take apart in one pass

 @returns generator of one word after the other

 @example
 ```ts
 [...wordsOf('My session.')]; // ['my', 'session']
 ```
 */
function* wordsOf(prose: string,): Generator<string> {
  for (const {
    isWordLike,
    segment,
  } of new Intl.Segmenter(
    'en',
    { granularity: 'word', },
  ).segment(prose,)) {
    if (isWordLike === true)
      yield segment.toLowerCase();
  }
}

/**
 Reports whether a text uses the word for a session other than the writer's own.

 @param prose - text whose words are read

 @returns whether at least one use means another session

 @example
 ```ts
 speaksOfAnotherSession('In this session I wait for the docs session.'); // true
 ```
 */
function speaksOfAnotherSession(prose: string,): boolean {
  /**
   All words, so each can be read with the one before it.
   */
  const words = [...wordsOf(prose,),];
  return words.some(function meansAnother(
    word,
    index,
  ) {
    return SESSION_WORDS.has(word,) && (!OWN_WORDS.has(words[index - 1] ?? '',));
  },);
}

/**
 Names of the busy peer sessions in a `ListAgents` result.

 @param record - parsed transcript record

 @returns name of each busy row that has one

 @example
 ```ts
 busyPeerNames({ type: 'user', toolUseResult: { sections: [{ kind: 'sessions', rows: [{ name: 'Docs', status: 'busy' }] }] } }); // ['Docs']
 ```
 */
function busyPeerNames(record: TranscriptRecord,): readonly string[] {
  /**
   Structured sections of the listing result, left unknown until checked.
   */
  const sections: unknown = record.toolUseResult
    ?.sections;
  if (!Array.isArray(sections,))
    return [];
  return sections.flatMap(function namesOf(section,): readonly string[] {
    if ((!isObjectRecord(section,)) || (section.kind !== SESSIONS_SECTION_KIND)
      || (!Array.isArray(section.rows,)))
      return [];
    return section.rows
      .flatMap(function nameOf(row,): readonly string[] {
        return (isObjectRecord(row,) && (row.status === BUSY_SESSION_STATUS)
          && ((typeof row.name) === 'string'))
          ? [row.name as string,]
          : [];
      },);
  },);
}

/**
 Name of the session that sent a queued message.

 @param content - whole cross-session message

 @returns the name, or nothing when the opening tag carries none

 @example
 ```ts
 senderName('<cross-session-message from="a" from-name="Docs">\nhi\n</cross-session-message>'); // ['Docs']
 ```
 */
function senderName(content: string,): readonly string[] {
  /**
   Opening tag alone, so text inside the message cannot supply a name.
   */
  const openingTag = content.slice(
    0,
    content.indexOf('>',),
  );
  /**
   Position of the attribute's value.
   */
  const start = openingTag.indexOf(FROM_NAME_OPEN,);
  if (start === (-1))
    return [];
  /**
   Text from the value to the end of the tag.
   */
  const rest = openingTag.slice(start + FROM_NAME_OPEN.length,);
  return [rest.slice(
    0,
    rest.indexOf('"',),
  ),];
}

/**
 Reports whether a reply speaks of another session, by a peer's name or by the word itself.

 @param prose - final message without code and quotations

 @param message - final message as it was written, because a name often stands in code marks

 @param peerNames - names of the live peers of this turn

 @returns whether a wait in this reply can be a wait on a peer

 @example
 ```ts
 speaksOfPeerSession({ prose: 'The docs session is still writing.', message: '', peerNames: [] }); // true
 ```
 */
function speaksOfPeerSession(
  {
    prose,
    message,
    peerNames,
  }: {
    readonly prose: string;
    readonly message: string;
    readonly peerNames: readonly string[];
  },
): boolean {
  return speaksOfAnotherSession(prose,)
    || peerNames.some(function isNamed(name,) {
      return (name !== '') && message.includes(name,);
    },);
}

//endregion Names

//region Detection

/**
 Live peer sessions of the current turn.
 */
type LivePeers = {
  /**
   Whether the host recorded either kind of evidence.
   */
  readonly live: boolean;
  /**
   Names that evidence carries, empty when it names nobody.
   */
  readonly names: readonly string[];
};

/**
 State before any evidence.
 */
const NOBODY: LivePeers = {
  live: false,
  names: [],
};

/**
 Reads the host evidence of live peer sessions in the current turn.

 Walks the transcript oldest first and resets on each human turn, so only records since the
 last human turn count. A `ListAgents` result counts only when it answers a listing call from
 the same turn and lists a busy peer session in its `sessions` section. A queued
 cross-session message counts from its host-written queue record.

 @param transcriptLines - transcript lines, oldest first

 @returns whether the current turn holds either kind of host evidence, and the names in it

 @example
 ```ts
 readLivePeers([humanTurn, listAgentsCall, busyListAgentsResult]); // { live: true, names: ['Docs'] }
 ```
 */
function readLivePeers(transcriptLines: readonly string[],): LivePeers {
  /**
   `ListAgents` call identifiers seen since the last human turn.
   */
  let callIds = new Set<string>();
  /**
   Evidence of either kind since the last human turn.
   */
  let peers: LivePeers = NOBODY;
  for (const line of transcriptLines) {
    if ((line === '')
      || ((!mentionsTurnBoundary(line,)) && (!mentionsPeerSessionEvidence(line,))))
      continue;
    /**
     Parsed record, or the sentinel for a truncated line.
     */
    const record = parseRecord(line,);
    if (record === UNPARSABLE)
      continue;
    if (isHumanTurnRecord(record,)) {
      callIds = new Set();
      peers = NOBODY;
      continue;
    }
    /**
     Queued text, present on a peer's message and on other queue records.
     */
    const { content, } = record;
    if (isPeerMessage(record,) && ((typeof content) === 'string')) {
      peers = {
        live: true,
        names: [
          ...peers.names,
          ...senderName(content,),
        ],
      };
      continue;
    }
    for (const id of listAgentsCallIds(record,)) {
      callIds.add(id,);
    }
    if (isBusyListAgentsResult({
      record,
      callIds,
    },)) {
      peers = {
        live: true,
        names: [
          ...peers.names,
          ...busyPeerNames(record,),
        ],
      };
    }
  }
  return peers;
}

/**
 Reports whether the current turn holds host evidence of a live peer session.

 @param transcriptLines - transcript lines, oldest first

 @returns whether the current turn holds either kind of host evidence

 @example
 ```ts
 hasLivePeerSessionEvidence([humanTurn, listAgentsCall, busyListAgentsResult]); // true
 ```
 */
function hasLivePeerSessionEvidence(transcriptLines: readonly string[],): boolean {
  return readLivePeers(transcriptLines,)
    .live;
}

//endregion Detection

export {
  hasLivePeerSessionEvidence,
  type LivePeers,
  readLivePeers,
  speaksOfPeerSession,
};
