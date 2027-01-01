/**
 The names, command shapes and environment-value reader for the tools mvm runs:
 the environment variables that configure `virsh`, `qemu-img` and `virtqemud`,
 the Flatpak application that ships `virsh` and `qemu-img`, the command a tool
 runs as, and the reader and error for the JSON array a tool's variable holds.

 `libvirt-tools.ts` reads these to choose and resolve the commands on this host.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Names

/**
 Environment variable holding the command that runs `virsh`, as a JSON array.
 */
export const VIRSH_COMMAND_ENV = 'MVM_VIRSH_COMMAND';

/**
 Environment variable holding the command that runs `qemu-img`, as a JSON array.
 */
export const QEMU_IMG_COMMAND_ENV = 'MVM_QEMU_IMG_COMMAND';

/**
 Environment variable holding the command that runs `virtqemud`, as a JSON
 array.

 Unset, mvm derives the daemon command from the command that runs `virsh` by
 replacing `virsh` with `virtqemud` in each argument; this variable is for a
 wrapper whose name does not say `virsh`.
 */
export const VIRTQEMUD_COMMAND_ENV = 'MVM_VIRTQEMUD_COMMAND';

/**
 Flatpak application whose sandbox ships libvirt and QEMU on hosts that have neither installed.
 */
export const VIRT_MANAGER_FLATPAK = 'org.virt_manager.virt-manager';

/**
 Where a tool command came from.

 @example
 ```ts
 const origin: ToolOrigin = 'flatpak';
 ```
 */
export type ToolOrigin = 'environment' | 'flatpak' | 'path';

/**
 Command that runs one tool: the executable, then arguments placed before the tool's own.

 @example
 ```ts
 const virsh: ToolCommand = {
   argv: ['flatpak', 'run', '--command=virsh', 'org.virt_manager.virt-manager'],
   origin: 'flatpak',
 };
 ```
 */
export type ToolCommand = {
  /**
   Executable followed by its leading arguments; never empty.
   */
  readonly argv: readonly [
    string,
    ...string[]
  ];
  /**
   Where the command came from, for diagnostics.
   */
  readonly origin: ToolOrigin;
};

/**
 Commands for the libvirt tools mvm runs.

 @example
 ```ts
 const tools: LibvirtTools = await libvirtTools();
 ```
 */
export type LibvirtTools = {
  readonly qemuImg: ToolCommand;
  readonly virsh: ToolCommand;
};

//endregion Names

//region Environment values

/**
 Example value shown when a tool variable cannot be read.
 */
const EXAMPLE_VALUE = `["flatpak","run","--command=virsh","${VIRT_MANAGER_FLATPAK}"]`;

/**
 A tool variable is set to something other than a JSON array of non-empty strings.

 @example
 ```ts
 try {
   parseToolCommand({ value: 'flatpak run virsh', variable: 'MVM_VIRSH_COMMAND' });
 }
 catch (error) {
   if (error instanceof ToolCommandConfigError) console.error(error.variable);
 }
 ```
 */
export class ToolCommandConfigError extends Error {
  /**
   Name of the environment variable holding the unusable value.
   */
  readonly variable: string;

  /**
   @param cause - Parse failure, when the value is not JSON at all

   @param example - JSON array shown as the expected form; omitted, the message shows the `virsh` form

   @param value - Text the variable holds, quoted in the message

   @param variable - Name of the environment variable
   */
  constructor({
    cause,
    example = EXAMPLE_VALUE,
    value,
    variable,
  }: {
    readonly cause?: unknown;
    readonly example?: string;
    readonly value: string;
    readonly variable: string;
  },) {
    super(
      [
        `${variable} must be a JSON array of non-empty strings: the executable, then its leading arguments.`,
        `It is set to: ${value}`,
        `Example: ${variable}='${example}' in bash, zsh and fish, or $env:${variable} = '${example}' in pwsh`,
        'A JSON array is used so that an argument may contain spaces without any quoting rules.',
      ].join('\n',),
      { cause, },
    );
    this.name = 'ToolCommandConfigError';
    this.variable = variable;
  }
}

/**
 Checks that a parsed value is a non-empty list of non-empty strings.

 @param value - Parsed JSON value

 @returns Whether `value` can be a tool command

 @example
 ```ts
 isArgv(['virsh']); // true
 isArgv([]);        // false
 ```
 */
function isArgv(value: unknown,): value is readonly [
  string,
  ...string[]
] {
  return Array.isArray(value,)
    && (value.length > 0)
    && value.every(function isNonEmptyText(element: unknown,) {
      return ((typeof element) === 'string') && (element !== '');
    },);
}

/**
 Reads a tool command from the text of its environment variable.

 @param example - Rendered JSON array shown as the expected form; omitted, the message shows the `virsh` form

 @param value - Text the variable holds

 @param variable - Name of the environment variable, named in the error

 @returns Executable followed by its leading arguments

 @throws {@link ToolCommandConfigError} when the text is not a JSON array of non-empty strings

 @example
 ```ts
 parseToolCommand({ value: '["virsh"]', variable: 'MVM_VIRSH_COMMAND' }); // => ['virsh']
 ```
 */
export function parseToolCommand({
  example,
  value,
  variable,
}: {
  readonly example?: string;
  readonly value: string;
  readonly variable: string;
},): readonly [
  string,
  ...string[]
] {
  /**
   Logger scoped to the parse so an unreadable value is attributable.
   */
  const rl = tagged({
    tag: parseToolCommand.name,
    l,
  },);
  /**
   Parsed value, typed as unknown until the shape check narrows it.
   */
  const parsed = (function parse(): unknown {
    try {
      return JSON.parse(value,);
    }
    catch (error) {
      rl.debug(`${variable} is not JSON`,);
      throw new ToolCommandConfigError({
        cause: error,
        ...(example === undefined ? {} : { example, }),
        value,
        variable,
      },);
    }
  })();
  if (!isArgv(parsed,)) {
    throw new ToolCommandConfigError({
      ...(example === undefined ? {} : { example, }),
      value,
      variable,
    },);
  }
  return parsed;
}

//endregion Environment values
