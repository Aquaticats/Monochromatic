/**
 The members of Pi's extension interface that register something.

 Each one appends a call to the recording and, where Pi gives the registration a
 name, renders that name into the registration list a verification compares; the
 list of 2026-12-01 fakes compared exactly these words.

 The group is typed as the interface's own members, so a member Pi retypes fails
 here rather than in a plugin's verification.

 @module
 */

import type {
  ExtensionAPI,
} from '@earendil-works/pi-coding-agent';
import type { Provider, } from '@earendil-works/pi-ai';

import { providerIdentity, } from './policy.ts';
import {
  recordHandler,
  type HostRecording,
} from './the-recording-a-host-keeps.ts';
import type {
  RecordedHandler,
  RecordedTool,
  SentMessage,
} from './recorded-call.ts';
import type { FakeExtensionHostOptions, } from './what-a-plugin-states-about-its-host.ts';

//region What a registration carries

/**
 A message an extension sends, as Pi types it: the host keeps the whole message,
 beside the custom type the registration list renders.
 */
type MessageToSend = Parameters<ExtensionAPI['sendMessage']>[0];

//endregion What a registration carries

//region The member types this group answers

/**
 The members of `ExtensionAPI` that register a tool, a command, a renderer, a
 provider or a handler.

 @example
 ```ts
 const members: RegistrationMembers = registerSomething({ recording, options });
 ```
 */
export type RegistrationMembers = Pick<
  ExtensionAPI,
  | 'on'
    | 'registerTool'
    | 'registerCommand'
    | 'registerShortcut'
    | 'registerFlag'
    | 'registerMessageRenderer'
    | 'registerMarkdownTransformer'
    | 'registerEntryRenderer'
    | 'registerToolRenderer'
    | 'registerProvider'
    | 'unregisterProvider'
    | 'registerMcpServer'
    | 'registerPendingNamespace'
    | 'unregisterMcpServer'
    | 'registerVirtualModel'
    | 'unregisterVirtualModel'
    | 'sendMessage'
    | 'sendUserMessage'
    | 'appendEntry'
  >;

//endregion The member types this group answers

//region The members themselves

/**
 Builds the members of the host that register something.

 @param recording - the recording every registration joins

 @param stated - what the plugin stated about points no shared behaviour decides

 @returns the registering members of Pi's extension interface

 @example
 ```ts
 const members = registerSomething({ recording, stated: { thinkingLevel: 'off' } });
 ```
 */
export function registerSomething(
  {
    recording,
    stated,
  }: {
    readonly recording: HostRecording;
    readonly stated: FakeExtensionHostOptions;
  },
): RegistrationMembers {
  return {
    on: function on(
      event: string,
      handler: RecordedHandler,
    ): () => void {
      recordHandler({
        recording,
        event,
        handler,
      },);
      // Pi answers a registration with the way back out of it.
      return function unsubscribe(): void {
        recording.record({
          member: 'on',
          arguments: [event,],
          registration: `unevent:${event}`,
        },);
      };
    },
    registerTool: function registerTool(tool: RecordedTool,): void {
      recording.tools
        .push(tool,);
      recording.record({
        member: 'registerTool',
        arguments: [tool,],
        registration: `tool:${tool.name}`,
      },);
    },
    registerCommand: function registerCommand(
      name: string,
      commandOptions: unknown,
    ): void {
      recording.record({
        member: 'registerCommand',
        arguments: [
          name,
          commandOptions,
        ],
        registration: `command:${name}`,
      },);
    },
    registerShortcut: function registerShortcut(
      shortcut: string,
      shortcutOptions?: unknown,
    ): void {
      recording.record({
        member: 'registerShortcut',
        arguments: [
          shortcut,
          shortcutOptions,
        ],
        registration: `shortcut:${shortcut}`,
      },);
    },
    registerFlag: function registerFlag(
      name: string,
      flagOptions?: unknown,
    ): void {
      recording.record({
        member: 'registerFlag',
        arguments: [
          name,
          flagOptions,
        ],
        registration: `flag:${name}`,
      },);
    },
    registerMessageRenderer: function registerMessageRenderer(
      customType: string,
      renderer: unknown,
    ): void {
      recording.record({
        member: 'registerMessageRenderer',
        arguments: [
          customType,
          renderer,
        ],
        registration: `renderer:${customType}`,
      },);
    },
    registerMarkdownTransformer: function registerMarkdownTransformer(
      transformer: unknown,
      transformerOptions?: unknown,
    ): void {
      recording.record({
        member: 'registerMarkdownTransformer',
        arguments: [
          transformer,
          transformerOptions,
        ],
      },);
    },
    registerEntryRenderer: function registerEntryRenderer(
      customType: string,
      renderer: unknown,
    ): void {
      recording.record({
        member: 'registerEntryRenderer',
        arguments: [
          customType,
          renderer,
        ],
        registration: `entry-renderer:${customType}`,
      },);
    },
    registerToolRenderer: function registerToolRenderer(resolver: unknown,): void {
      recording.record({
        member: 'registerToolRenderer',
        arguments: [resolver,],
        registration: 'tool-renderer:registered',
      },);
    },
    registerProvider: function registerProvider(
      providerOrName: Provider | string,
      config?: unknown,
    ): void {
      recording.record({
        member: 'registerProvider',
        arguments: [
          providerOrName,
          config,
        ],
        registration: `provider:${providerIdentity(providerOrName,)}`,
      },);
    },
    unregisterProvider: function unregisterProvider(name: string,): void {
      recording.record({
        member: 'unregisterProvider',
        arguments: [name,],
        registration: `unprovider:${name}`,
      },);
    },
    registerPendingNamespace: function registerPendingNamespace(
      namespace: Parameters<ExtensionAPI['registerPendingNamespace']>[0],
      ready: Promise<unknown>,
    ): void {
      recording.record({
        member: 'registerPendingNamespace',
        arguments: [
          namespace,
          ready,
        ],
        registration: `pending-namespace:${namespace.name}`,
      },);
    },
    registerMcpServer: function registerMcpServer(
      name: string,
      config: unknown,
    ): void {
      recording.record({
        member: 'registerMcpServer',
        arguments: [
          name,
          config,
        ],
        registration: `mcp-server:${name}`,
      },);
    },
    unregisterMcpServer: function unregisterMcpServer(name: string,): void {
      recording.record({
        member: 'unregisterMcpServer',
        arguments: [name,],
        registration: `unmcp-server:${name}`,
      },);
    },
    registerVirtualModel: function registerVirtualModel(model: unknown,): void {
      recording.record({
        member: 'registerVirtualModel',
        arguments: [model,],
        registration: 'virtual-model:registered',
      },);
    },
    unregisterVirtualModel: function unregisterVirtualModel(
      provider: string,
      id: string,
    ): void {
      recording.record({
        member: 'unregisterVirtualModel',
        arguments: [
          provider,
          id,
        ],
        registration: `unvirtual-model:${provider}/${id}`,
      },);
    },
    sendMessage: function sendMessage(
      message: MessageToSend,
      messageOptions?: unknown,
    ): void {
      /**
       One delivery, kept as the message named itself and as the extension queued
       it: the message Pi was given, whole, and the options beside it.
       */
      const sent: SentMessage = messageOptions === undefined
        ? { message, }
        : {
          message,
          options: messageOptions,
        };
      recording.messages
        .push(sent,);
      recording.record({
        member: 'sendMessage',
        arguments: [
          message,
          messageOptions,
        ],
        registration: `message:${message.customType}`,
      },);
      stated.onMessageSent?.(sent,);
    },
    sendUserMessage: function sendUserMessage(
      content: string,
      contentOptions?: unknown,
    ): void {
      recording.record({
        member: 'sendUserMessage',
        arguments: [
          content,
          contentOptions,
        ],
      },);
    },
    appendEntry: function appendEntry(
      customType: string,
      data?: unknown,
    ): void {
      recording.record({
        member: 'appendEntry',
        arguments: [
          customType,
          data,
        ],
        registration: `entry:${customType}`,
      },);
    },
  };
}

//endregion The members themselves
