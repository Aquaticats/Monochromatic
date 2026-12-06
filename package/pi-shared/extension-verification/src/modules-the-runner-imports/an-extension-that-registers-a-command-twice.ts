/**
 A built extension module the runner's own tests import when a registration must
 be made twice: one tool once, and one command twice under the same name.

 A verification that names the command once is satisfied by a list that holds it
 twice, because a comparison that asks whether a name is present and not how many
 times it is present cannot see the second one, so this fixture is what stages the
 count.

 @module
 */

import type {
  ExtensionAPI,
  RegisteredCommand,
} from '@earendil-works/pi-coding-agent';

/**
 Name the command this fixture registers twice.
 */
export const FIXTURE_TWICE_COMMAND_NAME = 'fixture_twice_command';

/**
 The tool this fixture registers once, so a verification of it has one clean
 registration beside the repeated command.
 */
const FIXTURE_TOOL_NAME = 'fixture_tool';

/**
 Registers one tool once and one command twice, as a built extension's factory
 that repeated a registration does.

 @param api - the extension interface Pi hands a factory

 @example
 ```ts
 default(api);
 ```
 */
export default function registersOneCommandTwice(api: ExtensionAPI,): void {
  api.registerTool({
    name: FIXTURE_TOOL_NAME,
    label: 'Fixture tool',
    description: 'A tool the runner tests register.',
    parameters: {
      type: 'object',
      properties: {},
    },
    execute: neverCalledTool,
  },);
  /**
   The command registered both times, so the repetition is one declaration.
   */
  const command: Omit<RegisteredCommand, 'name' | 'sourceInfo'> = {
    description: 'A command the runner tests register twice.',
    handler: neverCalledCommand,
  };
  api.registerCommand(
    FIXTURE_TWICE_COMMAND_NAME,
    command,
  );
  api.registerCommand(
    FIXTURE_TWICE_COMMAND_NAME,
    command,
  );
}

/**
 Refuses a call, because a verification registers a tool and never runs it.

 @example
 ```ts
 api.registerTool({ ...tool, execute: neverCalledTool });
 ```
 */
function neverCalledTool(): Promise<never> {
  return Promise.reject(new Error('a verification never calls a registered tool',),);
}

/**
 Refuses a call, because a verification registers a command and never runs it.

 @example
 ```ts
 api.registerCommand(name, { handler: neverCalledCommand });
 ```
 */
function neverCalledCommand(): Promise<never> {
  return Promise.reject(new Error('a verification never runs a registered command',),);
}
