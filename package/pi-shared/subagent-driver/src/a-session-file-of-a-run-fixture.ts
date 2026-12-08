/**
 The entries of a Pi session file, built the way Pi's own session manager writes them, for the tests about continuing a session.

 A session file is one JSON record per line, and Pi's manager writes one through `appendMessage`
 (`@earendil-works/pi-coding-agent` 1.8.0, `dist/core/session-manager.js:868`): `{type: 'message', id, parentId, timestamp, message}`,
 appended with `appendFileSync` so each entry is one line. The tool-call and tool-result parts are the model's and the tool's own
 shapes, and they are stand-ins here for a capture this package keeps none of.

 @module
 */

/**
 The instant every entry of these tests carries, which no test reads.
 */
const AN_INSTANT = '2026-12-08T11:00:00.000Z';

/**
 One text part of a message.
 */
type ATextPart = {
  readonly type: 'text';
  readonly text: string;
};

/**
 One tool-call part of a message, as a model asks for a tool.
 */
type AToolCallPart = {
  readonly type: 'toolCall';
  readonly id: string;
  readonly name: string;
  readonly arguments: Readonly<Record<string, string>>;
};

/**
 One session entry, in the shape Pi's own session manager writes.

 @param fields - the fields of the entry, without the identifier, the parent and the timestamp a session gives it

 @returns the entry as one line of a session file

 @example
 ```ts
 const line = anEntry({ type: 'session', version: 3, id: 'a', cwd: '/w' },);
 ```
 */
export function anEntry(fields: Record<string, unknown>,): string {
  return `${JSON.stringify({
    id: 'an-entry',
    parentId: null,
    timestamp: AN_INSTANT,
    ...fields,
  })}\n`;
}

/**
 One message entry, with the fields a message carries.

 @param message - the message, as Pi keeps it

 @returns the entry as one line of a session file

 @example
 ```ts
 const line = aMessage({ role: 'assistant', content: 'done', },);
 ```
 */
function aMessage(message: Record<string, unknown>,): string {
  return anEntry({
    type: 'message',
    message,
  },);
}

/**
 The user message a run is given.

 @param text - what it says

 @returns the entry as one line of a session file

 @example
 ```ts
 const line = aUserMessage({ text: 'the first thing that run was told' },);
 ```
 */
export function aUserMessage({ text }: { readonly text: string },): string {
  return aMessage({
    role: 'user',
    content: text,
  },);
}

/**
 One assistant message that asked for a tool, which is the shape a turn ends with when the kill lands inside it.

 @param id - the identifier of the call, which the result that answers it names

 @returns the entry as one line of a session file

 @example
 ```ts
 const line = anAssistantAskingFor({ id: 'call-1' },);
 ```
 */
export function anAssistantAskingFor({ id }: { readonly id: string },): string {
  /**
   The text part that stands before the call.
   */
  const text: ATextPart = {
    type: 'text',
    text: 'I will look at the file.',
  };
  /**
   The call itself.
   */
  const call: AToolCallPart = {
    type: 'toolCall',
    id,
    name: 'read',
    arguments: { path: '/a/file', },
  };
  return aMessage({
    role: 'assistant',
    content: [
      text,
      call,
    ],
  },);
}

/**
 One assistant message that only wrote text, which is a whole turn on its own.

 @param text - what it says

 @returns the entry as one line of a session file

 @example
 ```ts
 const line = anAssistantSaying({ text: 'done' },);
 ```
 */
export function anAssistantSaying({ text }: { readonly text: string },): string {
  /**
   The one text part of the message.
   */
  const part: ATextPart = {
    type: 'text',
    text,
  };
  return aMessage({
    role: 'assistant',
    content: [
      part,
    ],
  },);
}

/**
 The result that answers one tool call.

 @param id - the identifier of the call it answers

 @returns the entry as one line of a session file

 @example
 ```ts
 const line = aResultFor({ id: 'call-1' },);
 ```
 */
export function aResultFor({ id }: { readonly id: string },): string {
  /**
   The one text part of the result.
   */
  const part: ATextPart = {
    type: 'text',
    text: 'the file, whole',
  };
  return aMessage({
    role: 'toolResult',
    toolCallId: id,
    toolName: 'read',
    content: [
      part,
    ],
  },);
}

/**
 The fragment of a line a kill leaves when it lands inside a write.

 Every line of a session ends with its line feed, so a line without one is no record, and this is that fragment: the beginning of
 the JSON an entry is written as, and nothing that closes it.

 @returns the fragment, with no line feed

 @example
 ```ts
 const fragment = aHalfWrittenLine();
 ```
 */
export function aHalfWrittenLine(): string {
  return '{"id":"an-entry","parentId":null,"timestamp":"2026-12-08T11:00:02.000Z","type":"message","return';
}
