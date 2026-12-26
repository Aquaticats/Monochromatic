/**
 Builds the public result of the calling-conversation finder from one located
 call record, naming whether the transcript is the main conversation or a
 subagent and reading a subagent's description from its sibling metadata file.

 @module
 */

import type { AssistantRecord, } from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import type { FoundCallingConversation, } from './calling-conversation-types.ts';
import type { LocatedCallRecord, } from './finding-call-record.ts';
import {
  isSubagentTranscriptPath,
  readSubagentDescription,
  type SubagentDescription,
} from './subagent-conversation.ts';

//region Helpers

/**
 Builds the optional `endRecordUuid` field from an end record's own uuid.

 @param endRecord - end record the conversation stops at

 @returns an object holding `endRecordUuid` when the record carries a non-empty string uuid, else an empty object

 @example
 ```ts
 endRecordUuidField({ endRecord: { type: 'assistant', uuid: 'a1' } }); // { endRecordUuid: 'a1' }
 ```
 */
function endRecordUuidField({
  endRecord,
}: {
  readonly endRecord: AssistantRecord;
},): Readonly<{ readonly endRecordUuid?: string; }> {
  /**
   Raw uuid field of the end record.
   */
  const { uuid, } = endRecord;
  if (((typeof uuid) === 'string') && (uuid.length > 0)) return { endRecordUuid: uuid, };
  return {};
}

//endregion Helpers

//region Public API

/**
 Builds the public result from one located call record.

 @param location - located transcript path, end record and how they were found

 @param logger - logger receiving metadata read diagnostics

 @returns public finder result naming the conversation kind and description

 @example
 ```ts
 await foundCallingConversationResult({ location, logger });
 ```
 */
async function foundCallingConversationResult({
  location,
  logger,
}: {
  readonly location: LocatedCallRecord;
  readonly logger: Logger;
},): Promise<FoundCallingConversation> {
  /**
   Whether the located transcript is a subagent file.
   */
  const subagent = isSubagentTranscriptPath({ transcriptPath: location.transcriptPath, },);
  /**
   Description read from the metadata file beside a subagent transcript.
   */
  const description: SubagentDescription = subagent
    ? await readSubagentDescription({
      transcriptPath: location.transcriptPath,
      logger,
    },)
    : { kind: 'no-description', };
  return {
    transcriptPath: location.transcriptPath,
    endRecord: location.endRecord,
    ...endRecordUuidField({ endRecord: location.endRecord, },),
    foundBy: location.foundBy,
    foundIn: location.foundIn,
    conversationKind: subagent ? 'subagent-conversation' : 'main-conversation',
    ...(description.kind === 'described' ? { conversationDescription: description.description, } : {}),
  };
}

//endregion Public API

export { foundCallingConversationResult, };
