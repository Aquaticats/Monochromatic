/**
 A stand-in model endpoint for this round's driven-run control: it speaks enough of the OpenAI chat-completions protocol, over server-sent
 events, to answer a Pi turn, and it is scripted rather than intelligent.

 This is a **stand-in**: nothing here is a real model, and no claim about real model behaviour rests on it. What it gives the control is a
 real Pi, a real driver and a real RPC session with a first prompt that is answered, so the question "does this plugin disturb a driven
 run" is asked of Pi's own machinery.

 The script, by how many messages the request carries:

 - the first request of a turn: one call to Pi's `bash` tool, printing a line, so the run has a tool result to carry back;
 - every later request: one short answer, which ends the turn.

 Run: `node --experimental-strip-types <this file>`; it prints the port it listens on.
 */

import { createServer, } from 'node:http';

/**
 The port the fixture's `models.json` names, on the loopback address.
 */
const PORT = Number(process.env.STANDIN_MODEL_PORT ?? '8731',);

/**
 How long the stand-in takes to answer, which is the only sense in which it stands in for a model's speed: a real model's first turn
 lasts whole seconds, and a control that answered at once would let a session end before a rebuild could land inside it.
 */
const ANSWER_MILLISECONDS = Number(process.env.STANDIN_MODEL_ANSWER_MILLISECONDS ?? '0',);

/**
 What the stand-in calls as a tool, which writes one line and changes nothing.
 */
const TOOL_ARGUMENTS = `${JSON.stringify({ command: 'printf \'standin-tool-ran\\n\'', },)}\n`;

// The model this stand-in answers as, which the fixture's `models.json` declares.
const MODEL = 'standin-model';

/**
 Pieces of a streamed chat-completion answer, in the order the protocol sends them.

 @param withAToolCall - whether this answer calls the tool or ends the turn with text

 @returns the `data:` records of the answer
 */
function eventsOf({ withAToolCall, }: { readonly withAToolCall: boolean },): readonly string[] {
  /**
   The record every chunk repeats.
   */
  const envelope = {
    id: 'standin-chat-1',
    object: 'chat.completion.chunk',
    created: 0,
    model: MODEL,
  };
  /**
   The text of the answer when it is text.
   */
  const text = 'standin answer: one turn done';

  if (withAToolCall) {
    return [
      { ...envelope, choices: [{ index: 0, delta: { role: 'assistant', tool_calls: [{ index: 0, id: 'standin-call-1', type: 'function', function: { name: 'bash', arguments: TOOL_ARGUMENTS, }, },], }, finish_reason: null, },], },
      { ...envelope, choices: [{ index: 0, delta: {}, finish_reason: 'tool_calls', },], },
      { ...envelope, choices: [], usage: { prompt_tokens: 10, completion_tokens: 5, total_tokens: 15, }, },
    ]
      .map(function asData(record,) {
        return `data: ${JSON.stringify(record,)}\n\n`;
      },);
  }
  return [
    { ...envelope, choices: [{ index: 0, delta: { role: 'assistant', content: text, }, finish_reason: null, },], },
    { ...envelope, choices: [{ index: 0, delta: {}, finish_reason: 'stop', },], },
    { ...envelope, choices: [], usage: { prompt_tokens: 10, completion_tokens: 5, total_tokens: 15, }, },
  ]
    .map(function asData(record,) {
      return `data: ${JSON.stringify(record,)}\n\n`;
    },);
}

/**
 The messages of a chat-completions request, read from what it sent.

 @param body - the request's body

 @returns the messages, or none when the body is not the shape of a request
 */
function messagesOf({ body, }: { readonly body: string },): readonly unknown[] {
  try {
    /**
     What the request parsed to.
     */
    const parsed: unknown = JSON.parse(body,);
    if ((typeof parsed) !== 'object' || (parsed === null) || (!('messages' in parsed))) {
      return [];
    }
    return Array.isArray(parsed.messages) ? parsed.messages : [];
  }
  catch {
    return [];
  }
}

/**
 Says whether a request carries a tool result already, which is what decides whether the stand-in calls the tool again.

 @param messages - the messages the request carries

 @returns whether one of them is a tool result
 */
function carriesAToolResult({ messages, }: { readonly messages: readonly unknown[] },): boolean {
  return messages.some(function isAToolResult(message,) {
    return ((typeof message) === 'object') && (message !== null) && ('role' in message) && (message.role === 'tool');
  },);
}

/**
 The endpoint.
 */
const server = createServer(function answer(request, response,) {
  /**
   The body of the request, as it arrives.
   */
  const pieces: string[] = [];
  request.setEncoding('utf8',);
  request.on('data', function keep(piece: string,) {
    pieces.push(piece,);
  },);
  request.on('end', function answerIt() {
    /**
     The messages the request carried.
     */
    const messages = messagesOf({ body: pieces.join('',), },);
    if (request.url?.includes('/chat/completions',) !== true) {
      response.writeHead(404, { 'content-type': 'application/json', },);
      response.end('{"error":"this stand-in answers chat completions only"}',);
      return;
    }
    // Every request is logged, so a reader of the control can count the turns the run really made.
    process.stdout.write(`${JSON.stringify({ messages: messages.length, toolResult: carriesAToolResult({ messages, },), },)}\n`,);
    setTimeout(
      function answerAfterAWhile() {
        response.writeHead(200, {
          'content-type': 'text/event-stream',
          'cache-control': 'no-cache',
          connection: 'keep-alive',
        },);
        for (const event of eventsOf({ withAToolCall: !carriesAToolResult({ messages, },), },)) {
          response.write(event,);
        }
        response.end('data: [DONE]\n\n',);
      },
      ANSWER_MILLISECONDS,
    );
  },);
},);

server.listen(
  PORT,
  '127.0.0.1',
  function announce() {
    process.stdout.write(`stand-in model endpoint listening on 127.0.0.1:${String(PORT,)}\n`,);
  },
);
