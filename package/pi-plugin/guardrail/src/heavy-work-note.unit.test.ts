/**
 Tests for the note a shell call gets before heavy work starts on a loaded computer,
 on stand-in computers that are loaded or idle as each case asks.

 @module
 */

import type {
  ExtensionAPI,
  ExtensionContext,
} from '@earendil-works/pi-coding-agent';
import { analyzeShellCommand, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  COMBINED_MVM_BACKEND,
  noteBeforeHeavyWork,
  NO_NOTE,
  readHeavyWork,
  registerGuardrail,
  type NoteSources,
} from '../dist/final/node/index.mjs';
import {
  standInComputer,
  type StandInLoad,
  type StandInNoteComputer,
} from './fixture.stand-in-computer.ts';

//region Fixtures

/**
 Folder every case starts its command in: the top of the stand-in checkout.
 */
const CHECKOUT = '/repo';

/**
 Memory in use on the loaded stand-in computer, in percent.
 */
const LOADED_MEMORY = 90;

/**
 Words that start every command the note offers on a rented machine.
 */
const RENTED_RUN = 'mvm --backend beam run-commit -- ';

/**
 Reads the note of a command on a computer whose memory is nearly full.

 @param command - command line

 @param load - what else is busy

 @returns the note, or the sentinel for none, and the computer

 @example
 ```ts
 const { note } = await noteOn({ command: 'cargo test' });
 ```
 */
async function noteOn({
  command,
  load = { memory: LOADED_MEMORY, },
}: {
  readonly command: string;
  readonly load?: StandInLoad;
},): Promise<{
  readonly note: string | typeof NO_NOTE;
  readonly computer: StandInNoteComputer;
}> {
  /**
   Computer of this case.
   */
  const computer = standInComputer(load,);
  return {
    note: await noteBeforeHeavyWork({
      command,
      cwd: CHECKOUT,
      sources: computer.sources,
    },),
    computer,
  };
}

/**
 Reads the note of a command that must get one.

 @param command - command line

 @param load - what is busy

 @returns the note

 @throws Error when the command got none

 @example
 ```ts
 await textOfNote({ command: 'cargo test' });
 ```
 */
async function textOfNote({
  command,
  load,
}: {
  readonly command: string;
  readonly load?: StandInLoad;
},): Promise<string> {
  /**
   What the command got.
   */
  const { note, } = await noteOn({
    command,
    ...((load === undefined) ? {} : { load, }),
  },);
  if (note === NO_NOTE)
    throw new Error(`no note for ${command}`,);
  return note;
}

/**
 Kinds of heavy work a command starts.

 @param command - command line

 @returns the kinds in order

 @example
 ```ts
 await kindsOf('cargo test'); // ['build-or-test']
 ```
 */
async function kindsOf(command: string,): Promise<readonly string[]> {
  return (await readHeavyWork({
    command,
    cwd: CHECKOUT,
    files: standInComputer().sources.files,
  },)).map(function kindOf(work,) {
    return work.kind;
  },);
}

/**
 Handler the fake of Pi records.
 */
type Handler = (event: Record<string, unknown>, ctx: ExtensionContext,) => unknown;

/**
 A stand-in of Pi that runs the extension's handlers of one tool call: the one of `tool_call`,
 then the one of `tool_result`.
 */
type PiStandIn = {
  /**
   Runs the `tool_call` handler and returns its refusal, if it refused.
   */
  readonly call: (event: Record<string, unknown>,) => Promise<unknown>;
  /**
   Runs the `tool_result` handler and returns the result as it leaves it.
   */
  readonly result: (event: Record<string, unknown>,) => Promise<Record<string, unknown>>;
};

/**
 Registers the extension in a stand-in of Pi.

 @param sources - sources of the note

 @returns the stand-in

 @throws Error when the extension did not register both handlers

 @example
 ```ts
 const pi = await piWithGuardrail(standInComputer().sources);
 ```
 */
async function piWithGuardrail(sources: NoteSources,): Promise<PiStandIn> {
  /**
   Handler by event name; the extension registers one of each.
   */
  const handlers = new Map<string, Handler>();
  /**
   Extension API that records handlers.
   */
  const api = {
    on(
      event: string,
      handler: Handler,
    ) {
      if (handlers.has(event,))
        throw new Error(`a second handler of ${event}`,);
      handlers.set(
        event,
        handler,
      );
    },
  } as unknown as ExtensionAPI;
  await registerGuardrail({
    pi: api,
    loadConfig: async function loadConfig() {
      return await Promise.resolve({
        pathRules: [],
        blockBunTest: true,
        source: {
          path: '/home/me/pi-guardrail.json',
          loaded: false,
        },
      },);
    },
    noteSources: sources,
  },);
  /**
   Context of every call.
   */
  const context = {
    cwd: CHECKOUT,
    hasUI: false,
  } as unknown as ExtensionContext;
  /**
   The handler of calls.
   */
  const onCall = handlers.get('tool_call',);
  /**
   The handler of results.
   */
  const onResult = handlers.get('tool_result',);
  if ((onCall === undefined) || (onResult === undefined))
    throw new Error('the extension registered no handler of calls or of results',);
  return {
    call: async function call(event,) {
      return await onCall(
        event,
        context,
      );
    },
    result: async function result(event,) {
      /**
       What the handler replaces, if anything.
       */
      const changed = await onResult(
        event,
        context,
      );
      /**
       The result with the handler's replacements.
       */
      const left: Record<string, unknown> = {
        ...event,
        ...(changed as Record<string, unknown>),
      };
      // Pi drops the machine-readable result when content is replaced without it.
      if ((changed !== undefined) && ((changed as Record<string, unknown>).structuredContent === undefined))
        delete left.structuredContent;
      return left;
    },
  };
}

/**
 A call of a tool and the result it ends with.

 @param toolName - Pi tool

 @param input - its arguments

 @param id - call id

 @returns the two events

 @example
 ```ts
 const { call, result } = eventsOf({ toolName: 'bash', input: { command: 'ls' }, id: 'a' });
 ```
 */
function eventsOf({
  toolName,
  input,
  id,
  parentToolCallId,
}: {
  readonly toolName: string;
  readonly input: Record<string, unknown>;
  readonly id: string;
  readonly parentToolCallId?: string;
},): {
  readonly call: Record<string, unknown>;
  readonly result: Record<string, unknown>;
} {
  /**
   Fields both events carry.
   */
  const common = {
    toolName,
    toolCallId: id,
    input,
    ...((parentToolCallId === undefined) ? {} : { parentToolCallId, }),
  };
  return {
    call: {
      type: 'tool_call',
      ...common,
    },
    result: {
      type: 'tool_result',
      ...common,
      content: [{
        type: 'text',
        text: 'output',
      },],
      structuredContent: { output: 'output', },
      isError: false,
    },
  };
}

/**
 Text blocks of a result.

 @param result - result left by the handlers

 @returns their texts

 @example
 ```ts
 textsOf(result); // ['output']
 ```
 */
function textsOf(result: Record<string, unknown>,): readonly string[] {
  return (result.content as readonly { readonly text: string; }[]).map(function textOf(block,) {
    return block.text;
  },);
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: readHeavyWork.name,
      children: [
        ...([
          ['cargo test', 'build-or-test',],
          ['cargo +nightly build --release', 'build-or-test',],
          ['cargo-shadow update', 'build-or-test',],
          ['mise exec -- cargo nextest run', 'build-or-test',],
          ['timeout 600 cargo clippy 2>&1 | tail -5', 'build-or-test',],
          ['cargo dylint --all', 'build-or-test',],
          ['systemd-run --user --scope --slice=agent-work.slice -- cargo build', 'build-or-test',],
          ['bash -c "cargo test"', 'build-or-test',],
          ['go build ./...', 'build-or-test',],
          ['./gradlew assembleDebug', 'build-or-test',],
          ['pants --no-pantsd export-codegen //package/x:test.unit', 'build-or-test',],
          ['pants --no-pantsd export-codegen //package/x:build', 'build-or-test',],
          ['pants test ::', 'build-or-test',],
          ['pants --no-pantsd export-codegen //:lint', 'build-or-test',],
          ['pants --no-pantsd export-codegen //package/crate:lint', 'build-or-test',],
          ['pants --no-pantsd export-codegen //package/crate:lint.monochromatic-lint', 'build-or-test',],
          ['pants --no-pantsd export-codegen //:lint.monochromatic-lint', 'build-or-test',],
          ['pants --no-pantsd export-codegen //package/x:lint.clippy', 'build-or-test',],
          ['monochromatic-lint src/a.rs', 'build-or-test',],
          ['monochromatic-lint package/crate', 'build-or-test',],
          ['monochromatic-lint package/crate/src', 'build-or-test',],
          ['monochromatic-lint .', 'build-or-test',],
          ['monochromatic-lint', 'build-or-test',],
          ['emulator -avd pixel', 'emulator',],
          ['qemu-system-x86_64 -m 4096', 'emulator',],
          ['podman build --tag x .', 'container',],
          ['podman container run --rm alpine', 'container',],
          ['mvm --backend libvirt run -- uname -a', 'local-virtual-machine',],
          ['MVM_BACKEND=podman mvm create box', 'local-virtual-machine',],
          ['git worktree add .claude/worktrees/x main', 'worktree-add',],
          ['git -C /repo worktree add x', 'worktree-add',],
          ['journalctl --user --unit="a*"', 'journal-pattern',],
          ['journalctl -ua?b', 'journal-pattern',],
          ['rg needle', 'repository-root-search',],
          ['rg needle | head -20', 'repository-root-search',],
          ['rg needle /home/me/other', 'repository-root-search',],
          ['grep -rn needle .', 'repository-root-search',],
          ['find . -name "*.ts"', 'repository-root-search',],
          ['fd needle', 'repository-root-search',],
          ['git grep needle', 'repository-root-search',],
          ['true || rg needle', 'repository-root-search',],
        ] as const).map(function heavyCase([command, kind,],) {
          return it({
            name: `reads ${command} as ${kind}`,
            fn: async function testHeavy() {
              expect(await kindsOf(command,),).toStrictEqual([kind,],);
            },
          },);
        },),
        ...[
          'git status --short',
          'git commit --message "cargo build and pants test" -- a.md',
          'git add -- cargo.md',
          'cat package.json',
          'echo cargo test',
          'ssh host cargo build',
          'cargo --version',
          'cargo fmt',
          'cargo metadata --format-version=1',
          'pants --no-pantsd export-codegen //package/x:lint.types',
          'pants --no-pantsd export-codegen //package/x:lint',
          'pants --no-pantsd export-codegen //package/crate:lint.rustfmt',
          'pants --no-pantsd run //:chromapm.install',
          'monochromatic-lint README.md doc/a.mdx',
          'monochromatic-lint src/a.ts package/crate/src/b.tsx',
          'monochromatic-lint package/ts-only',
          'emulator -list-avds',
          'podman ps --all',
          'mvm --backend beam run-commit -- cargo test',
          `mvm --backend ${COMBINED_MVM_BACKEND} run -- cargo test`,
          'mvm --backend libvirt list',
          'git worktree list',
          'journalctl --user --unit=a.service',
          'journalctl --since="*"',
          'rg needle package/x',
          'cat a | rg needle',
          'cat a |\n  rg needle',
          'rg needle < a',
          'xargs rg needle',
          'grep needle a',
          'find . -maxdepth 1',
          'git grep needle -- package/x',
          'cd package/x && rg needle',
        ].map(function lightCase(command,) {
          return it({
            name: `reads no heavy work in ${command}`,
            fn: async function testLight() {
              expect(await kindsOf(command,),).toStrictEqual([],);
            },
          },);
        },),
      ],
    },),
    describe({
      name: noteBeforeHeavyWork.name,
      children: [
        it({
          name: 'gives a heavy command on a loaded computer one line with the numbers and the command for this work',
          fn: async function testLoaded() {
            /**
             Note of a test run.
             */
            const note = await textOfNote({ command: 'cargo test', },);
            expect(note,).toContain(`memory ${String(LOADED_MEMORY,)}% used`,);
            expect(note,).toContain(`\`${RENTED_RUN}'cargo test'\``,);
            expect(note,).not.toContain('\n',);
          },
        },),
        it({
          name: 'gives the same command none on an idle computer',
          fn: async function testIdle() {
            expect((await noteOn({
              command: 'cargo test',
              load: {},
            },)).note,).toBe(NO_NOTE,);
          },
        },),
        ...[
          'git commit --message x -- a.md',
          'cat package.json',
          'ls -la',
        ].map(function ordinaryCase(command,) {
          return it({
            name: `gives ${command} none on a loaded computer and never reads the computer for it`,
            fn: async function testOrdinary() {
              /**
               What the command got and what was read for it.
               */
              const { note, computer, } = await noteOn({ command, },);
              expect(note,).toBe(NO_NOTE,);
              expect(computer.reads,).toStrictEqual([],);
            },
          },);
        },),
        ...([
          [{ processor: 72, }, 'processor 72% busy',],
          [{ diskBusy: 84, }, 'disk sda 84% busy',],
          [{ diskSpace: 55, }, 'disk space of this folder 55% used',],
        ] as const).map(function busyCase([load, words,],) {
          return it({
            name: `names ${words} when that alone is busy`,
            fn: async function testNamesBusy() {
              /**
               Note with one busy part.
               */
              const note = await textOfNote({
                command: 'cargo test',
                load,
              },);
              expect(note,).toContain(words,);
              expect(note,).not.toContain('memory',);
            },
          },);
        },),
        ...[
          String.raw`cargo test "it's" 'a b'`,
          String.raw`cargo test '$(whoami); true'`,
          String.raw`cargo test "two  spaces" a\ b`,
        ].map(function quotingCase(command,) {
          return it({
            name: `offers ${command} so that the rented machine's shell reads the same words`,
            fn: async function testQuoting() {
              /**
               Note of the command.
               */
              const note = await textOfNote({ command, },);
              /**
               The offered call, which is the last thing in the note, between two back quotes.
               */
              const offered = note.slice(
                note.indexOf(RENTED_RUN,),
                -1,
              );
              /**
               The one word after `--`, which `mvm` hands to the guest's shell as its line.
               */
              const line = analyzeShellCommand(offered,).commands[0]?.args.at(-1,) ?? '';
              expect(analyzeShellCommand(line,).commands[0]?.args,)
                .toStrictEqual(analyzeShellCommand(command,).commands[0]?.args,);
            },
          },);
        },),
        it({
          name: 'steps into the folder of the work within its checkout',
          fn: async function testBelow() {
            expect(await textOfNote({ command: 'cd package/x && timeout 60 cargo test', },),)
              .toContain(`\`${RENTED_RUN}'cd package/x && cargo test'\``,);
          },
        },),
        it({
          name: 'steps into another checkout before calling mvm, and keeps the settings of the command',
          fn: async function testOtherCheckout() {
            expect(await textOfNote({ command: 'cd /home/me/other && A=1 env B="c d" cargo test', },),)
              .toContain(`\`cd /home/me/other && ${RENTED_RUN}`,);
          },
        },),
        it({
          name: 'says so when no checkout holds the folder, as mvm run-commit copies only a checkout',
          fn: async function testOutside() {
            /**
             Note of work outside every checkout.
             */
            const note = await textOfNote({ command: 'cd /home/me && cargo test', },);
            expect(note,).toContain('copies only a git checkout',);
            expect(note,).not.toContain(RENTED_RUN,);
          },
        },),
        ...([
          ['mvm --backend libvirt run -- uname -a', '`mvm --backend beam run -- uname -a`',],
          ['MVM_BACKEND=podman mvm create box', '`MVM_BACKEND=beam mvm create box`',],
          ['mvm --backend=podman exec box -- cargo test', `\`${RENTED_RUN}'cargo test'\``,],
          ['journalctl --user --unit="a*"', '`systemctl --user list-units --all \'a*\'`',],
          ['journalctl -u "a*"', '`systemctl list-units --all \'a*\'`',],
          ['emulator -avd pixel', 'Beam machines have no KVM; a Google `n1` machine has `/dev/kvm` with nested virtualization',],
          ['podman build .', `\`${RENTED_RUN}'podman build .'\``,],
          ['rg needle', `\`${RENTED_RUN}'rg needle'\``,],
        ] as const).map(function placeCase([command, place,],) {
          return it({
            name: `says where ${command} can run instead`,
            fn: async function testPlace() {
              expect(await textOfNote({ command, },),).toContain(place,);
            },
          },);
        },),
        it({
          name: 'gives a git worktree add none while no other runs',
          fn: async function testAloneAdd() {
            expect((await noteOn({
              command: 'git worktree add x',
              load: {
                memory: LOADED_MEMORY,
                processes: {
                  '10': ['git', 'worktree', 'list',],
                  '11': ['bash', '-c', 'git worktree add y',],
                },
              },
            },)).note,).toBe(NO_NOTE,);
          },
        },),
        it({
          name: 'gives a git worktree add the note while another runs',
          fn: async function testSecondAdd() {
            expect(await textOfNote({
              command: 'git worktree add x',
              load: {
                memory: LOADED_MEMORY,
                processes: { '12': ['/usr/bin/git', '-C', '/repo', 'worktree', 'add', 'y',], },
              },
            },),).toContain('another `git worktree add` is running',);
          },
        },),
        it({
          name: 'gives no note, without failing, when the computer cannot be read',
          fn: async function testUnreadable() {
            /**
             Sources whose load probe fails.
             */
            const { sources, } = standInComputer({ memory: LOADED_MEMORY, },);
            expect(await noteBeforeHeavyWork({
              command: 'cargo test',
              cwd: CHECKOUT,
              sources: {
                ...sources,
                load: {
                  ...sources.load,
                  statfs: async function broken() {
                    throw new Error('stand-in failure',);
                  },
                  wait: async function broken() {
                    throw new Error('stand-in failure',);
                  },
                },
              },
            },),).toBe(NO_NOTE,);
          },
        },),
        it({
          name: 'goes on without a note at its bound when reading the computer never ends',
          fn: async function testHang() {
            /**
             Short bound of this case.
             */
            const deadlineMs = 200;
            /**
             Loaded stand-in whose probe never ends.
             */
            const { sources, } = standInComputer({ memory: LOADED_MEMORY, },);
            /**
             When the call started.
             */
            const started = performance.now();
            expect(await noteBeforeHeavyWork({
              command: 'cargo test',
              cwd: CHECKOUT,
              sources: {
                ...sources,
                deadlineMs,
                load: {
                  ...sources.load,
                  wait: async function never() {
                    await new Promise<void>(function neverSettles() {},);
                  },
                },
              },
            },),).toBe(NO_NOTE,);
            // A timer may fire a millisecond early by the clock read here.
            expect(performance.now() - started,).toBeGreaterThanOrEqual(deadlineMs - 1,);
          },
        },),
      ],
    },),
    describe({
      name: 'the note in Pi',
      children: [
        it({
          name: 'lets a heavy call on a loaded computer run and puts the note at the end of its result',
          fn: async function testPiLoaded() {
            /**
             Pi on a loaded computer.
             */
            const { sources, } = standInComputer({ memory: LOADED_MEMORY, },);
            /**
             The extension on that computer.
             */
            const pi = await piWithGuardrail(sources,);
            /**
             A test run.
             */
            const events = eventsOf({
              toolName: 'bash',
              input: { command: 'cargo test', },
              id: 'a',
            },);
            expect(await pi.call(events.call,),).toBeUndefined();
            /**
             Result the agent reads.
             */
            const result = await pi.result(events.result,);
            expect(textsOf(result,),).toHaveLength(2,);
            expect(textsOf(result,)[1],).toContain(RENTED_RUN,);
            expect(result.structuredContent,).toStrictEqual({ output: 'output', },);
          },
        },),
        it({
          name: 'leaves the result of the same call alone on an idle computer',
          fn: async function testPiIdle() {
            /**
             Pi on an idle computer.
             */
            const pi = await piWithGuardrail(standInComputer().sources,);
            /**
             A test run.
             */
            const events = eventsOf({
              toolName: 'bash',
              input: { command: 'cargo test', },
              id: 'a',
            },);
            await pi.call(events.call,);
            /**
             Result the agent reads.
             */
            const unchanged = await pi.result(events.result,);
            expect(textsOf(unchanged,),).toStrictEqual(['output',],);
          },
        },),
        ...([
          ['subagent', {
            agent: 'writer',
            task: 'run cargo test',
          },],
          ['read', { path: 'Cargo.toml', },],
          ['bash', { command: 'git commit --message x -- a.md', },],
          ['process', { action: 'list', },],
        ] as const).map(function noneCase([toolName, input,],) {
          return it({
            name: `gives ${toolName} ${JSON.stringify(input,)} none and never reads the computer for it`,
            fn: async function testPiNone() {
              /**
               A loaded computer.
               */
              const computer = standInComputer({ memory: LOADED_MEMORY, },);
              /**
               Pi on it.
               */
              const pi = await piWithGuardrail(computer.sources,);
              /**
               The call.
               */
              const events = eventsOf({
                toolName,
                input,
                id: 'a',
              },);
              await pi.call(events.call,);
              /**
               Result the agent reads.
               */
              const unchanged = await pi.result(events.result,);
              expect(textsOf(unchanged,),).toStrictEqual(['output',],);
              expect(computer.reads,).toStrictEqual([],);
            },
          },);
        },),
        it({
          name: 'gives the note of work started through the process tool',
          fn: async function testPiProcess() {
            /**
             Pi on a loaded computer.
             */
            const { sources, } = standInComputer({ memory: LOADED_MEMORY, },);
            /**
             The extension on that computer.
             */
            const pi = await piWithGuardrail(sources,);
            /**
             A build left running.
             */
            const events = eventsOf({
              toolName: 'process',
              input: {
                action: 'start',
                command: 'cargo build',
                // Relative to the session's folder, as a model may write it.
                cwd: 'package/x',
              },
              id: 'a',
            },);
            await pi.call(events.call,);
            expect(textsOf(await pi.result(events.result,),)[1],).toContain('cd package/x && cargo build',);
          },
        },),
        it({
          name: 'holds the note of a call a script makes for the result of the script',
          fn: async function testPiNested() {
            /**
             Pi on a loaded computer.
             */
            const { sources, } = standInComputer({ memory: LOADED_MEMORY, },);
            /**
             The extension on that computer.
             */
            const pi = await piWithGuardrail(sources,);
            /**
             The call the script makes.
             */
            const inner = eventsOf({
              toolName: 'bash',
              input: { command: 'cargo test', },
              id: 'outer/1',
              parentToolCallId: 'outer',
            },);
            /**
             The script's own result.
             */
            const outer = eventsOf({
              toolName: 'codemode',
              input: { code: '', },
              id: 'outer',
            },);
            await pi.call(inner.call,);
            /**
             Result the agent reads.
             */
            const unchanged = await pi.result(inner.result,);
            expect(textsOf(unchanged,),).toStrictEqual(['output',],);
            expect(textsOf(await pi.result(outer.result,),)[1],).toContain(RENTED_RUN,);
          },
        },),
        it({
          name: 'gives a refused call no note',
          fn: async function testPiRefused() {
            /**
             A loaded computer.
             */
            const computer = standInComputer({ memory: LOADED_MEMORY, },);
            /**
             Pi on it.
             */
            const pi = await piWithGuardrail(computer.sources,);
            /**
             A call the guard refuses, which also starts heavy work.
             */
            const events = eventsOf({
              toolName: 'bash',
              input: { command: 'cargo build && bun test', },
              id: 'a',
            },);
            expect(await pi.call(events.call,),).toMatchObject({ block: true, },);
            expect(computer.reads,).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
