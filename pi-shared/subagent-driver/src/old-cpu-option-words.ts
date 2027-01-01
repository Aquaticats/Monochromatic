/**
 Reads the old launcher option spelling `--cpu` out of a command line, and reads an attached or detached option value the way
 Node's own option parser reads it.

 The launcher refuses `--cpu` everywhere except where the run's own record shows that a launcher started before the rename of
 2026-12-20 is resuming a run, so the words that name the old option are read here once and nowhere else.

 @module
 */

/**
 The option name that was renamed to `--cpu-percent` on 2026-12-20.
 */
const OLD_CPU_OPTION = '--cpu';

/**
 The prefix of the renamed option written attached to its value.
 */
const OLD_CPU_OPTION_PREFIX = `${OLD_CPU_OPTION}=`;

/**
 Reads one option's value from a command line, taking the last occurrence as Node's parser does.

 @param commandLine - arguments after the program name

 @param name - the option's name without its leading dashes

 @returns the value, or nothing when no word names the option

 @example
 ```ts
 const value = optionValueIn({ commandLine: ['--name', 'a',], name: 'name', });
 ```
 */
export function optionValueIn({
  commandLine,
  name,
}: {
  readonly commandLine: readonly string[];
  readonly name: string;
}): { readonly value?: string } {
  /**
   The attached option word, which names the option's value after the equals sign.
   */
  const attached = `--${name}=`;
  /**
   The detached option word.
   */
  const detached = `--${name}`;
  return commandLine.reduce<{ readonly value?: string }>(
    function read(
      found,
      word,
      index,
    ) {
      if (word.startsWith(attached,)) {
        return { value: word.slice(attached.length,), };
      }
      if (word === detached) {
        return { value: commandLine[index + 1] ?? '', };
      }
      return found;
    },
    {},
  );
}

/**
 Reads one old `--cpu` option's value from a command line, taking the last occurrence as Node's parser does.

 @param commandLine - arguments after the program name

 @returns the value the caller gave the old option, or nothing when no word names it

 @example
 ```ts
 const old = oldCpuOptionIn({ commandLine: ['--cpu=200',], });
 ```
 */
export function oldCpuOptionIn({ commandLine, }: { readonly commandLine: readonly string[] },): { readonly value?: string } {
  return commandLine.reduce<{ readonly value?: string }>(
    function read(
      found,
      word,
      index,
    ) {
      if (word.startsWith(OLD_CPU_OPTION_PREFIX,)) {
        return { value: word.slice(OLD_CPU_OPTION_PREFIX.length,), };
      }
      if (word === OLD_CPU_OPTION) {
        return { value: commandLine[index + 1] ?? '', };
      }
      return found;
    },
    {},
  );
}

/**
 Replaces each old `--cpu` word of a command line with `--cpu-percent`, leaving every value and every other word where it stands.

 @param commandLine - arguments after the program name

 @returns the words with the old option renamed

 @example
 ```ts
 const renamed = wordsWithOldCpuRenamed({ commandLine: ['--cpu=200', '--cpu', '300',], });
 ```
 */
export function wordsWithOldCpuRenamed({
  commandLine,
}: {
  readonly commandLine: readonly string[];
}): readonly string[] {
  return commandLine.map(function renamed(word,) {
    if (word === OLD_CPU_OPTION) {
      return '--cpu-percent';
    }
    return word.startsWith(OLD_CPU_OPTION_PREFIX,)
      ? `--cpu-percent=${word.slice(OLD_CPU_OPTION_PREFIX.length,)}`
      : word;
  },);
}
