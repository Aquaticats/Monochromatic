/**
 Unit tests for the Advisor plugin registration and disposal lifecycle.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  mkdtempDisposable,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { SessionId, } from '@deepseek-ai/dsh-session';

import {
  apply,
} from '../dist/final/node/index.mjs';

/**
 One command definition captured from the plugin's command registration.
 */
type RegisteredCommand = {
  readonly handler: (invocation: {
    readonly agent: unknown;
    readonly rawInput: string;
    readonly signal: AbortSignal;
  }) => Promise<unknown>;
};

/**
 Overrides HOME for one test scope and restores the previous value on disposal.
 
 @param path - home directory the plugin config loader should read under
 
 @returns disposable restoring the previous HOME value
 */
function homeOverride(path: string,): { readonly [Symbol.dispose]: () => void; } {
  /**
   HOME value present before this override.
   */
  const previousHome = process.env.HOME;
  process.env.HOME = path;
  return {
    [Symbol.dispose]: function restoreHome(): void {
      if (previousHome === undefined)
        delete process.env.HOME;
      else
        process.env.HOME = previousHome;
    },
  };
}

await describe({
  name: apply.name,
  children: [
    it({
      name: 'releases an adopted /advisor off tool restriction when the plugin effect is disposed',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'advisor-apply-',),);
        using restoreHome = homeOverride(home.path,);
        /**
         Tool restriction filters the command asked the host to apply.
         */
        const restrictions: unknown[] = [];
        /**
         Disposers returned by the fake host, in call order.
         */
        const disposedRegistrations: string[] = [];
        /**
         Whether the adopted tool restriction disposer ran.
         */
        let restrictionDisposed = false;
        /**
         Command definitions the plugin registered, in call order.
         */
        const registeredCommands: RegisteredCommand[] = [];
        /**
         Effects the plugin body registered, in call order.
         */
        const effects: Promise<() => void>[] = [];
        /**
         Minimal host context whose effect body runs immediately.
         */
        const fakeContext = {
          effect(execute: () => Promise<() => void>,): undefined {
            effects.push(execute(),);
            return undefined;
          },
          tools: {
            register(_tool: unknown,): () => void {
              return function disposeTool(): void {
                disposedRegistrations.push('tool',);
              };
            },
            restrict(filter: unknown,): () => void {
              restrictions.push(filter,);
              return function disposeRestriction(): void {
                restrictionDisposed = true;
              };
            },
          },
          commands: {
            register(command: RegisteredCommand,): () => void {
              registeredCommands.push(command,);
              return function disposeCommand(): void {
                disposedRegistrations.push('command',);
              };
            },
          },
          systemPrompt: {
            section(_section: unknown,): () => void {
              return function disposeSection(): void {
                disposedRegistrations.push('section',);
              };
            },
          },
          llm: {},
          workingDirectory: {
            get: () => '/work',
          },
        };
        apply(fakeContext as never,);
        const [effectResult,] = effects;
        if (effectResult === undefined)
          throw new Error('plugin apply did not run its effect body',);
        /**
         Disposer the plugin effect returned.
         */
        const disposeAdvisorPlugin = await effectResult;
        const [registeredCommand,] = registeredCommands;
        if (registeredCommand === undefined)
          throw new Error('plugin apply did not register the advisor command',);

        /**
         Result of turning Advisor off through the registered command.
         */
        const result = await registeredCommand.handler({
          agent: {
            id: SessionId('session-advisor-apply',),
            session: {
              deriveMessages: () => [],
            },
            options: {},
            whenIdle: () => Promise.resolve(),
            appendOperationRecord: () => undefined,
            assembleContext: () => ({}),
          },
          rawInput: 'off',
          signal: new AbortController().signal,
        },);
        expect(result,).toEqual({
          kind: 'success',
          text: 'Advisor disabled for this session.',
        },);
        expect(restrictions,).toHaveLength(1,);
        expect(restrictionDisposed,).toBe(false,);

        disposeAdvisorPlugin();
        expect(restrictionDisposed,).toBe(true,);
        expect(disposedRegistrations,).toEqual(['section', 'command', 'tool',],);
      },
    },),
  ],
},);
