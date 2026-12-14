/**
 The members of Pi's extension interface that answer a read or change session
 state.

 What each answers is the answer every fake counted on 2026-12-01 gave for the
 plugins that read it, except the two points a plugin states: the thinking level
 before an extension sets one, and the settings or MCP servers a plugin reads
 while it registers.

 A state change is recorded and answers nothing, because no fake of 2026-12-01
 made a level it set visible to a later read.

 @module
 */

import {
  createEventBus,
  type ExtensionAPI,
} from '@earendil-works/pi-coding-agent';

import type { InitialThinkingLevel, } from './policy.ts';
import type { HostRecording, } from './the-recording-a-host-keeps.ts';
import type { FakeExtensionHostOptions, } from './what-a-plugin-states-about-its-host.ts';

//region The member types this group answers

/**
 The members of `ExtensionAPI` that answer a read or change session state.

 @example
 ```ts
 const members: StateMembers = answerOrChange({ recording, stated });
 ```
 */
export type StateMembers = Pick<
  ExtensionAPI,
  | 'getFlag'
    | 'getSessionName'
    | 'setSessionName'
    | 'appendUsage'
    | 'setLabel'
    | 'exec'
    | 'getActiveTools'
    | 'getAllTools'
    | 'getSettings'
    | 'setActiveTools'
    | 'getCommands'
    | 'setModel'
    | 'getThinkingLevel'
    | 'setThinkingLevel'
    | 'getMcpServers'
    | 'getPendingNamespaces'
    | 'events'
  >;

//endregion The member types this group answers

//region The members themselves

/**
 Builds the members of the host that answer a read or change session state.

 @param recording - the recording every call joins

 @param stated - what the plugin stated about points no shared behaviour decides

 @returns the reading and state-changing members of Pi's extension interface

 @example
 ```ts
 const members = answerOrChange({ recording, stated: { thinkingLevel: 'off' } });
 ```
 */
export function answerOrChange(
  {
    recording,
    stated,
  }: {
    readonly recording: HostRecording;
    readonly stated: FakeExtensionHostOptions;
  },
): StateMembers {
  return {
    getFlag: function getFlag(name: string,): ReturnType<ExtensionAPI['getFlag']> {
      recording.record({
        member: 'getFlag',
        arguments: [name,],
      },);
      return undefined;
    },
    getSessionName: function getSessionName(): ReturnType<ExtensionAPI['getSessionName']> {
      recording.record({
        member: 'getSessionName',
        arguments: [],
      },);
      return undefined;
    },
    setSessionName: function setSessionName(name: string,): void {
      recording.record({
        member: 'setSessionName',
        arguments: [name,],
      },);
    },
    appendUsage: function appendUsage(
      record: Parameters<ExtensionAPI['appendUsage']>[0],
    ): void {
      recording.record({
        member: 'appendUsage',
        arguments: [record,],
      },);
    },
    setLabel: function setLabel(
      entryId: string,
      label?: string,
    ): void {
      recording.record({
        member: 'setLabel',
        arguments: [
          entryId,
          label,
        ],
      },);
    },
    exec: function exec(
      command: string,
      args: string[],
      execOptions?: unknown,
    ): ReturnType<ExtensionAPI['exec']> {
      recording.record({
        member: 'exec',
        arguments: [
          command,
          args,
          execOptions,
        ],
      },);
      return Promise.resolve({
        stdout: '',
        stderr: '',
        code: 0,
        killed: false,
        truncated: false,
      },);
    },
    getActiveTools: function getActiveTools(): ReturnType<ExtensionAPI['getActiveTools']> {
      recording.record({
        member: 'getActiveTools',
        arguments: [],
      },);
      return [];
    },
    getAllTools: function getAllTools(): ReturnType<ExtensionAPI['getAllTools']> {
      recording.record({
        member: 'getAllTools',
        arguments: [],
      },);
      return [];
    },
    getSettings: function getSettings(): ReturnType<ExtensionAPI['getSettings']> {
      recording.record({
        member: 'getSettings',
        arguments: [],
      },);
      return stated.settings
        ?? {};
    },
    setActiveTools: function setActiveTools(toolNames: string[],): void {
      recording.record({
        member: 'setActiveTools',
        arguments: [toolNames,],
      },);
    },
    getCommands: function getCommands(): ReturnType<ExtensionAPI['getCommands']> {
      recording.record({
        member: 'getCommands',
        arguments: [],
      },);
      return [];
    },
    setModel: function setModel(model: unknown,): Promise<boolean> {
      recording.record({
        member: 'setModel',
        arguments: [model,],
      },);
      return Promise.resolve(false,);
    },
    getThinkingLevel: function getThinkingLevel(): InitialThinkingLevel {
      recording.record({
        member: 'getThinkingLevel',
        arguments: [],
      },);
      return stated.thinkingLevel;
    },
    setThinkingLevel: function setThinkingLevel(level: InitialThinkingLevel,): void {
      recording.record({
        member: 'setThinkingLevel',
        arguments: [level,],
      },);
    },
    getMcpServers: function getMcpServers(): ReturnType<ExtensionAPI['getMcpServers']> {
      recording.record({
        member: 'getMcpServers',
        arguments: [],
      },);
      return stated.mcpServers
        ?? [];
    },
    getPendingNamespaces: function getPendingNamespaces(): ReturnType<ExtensionAPI['getPendingNamespaces']> {
      recording.record({
        member: 'getPendingNamespaces',
        arguments: [],
      },);
      return stated.pendingNamespaces
        ?? [];
    },
    events: createEventBus(),
  };
}

//endregion The members themselves
