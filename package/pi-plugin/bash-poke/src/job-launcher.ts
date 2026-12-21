/**
 An optional Pi extension can supply a child launcher. Bash-poke keeps the
 foreground notification, streams, full output spool and cancellation policy.
 An absent provider means the original detached shell is used unchanged.
 */

import type { ChildProcess, } from 'node:child_process';

import type { ExtensionAPI, } from '@earendil-works/pi-coding-agent';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

/**
 Values this package reads from Node's untyped child `close` payload.
 */
export type CloseReading = {
  /**
   Exit code, absent when a signal ended the process.
   */
  readonly code?: number;

  /**
   Signal name, absent when the process exited on its own.
   */
  readonly signal?: string;
};

//region Optional command controller

/**
 The command stays in one argv entry, including when it passes through a scope.
 A provider may call direct only before the command can have started.
 */
export type PokeLauncher = (request: {
  readonly executable: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly attach: (child: ForeignBorrowed<ChildProcess>,) => void;
  readonly warn: (message: string,) => void;
  readonly cancelled: () => boolean;
  readonly direct: () => Promise<CloseReading>;
},) => Promise<CloseReading>;

/**
 Ask at invocation time so the order in which the extensions loaded is immaterial.
 */
const REQUEST = 'bash-poke:request:job-launcher';

/**
 The request is made on the host's event bus and answered synchronously.
 */
type Request = {
  readonly reply: (launcher: PokeLauncher,) => void;
};

/**
 Only a listener responding to our request receives a callback.

 @param value - host event payload

 @returns whether the event can accept the controller
 */
function isRequest(value: unknown,): value is Request {
  return ((typeof value) === 'object') && (value !== null)
    && ('reply' in value)
    && ((typeof value.reply) === 'function');
}

/**
 Offer a detached shell launcher without taking over the user_bash event.

 @param events - bus local to the active Pi session

 @param launcher - operation that starts the shell or calls the direct path

 @example
 ```ts
 providePokeLauncher({ events: pi.events, launcher });
 ```
 */
export function providePokeLauncher({
  events,
  launcher,
}: {
  readonly events: Pick<ExtensionAPI['events'], 'on'>;
  readonly launcher: PokeLauncher;
},): void {
  events.on(
    REQUEST,
    function supply(message,) {
      if (isRequest(message,)) message.reply(launcher,);
    },
  );
}

/**
 Resolve a launcher only for the interactive command handled by this plugin.

 @param events - bus of the current Pi session

 @returns override or empty options for an ordinary detached shell

 @example
 ```ts
 const optional = requestPokeLauncher(pi.events);
 ```
 */
export function requestPokeLauncher(
  events: Pick<ExtensionAPI['events'], 'emit'>,
): { readonly launcher?: PokeLauncher; } {
  /**
   The response is scoped to this single command.
   */
  const result: { launcher?: PokeLauncher; } = {};
  events.emit(
    REQUEST,
    {
      reply(launcher: PokeLauncher,): void {
        result.launcher = launcher;
      },
    } satisfies Request,
  );
  return result;
}

//endregion Optional command controller
