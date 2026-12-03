/**
 Command-line options for the publish tasks, parsed once and read by name.

 Every publish task takes long-form options only, and each one is either a
 single value, a value that may repeat, or a switch. Parsing lives here rather
 than in each task so a task cannot quietly accept an option it does not read:
 an unknown flag, a missing value, a repeated single-value flag and a stray word
 are all refused rather than ignored.

 @module
 */

//region Shapes

/**
 What an option takes: one value, a value that may repeat, or nothing at all.
 */
export type OptionKind = 'value' | 'repeat' | 'switch';

/**
 Every option one task accepts, and what each takes.
 */
export type OptionSpec = ReadonlyMap<string, OptionKind>;

/**
 One task's options as the command line spelled them.
 */
export type ParsedOptions = {
  readonly values: ReadonlyMap<string, readonly string[]>;
};

/**
 A command line the task cannot act on: an option it does not know, a missing
 value, a value given to a switch, or a word that names no option.
 */
export class UsageError extends Error {
  /**
   Build one usage error.

   @internal

   @param message - what the command line got wrong, naming the word it is about

   @param options - standard error options; `cause` chains a parse failure
   */
  constructor(
    message: string,
    options?: Readonly<ErrorOptions>,
  ) {
    super(
      message,
      options,
    );
    this.name = 'UsageError';
  }
}

//endregion Shapes

//region Parsing

/**
 The flag words a spec accepts, in the order it declares them, for a refusal that
 says what could have been written.

 @internal

 @param spec - every option the task accepts

 @returns the flags, comma separated
 */
function knownFlagsText(spec: OptionSpec,): string {
  return [...spec.keys(),].join(', ',);
}

/**
 Record one value for a flag, refusing a second value for a single-value option.

 @internal

 @param values - the values recorded so far, which this call adds to

 @param flag - option the value belongs to

 @param kind - what that option takes

 @param value - value found for it

 @mutates values - adds one value under the flag's own key

 @throws UsageError when a single-value option is given twice
 */
function recordValue(
  {
    values,
    flag,
    kind,
    value,
  }: {
    readonly values: Map<string, readonly string[]>;
    readonly flag: string;
    readonly kind: OptionKind;
    readonly value: string;
  },
): void {
  /**
   Values already recorded for this flag.
   */
  const existing = values.get(flag,) ?? [];
  if ((kind === 'value') && (existing.length > 0)) {
    throw new UsageError(
      `${flag} takes one value and was given twice; use ${flag} once`,
    );
  }
  values.set(
    flag,
    [
      ...existing,
      value,
    ],
  );
}

/**
 Parse a task's command line against the options it declares.

 @internal

 @param argv - words after the task name, as the shell passed them

 @param spec - every option the task accepts

 @returns the values recorded per flag, a switch present with no value

 @throws UsageError when the command line names an option the task does not
   accept, gives a switch a value, gives a value option no value, gives a
   single-value option twice, or carries a word that names no option

 @example
 ```ts
 const parsed = parseOptions({
   argv: ['--build', '2026.12.03.041500-4f3a1b2c9d0e', '--base', 'https://aquati.cat'],
   spec: new Map([['--build', 'value'], ['--base', 'repeat']]),
 });
 requireOption({ parsed, flag: '--build' });
 ```
 */
export function parseOptions(
  {
    argv,
    spec,
  }: {
    readonly argv: readonly string[];
    readonly spec: OptionSpec;
  },
): ParsedOptions {
  /**
   The words' own positions, so a value is taken from the word after its flag
   and the scan is a plain loop rather than an index counter.
   */
  const words = [...argv,].entries();
  /**
   The values recorded so far, one entry per flag seen.
   */
  const values = new Map<string, readonly string[]>();
  for (const [, word,] of words) {
    if (word === '--') {
      /**
       The word after the separator, which this parser does not accept.
       */
      const trailing = words.next();
      if (trailing.done !== true) {
        throw new UsageError(
          `${trailing.value[1]} follows --, and every option of this task takes its value from the word after it, so no word may follow the separator`,
        );
      }
      continue;
    }
    if (!word.startsWith('--')) {
      throw new UsageError(
        `${word} names no option; this task accepts ${knownFlagsText(spec,)}`,
      );
    }
    /**
     Flag name and, when the word carries one, the value written after `=`.
     */
    const [flag = word, inlineValue,] = word.split('=',);
    /**
     What the spec says this option takes.
     */
    const kind = spec.get(flag,);
    if (kind === undefined) {
      throw new UsageError(
        `${flag} is not an option of this task; it accepts ${knownFlagsText(spec,)}`,
      );
    }
    if (kind === 'switch') {
      if (inlineValue !== undefined) {
        throw new UsageError(
          `${flag} is a switch and takes no value`,
        );
      }
      values.set(
        flag,
        [],
      );
      continue;
    }
    if (inlineValue !== undefined) {
      recordValue({
        values,
        flag,
        kind,
        value: inlineValue,
      },);
      continue;
    }
    /**
     The word after the flag, which must be its value.
     */
    const value = words.next();
    if (value.done === true) {
      throw new UsageError(
        `${flag} expects a value`,
      );
    }
    /**
     The value word itself, which a reader must be able to tell from a new flag.
     */
    const [, valueWord,] = value.value;
    if (valueWord.startsWith('--')) {
      throw new UsageError(
        `${flag} expects a value, and ${valueWord} is the next option`,
      );
    }
    recordValue({
      values,
      flag,
      kind,
      value: valueWord,
    },);
  }
  return {
    values,
  };
}

//endregion Parsing

//region Reading

/**
 The one value a single-value option was given.

 @internal

 @param parsed - the parsed command line

 @param flag - option to read

 @returns the value it was given

 @throws UsageError when the option was not given
 */
export function requireOption(
  {
    parsed,
    flag,
  }: {
    readonly parsed: ParsedOptions;
    readonly flag: string;
  },
): string {
  /**
   Values recorded for this flag.
   */
  const recorded = parsed.values
    .get(flag,);
  if ((recorded === undefined) || (recorded.length === 0)) {
    throw new UsageError(
      `${flag} is required, and this command line did not give it`,
    );
  }
  /**
   The last value recorded, which a single-value option has exactly one of.
   */
  const [last,] = recorded.slice(-1,);
  return last ?? '';
}

/**
 Every value a repeating option was given.

 @internal

 @param parsed - the parsed command line

 @param flag - option to read

 @returns the values in the order written, empty when the option was absent
 */
export function optionValues(
  {
    parsed,
    flag,
  }: {
    readonly parsed: ParsedOptions;
    readonly flag: string;
  },
): readonly string[] {
  return parsed.values
    .get(flag,)
    ?? [];
}

/**
 Whether a switch was written on the command line.

 @internal

 @param parsed - the parsed command line

 @param flag - switch to read

 @returns true when the switch was given
 */
export function switchGiven(
  {
    parsed,
    flag,
  }: {
    readonly parsed: ParsedOptions;
    readonly flag: string;
  },
): boolean {
  return parsed.values
    .has(flag,);
}

//endregion Reading
