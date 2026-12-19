/**
 Renders the computed environment as shell assignments for bash or fish.

 @module
 */

//region Types

/**
 Shell names whose assignment syntax the renderer knows.
 */
export type ShellName = 'bash' | 'fish';

//endregion Types

//region Quoting

/**
 Quotes one value as a bash single-quoted string.

 @param value - text to quote

 @returns bash literal

 @example
 ```ts
 const literal = quoteBash({ value: "a'b" });
 ```
 */
function quoteBash({ value, }: { readonly value: string; },): string {
  return `'${value.replaceAll(
    "'",
    String.raw`'\''`,
  )}'`;
}

/**
 Quotes one value as a fish single-quoted string.

 @param value - text to quote

 @returns fish literal

 @example
 ```ts
 const literal = quoteFish({ value: "a'b" });
 ```
 */
function quoteFish({ value, }: { readonly value: string; },): string {
  return `'${value.replaceAll(
    '\\',
    String.raw`\\`,
  )
    .replaceAll(
      "'",
      String.raw`\'`,
    )}'`;
}

//endregion Quoting

//region Rendering

/**
 Renders the computed environment as shell assignments.

 @param shell - shell whose assignment syntax is rendered

 @param path - final executable search path string

 @param variables - declared variables placed in the shell

 @returns shell script text ending with a newline

 @example
 ```ts
 const script = renderShellOutput({ shell: 'bash', path: '/repo/.cache/bin:/usr/bin', variables: { A: '1' } });
 ```
 */
export function renderShellOutput(
  {
    shell,
    path,
    variables,
  }: {
    readonly shell: ShellName;
    readonly path: string;
    readonly variables: Readonly<Record<string, string>>;
  },
): string {
  /**
   Variable names in sorted order.
   */
  const names = Object.keys(variables,)
    .toSorted();
  /**
   Assignment lines being collected.
   */
  const lines: string[] = [];
  if (shell === 'bash') {
    lines.push(`export PATH=${quoteBash({ value: path, },)}`,);
    for (const name of names)
      lines.push(`export ${name}=${quoteBash({ value: variables[name] ?? '', },)}`,);
  }
  else {
    /**
     `PATH` entries as a fish list.
     */
    const entries = (path === '') ? [] : path.split(':',);
    /**
     Quoted fish `PATH` words joined for one command.
     */
    const words = entries
      .map(function quoteEntry(entry,) {
        return quoteFish({ value: entry, },);
      },)
      .join(' ',);
    lines.push((words === '') ? 'set -gx PATH' : `set -gx PATH ${words}`,);
    for (const name of names) {
      lines.push(
        `set -gx ${name} ${quoteFish({ value: variables[name] ?? '', },)}`,
      );
    }
  }
  return `${lines.join('\n',)}\n`;
}

//endregion Rendering
