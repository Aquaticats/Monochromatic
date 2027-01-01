/**
 Cases for every mvm tool handler, driven against a recorded backend.

 The handlers are reachable in production only through the bin entry, whose import starts
 a stdio server loop, so these cases import the built module that re-exports them. Each
 handler is called the way `mcp-stdio` calls it: with arguments its schema already
 accepted. That is the only way to observe the operations a handler chooses and the
 argument objects it builds without provisioning a real VM.

 The backend the handlers resolve through the CLI's registry is replaced for the whole
 file, so every case runs against {@link fakeBackend} and nothing reaches KVM or Hetzner.
 Cases therefore run one at a time: they share that one replacement, and its spies and
 its list belong to whichever case is running.
 */

import type {
  Backend,
  ExecResult,
  VmInfo,
} from '@monochromatic-dev/mvm-cli/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { ToolCallResult, ToolEntry, } from '@monochromatic-dev/mcp-stdio/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  BACKENDS,
  IncompleteListingError,
  createTool,
  destroyTool,
  execTool,
  leftoversTool,
  listTool,
  pullTool,
  pushTool,
  runTool,
  sizesTool,
  updateTool,
} from '../dist/final/node/exports-for-built-artifact-tests.mjs';

//region Fake backend: answers with fixed values and records what it was asked

/**
 Backend kind the replacement answers to.
 Hetzner is registered for every platform, so these cases never depend on the host
 supporting the libvirt backend.
 */
const FAKE_BACKEND_KIND = 'hetzner';

/**
 Result the fake reports for an executed command, formatted by the handlers under test.
 */
const EXEC_RESULT: ExecResult = {
  stdout: 'Linux dev-01',
  stderr: '',
  exitCode: 0,
};

/**
 Bytes the fake hands back for a pull, written to the host by the handler.
 */
const PULLED_BYTES = Buffer.from('guest file contents',);

/**
 Binary pull bytes with a NUL and a multibyte character, whose byte length differs
 from the decoded character count the MCP reply must not use.
 */
const PULLED_BINARY = Buffer.from([0x00, 0xC3, 0xB6, 0xE6, 0xBC, 0xA2, 0xFF, 0x0A,],);

/**
 The size line the fake's create answers with, standing for the line a real
 backend prints and returns for the same machine.
 */
const SIZE_LINE = 'size at least 2 vCPUs fits a stand-in machine';

/**
 The lines the fake's size listing answers with, standing for what a real backend
 builds from the same resolution a create runs.
 */
const SIZE_ROWS = [
  '* a stand-in type  <- the one a create would take',
  '  another stand-in type',
] as const;

/**
 VMs the fake reports from `list`.
 A listing case that needs a different shape stubs this operation for its own run, so no
 case has to change what another one sees.
 */
const LISTED_VMS: readonly VmInfo[] = [
  {
    name: 'dev-01',
    state: 'running',
  },
  {
    name: 'win-01',
    state: 'shut off',
  },
];

/**
 Backend whose operations resolve with fixed values and touch nothing.
 A case spies on the operations it expects and asserts the arguments the handler built.
 
 @returns Backend recording nothing on its own
 
 @example
 ```ts
 const create = ctx.sinon.spy(fakeBackend, 'create');
 ```
 */
function inertBackend(): Backend {
  return {
    create: async function create() {
      return { sizeLine: SIZE_LINE, };
    },
    clone: async function clone() {},
    destroy: async function destroy() {},
    destroyAll: async function destroyAll() {},
    list: async function list() {
      return LISTED_VMS;
    },
    leftovers: async function leftovers() {
      return [];
    },
    exec: async function exec() {
      return EXEC_RESULT;
    },
    run: async function run() {
      return {
        created: { sizeLine: SIZE_LINE, },
        result: EXEC_RESULT,
      };
    },
    pushFile: async function pushFile() {
      return '';
    },
    pullFile: async function pullFile() {
      return PULLED_BYTES;
    },
    sizes: async function sizes() {
      return { lines: [...SIZE_ROWS,], };
    },
    update: async function update() {},
    shell: async function shell() {},
  };
}

/**
 Backend every handler in this file resolves.
 */
const fakeBackend = inertBackend();

/**
 The registry entries as they were before this file replaced them, restored once the cases finish.
 One per kind, so the replacement is undone in full.
 */
const REAL_ENTRIES: Readonly<Record<string, (typeof BACKENDS)[keyof typeof BACKENDS]>> = Object.fromEntries(
  Object.keys(BACKENDS,)
    .map(function entryOf(kind,) {
      return [kind, BACKENDS[kind as keyof typeof BACKENDS],];
    },),
);

/**
 Points the handlers at {@link fakeBackend} for as long as the returned value lives.
 
 Every registered kind is replaced, not only the one these cases name. A handler call that
 reaches a kind this file left real is a call into this machine: on 2026-11-28 a run of this
 suite from a branch whose resolver still answered a default for an unnamed backend started a
 real libvirt template build on this host, because the case for a call naming no backend resolved
 to `libvirt`, the one kind whose real entry stood here. With every kind a stand-in, no case,
 and no branch's resolver, can reach a machine.
 
 @returns Disposable that puts the entries the CLI shipped back, including after a failed
   case, so the real loaders are never left replaced
 
 @example
 ```ts
 using registryEntries = fakeBackendInstalled();
 ```
 */
function fakeBackendInstalled(): Disposable {
  for (const [kind, real,] of Object.entries(REAL_ENTRIES,)) {
    BACKENDS[kind as keyof typeof BACKENDS] = {
      meta: real.meta,
      load: async function loadFakeBackend() {
        return fakeBackend;
      },
    };
  }
  return {
    [Symbol.dispose]() {
      for (const [kind, real,] of Object.entries(REAL_ENTRIES,)) {
        BACKENDS[kind as keyof typeof BACKENDS] = real;
      }
    },
  };
}

/**
 Message the first content item of a handler response carries, which is all a client reads.
 
 @param response - Result a tool handler answered with
 
 @returns Text of its single content item
 
 @throws When a handler answered with anything but text
 
 @example
 ```ts
 expect(firstText(await listTool.handler({}))).toBe('No VMs found.');
 ```
 */
function firstText(response: ToolCallResult,): string {
  const [first] = response.content;
  if ((first === undefined) || (first.type !== 'text'))
    throw new Error(`expected a single text content item, received "${String(first?.type,)}"`,);
  return first.text;
}

//endregion Fake backend

//region Handler calls that carry no usable argument

/**
 One handler call carrying no argument at all, per tool that extracts a required string.
 */
const MISSING_ARGUMENT_CASES: readonly { readonly tool: ToolEntry; }[] = [
  { tool: execTool, },
  { tool: runTool, },
  { tool: createTool, },
  { tool: pushTool, },
  { tool: pullTool, },
];

/**
 One handler call whose named argument carries a number where the tool requires a string,
 one case per extraction site in the five tools that validate their strings at runtime.
 */
const SPOILED_ARGUMENT_CASES: readonly {
  readonly tool: ToolEntry;
  readonly argument: string;
  readonly args: Readonly<Record<string, unknown>>;
}[] = [
  {
    tool: execTool,
    argument: 'name',
    args: {
      name: 1,
      command: 'uname -a',
    },
  },
  {
    tool: execTool,
    argument: 'command',
    args: {
      name: 'dev-01',
      command: 1,
    },
  },
  {
    tool: runTool,
    argument: 'command',
    args: { command: 1, },
  },
  {
    tool: createTool,
    argument: 'name',
    args: { name: 1, },
  },
  {
    tool: pushTool,
    argument: 'name',
    args: {
      name: 1,
      hostPath: 'artifact.txt',
      guestPath: '/root/artifact.txt',
    },
  },
  {
    tool: pushTool,
    argument: 'hostPath',
    args: {
      name: 'dev-01',
      hostPath: 1,
      guestPath: '/root/artifact.txt',
    },
  },
  {
    tool: pushTool,
    argument: 'guestPath',
    args: {
      name: 'dev-01',
      hostPath: 'artifact.txt',
      guestPath: 1,
    },
  },
  {
    tool: pullTool,
    argument: 'name',
    args: {
      name: 1,
      guestPath: '/etc/hostname',
      hostPath: 'pulled-hostname.txt',
    },
  },
  {
    tool: pullTool,
    argument: 'guestPath',
    args: {
      name: 'dev-01',
      guestPath: 1,
      hostPath: 'pulled-hostname.txt',
    },
  },
  {
    tool: pullTool,
    argument: 'hostPath',
    args: {
      name: 'dev-01',
      guestPath: '/etc/hostname',
      hostPath: 1,
    },
  },
];

//endregion Handler calls that carry no usable argument

//region Handler calls that name no backend

/**
 One handler call per tool that resolves a backend, carrying the arguments its schema requires
 and no `backend` at all.

 The server validates arguments before dispatch, so a call like these is normally refused on the
 advertised schema; these cases are what a caller that skipped it meets, and they hold that the
 handler never resolves a backend the call did not name.
 */
const NO_BACKEND_CASES: readonly {
  readonly args: Readonly<Record<string, unknown>>;
  readonly tool: ToolEntry;
}[] = [
  { args: {}, tool: listTool, },
  { args: {}, tool: updateTool, },
  { args: {}, tool: sizesTool, },
  { args: { name: 'dev-01', }, tool: createTool, },
  { args: { name: 'dev-01', }, tool: destroyTool, },
  {
    args: {
      name: 'dev-01',
      command: 'uname -a',
    },
    tool: execTool,
  },
  { args: { command: 'uname -a', }, tool: runTool, },
  {
    args: {
      name: 'dev-01',
      hostPath: 'artifact.txt',
      guestPath: '/root/artifact.txt',
    },
    tool: pushTool,
  },
  {
    args: {
      name: 'dev-01',
      guestPath: '/etc/hostname',
      hostPath: 'pulled-hostname.txt',
    },
    tool: pullTool,
  },
];

//endregion Handler calls that name no backend

using registryEntry = fakeBackendInstalled();

await describe({
  name: 'mvm tool handlers',
  concurrency: 1,
  children: [
    //region Seam: the handlers resolve through the registry entries this file installs

    it({
      name: 'resolves its backend through the replacement registry entries',
      fn: async () => {
        // The handlers run from a bundle carrying its own copy of the CLI registry, so the
        // replacement only holds when it is installed on that same object. This case is the
        // positive control: without it, a case could reach a real backend unnoticed.
        /**
         Every kind of the replacement registry.
         */
        const kinds = Object.keys(BACKENDS,);
        expect(kinds.length,).toBeGreaterThan(0,);
        /**
         What each replacement entry loads, taken together so no case waits on a loop of awaits.
         */
        const loaded = await Promise.all(kinds.map(function loadEntry(kind,) {
          return BACKENDS[kind as keyof typeof BACKENDS].load();
        },));
        for (const [index, kind,] of kinds.entries()) {
          expect(BACKENDS[kind as keyof typeof BACKENDS],).toBeDefined();
          expect(loaded.at(index,),).toBe(fakeBackend,);
        }
      },
    },),

    it({
      name: 'replaces every kind there is, so no call can reach this machine',
      fn: async () => {
        // The case this rests on: a handler call naming a kind this file never installed would
        // load that kind's real backend, which is a call into this host.
        /**
         Every kind this host really has.
         */
        const kinds = Object.keys(REAL_ENTRIES,);
        /**
         What the replacement entry of each real kind loads, taken together so no
         case waits on a loop of awaits.
         */
        const loaded = await Promise.all(kinds.map(function loadEntry(kind,) {
          return BACKENDS[kind as keyof typeof BACKENDS].load();
        },));
        for (const [index, kind,] of kinds.entries()) {
          expect(kind in BACKENDS,).toBe(true,);
          expect(loaded.at(index,),).toBe(fakeBackend,);
        }
      },
    },),

    //endregion Seam

    //region Argument refusal: a client that bypassed the advertised schema

    ...MISSING_ARGUMENT_CASES.map(function mapMissingArgument(missingCase,) {
      return it({
        name: `${missingCase.tool.name} refuses a call carrying no arguments at all`,
        fn: async () => {
          let caught: unknown;
          try {
            await missingCase.tool.handler({},);
          }
          catch (error: unknown) {
            caught = error;
          }

          // The server validates arguments before dispatch, so this branch is reachable
          // only by a caller that skipped the schema. It must still stop here rather than
          // hand `undefined` to a backend.
          expect(caught,).toBeInstanceOf(TypeError,);
          expect(caughtValueText(caught,),).toBe(
            'Required MCP tool argument must be a string.',
          );
        },
      },);
    },),

    ...SPOILED_ARGUMENT_CASES.map(function mapSpoiledArgument(spoiledCase,) {
      return it({
        name: `${spoiledCase.tool.name} refuses a call whose ${spoiledCase.argument} is not a string`,
        fn: async () => {
          let caught: unknown;
          try {
            await spoiledCase.tool.handler(spoiledCase.args,);
          }
          catch (error: unknown) {
            caught = error;
          }

          expect(caught,).toBeInstanceOf(TypeError,);
          expect(caughtValueText(caught,),).toBe(
            'Required MCP tool argument must be a string.',
          );
        },
      },);
    },),

    //endregion Argument refusal

    //region No backend named: the refusal names the argument, and no backend is resolved

    ...NO_BACKEND_CASES.map(function mapNoBackend(noBackendCase,) {
      return it({
        name: `${noBackendCase.tool.name} refuses a call that names no backend`,
        fn: async () => {
          const response = await noBackendCase.tool.handler(noBackendCase.args,);

          expect(response.isError,).toBe(true,);
          expect(firstText(response,),).toContain('no backend named',);
          // Naming the argument is what tells a caller which field to fill in; the kinds are
          // what it may write there.
          expect(firstText(response,),).toContain('backend',);
          for (const kind of Object.keys(BACKENDS,)) {
            expect(firstText(response,),).toContain(kind,);
          }
        },
      },);
    },),

    it({
      name: 'refuses an empty backend argument rather than filling it in',
      fn: async () => {
        // A client that sends the argument empty has named no backend, and the variable a
        // server process inherited is not that client's choice.
        const response = await listTool.handler({ backend: '', },);

        expect(response.isError,).toBe(true,);
        expect(firstText(response,),).toContain('no backend named',);
      },
    },),

    //endregion No backend named

    //region create_vm: create fresh or clone, and what each path forwards

    describe({
      name: createTool.name,
      children: [
        it({
          name: 'creates with only the name when no optional argument is given',
          fn: async ctx => {
            const create = ctx.sinon.spy(fakeBackend, 'create',);
            const clone = ctx.sinon.spy(fakeBackend, 'clone',);

            const response = await createTool.handler({
              name: 'dev-01',
              backend: FAKE_BACKEND_KIND,
            },);

            expect(create.callCount,).toBe(1,);
            // Absent optionals must not be forwarded as explicit `undefined`: a backend
            // that distinguishes "passed" from "absent" would take the wrong default.
            // The tool offers `server_type`, so a refusal from the create path names it.
            expect(create.firstCall.args,).toEqual([{
              name: 'dev-01',
              overrideFlag: '`server_type`',
            },],);
            expect(clone.callCount,).toBe(0,);
            expect(firstText(response,),).toBe(
              `VM dev-01 created and started.\n${SIZE_LINE}\nUse exec_in_vm to run commands inside it.`,
            );
          },
        },),
        it({
          name: 'forwards image, server_type and location under the backend argument names',
          fn: async ctx => {
            const create = ctx.sinon.spy(fakeBackend, 'create',);

            await createTool.handler({
              name: 'web-01',
              image: 'fedora',
              server_type: 'cx23',
              location: 'fsn1,nbg1',
              backend: FAKE_BACKEND_KIND,
            },);

            // The tool's snake_case argument names map to the backend's camelCase ones.
            expect(create.callCount,).toBe(1,);
            expect(create.firstCall.args,).toEqual([{
              name: 'web-01',
              image: 'fedora',
              serverType: 'cx23',
              location: 'fsn1,nbg1',
              overrideFlag: '`server_type`',
            },],);
          },
        },),
        it({
          name: 'clones from the named source instead of creating',
          fn: async ctx => {
            const create = ctx.sinon.spy(fakeBackend, 'create',);
            const clone = ctx.sinon.spy(fakeBackend, 'clone',);

            const response = await createTool.handler({
              name: 'web-02',
              from: 'web-01',
              backend: FAKE_BACKEND_KIND,
            },);

            expect(clone.callCount,).toBe(1,);
            expect(clone.firstCall.args,).toEqual([{
              destination: 'web-02',
              source: 'web-01',
            },],);
            expect(create.callCount,).toBe(0,);
            expect(firstText(response,),).toBe(
              'VM web-02 created (cloned from web-01) and started. Use exec_in_vm to run commands inside it.',
            );
          },
        },),
        it({
          name: 'refuses server_type beside a source machine instead of dropping it',
          fn: async ctx => {
            const create = ctx.sinon.spy(fakeBackend, 'create',);
            const clone = ctx.sinon.spy(fakeBackend, 'clone',);

            const response = await createTool.handler({
              name: 'web-03',
              from: 'web-01',
              image: 'fedora',
              server_type: 'cx23',
              backend: FAKE_BACKEND_KIND,
            },);

            // A clone boots its source's own disk and keeps its size, so a size named
            // for it cannot be honoured. Refusing says so and names both words a clone's
            // size can be named by; dropping it would hand back a machine of another size.
            expect(create.callCount,).toBe(0,);
            expect(clone.callCount,).toBe(0,);
            expect(firstText(response,),).toContain('cx23',);
            expect(firstText(response,),).toContain('MVM_OVH_FLAVOR',);
            expect(firstText(response,),).toContain('MVM_HCLOUD_SERVER_TYPE',);
          },
        },),
        it({
          name: 'refuses image beside a source machine instead of dropping it',
          fn: async ctx => {
            const create = ctx.sinon.spy(fakeBackend, 'create',);
            const clone = ctx.sinon.spy(fakeBackend, 'clone',);

            const response = await createTool.handler({
              name: 'web-08',
              from: 'web-01',
              image: 'fedora',
              backend: FAKE_BACKEND_KIND,
            },);

            // A clone boots its source's own disk, so an image named for it cannot be
            // honoured. Refusing says so; dropping it would leave the caller believing
            // the clone took the image.
            expect(create.callCount,).toBe(0,);
            expect(clone.callCount,).toBe(0,);
            expect(firstText(response,),).toContain('fedora',);
            expect(firstText(response,),).toContain('`image`',);
          },
        },),
        it({
          name: 'refuses location beside a source machine instead of dropping it',
          fn: async ctx => {
            const create = ctx.sinon.spy(fakeBackend, 'create',);
            const clone = ctx.sinon.spy(fakeBackend, 'clone',);

            const response = await createTool.handler({
              name: 'web-09',
              from: 'web-01',
              location: 'fsn1',
              backend: FAKE_BACKEND_KIND,
            },);

            // A clone carries no location of its own, so a location named for it cannot
            // be honoured. Refusing says so; dropping it would leave the caller believing
            // the clone went to the named place.
            expect(create.callCount,).toBe(0,);
            expect(clone.callCount,).toBe(0,);
            expect(firstText(response,),).toContain('fsn1',);
            expect(firstText(response,),).toContain('`location`',);
          },
        },),
        it({
          name: 'refuses a floor beside a source machine instead of dropping the floor',
          fn: async ctx => {
            const create = ctx.sinon.spy(fakeBackend, 'create',);
            const clone = ctx.sinon.spy(fakeBackend, 'clone',);

            const response = await createTool.handler({
              name: 'web-04',
              from: 'web-01',
              vcpus: 2,
              memory: 4,
              backend: FAKE_BACKEND_KIND,
            },);

            // A clone boots its source's size, so the floors cannot be honoured. Refusing
            // says so; dropping them would hand back a machine smaller than the caller asked for.
            expect(create.callCount,).toBe(0,);
            expect(clone.callCount,).toBe(0,);
            expect(firstText(response,),).toContain('keeps the source size',);
            expect(firstText(response,),).toContain('at least 2 vCPUs',);
            expect(firstText(response,),).toContain('at least 4 GiB of memory',);
          },
        },),
        it({
          name: 'creates a sized machine when the caller asks for floors and no source',
          fn: async ctx => {
            const create = ctx.sinon.spy(fakeBackend, 'create',);

            await createTool.handler({
              name: 'web-05',
              vcpus: 2,
              memory: 4,
              backend: FAKE_BACKEND_KIND,
            },);

            expect(create.callCount,).toBe(1,);
            expect(create.firstCall.args,).toEqual([{
              name: 'web-05',
              vcpus: 2,
              memoryGiB: 4,
              overrideFlag: '`server_type`',
            },],);
          },
        },),
        it({
          name: 'forwards the disk floor the caller asked for',
          fn: async ctx => {
            const create = ctx.sinon.spy(fakeBackend, 'create',);

            await createTool.handler({
              name: 'web-disk',
              disk_gib: 100,
              backend: FAKE_BACKEND_KIND,
            },);

            expect(create.callCount,).toBe(1,);
            expect(create.firstCall.args,).toEqual([{
              name: 'web-disk',
              diskGiB: 100,
              overrideFlag: '`server_type`',
            },],);
          },
        },),
        it({
          name: 'forwards the network mode the caller asked for',
          fn: async ctx => {
            const create = ctx.sinon.spy(fakeBackend, 'create',);

            await createTool.handler({
              name: 'quiet-01',
              network: 'none',
              backend: FAKE_BACKEND_KIND,
            },);

            // The mode reaches the backend's create, which is where the libvirt backend
            // hands it to the domain definition and a rented machine refuses it.
            expect(create.callCount,).toBe(1,);
            expect(create.firstCall.args,).toEqual([{
              name: 'quiet-01',
              network: 'none',
              overrideFlag: '`server_type`',
            },],);
          },
        },),
        it({
          name: 'omits the network mode when the caller named none',
          fn: async ctx => {
            const create = ctx.sinon.spy(fakeBackend, 'create',);

            await createTool.handler({
              name: 'web-06',
              backend: FAKE_BACKEND_KIND,
            },);

            const [arguments_,] = create.firstCall.args;
            // Absent, not an explicit `undefined`: the default network device is the
            // backend's own to apply, and a backend that cannot take the mode must not
            // be told a caller asked for one.
            expect(Object.hasOwn(arguments_, 'network',),).toBe(false,);
          },
        },),
        it({
          name: 'refuses no network device beside a source machine instead of dropping it',
          fn: async ctx => {
            const create = ctx.sinon.spy(fakeBackend, 'create',);
            const clone = ctx.sinon.spy(fakeBackend, 'clone',);

            const response = await createTool.handler({
              name: 'web-07',
              from: 'web-01',
              network: 'none',
              backend: FAKE_BACKEND_KIND,
            },);

            // A clone's definition takes the user-mode interface every guest got before
            // this argument existed, so the ask cannot be honoured. Refusing says so and
            // names both ways on; dropping it would hand back a machine that reaches the
            // network while the caller asked for one that cannot.
            expect(create.callCount,).toBe(0,);
            expect(clone.callCount,).toBe(0,);
            expect(response.isError,).toBe(true,);
            expect(firstText(response,),).toContain('web-01',);
            expect(firstText(response,),).toContain('network device',);
          },
        },),
      ],
    },),

    //region destroy_vm: one VM or every VM

    describe({
      name: destroyTool.name,
      children: [
        it({
          name: 'destroys the named VM alone',
          fn: async ctx => {
            const destroy = ctx.sinon.spy(fakeBackend, 'destroy',);
            const destroyAll = ctx.sinon.spy(fakeBackend, 'destroyAll',);

            const response = await destroyTool.handler({
              name: 'dev-01',
              backend: FAKE_BACKEND_KIND,
            },);

            expect(destroy.callCount,).toBe(1,);
            expect(destroy.firstCall.args,).toEqual([{ word: 'dev-01', },],);
            expect(destroyAll.callCount,).toBe(0,);
            expect(firstText(response,),).toBe('VM dev-01 destroyed.',);
          },
        },),
        it({
          name: 'with a prefix destroys only the machine whose name begins it',
          fn: async ctx => {
            const destroy = ctx.sinon.spy(fakeBackend, 'destroy',);
            const destroyAll = ctx.sinon.spy(fakeBackend, 'destroyAll',);

            const response = await destroyTool.handler({
              all: true,
              prefix: 'dev-',
              backend: FAKE_BACKEND_KIND,
            },);

            expect(destroy.callCount,).toBe(1,);
            expect(destroy.firstCall.args,).toEqual([{ word: 'dev-01', },],);
            expect(destroyAll.callCount,).toBe(0,);
            expect(response.isError,).toBeUndefined();
          },
        },),
        it({
          name: 'goes on after one destroy fails and names every machine that may still stand with its provider\'s words',
          fn: async ctx => {
            ctx.sinon.stub(fakeBackend, 'list',).resolves([
              { name: 'dev-01', state: 'running', },
              { name: 'dev-02', state: 'running', },
              { name: 'dev-03', state: 'running', },
            ],);
            const destroy = ctx.sinon.stub(fakeBackend, 'destroy',)
              .callsFake(async function destroy(target,) {
                if (target.word === 'dev-01')
                  throw new Error('provider says dev-01 is stuck',);
                if (target.word === 'dev-03')
                  throw new Error('provider says dev-03 is stuck',);
              },);

            const response = await destroyTool.handler({
              all: true,
              prefix: 'dev-',
              backend: FAKE_BACKEND_KIND,
            },);

            expect(destroy.callCount,).toBe(3,);
            expect(response.isError,).toBe(true,);
            expect(firstText(response,),).toContain('dev-01',);
            expect(firstText(response,),).toContain('provider says dev-01 is stuck',);
            expect(firstText(response,),).toContain('dev-03',);
            expect(firstText(response,),).toContain('provider says dev-03 is stuck',);
            expect(firstText(response,),).not.toContain('dev-02',);
          },
        },),
        it({
          name: 'with a prefix ends what it could list when one provider\'s listing fails, then names the missing listing',
          fn: async ctx => {
            ctx.sinon.stub(fakeBackend, 'list',).rejects(new IncompleteListingError({
              machines: [
                { name: 'dev-01', state: 'running', },
                { name: 'win-01', state: 'running', },
              ],
              unavailable: 'Mac (utm)',
            },),);
            const destroy = ctx.sinon.spy(fakeBackend, 'destroy',);

            const response = await destroyTool.handler({
              all: true,
              prefix: 'dev-',
              backend: FAKE_BACKEND_KIND,
            },);

            expect(destroy.callCount,).toBe(1,);
            expect(destroy.firstCall.args,).toEqual([{ word: 'dev-01', },],);
            expect(response.isError,).toBe(true,);
            expect(firstText(response,),).toContain('Mac (utm)',);
            expect(firstText(response,),).toContain('may still stand',);
          },
        },),
        it({
          name: 'refuses an empty prefix match when a listing was incomplete',
          fn: async ctx => {
            ctx.sinon.stub(fakeBackend, 'list',).rejects(new IncompleteListingError({
              machines: [{ name: 'win-01', state: 'running', },],
              unavailable: 'Mac (utm)',
            },),);
            const destroy = ctx.sinon.spy(fakeBackend, 'destroy',);

            const response = await destroyTool.handler({
              all: true,
              prefix: 'dev-',
              backend: FAKE_BACKEND_KIND,
            },);

            expect(destroy.callCount,).toBe(0,);
            expect(response.isError,).toBe(true,);
            expect(firstText(response,),).toContain('Mac (utm)',);
          },
        },),
        it({
          name: 'a bare all ends nothing when a listing was incomplete',
          fn: async ctx => {
            ctx.sinon.stub(fakeBackend, 'list',).rejects(new IncompleteListingError({
              machines: [{ name: 'dev-01', state: 'running', },],
              unavailable: 'Mac (utm)',
            },),);
            const destroy = ctx.sinon.spy(fakeBackend, 'destroy',);

            const response = await destroyTool.handler({
              all: true,
              backend: FAKE_BACKEND_KIND,
            },);

            expect(destroy.callCount,).toBe(0,);
            expect(response.isError,).toBe(true,);
          },
        },),
        it({
          name: 'a bare all ends nothing, names every machine that stands and gives both ways on',
          fn: async ctx => {
            const destroy = ctx.sinon.spy(fakeBackend, 'destroy',);
            const destroyAll = ctx.sinon.spy(fakeBackend, 'destroyAll',);

            const response = await destroyTool.handler({
              all: true,
              backend: FAKE_BACKEND_KIND,
            },);

            expect(destroy.callCount,).toBe(0,);
            expect(destroyAll.callCount,).toBe(0,);
            expect(response.isError,).toBe(true,);
            expect(firstText(response,),).toContain('dev-01',);
            expect(firstText(response,),).toContain('win-01',);
            expect(firstText(response,),).toContain('prefix',);
            expect(firstText(response,),).toContain('no_enforce_one_round',);
          },
        },),
        it({
          name: 'destroys every VM when all is true and no_enforce_one_round is true',
          fn: async ctx => {
            const destroy = ctx.sinon.spy(fakeBackend, 'destroy',);
            const destroyAll = ctx.sinon.spy(fakeBackend, 'destroyAll',);

            const response = await destroyTool.handler({
              all: true,
              no_enforce_one_round: true,
              backend: FAKE_BACKEND_KIND,
            },);

            expect(destroyAll.callCount,).toBe(1,);
            expect(destroy.callCount,).toBe(0,);
            expect(firstText(response,),).toBe('All VMs destroyed.',);
          },
        },),
      ],
    },),

    //endregion destroy_vm

    //region exec_in_vm and run_in_vm: commands inside VMs

    describe({
      name: execTool.name,
      children: [
        it({
          name: 'wraps the command line for a machine run-commit made',
          fn: async ctx => {
            const exec = ctx.sinon.spy(fakeBackend, 'exec',);
            /**
             Folder holding this case's provider records.
             */
            const records = join(
              await mkdtemp(join(scratchRoot(), 'mcp-mvm-exec-records-',),),
              'provider-records',
            );
            await mkdir(records, { recursive: true, },);
            await writeFile(
              join(records, 'dev-01.json',),
              JSON.stringify({
                attempt: 'attempt-1',
                commandUser: 'root',
                createdAt: '2027-01-01T12:00:00+00:00',
                name: 'dev-01',
                pid: 1,
                processStart: '1',
                provider: 'beam',
                state: 'ready',
                version: 1,
              },),
            );
            /**
             Prior value of the records-folder variable.
             */
            const prior = process.env.MVM_PROVIDER_RECORDS_DIR;
            process.env.MVM_PROVIDER_RECORDS_DIR = records;
            /**
             Restores the records-folder variable when this scope ends.
             */
            using _recordsEnvironment: Disposable = {
              [Symbol.dispose]() {
                if (prior === undefined)
                  Reflect.deleteProperty(process.env, 'MVM_PROVIDER_RECORDS_DIR',);
                else
                  process.env.MVM_PROVIDER_RECORDS_DIR = prior;
              },
            };
            await execTool.handler({
              name: 'dev-01',
              command: 'id --user --name; pwd',
              backend: FAKE_BACKEND_KIND,
            },);
            expect(exec.callCount,).toBe(1,);
            const [arguments_,] = exec.firstCall.args;
            expect(arguments_.name,).toBe('dev-01',);
            expect(arguments_.words,).toHaveLength(1,);
            expect(arguments_.words[0],).toContain('mvm cannot run the command as root in /root/mvm-run-commit/repository: the checkout is missing',);
            expect(arguments_.words[0],).toContain('id --user --name; pwd',);
          },
        },),
        it({
          name: 'runs the command in the named VM and formats the result',
          fn: async ctx => {
            const exec = ctx.sinon.spy(fakeBackend, 'exec',);

            const response = await execTool.handler({
              name: 'dev-01',
              command: 'uname -a',
              backend: FAKE_BACKEND_KIND,
            },);

            expect(exec.callCount,).toBe(1,);
            expect(exec.firstCall.args,).toEqual([{
              words: ['uname -a',],
              name: 'dev-01',
            },],);
            expect(firstText(response,),).toBe('stdout:\nLinux dev-01\n\nexit code: 0',);
          },
        },),
      ],
    },),

    describe({
      name: runTool.name,
      children: [
        it({
          name: 'forwards from when the caller named a source VM',
          fn: async ctx => {
            const run = ctx.sinon.spy(fakeBackend, 'run',);

            await runTool.handler({
              command: 'uname -a',
              from: 'base-01',
              backend: FAKE_BACKEND_KIND,
            },);

            expect(run.callCount,).toBe(1,);
            expect(run.firstCall.args,).toEqual([{
              words: ['uname -a',],
              from: 'base-01',
            },],);
          },
        },),
        it({
          name: 'omits from when the caller named no source VM, and carries the size line in its answer',
          fn: async ctx => {
            const run = ctx.sinon.spy(fakeBackend, 'run',);

            const response = await runTool.handler({
              command: 'uname -a',
              backend: FAKE_BACKEND_KIND,
            },);

            expect(run.callCount,).toBe(1,);
            const [arguments_,] = run.firstCall.args;
            expect(arguments_,).toEqual({ words: ['uname -a',], },);
            // The create-fresh path is selected by the absence of `from`, not by an
            // explicit `undefined`, so the key must not be there at all.
            expect(Object.hasOwn(arguments_, 'from',),).toBe(false,);
            // The answer names the machine the command ran in, above its output.
            expect(firstText(response,),).toBe(
              `${SIZE_LINE}\n\nstdout:\nLinux dev-01\n\nexit code: 0`,
            );
          },
        },),
        it({
          name: 'carries the notes of the machine above the output of the command',
          fn: async ctx => {
            ctx.sinon.stub(fakeBackend, 'run',).resolves({
              created: {
                notes: ['its commands run as an ordinary account',],
                sizeLine: SIZE_LINE,
              },
              machineGone: true,
              result: {
                exitCode: 0,
                stderr: '',
                stdout: 'Linux dev-01',
              },
            },);

            const response = await runTool.handler({
              command: 'uname -a',
              backend: FAKE_BACKEND_KIND,
            },);

            expect(firstText(response,),).toBe(
              `${SIZE_LINE}\nits commands run as an ordinary account\n\nstdout:\nLinux dev-01\n\nexit code: 0`,
            );
          },
        },),
        it({
          name: 'forwards the floors a fresh one-shot run asked for',
          fn: async ctx => {
            const run = ctx.sinon.spy(fakeBackend, 'run',);

            await runTool.handler({
              command: 'nproc',
              vcpus: 2,
              memory: 4,
              backend: FAKE_BACKEND_KIND,
            },);

            // The floors reach the backend's run, which is where each backend hands them
            // to the create that makes the machine.
            expect(run.callCount,).toBe(1,);
            expect(run.firstCall.args,).toEqual([{
              words: ['nproc',],
              vcpus: 2,
              memoryGiB: 4,
            },],);
          },
        },),
        it({
          name: 'forwards the network mode the caller asked for',
          fn: async ctx => {
            const run = ctx.sinon.spy(fakeBackend, 'run',);

            await runTool.handler({
              command: 'getent hosts example.com',
              network: 'none',
              backend: FAKE_BACKEND_KIND,
            },);

            expect(run.callCount,).toBe(1,);
            expect(run.firstCall.args,).toEqual([{
              words: ['getent hosts example.com',],
              network: 'none',
            },],);
          },
        },),
        it({
          name: 'refuses no network device beside a source machine instead of dropping it',
          fn: async ctx => {
            const run = ctx.sinon.spy(fakeBackend, 'run',);

            const response = await runTool.handler({
              command: 'uname -a',
              from: 'base-01',
              network: 'none',
              backend: FAKE_BACKEND_KIND,
            },);

            expect(run.callCount,).toBe(0,);
            expect(response.isError,).toBe(true,);
            expect(firstText(response,),).toContain('base-01',);
            expect(firstText(response,),).toContain('network device',);
          },
        },),
      ],
    },),

    //endregion exec_in_vm and run_in_vm

    //region list_vms and update_templates: the two tools that take no required argument

    describe({
      name: listTool.name,
      children: [
        it({
          name: 'reports that no VMs were found when the backend lists none',
          fn: async ctx => {
            // The empty branch is this case's own state rather than the fake's default.
            ctx.sinon.stub(fakeBackend, 'list',).resolves([],);

            const response = await listTool.handler({ backend: FAKE_BACKEND_KIND, },);

            expect(firstText(response,),).toBe('No VMs found.',);
          },
        },),
        it({
          name: 'returns readable machines with an error status when the provider response was incomplete',
          fn: async ctx => {
            const failure = new IncompleteListingError({
              machines: [{ name: 'dev-01', state: 'running', },],
              unavailable: 'one region',
            },);
            ctx.sinon.stub(fakeBackend, 'list',).rejects(failure,);
            const response = await listTool.handler({ backend: FAKE_BACKEND_KIND, },);
            expect(response.isError,).toBe(true,);
            expect(firstText(response,),).toContain('listing incomplete',);
            expect(firstText(response,),).toContain('dev-01: running',);
            expect(firstText(response,),).not.toContain('No VMs found',);
          },
        },),
        it({
          name: 'forwards a host alias to the backend listing',
          fn: async ctx => {
            const list = ctx.sinon.spy(fakeBackend, 'list',);
            await listTool.handler({ backend: FAKE_BACKEND_KIND, host: 'a-host', },);
            const [arguments_,] = list.firstCall.args;
            expect(arguments_,).toEqual({ host: 'a-host', },);
          },
        },),
        it({
          name: 'reports one name and state line per listed VM',
          fn: async () => {
            const response = await listTool.handler({ backend: FAKE_BACKEND_KIND, },);

            expect(firstText(response,),).toBe('dev-01: running\nwin-01: shut off',);
          },
        },),
      ],
    },),

    describe({
      name: leftoversTool.name,
      children: [
        it({
          name: 'forwards a host alias to the backend leftovers',
          fn: async ctx => {
            const leftovers = ctx.sinon.spy(fakeBackend, 'leftovers',);
            const response = await leftoversTool.handler({ backend: FAKE_BACKEND_KIND, host: 'a-host', },);
            const [arguments_,] = leftovers.firstCall.args;
            expect(arguments_,).toEqual({ host: 'a-host', },);
            expect(firstText(response,),).toBe('No leftovers found.',);
          },
        },),
      ],
    },),

    describe({
      name: updateTool.name,
      children: [
        it({
          name: 'reports success after the backend refreshed its images',
          fn: async ctx => {
            const update = ctx.sinon.spy(fakeBackend, 'update',);

            const response = await updateTool.handler({ backend: FAKE_BACKEND_KIND, },);

            expect(update.callCount,).toBe(1,);
            expect(firstText(response,),).toBe('Templates updated successfully.',);
          },
        },),
      ],
    },),

    describe({
      name: sizesTool.name,
      children: [
        it({
          name: 'answers with the lines the backend builds for the same arguments',
          fn: async ctx => {
            const sizes = ctx.sinon.spy(fakeBackend, 'sizes',);

            const response = await sizesTool.handler({
              vcpus: 2,
              memory: 4,
              backend: FAKE_BACKEND_KIND,
            },);

            expect(sizes.callCount,).toBe(1,);
            // The tool forwards the two floors and nothing it was not given.
            const [arguments_,] = sizes.firstCall.args;
            expect(arguments_,).toEqual({
              memoryGiB: 4,
              vcpus: 2,
              overrideFlag: '`server_type`',
            },);
            expect(firstText(response,),).toBe(SIZE_ROWS.join('\n',),);
          },
        },),
        it({
          name: 'forwards the disk floor to the size listing',
          fn: async ctx => {
            const sizes = ctx.sinon.spy(fakeBackend, 'sizes',);

            await sizesTool.handler({
              disk_gib: 100,
              backend: FAKE_BACKEND_KIND,
            },);

            expect(sizes.callCount,).toBe(1,);
            expect(sizes.firstCall.args,).toEqual([{
              diskGiB: 100,
              overrideFlag: '`server_type`',
            },],);
          },
        },),
        it({
          name: 'forwards a named size, a location and an image as the backend reads them',
          fn: async ctx => {
            const sizes = ctx.sinon.spy(fakeBackend, 'sizes',);

            await sizesTool.handler({
              server_type: 'cx23',
              location: 'fsn1',
              image: 'ubuntu',
              backend: FAKE_BACKEND_KIND,
            },);

            const [arguments_,] = sizes.firstCall.args;
            expect(arguments_,).toEqual({
              image: 'ubuntu',
              location: 'fsn1',
              serverType: 'cx23',
              overrideFlag: '`server_type`',
            },);
          },
        },),
      ],
    },),

    //endregion list_vms and update_templates

    //region push_to_vm and pull_from_vm: file transfer

    describe({
      name: pushTool.name,
      children: [
        it({
          name: 'pushes the named host file to the named guest path',
          fn: async ctx => {
            const pushFile = ctx.sinon.stub(fakeBackend, 'pushFile',).resolves('/root/artifact.txt',);

            const response = await pushTool.handler({
              name: 'dev-01',
              hostPath: 'artifact.txt',
              guestPath: '/root/artifact.txt',
              backend: FAKE_BACKEND_KIND,
            },);

            expect(pushFile.callCount,).toBe(1,);
            expect(pushFile.firstCall.args,).toEqual([{
              name: 'dev-01',
              hostPath: 'artifact.txt',
              guestPath: '/root/artifact.txt',
            },],);
            expect(firstText(response,),).toBe(
              'Pushed artifact.txt -> /root/artifact.txt in VM dev-01',
            );
          },
        },),
        it({
          name: 'adds where the guest finds the file when the backend reports another path',
          fn: async ctx => {
            /**
             Guest path the stand-in backend reports for a shared-mount push.
             */
            const RESOLVED_GUEST_PATH = '/mnt/shared/artifact.txt';
            ctx.sinon.stub(fakeBackend, 'pushFile',).resolves(RESOLVED_GUEST_PATH,);

            const response = await pushTool.handler({
              name: 'dev-01',
              hostPath: 'artifact.txt',
              guestPath: '/root/artifact.txt',
              backend: FAKE_BACKEND_KIND,
            },);

            expect(firstText(response,),).toBe(
              'Pushed artifact.txt -> /root/artifact.txt in VM dev-01. The guest finds it at /mnt/shared/artifact.txt',
            );
          },
        },),
        it({
          name: 'reports a backend push failure as an error response',
          fn: async ctx => {
            /**
             Error the stand-in backend throws from its push.
             */
            const failure = new Error('push refused by the stand-in',);
            ctx.sinon.stub(fakeBackend, 'pushFile',).rejects(failure,);

            const response = await pushTool.handler({
              name: 'dev-01',
              hostPath: 'artifact.txt',
              guestPath: '/root/artifact.txt',
              backend: FAKE_BACKEND_KIND,
            },);

            expect(response.isError,).toBe(true,);
            expect(firstText(response,),).toBe(`Error: ${failure.message}`,);
          },
        },),
      ],
    },),

    describe({
      name: pullTool.name,
      children: [
        it({
          name: 'writes the pulled bytes to the host path and reports their count',
          fn: async () => {
            /**
             Disposable directory this case writes the pulled file into.
             */
            const directory = await mkdtemp(join(scratchRoot(), 'mcp-mvm-pull-',),);
            /**
             Host path the handler is asked to write, inside the disposable directory.
             */
            const hostPath = join(directory, 'pulled.txt',);

            const response = await pullTool.handler({
              name: 'dev-01',
              guestPath: '/etc/hostname',
              hostPath,
              backend: FAKE_BACKEND_KIND,
            },);

            // The handler reads the guest path itself and only hands the backend the pair
            // it needs, so the host path never reaches the backend call.
            expect(await readFile(hostPath, 'utf8',),).toBe(PULLED_BYTES.toString('utf8',),);
            expect(firstText(response,),).toBe(
              `Pulled /etc/hostname -> ${hostPath} from VM dev-01 (${
                String(PULLED_BYTES.length,)
              } bytes)`,
            );
          },
        },),
        it({
          name: 'writes binary pull bytes exactly and reports their byte length',
          fn: async ctx => {
            /**
             Backend pull stand-in answering with bytes whose length differs from their decoded text length.
             */
            const pullFile = ctx.sinon.stub(fakeBackend, 'pullFile',).resolves(PULLED_BINARY,);
            /**
             Disposable directory this case writes the binary pull into.
             */
            const directory = await mkdtemp(join(scratchRoot(), 'mcp-mvm-pull-binary-',),);
            /**
             Host path the handler is asked to write, inside the disposable directory.
             */
            const hostPath = join(directory, 'binary.bin',);
            /**
             Windows guest path the reply must name as the source.
             */
            const guestPath = String.raw`C:\Temp\tool.bin`;

            const response = await pullTool.handler({
              name: 'dev-01',
              guestPath,
              hostPath,
              backend: FAKE_BACKEND_KIND,
            },);

            expect(pullFile.firstCall.args,).toEqual([{
              name: 'dev-01',
              guestPath,
            },],);
            expect(await readFile(hostPath,),).toEqual(PULLED_BINARY,);
            expect(PULLED_BINARY.length,).not.toBe(PULLED_BINARY.toString('utf8',).length,);
            expect(firstText(response,),).toBe(
              `Pulled ${guestPath} -> ${hostPath} from VM dev-01 (${
                String(PULLED_BINARY.length,)
              } bytes)`,
            );
          },
        },),
        it({
          name: 'reports a backend pull failure and creates no host file',
          fn: async ctx => {
            /**
             Error the stand-in backend throws from its pull.
             */
            const failure = new Error('pull refused by the stand-in',);
            ctx.sinon.stub(fakeBackend, 'pullFile',).rejects(failure,);
            /**
             Disposable directory this case leaves without a written file.
             */
            const directory = await mkdtemp(join(scratchRoot(), 'mcp-mvm-pull-failure-',),);
            /**
             Host path the failed pull must not create.
             */
            const hostPath = join(directory, 'absent.bin',);

            const response = await pullTool.handler({
              name: 'dev-01',
              guestPath: '/etc/hostname',
              hostPath,
              backend: FAKE_BACKEND_KIND,
            },);

            expect(response.isError,).toBe(true,);
            expect(firstText(response,),).toBe(`Error: ${failure.message}`,);
            expect(await readdir(directory,),).toEqual([],);
          },
        },),
      ],
    },),

    //endregion push_to_vm and pull_from_vm
  ],
},);
