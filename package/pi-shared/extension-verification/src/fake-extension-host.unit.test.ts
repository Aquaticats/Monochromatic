/**
 What one fake host records for every member of Pi's extension interface, and how
 a handler lookup answers.

 The member table below is typed as the interface's own keys, so a member Pi adds
 fails this file's type check until the host and this test both answer it.

 @module
 */

import type { ExtensionAPI, } from '@earendil-works/pi-coding-agent';
import type { Provider, } from '@earendil-works/pi-ai';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createFakeExtensionHost,
  type ExtensionEventName,
  type FakeExtensionHost,
  type FakeExtensionHostOptions,
  HandlerLookupError,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Members the host must answer, typed as the interface's own keys.

 @example
 ```ts
 expect(Object.keys(createFakeExtensionHost(options).api).sort()).toEqual(EXPECTED_MEMBERS);
 ```
 */
const EXPECTED_MEMBERS: Readonly<Record<keyof ExtensionAPI, true>> = {
  appendEntry: true,
  appendUsage: true,
  events: true,
  exec: true,
  getActiveTools: true,
  getAllTools: true,
  getCommands: true,
  getFlag: true,
  getMcpServers: true,
  getPendingNamespaces: true,
  getSessionName: true,
  getSettings: true,
  getThinkingLevel: true,
  on: true,
  registerCommand: true,
  registerEntryRenderer: true,
  registerFlag: true,
  registerMarkdownTransformer: true,
  registerMcpServer: true,
  registerMessageRenderer: true,
  registerPendingNamespace: true,
  registerProvider: true,
  registerShortcut: true,
  registerTool: true,
  registerToolRenderer: true,
  registerVirtualModel: true,
  sendMessage: true,
  sendUserMessage: true,
  setActiveTools: true,
  setLabel: true,
  setModel: true,
  setSessionName: true,
  setThinkingLevel: true,
  unregisterMcpServer: true,
  unregisterProvider: true,
  unregisterVirtualModel: true,
};

/**
 What every case here tells the host it cannot decide: the thinking level the two
 moved plugins' own fakes answered.
 */
const HOST_OPTIONS: FakeExtensionHostOptions = {
  thinkingLevel: 'off',
};

/**
 A tool definition as the extensions of 2026-12-01 registered one: the name the
 host reads, and a schema one case below inspects the way a plugin narrows it.
 */
const FIXTURE_TOOL = {
  name: 'fixture_tool',
  label: 'Fixture tool',
  description: 'A tool this test registers and reads back.',
  parameters: { properties: { question: { type: 'string', }, }, },
  execute: function execute(): Promise<never> {
    return Promise.reject(new Error('the fake host never calls a tool',),);
  },
};

/**
 A command's options, whose handler Pi types as answering a promise.
 */
const FIXTURE_COMMAND_OPTIONS: Parameters<ExtensionAPI['registerCommand']>[1] = {
  handler: function commandHandler(): Promise<void> {
    return Promise.resolve();
  },
};

/**
 A shortcut's options, as Pi declares them.
 */
const FIXTURE_SHORTCUT_OPTIONS: Parameters<ExtensionAPI['registerShortcut']>[1] = {
  description: 'fixture shortcut',
  handler: function shortcutHandler(): void {},
};

/**
 A flag's options, as Pi declares them.
 */
const FIXTURE_FLAG_OPTIONS: Parameters<ExtensionAPI['registerFlag']>[1] = {
  type: 'boolean',
  default: false,
};

/**
 A provider object that declares its own identity.
 */
const FIXTURE_PROVIDER = { id: 'openai-fast', } as unknown as Provider;

/**
 Settings a fake host can be told to answer.
 */
const FIXTURE_SETTINGS = { theme: 'dark', } as unknown as ReturnType<ExtensionAPI['getSettings']>;

/**
 An MCP server a fake host can be told to answer with.
 */
const FIXTURE_MCP_SERVERS = [{ name: 'jira', },] as unknown as ReturnType<ExtensionAPI['getMcpServers']>;

/**
 A model an extension asks the session to switch to.
 */
const FIXTURE_MODEL = { id: 'fixture', } as unknown as Parameters<ExtensionAPI['setModel']>[0];

/**
 A virtual model an extension registers.
 */
const FIXTURE_VIRTUAL_MODEL = {
  provider: 'openai-fast',
  id: 'fast',
} as unknown as Parameters<ExtensionAPI['registerVirtualModel']>[0];

/**
 A message renderer, as `advisor` registers one.
 */
function FIXTURE_MESSAGE_RENDERER(): undefined {
  return undefined;
}

/**
 An entry renderer, as `goal` registers one.
 */
function FIXTURE_ENTRY_RENDERER(): undefined {
  return undefined;
}

/**
 A tool renderer resolver, as this repository's plugins register one.
 */
function FIXTURE_TOOL_RENDERER(): undefined {
  return undefined;
}

/**
 A markdown transformer, which Pi types as answering the markdown it was given.
 */
function FIXTURE_TRANSFORMER(markdown: string,): string {
  return markdown;
}

/**
 Whether a value can be read by name.

 The host keeps a tool's parameter schema as `unknown`, because it records the
 definition Pi was given without naming any one tool's schema type, so a plugin
 narrows the schema with a guard of its own; the case below uses this one.

 @param value - value read out of a recorded tool

 @returns whether the value is a record

 @example
 ```ts
 isRecord({ properties: {} }); // true
 ```
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Reads whether one recorded tool's parameter schema declares a named parameter.

 This is the read `advisor`'s verification makes of its own tool: the schema's
 `properties` member holds one entry per parameter, so the presence of the name is
 the whole check.

 @param schema - the `parameters` member of a tool the host recorded

 @param parameterName - parameter the schema must declare

 @returns whether the schema declares the parameter

 @example
 ```ts
 declaresParameter({ schema: FIXTURE_TOOL.parameters, parameterName: 'question' });
 ```
 */
function declaresParameter(
  {
    schema,
    parameterName,
  }: {
    readonly schema: unknown;
    readonly parameterName: string;
  },
): boolean {
  if (!isRecord(schema,))
    return false;
  /**
   Schema with its members destructured, so the parameter map is read once.
   */
  const { properties, } = schema;
  if (!isRecord(properties,))
    return false;
  return parameterName in properties;
}

/**
 The config of an MCP server an extension registers.
 */
const FIXTURE_MCP_SERVER_CONFIG: Parameters<ExtensionAPI['registerMcpServer']>[1] = { url: 'https://example.invalid', };

/**
 A usage record an extension reports: the fields Pi's `UsageRecord` names, in the
 example the installed `docs/extensions.md` gives for `pi.appendUsage()`.

 The `usage` itself is left empty because no case here reads a token or cost count.
 */
const FIXTURE_USAGE = {
  kind: 'subagent',
  provider: 'openai',
  model: 'gpt-6',
  usage: {},
  note: 'explorer',
} as unknown as Parameters<ExtensionAPI['appendUsage']>[0];

//endregion Fixtures

//region Reading a failed lookup without a mutable local

/**
 What one handler lookup threw.

 @param host - the host to look a handler up in

 @param asked - the event the case asks for

 @returns the value the lookup threw

 @example
 ```ts
 const caught = thrownByLookup(host, { event: 'agent_settled' });
 ```
 */
function thrownByLookup(
  host: FakeExtensionHost,
  asked: {
    /** Event whose handler the case asks for. */
    readonly event: ExtensionEventName;
  },
): unknown {
  try {
    host.handlerFor(asked,);
    return NOTHING_THROWN;
  }
  catch (error: unknown) {
    return error;
  }
}

/**
 The value `thrownByLookup()` answers when the lookup threw nothing.

 @example
 ```ts
 expect(caught).toBe(NOTHING_THROWN);
 ```
 */
const NOTHING_THROWN = Symbol('the lookup threw nothing',);

//endregion Reading a failed lookup without a mutable local

await describe({
  name: createFakeExtensionHost.name,
  children: [
    //region The interface it answers

    it({
      name: 'answers every member the installed ExtensionAPI declares',
      fn: async function answersEveryMember(): Promise<void> {
        /**
         Members the host answers at run time.
         */
        const answered = Object.keys(createFakeExtensionHost(HOST_OPTIONS,).api,);

        expect(answered.toSorted(),).toEqual(Object.keys(EXPECTED_MEMBERS,).toSorted(),);
      },
    },),

    //endregion The interface it answers

    //region Registrations the list records

    it({
      name: 'records an event registration and the way back out of it',
      fn: async function recordsEventAndUnsubscribe(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        /**
         The way back out of the registration Pi answers with.
         */
        const unsubscribe = host.api.on(
          'agent_settled',
          function settled(): void {}
        );

        expect(host.registrations(),).toEqual(['event:agent_settled',],);

        unsubscribe();
        expect(host.registrations(),).toEqual([
          'event:agent_settled',
          'unevent:agent_settled',
        ],);
      },
    },),

    it({
      name: 'records one registration per handler, so a duplicate stays visible',
      fn: async function recordsBothDuplicateHandlers(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);

        host.api.on(
          'agent_settled',
          function first(): void {}
        );
        host.api.on(
          'agent_settled',
          function second(): void {},
        );

        expect(host.registrations(),).toEqual([
          'event:agent_settled',
          'event:agent_settled',
        ],);
        expect(host.handlersFor('agent_settled',),).toHaveLength(2,);
      },
    },),

    it({
      name: 'records a tool under the name it is registered with, and keeps the definition',
      fn: async function recordsTool(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        host.api.registerTool(FIXTURE_TOOL,);

        expect(host.registrations(),).toEqual(['tool:fixture_tool',],);
        expect(host.tools(),).toEqual([FIXTURE_TOOL,],);
      },
    },),

    it({
      name: 'keeps the parameter schema of a registered tool, so a plugin can read one parameter out of it',
      fn: async function keepsTheParameterSchema(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        host.api.registerTool(FIXTURE_TOOL,);
        /**
         Tool the host recorded, read the way a plugin's own check reads it.
         */
        const [recorded,] = host.tools();

        expect(recorded?.parameters,).toBe(FIXTURE_TOOL.parameters,);
        expect(declaresParameter({
          schema: recorded?.parameters,
          parameterName: 'question',
        },),).toBe(true,);
        expect(declaresParameter({
          schema: recorded?.parameters,
          parameterName: 'absent_parameter',
        },),).toBe(false,);
      },
    },),

    it({
      name: 'records a command, a shortcut, a flag and a message renderer',
      fn: async function recordsTheFourNameRegistrations(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        host.api.registerCommand(
          'goal',
          FIXTURE_COMMAND_OPTIONS
        );
        host.api.registerShortcut(
          'ctrl+g',
          FIXTURE_SHORTCUT_OPTIONS
        );
        host.api.registerFlag(
          'goal-quiet',
          FIXTURE_FLAG_OPTIONS
        );
        host.api.registerMessageRenderer(
          'pi-advisor.review',
          FIXTURE_MESSAGE_RENDERER,
        );

        expect(host.registrations(),).toEqual([
          'command:goal',
          'shortcut:ctrl+g',
          'flag:goal-quiet',
          'renderer:pi-advisor.review',
        ],);
      },
    },),

    it({
      name: 'records an entry renderer and a tool renderer',
      fn: async function recordsRenderers(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        host.api.registerEntryRenderer(
          'goal:completion',
          FIXTURE_ENTRY_RENDERER,
        );
        host.api.registerToolRenderer(FIXTURE_TOOL_RENDERER,);

        expect(host.registrations(),).toEqual([
          'entry-renderer:goal:completion',
          'tool-renderer:registered',
        ],);
      },
    },),

    it({
      name: 'records a markdown transformer as a call that adds no registration name',
      fn: async function recordsTransformer(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        host.api.registerMarkdownTransformer(FIXTURE_TRANSFORMER,);

        expect(host.registrations(),).toEqual([],);
        expect(host.calls('registerMarkdownTransformer',),).toHaveLength(1,);
      },
    },),

    it({
      name: 'records a usage entry as a call that adds no registration name',
      fn: async function recordsUsage(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        host.api.appendUsage(FIXTURE_USAGE,);

        expect(host.registrations(),).toEqual([],);
        expect(host.calls('appendUsage',),).toEqual([{
          member: 'appendUsage',
          arguments: [FIXTURE_USAGE,],
        },],);
      },
    },),

    it({
      name: 'records a sent message, keeps its options and calls the sendMessage spy the caller passed',
      fn: async function recordsSentMessage(): Promise<void> {
        /**
         Custom types the caller's spy saw.
         */
        const spied: string[] = [];
        /**
         Host under test.
         */
        const host = createFakeExtensionHost({
          ...HOST_OPTIONS,
          onMessageSent: function recordCustomType(sent,) {
            spied.push(sent.message.customType,);
          },
        },);
        host.api.sendMessage(
          {
            customType: 'spawn-pi',
            content: 'a child finished',
            display: true,
          },
          { deliverAs: 'steer', }
        );

        expect(host.registrations(),).toEqual(['message:spawn-pi',],);
        expect(host.sentMessages(),).toEqual([{
          message: {
            customType: 'spawn-pi',
            content: 'a child finished',
            display: true,
          },
          options: { deliverAs: 'steer', },
        },],);
        expect(spied,).toEqual(['spawn-pi',],);
      },
    },),

    it({
      name: 'keeps the content, the display flag and the details of a sent message, so a plugin test can assert what it delivered',
      fn: async function keepsWhatMessageCarries(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        host.api.sendMessage({
          customType: 'spawn-pi',
          content: 'child result',
          display: true,
          details: { spawnId: 'spawn-1', },
        },);

        /**
         The one delivery the host recorded.
         */
        const [sent,] = host.sentMessages();
        expect(sent?.message.content,).toBe('child result',);
        expect(sent?.message.display,).toBe(true,);
        expect(sent?.message.details,).toEqual({ spawnId: 'spawn-1', },);
      },
    },),

    it({
      name: 'records a user message and an appended entry, and keeps no delivery record for either',
      fn: async function recordsUserMessageAndEntry(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        host.api.sendUserMessage('continue',);
        host.api.appendEntry(
          'goal:state',
          { paused: true, }
        );

        expect(host.registrations(),).toEqual(['entry:goal:state',],);
        expect(host.sentMessages(),).toEqual([],);
        expect(host.calls('sendUserMessage',),).toHaveLength(1,);
      },
    },),

    it({
      name: 'records a pending namespace and exposes the list supplied by the host fixture',
      fn: async function recordsPendingNamespace(): Promise<void> {
        /**
         The namespace and completion signal supplied to Pi.
         */
        const request = {
          namespace: { name: 'documentation', },
          ready: Promise.resolve(),
        };
        /**
         The host controls its read answers independently of its registration history.
         */
        const host = createFakeExtensionHost({
          ...HOST_OPTIONS,
          pendingNamespaces: [request,],
        },);
        host.api.registerPendingNamespace(
          request.namespace,
          request.ready,
        );
        expect(host.registrations(),).toEqual(['pending-namespace:documentation',],);
        expect(host.api.getPendingNamespaces(),).toEqual([request,],);
        expect(host.calls('getPendingNamespaces',),).toHaveLength(1,);
        expect(createFakeExtensionHost(HOST_OPTIONS,).api.getPendingNamespaces(),).toEqual([],);
      },
    },),
    it({
      name: 'records a provider registration under the name it was given',
      fn: async function recordsProviderName(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        host.api.registerProvider(
          'neuralwatt',
          { baseUrl: 'https://example.invalid', }
        );

        expect(host.registrations(),).toEqual(['provider:neuralwatt',],);
      },
    },),

    it({
      name: 'records a provider object under the id it declares, whatever the host was told about provider recording',
      fn: async function recordsProviderObjectId(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        host.api.registerProvider(FIXTURE_PROVIDER,);

        expect(host.registrations(),).toEqual(['provider:openai-fast',],);
      },
    },),

    it({
      name: 'records an unregistered provider, both MCP server calls and both virtual model calls',
      fn: async function recordsTheUnregisteringCalls(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        host.api.unregisterProvider('neuralwatt',);
        host.api.registerMcpServer(
          'jira',
          FIXTURE_MCP_SERVER_CONFIG,
        );
        host.api.unregisterMcpServer('jira',);
        host.api.registerVirtualModel(FIXTURE_VIRTUAL_MODEL,);
        host.api.unregisterVirtualModel(
          'openai-fast',
          'fast'
        );

        expect(host.registrations(),).toEqual([
          'unprovider:neuralwatt',
          'mcp-server:jira',
          'unmcp-server:jira',
          'virtual-model:registered',
          'unvirtual-model:openai-fast/fast',
        ],);
      },
    },),

    //endregion Registrations the list records

    //region What each read answers

    it({
      name: 'answers the thinking level the caller stated, and records the one an extension set',
      fn: async function recordsThinkingLevel(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost({
          ...HOST_OPTIONS,
          thinkingLevel: 'high',
        },);

        expect(host.api.getThinkingLevel(),).toBe('high',);
        host.api.setThinkingLevel('off',);
        expect(host.api.getThinkingLevel(),).toBe('high',);
        expect(host.calls('setThinkingLevel',),).toEqual([{
          member: 'setThinkingLevel',
          arguments: ['off',],
        },],);
      },
    },),

    it({
      name: 'answers the settings the caller stated, and empty settings when it stated none',
      fn: async function answersSettings(): Promise<void> {
        /**
         Host told what settings to answer.
         */
        const told = createFakeExtensionHost({
          ...HOST_OPTIONS,
          settings: FIXTURE_SETTINGS,
        },);

        expect(told.api.getSettings(),).toBe(FIXTURE_SETTINGS,);
        expect(createFakeExtensionHost(HOST_OPTIONS,).api.getSettings(),).toEqual({},);
      },
    },),

    it({
      name: 'answers the MCP servers the caller stated, and none when it stated none',
      fn: async function answersMcpServers(): Promise<void> {
        /**
         Host told which servers to answer with.
         */
        const told = createFakeExtensionHost({
          ...HOST_OPTIONS,
          mcpServers: FIXTURE_MCP_SERVERS,
        },);

        expect(told.api.getMcpServers(),).toBe(FIXTURE_MCP_SERVERS,);
        expect(createFakeExtensionHost(HOST_OPTIONS,).api.getMcpServers(),).toEqual([],);
      },
    },),

    it({
      name: 'answers a flag as unset, a session name as unset, and the tools and commands empty',
      fn: async function answersTheEmptyReads(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);

        expect(host.api.getFlag('goal-quiet',),).toBeUndefined();
        expect(host.api.getSessionName(),).toBeUndefined();
        expect(host.api.getActiveTools(),).toEqual([],);
        expect(host.api.getAllTools(),).toEqual([],);
        expect(host.api.getCommands(),).toEqual([],);
      },
    },),

    it({
      name: 'answers a completed exec with no output, and records the command it was asked for',
      fn: async () => {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        /**
         Result the host reports for the command.
         */
        const result = await host.api.exec(
          'git',
          ['status',]
        );

        expect(result,).toEqual({
          stdout: '',
          stderr: '',
          code: 0,
          killed: false,
          truncated: false,
        },);
        expect(host.calls('exec',)[0]?.arguments,).toEqual([
          'git',
          ['status',],
          undefined,
        ],);
      },
    },),

    it({
      name: 'answers a model it cannot set with false, and records the tool, label and session name calls',
      fn: async () => {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        host.api.setSessionName('verification',);
        host.api.setLabel(
          'entry-1',
          undefined
        );
        host.api.setActiveTools(['web_search',],);

        expect(await host.api.setModel(FIXTURE_MODEL,),).toBe(false,);
        expect(host.calls('setActiveTools',)[0]?.arguments,).toEqual([['web_search',],],);
        expect(host.calls('setLabel',)[0]?.arguments,).toEqual([
          'entry-1',
          undefined,
        ],);
        expect(host.calls('setSessionName',)[0]?.arguments,).toEqual(['verification',],);
      },
    },),

    it({
      name: 'answers an event bus from the factory Pi itself uses',
      fn: async function answersAnEventBus(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);

        expect(host.api.events,).toBeDefined();
        expect((typeof host.api.events.on),).toBe('function',);
      },
    },),

    //endregion What each read answers

    //region The recordings a caller reads

    it({
      name: 'answers every call in arrival order, and the calls to one member alone',
      fn: async function answersCalls(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        host.api.getThinkingLevel();
        host.api.registerTool(FIXTURE_TOOL,);
        host.api.getThinkingLevel();

        expect(host.calls(),).toHaveLength(3,);
        expect(host.calls('getThinkingLevel',),).toHaveLength(2,);
        expect(host.calls('registerTool',)[0]?.registration,).toBe('tool:fixture_tool',);
      },
    },),

    //endregion The recordings a caller reads

    //region How a handler is looked up

    it({
      name: 'answers the only handler an event carries',
      fn: async function answersTheOnlyHandler(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        /**
         Handler the extension registers.
         */
        function settled(): void {}
        host.api.on(
          'agent_settled',
          settled,
        );

        expect(host.handlerFor({
          event: 'agent_settled',
        },),).toBe(settled,);
      },
    },),

    it({
      name: 'refuses an event that carries two handlers',
      fn: async function refusesAnEventThatCarriesTwo(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        /**
         Handler the extension registered first, so the event carries two and
         neither may be read.
         */
        function firstHandler(): void {}
        host.api.on(
          'session_start',
          firstHandler,
        );
        host.api.on(
          'session_start',
          function secondHandler(): void {},
        );
        /**
         Failure the lookup threw.
         */
        const caught = thrownByLookup(host, {
          event: 'session_start',
        },);

        expect(caught,).toBeInstanceOf(HandlerLookupError,);
        expect((caught as HandlerLookupError).registered,).toBe(2,);
        expect((caught as HandlerLookupError).event,).toBe('session_start',);
      },
    },),

    it({
      name: 'names the event and the count in the failure a second handler throws',
      fn: async function refusesADuplicate(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        host.api.on(
          'agent_settled',
          function first(): void {}
        );
        host.api.on(
          'agent_settled',
          function second(): void {},
        );
        /**
         Failure the lookup threw.
         */
        const caught = thrownByLookup(host, {
          event: 'agent_settled',
        },);

        expect(caught,).toBeInstanceOf(HandlerLookupError,);
        expect((caught as HandlerLookupError).registered,).toBe(2,);
        expect((caught as HandlerLookupError).event,).toBe('agent_settled',);
        expect((caught as HandlerLookupError).message,).toContain('carries 2 handler(s)',);
      },
    },),

    it({
      name: 'refuses an event no handler was registered for',
      fn: async function refusesAnAbsentHandler(): Promise<void> {
        /**
         Host under test.
         */
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        /**
         Failure the lookup threw.
         */
        const caught = thrownByLookup(host, {
          event: 'agent_end',
        },);

        expect(caught,).toBeInstanceOf(HandlerLookupError,);
        expect((caught as HandlerLookupError).registered,).toBe(0,);
        expect((caught as HandlerLookupError).event,).toBe('agent_end',);
      },
    },),

    it({
      name: 'names itself in the failure a failed lookup throws',
      fn: async function namesItself(): Promise<void> {
        /**
         Failure the constructor builds.
         */
        const error = new HandlerLookupError({
          event: 'session_start',
          registered: 0,
        },);

        expect(error.name,).toBe('HandlerLookupError',);
        expect(error,).toBeInstanceOf(Error,);
      },
    },),

    //endregion How a handler is looked up
  ],
},);
