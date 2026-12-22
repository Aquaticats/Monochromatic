import {
  chmodSync,
  existsSync,
  mkdirSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';
import { join, } from 'node:path';

import {
  createFakeExtensionHost,
  type FakeExtensionHostOptions,
} from '@monochromatic-dev/pi-shared-extension-verification/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import spawnPi, {
  byPidDir,
  deliverCompletedChildren,
  reportedStatePath,
  SPAWN_EXTENSION_PATH_ENV,
  SPAWN_ID_ENV,
  SPAWN_PI_CUSTOM_TYPE,
  spawnStatePath,
  type SpawnState,
  writeInitialSpawnState,
} from '../dist/final/node/index.mjs';
import {
  createAgentEndEvent,
  createExtensionContext,
  createSessionShutdownEvent,
  createSessionStartEvent,
  type AgentEndHandler,
  type NotificationRecord,
  type SessionShutdownHandler,
  type SessionStartHandler,
} from './test-fixtures.ts';
import {
  CLEAR_ENV,
  envVar,
  tempDir,
} from './test-support.ts';

/**
 What the shared fake host is told about points no shared behaviour decides.

 This package's own fake answered the thinking level with `'off'`, and spawn-pi
 reads no thinking level while it registers.
 */
const HOST_OPTIONS = {
  thinkingLevel: 'off',
} as const satisfies FakeExtensionHostOptions;

/**
 Fields tests may override on default extension spawn state fixture.
 */
type SpawnStateFixtureOverrides = {
  /**
   Spawn identifier for fixture.
   */
  readonly spawnId?: SpawnState['spawnId'];
  /**
   Child session identifier for fixture.
   */
  readonly sessionId?: SpawnState['sessionId'];
  /**
   Child session file for fixture.
   */
  readonly sessionFile?: SpawnState['sessionFile'];
  /**
   Parent session identifier for fixture.
   */
  readonly parentSessionId?: SpawnState['parentSessionId'];
  /**
   Parent session file for fixture.
   */
  readonly parentSessionFile?: SpawnState['parentSessionFile'];
  /**
   Working directory for fixture.
   */
  readonly cwd?: SpawnState['cwd'];
  /**
   Lifecycle status for fixture.
   */
  readonly status?: SpawnState['status'];
  /**
   Last assistant message for fixture.
   */
  readonly lastMessage?: SpawnState['lastMessage'];
};

/**
 Builds spawn state fixture for extension tests.
 
 @param overrides - fields to override from default state.
 
 @returns spawn state fixture.
 */
function spawnStateFixture(overrides: SpawnStateFixtureOverrides = {},): SpawnState {
  return {
    spawnId: 'spawn-1',
    sessionId: '',
    sessionFile: '',
    parentSessionId: 'parent-session',
    parentSessionFile: '/tmp/parent.jsonl',
    cwd: '/repo',
    status: 'running',
    lastMessage: '',
    ...overrides,
  };
}

await describe({
  name: spawnPi.name,
  concurrency: 1,
  children: [
    it({
      name: 'registers coordination event handlers',
      fn: async function testRegistrations() {
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        spawnPi(host.api,);

        expect(host.registrations(),).toContain('event:session_start',);
        expect(host.registrations(),).toContain('event:session_shutdown',);
        expect(host.registrations(),).toContain('event:agent_end',);
      },
    },),
    it({
      name: 'session_start writes pid mapping, extension env, and child claim',
      fn: async function testSessionStart() {
        await using dir = await tempDir({ prefix: 'spawn-pi-index-start-', },);
        using _agentDir = envVar({
          name: 'PI_CODING_AGENT_DIR',
          value: dir.path,
        },);
        using _spawnId = envVar({
          name: SPAWN_ID_ENV,
          value: 'spawn-1',
        },);
        using _extensionPath = envVar({
          name: SPAWN_EXTENSION_PATH_ENV,
          value: CLEAR_ENV,
        },);

        await writeInitialSpawnState({ state: spawnStateFixture(), },);
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        spawnPi(host.api,);

        await host.handlerFor<SessionStartHandler>({ event: 'session_start', },)(
          createSessionStartEvent(),
          createExtensionContext({
            sessionId: 'child-session',
            sessionFile: '/tmp/child.jsonl',
            cwd: '/repo',
          },),
        );

        expect(process.env[SPAWN_EXTENSION_PATH_ENV]?.endsWith('/index.mjs',),).toBe(true,);
        expect(readFileSync(join(
          byPidDir(),
          String(process.pid,),
        ), 'utf8',),).toContain('child-session',);
        expect(readFileSync(spawnStatePath({ spawnId: 'spawn-1', },), 'utf8',),)
          .toContain('child-session',);

        await host.handlerFor<SessionShutdownHandler>({ event: 'session_shutdown', },)(
          createSessionShutdownEvent(),
          createExtensionContext({ sessionId: 'child-session', },),
        );
      },
    },),
    it({
      name: 'session_start warns through interactive UI when spawn-pi is absent and leaves a conflicting home file alone',
      fn: async function testSessionStartMissingCommandWarning() {
        await using agentDir = await tempDir({ prefix: 'spawn-pi-index-warn-agent-', },);
        await using homeDir = await tempDir({ prefix: 'spawn-pi-index-warn-home-', },);
        using _agentDir = envVar({
          name: 'PI_CODING_AGENT_DIR',
          value: agentDir.path,
        },);
        using _home = envVar({
          name: 'HOME',
          value: homeDir.path,
        },);
        using _path = envVar({
          name: 'PATH',
          value: '/usr/bin:/bin',
        },);
        using _spawnId = envVar({
          name: SPAWN_ID_ENV,
          value: CLEAR_ENV,
        },);
        /**
         User-local bin directory holding a conflicting personal command file.
         */
        const localBin = join(
          homeDir.path,
          '.local',
          'bin',
        );
        mkdirSync(
          localBin,
          { recursive: true, },
        );
        /**
         Conflicting file at the retired home link path.
         */
        const conflictingPath = join(
          localBin,
          'spawn-pi',
        );
        writeFileSync(
          conflictingPath,
          'user-owned spawn-pi script\n',
        );
        /**
         Notifications captured from the interactive fake UI.
         */
        const notifications: NotificationRecord[] = [];
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        spawnPi(host.api,);

        await host.handlerFor<SessionStartHandler>({ event: 'session_start', },)(
          createSessionStartEvent(),
          createExtensionContext({
            sessionId: 'parent-session',
            hasUI: true,
            notifications,
          },),
        );
        await host.handlerFor<SessionShutdownHandler>({ event: 'session_shutdown', },)(
          createSessionShutdownEvent(),
          createExtensionContext({ sessionId: 'parent-session', },),
        );

        expect(notifications,).toHaveLength(1,);
        expect(notifications[0]?.level,).toBe('warning',);
        expect(notifications[0]?.message,).toContain('[spawn-pi]',);
        expect(notifications[0]?.message,).toContain('node_modules/.bin',);
        expect(readFileSync(conflictingPath, 'utf8',),)
          .toBe('user-owned spawn-pi script\n',);
      },
    },),
    it({
      name: 'session_start reports no warning when spawn-pi is on PATH',
      fn: async function testSessionStartAvailableCommand() {
        await using agentDir = await tempDir({ prefix: 'spawn-pi-index-bin-agent-', },);
        await using homeDir = await tempDir({ prefix: 'spawn-pi-index-bin-home-', },);
        await using binDir = await tempDir({ prefix: 'spawn-pi-index-bin-path-', },);
        using _agentDir = envVar({
          name: 'PI_CODING_AGENT_DIR',
          value: agentDir.path,
        },);
        using _home = envVar({
          name: 'HOME',
          value: homeDir.path,
        },);
        using _path = envVar({
          name: 'PATH',
          value: `${binDir.path}:/usr/bin:/bin`,
        },);
        using _spawnId = envVar({
          name: SPAWN_ID_ENV,
          value: CLEAR_ENV,
        },);
        /**
         Fixture spawn-pi command placed on PATH.
         */
        const commandPath = join(
          binDir.path,
          'spawn-pi',
        );
        writeFileSync(
          commandPath,
          '#!/bin/sh\n',
        );
        chmodSync(
          commandPath,
          0o755,
        );
        /**
         Notifications captured from the interactive fake UI.
         */
        const notifications: NotificationRecord[] = [];
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        spawnPi(host.api,);

        await host.handlerFor<SessionStartHandler>({ event: 'session_start', },)(
          createSessionStartEvent(),
          createExtensionContext({
            sessionId: 'parent-session',
            hasUI: true,
            notifications,
          },),
        );
        await host.handlerFor<SessionShutdownHandler>({ event: 'session_shutdown', },)(
          createSessionShutdownEvent(),
          createExtensionContext({ sessionId: 'parent-session', },),
        );

        expect(notifications,).toHaveLength(0,);
        /**
         Home-local directory that must stay absent.
         */
        const localDir = join(
          homeDir.path,
          '.local',
        );
        expect(existsSync(localDir,),).toBe(false,);
      },
    },),
    it({
      name: 'agent_end writes child completion into claimed spawn state',
      fn: async function testAgentEndCompletion() {
        await using dir = await tempDir({ prefix: 'spawn-pi-index-end-', },);
        using _agentDir = envVar({
          name: 'PI_CODING_AGENT_DIR',
          value: dir.path,
        },);
        using _spawnId = envVar({
          name: SPAWN_ID_ENV,
          value: 'spawn-1',
        },);

        await writeInitialSpawnState({
          state: spawnStateFixture({
            sessionId: 'child-session',
            sessionFile: '/tmp/child.jsonl',
          },),
        },);
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        spawnPi(host.api,);

        await host.handlerFor<AgentEndHandler>({ event: 'agent_end', },)(
          createAgentEndEvent('child result',),
          createExtensionContext({ sessionId: 'child-session', },),
        );

        /**
         Completed state JSON after child agent_end.
         */
        const raw = readFileSync(spawnStatePath({ spawnId: 'spawn-1', },), 'utf8',);
        expect(raw,).toContain('"status":"stopped"',);
        expect(raw,).toContain('child result',);
      },
    },),
    it({
      name: 'session_shutdown stops completed-child monitor',
      fn: async function testSessionShutdown() {
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        spawnPi(host.api,);

        await host.handlerFor<SessionShutdownHandler>({ event: 'session_shutdown', },)(
          createSessionShutdownEvent(),
          createExtensionContext({ sessionId: 'parent-session', },),
        );

        expect(host.registrations(),).toContain('event:session_shutdown',);
      },
    },),
    it({
      name: 'deliverCompletedChildren sends completed child message and consumes state',
      fn: async function testDeliverCompletedChildren() {
        await using dir = await tempDir({ prefix: 'spawn-pi-index-deliver-', },);
        using _agentDir = envVar({
          name: 'PI_CODING_AGENT_DIR',
          value: dir.path,
        },);
        using _spawnId = envVar({
          name: SPAWN_ID_ENV,
          value: CLEAR_ENV,
        },);

        await writeInitialSpawnState({
          state: spawnStateFixture({
            sessionId: 'child-session',
            sessionFile: '/tmp/child.jsonl',
            status: 'stopped',
            lastMessage: 'child result',
          },),
        },);
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        const delivered = await deliverCompletedChildren({
          pi: host.api,
          ctx: createExtensionContext({ sessionId: 'parent-session', },),
        },);

        /**
         Messages the extension sent to the parent session.
         */
        const sentMessages = host.sentMessages();
        expect(delivered,).toBe(true,);
        expect(sentMessages,).toHaveLength(1,);
        expect(sentMessages[0]?.message.customType,).toBe(SPAWN_PI_CUSTOM_TYPE,);
        expect(String(sentMessages[0]?.message.content,),).toContain('child result',);
        expect(sentMessages[0]?.message.display,).toBe(true,);
        /**
         Reported marker path after delivery consumes state.
         */
        const reportedSpawnPath = reportedStatePath({ spawnId: 'spawn-1', },);

        expect(existsSync(reportedSpawnPath,),).toBe(true,);
      },
    },),
  ],
},);
