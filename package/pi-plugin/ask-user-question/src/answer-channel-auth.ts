import { addAbortListener, } from 'node:events';
import type {
  Server,
  Socket,
} from 'node:net';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { HelperProtocolError, } from './helper-protocol.ts';

//region Constants

/**
 Milliseconds before logging delayed startup, without expiring a pending question.
 */
const HELPER_START_NOTICE_MS = 30_000;

/**
 Connected candidates must send authentication promptly; desktop launch has no deadline.
 */
const AUTHENTICATION_TIMEOUT_MS = 5_000;

/**
 At most 16 candidates wait for authentication at once.
 Each may hold one socket and up to MAX_PROTOCOL_BYTES of token text,
 so the bound keeps stray connections within 16 descriptors and 256 KiB while the oldest makes room for another helper.
 */
const MAX_PENDING_AUTHENTICATIONS = 16;

/**
 Bytes in one kibibyte.
 */
const BYTES_PER_KIBIBYTE = 1_024;

/**
 Protocol kibibytes allowed for authentication and completion metadata.
 */
const MAX_PROTOCOL_KIBIBYTES = 16;

/**
 Byte cap for authentication and completion metadata.
 */
export const MAX_PROTOCOL_BYTES: number = MAX_PROTOCOL_KIBIBYTES * BYTES_PER_KIBIBYTE;

/**
 Domain sentinel for candidate connection with wrong token.
 */
const AUTHENTICATION_REJECTED: unique symbol = Symbol('ask-user-question/helper-authentication-rejected',);

//endregion Constants

//region Logger

/**
 Tagged logger for helper authentication.
 */
const l = tagged({ tag: 'ask-user-question:answer-channel-auth', },);

//endregion Logger

//region Types

/**
 Authenticated socket plus already-read completion bytes.
 */
export type AuthenticatedSocket = {
  /**
   Connected helper socket.
   */
  readonly socket: Socket;
  /**
   Iterator continuing after authentication frame.
   */
  readonly iterator: AsyncIterator<string>;
  /**
   Completion bytes received in same chunk as token line.
   */
  readonly remainder: string;
};

//endregion Types

//region Authentication

/**
 Builds cancellation failure preserving caller abort reason.
 
 @param signal - aborted startup signal
 
 @returns AbortError-shaped failure with signal reason as cause
 */
function abortError(signal: AbortSignal,): Error {
  /**
   Cancellation failure retaining the caller's abort reason.
   */
  const error = new Error(
    'The operation was aborted',
    { cause: signal.reason, },
  );
  error.name = 'AbortError';
  return error;
}

/**
 Accepts connections until the first helper authenticates or the caller cancels.
 Candidates authenticate concurrently, each bounded by its own timeout;
 the oldest waits no longer when the pending bound is exceeded.
 
 @param server - loopback listener
 
 @param token - expected per-request authentication token
 
 @param signal - optional tool cancellation signal
 
 @returns first authenticated socket positioned after token line; other candidates are closed
 
 @throws when caller cancellation aborts waiting or a candidate fails unexpectedly
 
 @example
 ```ts
 await acceptAuthenticatedSocket({ server, token: 'private-token' });
 ```
 */
export async function acceptAuthenticatedSocket(
  {
    server,
    token,
    signal,
  }: {
    readonly server: Server;
    readonly token: string;
    readonly signal?: AbortSignal;
  },
): Promise<AuthenticatedSocket> {
  /**
   Slow startup is observable, not evidence that the user cancelled the question.
   */
  using notice = setTimeout(
    function reportPendingStartup(): void {
      l.warn('The answer terminal has not connected yet. The question remains active; unlock or reveal the desktop, inspect the terminal, or cancel the tool in Pi.',);
    },
    HELPER_START_NOTICE_MS,
  );
  /**
   Only caller cancellation ends a pending desktop launch.
   */
  const startupSignal = signal ?? new AbortController().signal;
  if (startupSignal.aborted)
    throw abortError(startupSignal,);
  /**
   Candidates still waiting for their authentication line, oldest first.
   */
  const pending = new Set<Socket>();
  /**
   Settles with the first authenticated candidate or a candidate failure.
   */
  const winner = Promise.withResolvers<AuthenticatedSocket>();
  /**
   Lifecycle state shared by candidate tasks and cleanup.
   */
  const state = {
    settled: false,
  };
  /**
   Closes every candidate socket still waiting.
   */
  function discardPending(): void {
    for (const socket of pending)
      socket.destroy();
    pending.clear();
  }
  /**
   Starts one candidate's own bounded authentication.
   
   @param socket - candidate local socket
   */
  async function authenticateCandidate(socket: Socket,): Promise<void> {
    if (pending.size >= MAX_PENDING_AUTHENTICATIONS) {
      /**
       Oldest silent candidate makes room for the new one.
       */
      const [oldest] = pending;
      if (oldest !== undefined) {
        pending.delete(oldest,);
        oldest.destroy();
        l.warn('closed the oldest unauthenticated answer helper connection',);
      }
    }
    pending.add(socket,);
    try {
      /**
       Candidate authentication outcome or rejection sentinel.
       */
      const result = await authenticateSocket({
        socket,
        token,
        signal: startupSignal,
      },);
      pending.delete(socket,);
      if (state.settled)
        return;
      if (result === AUTHENTICATION_REJECTED) {
        socket.destroy();
        l.warn('rejected unauthenticated answer helper connection',);
        return;
      }
      state.settled = true;
      discardPending();
      winner.resolve(result,);
    }
    catch (error: unknown) {
      pending.delete(socket,);
      if (state.settled)
        return;
      state.settled = true;
      discardPending();
      winner.reject(error,);
    }
  }
  /**
   Starts authenticating every accepted connection independently.
   
   @param socket - accepted connection
   */
  function onConnection(socket: Socket,): void {
    if (state.settled) {
      socket.destroy();
      return;
    }
    void authenticateCandidate(socket,);
  }
  /**
   Stops accepting candidates and closes waiting sockets when this wait settles.
   */
  using connectionListener = {
    [Symbol.dispose](): void {
      state.settled = true;
      server.off(
        'connection',
        onConnection,
      );
      discardPending();
    },
  };
  /**
   Rejects waiting with caller cancellation.
   */
  using abortSubscription = addAbortListener(
    startupSignal,
    function abortStartup(): void {
      if (state.settled)
        return;
      state.settled = true;
      discardPending();
      winner.reject(abortError(startupSignal,),);
    },
  );
  server.on(
    'connection',
    onConnection,
  );
  return await winner.promise;
}

/**
 Reads first newline-delimited token from candidate socket.
 
 @param socket - candidate local socket
 
 @param token - expected authentication token
 
 @param signal - startup cancellation signal
 
 @returns authenticated socket state or rejection sentinel
 */
async function authenticateSocket(
  {
    socket,
    token,
    signal,
  }: {
    readonly socket: Socket;
    readonly token: string;
    readonly signal: AbortSignal;
  },
): Promise<AuthenticatedSocket | typeof AUTHENTICATION_REJECTED> {
  /**
   Only this candidate's authentication is bounded, not terminal startup.
   */
  const deadline = AbortSignal.timeout(AUTHENTICATION_TIMEOUT_MS,);
  /**
   Either cancellation source closes the candidate's pending read.
   */
  const candidateSignal = AbortSignal.any([
    signal,
    deadline,
  ],);
  /**
   Destroy a stalled candidate without ending the listener or question.
   */
  using abortSubscription = addAbortListener(
    candidateSignal,
    function abortAuthentication(): void {
      socket.destroy();
    },
  );
  try {
    return await readAuthentication({
      socket,
      token,
      signal: candidateSignal,
    },);
  }
  catch (error: unknown) {
    signal.throwIfAborted();
    /**
     Candidate-specific failure never revokes another helper's pending question.
     */
    const reason = deadline.aborted ? 'timed out' : 'failed before authentication';
    l.warn(`answer helper connection ${reason}: ${String(error,)}`,);
    return AUTHENTICATION_REJECTED;
  }
}

/**
 Reads a bounded authentication line while retaining any completion bytes.

 @param socket - connected candidate

 @param token - expected private credential

 @param signal - candidate-specific cancellation

 @returns accepted channel or wrong-token sentinel
 */
async function readAuthentication({
  socket,
  token,
  signal,
}: {
  readonly socket: Socket;
  readonly token: string;
  readonly signal: AbortSignal;
},): Promise<AuthenticatedSocket | typeof AUTHENTICATION_REJECTED> {
  socket.setEncoding('utf8',);
  /**
   Stream iterator retained for completion frame after authentication.
   */
  const iterator = socket[Symbol.asyncIterator]() as AsyncIterator<string>;
  /**
   Token-line accumulation state and loop gate.
   */
  const state = {
    text: '',
    reading: true,
  };
  while (state.reading) {
    /**
     Next decoded socket chunk.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- Stream chunks are ordered and authentication line cannot be parallelized.
    const next = await iterator.next();
    signal.throwIfAborted();
    if (next.done === true) {
      state.reading = false;
      continue;
    }
    state.text += next.value;
    if (Buffer.byteLength(
      state.text,
      'utf8',
    ) > MAX_PROTOCOL_BYTES)
      throw new HelperProtocolError('Answer helper authentication exceeded protocol byte limit.',);
    /**
     Authentication-line delimiter position,
     or negative while line remains incomplete.
     */
    const newlineIndex = state.text
      .indexOf('\n',);
    if (newlineIndex === (-1))
      continue;
    /**
     Candidate token before delimiter.
     */
    const candidate = state.text
      .slice(
      0,
      newlineIndex,
      );
    if (candidate !== token)
      return AUTHENTICATION_REJECTED;
    return {
      socket,
      iterator,
      remainder: state.text
        .slice(newlineIndex + 1,),
    };
  }
  return AUTHENTICATION_REJECTED;
}

//endregion Authentication
