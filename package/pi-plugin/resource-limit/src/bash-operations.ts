/**
 Pi retains its own Bash tool definition, command prefix, truncation, full
 output spool and error rendering. Only the operation that runs Bash changes.
 */

import { access, } from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  type BashOperations,
  createBashToolDefinition,
  createLocalBashOperations,
  type ExtensionAPI,
  getAgentDir,
  getShellConfig,
  SettingsManager,
} from '@earendil-works/pi-coding-agent';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { MONITOR, } from './artifacts.ts';
import { ResourceSetupError, } from './cgroup.ts';
import { fallbackNotice, } from './diagnostic.ts';
import {
  type Execution,
  runInScope,
} from './scope-controller.ts';
import {
  inheritedSession,
  type Session,
} from './session-owner.ts';

//region Host conventions

/**
 BashOperations passes seconds, AbortSignal.timeout reads milliseconds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Pi's Unix Bash operation and Node's timer use a signed 32-bit millisecond
 duration. Keep Pi's rejection instead of letting a large number become a
 near-immediate timeout. See the installed core/tools/bash.js resolveTimeoutMs.
 */
const MAX_TIMER_MS = 2_147_483_647;

/**
 The host supplies its computed environment for the model tool.
 Interactive calls omit it and use the Pi agent's bin path.

 @returns environment for an interactive call
 */
function interactiveEnvironment(): NodeJS.ProcessEnv {
  /**
   Same bin folder prepended by Pi's getShellEnv on Linux.
   */
  const bin = join(
    getAgentDir(),
    'bin',
  );
  /**
   Keep a caller-provided bin location in the same position.
   */
  const current = process.env
    .PATH
    ?? '';
  if (current.split(delimiter,)
    .includes(bin,)) return process.env;
  return {
    ...process.env,
    PATH: (current === '') ? bin : `${bin}${delimiter}${current}`,
  };
}

/**
 A caller can cancel every Bash command. Only an explicit timeout adds a deadline.

 @param options - Pi's requested timeout and cancellation

 @returns cancellation for setup and the running child together

 @throws ResourceSetupError for an invalid timeout, before any shell starts
 */
function commandSignal(options: Pick<Parameters<BashOperations['exec']>[2], 'timeout' | 'signal'>,): AbortSignal {
  /**
   The absence of a timeout is intentionally unlimited.
   */
  const cancellation = options.signal ?? new AbortController().signal;
  if (options.timeout === undefined) return cancellation;
  /**
   Preserve fractional seconds accepted by the host.
   */
  const milliseconds = options.timeout * MILLISECONDS_PER_SECOND;
  if ((!Number.isFinite(milliseconds,)) || (milliseconds <= 0))
    throw new ResourceSetupError('Invalid timeout: must be a finite number of seconds',);
  if (milliseconds > MAX_TIMER_MS)
    throw new ResourceSetupError(`Invalid timeout: maximum is ${MAX_TIMER_MS / MILLISECONDS_PER_SECOND} seconds`,);
  return AbortSignal.any([
    cancellation,
    AbortSignal.timeout(Math.ceil(milliseconds,),),
  ],);
}

/**
 Keep the sentinel messages the host formats into a timeout or cancellation.

 @param signal - combined caller and deadline signal

 @param options - original signals for distinguishing the two causes

 @throws ResourceSetupError when the caller cancelled or its deadline elapsed
 */
function checkCancelled({
  signal,
  options,
}: {
  readonly signal: AbortSignal;
  readonly options: Pick<Parameters<BashOperations['exec']>[2], 'timeout' | 'signal'>;
},): void {
  if (!signal.aborted) return;
  if ((options.signal
    ?.aborted
    === true) || (options.timeout === undefined))
    throw new ResourceSetupError('aborted',);
  throw new ResourceSetupError(`timeout:${options.timeout}`,);
}

//endregion Host conventions

//region Operations

/**
 A command starts with a validated launcher or through the host's ordinary
 local operation after a setup failure. The fallback call is outside the
 supervised attempt and cannot itself re-enter the fallback.

 @param surface - user-visible origin of the Bash call

 @param shellPath - path resolved from the host's effective settings

 @returns operations for a model or interactive invocation

 @example
 ```ts
 const operations = commandOperations({ surface: 'Bash' });
 ```
 */
export function commandOperations({
  surface,
  shellPath,
}: {
  readonly surface: 'Bash' | 'interactive Bash';
  readonly shellPath?: string;
},): BashOperations {
  /**
   Use the host implementation as the direct fallback.
   */
  const local = createLocalBashOperations((shellPath === undefined) ? {} : { shellPath, },);
  return {
    async exec(
      command,
      cwd,
      options,
    ): ReturnType<BashOperations['exec']> {
      /**
       One deadline covers the attempt and, if necessary, the fallback.
       */
      const signal = commandSignal(options,);
      checkCancelled({
        signal,
        options,
      },);
      try {
        await access(cwd,);
      } catch (error) {
        tagged({ tag: commandOperations.name, },)
          .debug(String(error,),);
        throw new ResourceSetupError(`Working directory does not exist: ${cwd}\nCannot execute bash commands.`,);
      }
      /**
       Save the parent fact even if creating the command scope fails.
       */
      const state: {
        session?: Session;
        result?: Execution
      } = {};
      try {
        state.session = await inheritedSession();
        /**
         Shell path and flags belong to Pi.
         */
        const configured = getShellConfig(shellPath,);
        if ((configured.commandTransport !== undefined) && (configured.commandTransport !== 'argv'))
          throw new ResourceSetupError('The configured Pi shell needs a non-argv transport. Check shellPath.',);
        state.result = await runInScope({
          session: state.session,
          profile: 'command',
          monitor: MONITOR,
          executable: configured.shell,
          args: [
            ...configured.args,
            command,
          ],
          cwd,
          env: options.env ?? interactiveEnvironment(),
          onData: options.onData,
          signal,
        },);
      } catch (error) {
        if (signal.aborted) {
          tagged({ tag: commandOperations.name, },)
            .debug(String(error,),);
          checkCancelled({
            signal,
            options,
          },);
        }
        /**
         Failed setup is visible in the tool's own output.
         */
        const warning = fallbackNotice({
          surface,
          error,
          parent: state.session !== undefined,
        },);
        tagged({ tag: commandOperations.name, },)
          .warn(warning,);
        options.onData(Buffer.from(`${warning}\n`,),);
        try {
          return await local.exec(
            command,
            cwd,
            {
              ...options,
              signal,
            },
          );
        } catch (directError) {
          if (signal.aborted) {
            tagged({ tag: commandOperations.name, },)
              .debug(String(directError,),);
            checkCancelled({
              signal,
              options,
            },);
          }
          throw directError;
        }
      }
      checkCancelled({
        signal,
        options,
      },);
      if (state.result
        .diagnostic
        .length
        > 0)
        options.onData(Buffer.from(`\n${state.result
          .diagnostic}\n`,),);
      return { exitCode: state.result
        .exitCode, };
    },
  };
}

/**
 Register the built-in definition with its original renderer and prompt metadata.
 The live settings are available only after Pi has initialized the extension runtime.

 @param pi - resolved extension API and trusted project settings

 @example
 ```ts
 registerBash(pi);
 ```
 */
export function registerBash(pi: ExtensionAPI,): void {
  /**
   Start with the complete built-in definition, including the tool schema.
   */
  const definition = createBashToolDefinition(process.cwd(),);
  pi.registerTool({
    ...definition,
    async execute(
      id,
      params,
      signal,
      update,
      ctx,
    ) {
      /**
       This snapshot has Pi's global and trusted project settings applied.
       */
      const settings = SettingsManager.inMemory(pi.getSettings(),);
      /**
       Preserve the shell path normalization and configured prefix.
       */
      const shellPath = settings.getShellPath();
      /**
       The host prepends this prefix once, before invoking the operations.
       */
      const prefix = settings.getShellCommandPrefix();
      /**
       Build the current definition only after settings initialization.
       */
      const tool = createBashToolDefinition(
        ctx.cwd,
        {
          operations: commandOperations({
            surface: 'Bash',
            ...((shellPath === undefined) ? {} : { shellPath, }),
          },),
          ...((prefix === undefined) ? {} : { commandPrefix: prefix, }),
        },
      );
      return await tool.execute(
        id,
        params,
        signal,
        update,
        ctx,
      );
    },
  },);
  pi.on(
    'user_bash',
    function interactiveBash() {
    /**
     Pi's interactive executor has already applied the command prefix.
     */
      const shellPath = SettingsManager.inMemory(pi.getSettings(),)
        .getShellPath();
      return { operations: commandOperations({
        surface: 'interactive Bash',
        ...((shellPath === undefined) ? {} : { shellPath, }),
      },), };
    },
  );
}

//endregion Operations
