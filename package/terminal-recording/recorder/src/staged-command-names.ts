/**
 Validating the command name and aliases a recording stages for its built CLI.

 A program that chooses its mode from the name it runs under is staged once
 under its main command name and once under each alias, so every staged name
 has to be one plain file name and no two names may collide.
 */

import {
  isSafeCommandName,
} from './environment-arguments.ts';
import {
  RecordingEnvironmentError,
} from './errors.ts';

/**
 Validates the primary command name and aliases and returns every staged name.

 @param commandName - primary command name

 @param commandAliases - optional extra names for the same built CLI

 @param installInHome - whether the built entry is staged under the invented home

 @returns the command name followed by each alias

 @throws RecordingEnvironmentError when a name is a path, repeats another name or is combined with installInHome

 @example
 ```ts
 const names = stagedCommandNames({
   commandName: 'cargo-shadow',
   commandAliases: ['cargo'],
 });
 // ['cargo-shadow', 'cargo']
 ```
 */
export function stagedCommandNames({
  commandName,
  commandAliases,
  installInHome,
}: {
  readonly commandName: string;
  readonly commandAliases?: readonly string[];
  readonly installInHome?: boolean;
},): readonly string[] {
  if (!isSafeCommandName(commandName,)) {
    throw new RecordingEnvironmentError(
      `command name "${commandName}" must be one plain file name, not a path`,
    );
  }
  /**
   Additional names the same built CLI is staged under.
   */
  const aliases = commandAliases ?? [];
  /**
   Names already taken by the primary command or an earlier alias.
   */
  const seenNames = new Set([commandName,]);
  for (const alias of aliases) {
    if (!isSafeCommandName(alias,)) {
      throw new RecordingEnvironmentError(
        `command alias "${alias}" must be one plain file name, not a path`,
      );
    }
    if (seenNames.has(alias,)) {
      throw new RecordingEnvironmentError(
        `command alias "${alias}" repeats a command name`,
      );
    }
    seenNames.add(alias,);
  }
  if ((installInHome === true) && (aliases.length > 0)) {
    throw new RecordingEnvironmentError(
      'command aliases cannot be combined with installInHome',
    );
  }
  return [
    commandName,
    ...aliases,
  ];
}
