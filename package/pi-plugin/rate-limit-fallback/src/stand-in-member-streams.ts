/**
 Streams the command-line check's stand-in writer members answer with, built without a transport.
 @module
 */

import {
  createAssistantMessageEventStream,
  type AssistantMessage,
  type AssistantMessageEventStream,
} from '@earendil-works/pi-ai';

//region The one message every stream carries

/**
 Prose the member writes before its backend fails.

 Made up: no run kept the frames that carried a mid-stream failure, only what had reached Pi, so no
 claim about a member's prose rests on it. Boundary: output exposed before the failure, which is what
 decides that a request ends at that member instead of moving on.
 */
export const PARTIAL_ANSWER = 'The failing test names the record, so I will read it first';

/**
 Empty usage, since a stand-in member bills nothing.
 */
const NO_USAGE = {
  input: 0,
  output: 0,
  cacheRead: 0,
  cacheWrite: 0,
  totalTokens: 0,
  cost: {
    input: 0,
    output: 0,
    cacheRead: 0,
    cacheWrite: 0,
    total: 0,
  },
} as const;

/**
 Model fields a stand-in message reports, project-owned so a catalog record is assignable.
 */
export type MemberIdentity = {
  readonly provider: string;
  readonly id: string;
  readonly api: string
};

/**
 Transcript size source: the member counts characters and reads nothing else.
 */
export type TranscriptView = { readonly messages: unknown; };

/**
 Build the assistant message a stand-in member reports.

 @param model - member its own stream names

 @param text - answer text, or empty for a refusal

 @param errorMessage - refusal text when the member refuses

 @returns terminal assistant message

 @example
 ```ts
 messageOf({ model, text: 'ok' });
 ```
 */
function messageOf({
  model,
  text,
  errorMessage,
}: {
  readonly model: MemberIdentity;
  readonly text: string;
  readonly errorMessage?: string;
},): AssistantMessage {
  return {
    role: 'assistant',
    provider: model.provider,
    model: model.id,
    api: model.api,
    content: text === '' ? [] : [
      {
        type: 'text',
        text,
      },
    ],
    usage: NO_USAGE,
    stopReason: errorMessage === undefined ? 'stop' : 'error',
    ...(errorMessage === undefined ? {} : { errorMessage, }),
    timestamp: Date.now(),
  };
}

/**
 Report one refusal as the stream event Pi's error path reads.

 @param model - member that refused

 @param errorMessage - refusal text

 @returns stream whose only content is the refusal

 @example
 ```ts
 refusalStream({ model, errorMessage: UNREACHABLE_REFUSAL });
 ```
 */
export function refusalStream({
  model,
  errorMessage,
}: {
  readonly model: MemberIdentity;
  readonly errorMessage: string;
},): AssistantMessageEventStream {
  /**
   Stream the pool reads, with no output before the refusal.
   */
  const stream = createAssistantMessageEventStream();
  /**
   Member-attributed refusal.
   */
  const message = messageOf({
    model,
    text: '',
    errorMessage,
  },);
  stream.push({
    type: 'start',
    partial: message,
  },);
  stream.push({
    type: 'error',
    reason: 'error',
    error: message,
  },);
  stream.end(message,);
  return stream;
}

/**
 Report one answer as the stream events Pi's done path reads.

 @param model - member that answered

 @param text - answer text

 @returns stream that completes normally

 @example
 ```ts
 answerStream({ model, text: 'Stand-in answer.' });
 ```
 */
export function answerStream({
  model,
  text,
}: {
  readonly model: MemberIdentity;
  readonly text: string;
},): AssistantMessageEventStream {
  /**
   Stream the pool reads to its terminal event.
   */
  const stream = createAssistantMessageEventStream();
  /**
   Partial message the answer is built into.
   */
  const message = messageOf({
    model,
    text,
  },);
  stream.push({
    type: 'start',
    partial: message,
  },);
  stream.push({
    type: 'text_start',
    contentIndex: 0,
    partial: message,
  },);
  stream.push({
    type: 'text_delta',
    contentIndex: 0,
    delta: text,
    partial: message,
  },);
  stream.push({
    type: 'text_end',
    contentIndex: 0,
    content: text,
    partial: message,
  },);
  stream.push({
    type: 'done',
    reason: 'stop',
    message,
  },);
  stream.end(message,);
  return stream;
}

/**
 Report output and then a failure as two kinds of event Pi's stream reader takes.

 @param model - member that failed

 @param errorMessage - failure text the member reported

 @returns stream that exposes prose and then fails

 @example
 ```ts
 failingAfterOutputStream({ model, errorMessage: BACKEND_FAILURE_QUOTED });
 ```
 */
export function failingAfterOutputStream({
  model,
  errorMessage,
}: {
  readonly model: MemberIdentity;
  readonly errorMessage: string;
},): AssistantMessageEventStream {
  /**
   Stream the pool reads to its terminal event.
   */
  const stream = createAssistantMessageEventStream();
  /**
   Part of an answer the member had written when it failed.
   */
  const message: AssistantMessage = {
    ...messageOf({
      model,
      text: PARTIAL_ANSWER,
    },),
    stopReason: 'error',
    errorMessage,
  };
  stream.push({
    type: 'start',
    partial: message,
  },);
  stream.push({
    type: 'text_start',
    contentIndex: 0,
    partial: message,
  },);
  stream.push({
    type: 'text_delta',
    contentIndex: 0,
    delta: PARTIAL_ANSWER,
    partial: message,
  },);
  stream.push({
    type: 'text_end',
    contentIndex: 0,
    content: PARTIAL_ANSWER,
    partial: message,
  },);
  stream.push({
    type: 'error',
    reason: 'error',
    error: message,
  },);
  stream.end(message,);
  return stream;
}

/**
 Size of everything a member would receive, counted in characters.

 @param context - transcript the pool forwards

 @returns characters of the serialized messages

 @example
 ```ts
 requestChars({ messages: [] });
 ```
 */
export function requestChars({ context }: { readonly context: TranscriptView; },): number {
  return JSON.stringify(context.messages,)
    .length;
}

//endregion The one message every stream carries
