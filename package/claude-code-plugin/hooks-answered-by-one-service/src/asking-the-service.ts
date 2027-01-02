/**
 Asking the running hooks service one harmless guardrail question over its loopback address, which is how `--check` tells that
 the socket starts the service and the service answers.

 @module
 */

import {
  request,
} from 'node:http';

/**
 What one question to the service answered.
 */
export type ServiceAnswer = {
  /**
   The HTTP status the service answered with.
   */
  readonly status: number;

  /**
   The answer's body as text.
   */
  readonly body: string;
};

/**
 A question the service did not answer within the bound, or one the connection refused.
 */
export class ServiceDidNotAnswerError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'ServiceDidNotAnswerError';
}

/**
 Milliseconds one check question may take, which includes the service's own start when the socket starts it for this question.
 */
const ANSWER_MILLISECONDS = 15_000;

/**
 One harmless PreToolUse event that names no transcript file, so the service writes no state while it answers.
 */
const CHECK_EVENT = JSON.stringify({
  hook_event_name: 'PreToolUse',
  session_id: 'hooks-service-check',
  transcript_path: '',
  cwd: '/',
  permission_mode: 'default',
  tool_name: 'Bash',
  tool_input: { command: 'true', },
  tool_use_id: 'hooks-service-check',
},);

/**
 Asks the service one harmless guardrail question over the loopback address.

 @param port - the port the socket listens on

 @param timeoutMilliseconds - how long the whole question may take

 @returns the status and body the service answered

 @throws ServiceDidNotAnswerError when the connection fails or the bound passes without an answer

 @example
 ```ts
 const answer = await askTheHooksService({ port: 27411, },);
 ```
 */
export async function askTheHooksService({
  port,
  timeoutMilliseconds = ANSWER_MILLISECONDS,
}: {
  readonly port: number;
  readonly timeoutMilliseconds?: number;
},): Promise<ServiceAnswer> {
  /**
   The answer this question settles with, and its refusal.
   */
  const result = Promise.withResolvers<ServiceAnswer>();
  /**
   The request to the guardrail endpoint.
   */
  const question = request(
    {
      host: '127.0.0.1',
      port,
      path: '/guardrail',
      method: 'POST',
      headers: {
        host: `127.0.0.1:${String(port,)}`,
        'content-type': 'application/json',
      },
    },
    function onAnswer(response,): void {
      /**
       Response body chunks as they arrive.
       */
      const chunks: Buffer[] = [];
      response.on(
        'data',
        function collect(chunk: Buffer,): void {
          chunks.push(chunk,);
        },
      );
      response.on(
        'end',
        function done(): void {
          result.resolve({
            status: response.statusCode ?? 0,
            body: Buffer.concat(chunks,)
              .toString('utf8',),
          },);
        },
      );
    },
  );
  question.setTimeout(
    timeoutMilliseconds,
    function timedOut(): void {
      question.destroy(
        new ServiceDidNotAnswerError(
          `the service at http://127.0.0.1:${String(port,)}/guardrail did not answer within ${String(timeoutMilliseconds,)} ms`,
        ),
      );
    },
  );
  question.on(
    'error',
    function failed(error: unknown,): void {
      result.reject(
        error instanceof ServiceDidNotAnswerError
          ? error
          : new ServiceDidNotAnswerError(
            `the service at http://127.0.0.1:${String(port,)}/guardrail could not be asked: ${String(error,)}`,
            { cause: error, },
          ),
      );
    },
  );
  question.end(CHECK_EVENT,);
  return await result.promise;
}
