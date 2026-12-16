/**
 A member's stream that fails after it had begun answering, built through the installed adapter.
 @module
 */

import type {
  Api,
  AssistantMessageEventStream,
  Model,
  SimpleStreamOptions,
  TranscriptContext,
} from '@earendil-works/pi-ai';
import { streamSimple as streamCompletions, } from '@earendil-works/pi-ai/api/openai-completions';
import { MEMBER_KEY, } from './stand-in-pi-fixture.ts';

/**
 What five rounds of 2026-11-30 recorded, quoted, in 46 characters.

 Capture: `doc/captures.md` under "A member's completion failure, quoted form". Each of the five runs
 reports it in `summary.json`'s `modelError` and on the assistant record that failed, every one from
 `synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`, and no other error text appears with it.

 The two quotation marks are the `openai` SDK's own: `APIError.makeMessage` runs
 `JSON.stringify(error)` when the body's `error` is a bare JSON string rather than an object, and the
 response carried no status for it to print in front (`openai` 7.59.0 `core/error.mjs`, `makeMessage`;
 the streamed frame is thrown by `core/streaming.mjs`, the `data.error` branch). Pi's
 `normalizeProviderError` finds no object to unwrap and keeps that message
 (`@earendil-works/pi-ai` dist/utils/error-body.js), so the text reaches the pool with no status and no
 wording of Pi's own.
 */
export const COMPLETION_FAILURE_TEXT = '"Completion request failed. Please try again."';

/**
 The recorded answer without the two quotation marks the SDK printed around it.

 The stream carries the sentence itself; the marks come from `APIError.makeMessage` stringifying a body
 whose `error` was a bare JSON string, exactly as `@earendil-works/pi-ai` dist/utils/error-body.js
 records elsewhere.

 Made up: the stream frame's shape is this fixture's own construction, and the sentence inside it is the
 capture above.
 */
const RECORDED_SENTENCE = COMPLETION_FAILURE_TEXT.slice(
  1,
  -1,
);

/**
 What a member streamed before it failed.

 Two of the five rounds hold a tool call alone and three hold thinking alone; the text arm is here
 because a writer's answer can also begin with prose.
 */
export type Exposed = 'toolCall' | 'thinking' | 'text' | 'none';

/**
 The JSON a member's `error` frame carried, which decides whether the answer keeps the SDK's marks.

 `a bare JSON string` is what the completion failure and the backend failure recorded: the SDK
 stringifies that value, so the pool reads the sentence with the two quotation marks around it
 (`openai` 7.59.0 `core/error.mjs`, `makeMessage`). `an object naming its message` prints the
 message bare, which is the shape the answer that it did not begin responding in time arrived in:
 the recorded text carries no marks and no status.
 */
export type ErrorFrameShape = 'a bare JSON string' | 'an object naming its message';

/**
 Serialize provider events as the OpenAI SDK's server-sent-event body reads them.

 @param events - frames the adapter consumes in order

 @returns body with one `data` line per frame, and the `event` line where a frame names one
 */
function frames(events: readonly {
  readonly type?: string;
  readonly data: unknown;
}[],): string {
  return events.map(function toFrame(event,) {
    /**
     The frame's own `event:` line, absent for a plain data frame.
     */
    const name = event.type === undefined ? '' : `event: ${event.type}\n`;
    return `${name}data: ${JSON.stringify(event.data,)}\n\n`;
  },)
    .join('',);
}

/**
 One Chat Completions chunk, the unit the streaming body carries.

 @param delta - the chunk's `delta`

 @param finish - `finish_reason` when the chunk terminates the answer, absent otherwise

 @returns parsed frame the adapter reads
 */
function chunk({
  delta,
  finish,
}: {
  readonly delta: object;
  readonly finish?: string;
},): { readonly data: object; } {
  return {
    data: {
      id: 'chatcmpl-completion-failure',
      object: 'chat.completion.chunk',
      created: 0,
      model: 'deepseek-ai/DeepSeek-V4.1-Flash-1017',
      choices: [
        {
          index: 0,
          delta,
          ...(finish === undefined ? {} : { finish_reason: finish, }),
        },
      ],
    },
  };
}

/**
 The delta of one assistant turn's opening chunk, so a stream has a role to attribute.
 */
const OPENING_DELTA = {
  role: 'assistant',
  content: '',
} as const;

/**
 The chunk every member's answer begins with.
 */
const OPENING_FRAME = chunk({ delta: OPENING_DELTA, },);

/**
 Thinking a member streams, in the shape one round's record holds.

 Stand-in, not a capture: the record holds the thinking that reached Pi, not the frames that carried
 it.
 */
const THINKING_DELTA = {
  role: 'assistant',
  reasoning_content: 'Let me read the record before I change it.',
} as const;

/**
 Prose a writer could stream before the failure.

 Stand-in, not a capture: no run on this machine recorded a member failing after prose.
 */
const SHOWN_TEXT_DELTA = { content: 'The failing test names the record, so I will read it first', } as const;

/**
 The first frame of the tool call two rounds recorded before their member failed.

 Stand-in, not a capture: the records hold the tool call that reached Pi, not the frames that carried
 it.
 */
const TOOL_CALL_OPENING_DELTA = {
  tool_calls: [
    {
      index: 0,
      id: 'call_completion_failure',
      type: 'function',
      function: {
        name: 'bash',
        arguments: '',
      },
    },
  ],
} as const;

/**
 The frame that streams the recorded tool call's arguments.
 */
const TOOL_CALL_ARGUMENTS_DELTA = {
  tool_calls: [
    {
      index: 0,
      function: { arguments: '{"command":"git log -1"}', },
    },
  ],
} as const;

/**
 Frames one member's stream carried for the output it exposed.

 Each is the delta shape the installed Completions adapter reads: `reasoning_content` for thinking,
 `tool_calls` for a tool call being built, and `content` for text.

 @param exposed - which output the member exposed before it failed

 @returns frames, in the order the adapter consumes them
 */
function exposedFrames(exposed: Exposed,): readonly { readonly data: object; }[] {
  if (exposed === 'none')
    return [];
  if (exposed === 'thinking')
    return [chunk({ delta: THINKING_DELTA, },),];
  if (exposed === 'text')
    return [
      OPENING_FRAME,
      chunk({ delta: SHOWN_TEXT_DELTA, },),
    ];
  return [
    OPENING_FRAME,
    chunk({ delta: TOOL_CALL_OPENING_DELTA, },),
    chunk({ delta: TOOL_CALL_ARGUMENTS_DELTA, },),
  ];
}

/**
 Build the recorded failure through the installed Completions adapter, over an in-memory body.

 The body answers HTTP 200 and then fails mid-stream with an `error` frame whose payload is a bare JSON
 string, which is the shape that reports the recorded 46 characters byte for byte: the adapter's
 `data.error` branch throws `APIError` with no status (`openai` 7.59.0 `core/streaming.mjs`), and Pi
 keeps the SDK's message (`@earendil-works/pi-ai` dist/utils/error-body.js). Run against the installed
 adapter, this body reproduces the recorded text; a body whose `error` was an object with a `message`
 field would report the same sentence without the two quotation marks, which no run recorded.

 @param model - physical model whose adapter reads the body

 @param context - transcript the member is asked about

 @param options - request options the pool forwarded to the member

 @param exposed - output the member exposes before it fails

 @returns physical stream that fails with the recorded text

 @example
 ```ts
 completionFailureStream({ model: SYNTHETIC, context: TRANSCRIPT_TOOL, exposed: 'toolCall' });
 ```
 */
export function completionFailureStream({
  model,
  context,
  options,
  exposed,
}: FailedStreamFacts,): AssistantMessageEventStream {
  return failedAfterOutputStream({
    model,
    context,
    ...(options === undefined ? {} : { options, }),
    exposed,
    sentence: RECORDED_SENTENCE,
  },);
}

/**
 What one member's stream is asked for: the member, the transcript, the options and the output it
 exposed before it failed.
 */
export type FailedStreamFacts = {
  readonly model: Model<Api>;
  readonly context: TranscriptContext;
  readonly options?: SimpleStreamOptions;
  readonly exposed: Exposed
};

/**
 Build any member's after-output failure from its own sentence through the installed Completions
 adapter, over an in-memory body.

 Two captures share this shape: the completion failure's `"Completion request failed. Please try
 again."` and a member's own backend failure. Both arrive as a mid-stream `error` frame whose payload
 is a bare JSON string, which is the shape that keeps the SDK's two quotation marks and reports no
 status: the adapter's `data.error` branch throws `APIError` with no status to print (`openai` 7.59.0
 `core/streaming.mjs`), and Pi keeps the SDK's message (`@earendil-works/pi-ai`
 dist/utils/error-body.js). Only the sentence inside the frame is a capture; the frames that carry it
 are this fixture's own construction.

 @param sentence - the member's own sentence, as the frame carried it

 @param model - physical model whose adapter reads the body

 @param context - transcript the member is asked about

 @param options - request options the pool forwarded to the member

 @param exposed - output the member exposes before it fails

 @param errorFrame - JSON the failure frame's `error` member carried, which decides whether the answer
 keeps the SDK's two quotation marks; the captures that keep them leave this out

 @returns physical stream that fails with that sentence

 @example
 ```ts
 failedAfterOutputStream({ sentence: 'engine core reported fatal failure', model: SYNTHETIC, context: TRANSCRIPT_TOOL, exposed: 'toolCall' });
 ```
 */
export function failedAfterOutputStream({
  sentence,
  model,
  context,
  options,
  exposed,
  errorFrame = 'a bare JSON string',
}: FailedStreamFacts & {
  readonly sentence: string;
  readonly errorFrame?: ErrorFrameShape;
},): AssistantMessageEventStream {
  /**
   One in-memory body: the exposed output, then the failure frame; the adapter reaches no network.
   */
  const body = frames([
    ...exposedFrames(exposed,),
    {
      type: 'error',
      data: errorFrame === 'a bare JSON string' ? sentence : { message: sentence, },
    },
  ],);
  return streamCompletions(
    {
      ...model,
      api: 'openai-completions',
    },
    context,
    {
      ...options,
      apiKey: MEMBER_KEY,
      maxRetries: 0,
      fetch() {
        return Promise.resolve(new Response(
          body,
          {
            status: 200,
            headers: { 'content-type': 'text/event-stream', },
          },
        ),);
      },
    },
  );
}
