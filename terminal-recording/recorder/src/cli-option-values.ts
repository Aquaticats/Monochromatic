/**
 Reading the value that follows a command-line option.
 */

import { CliUsageError, } from './errors.ts';
import {
  isRecordedShellName,
  RECORDED_SHELL_NAMES,
  type RecordedShellName,
} from './recorded-shell.ts';

/**
 Reads a flag's value from the next argument.

 @param argv - command-line arguments
 
 @param index - flag position
 
 @param flag - flag name for the error

 @returns the value after the flag

 @throws CliUsageError when nothing follows the flag

 @example
 ```ts
 valueAfter({ argv: ['--cast', 'a.cast'], index: 0, flag: '--cast' }); // 'a.cast'
 ```
 */
export function valueAfter({
  argv,
  index,
  flag,
}: {
  readonly argv: readonly string[];
  readonly index: number;
  readonly flag: string;
},): string {
  /**
   Value following the flag.
   */
  const value = argv[index + 1];
  if (value === undefined)
    throw new CliUsageError(`${flag} needs a value`,);
  return value;
}

/**
 Reads the value of `--shell`.

 @param value - text after the flag

 @returns checked shell name

 @throws CliUsageError when the recorder has no such shell

 @example
 ```ts
 shellNamed('zsh');
 ```
 */
export function shellNamed(value: string,): RecordedShellName {
  if (!isRecordedShellName(value,))
    throw new CliUsageError(`--shell must be one of ${RECORDED_SHELL_NAMES.join(', ',)}, got ${value}`,);
  return value;
}
