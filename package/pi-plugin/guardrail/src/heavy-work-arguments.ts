/**
 Reads subcommands and option values from the words of one parsed command.

 @module
 */

//region Arguments

/**
 The first word that is no option, and where it stands.
 */
type Operand = {
  /**
   The word, or empty text when the arguments hold no such word.
   */
  readonly word: string;
  /**
   Its position among the arguments.
   */
  readonly at: number;
};

/**
 Reads the first word that is no option, stepping over options that take the next word.

 @param args - words after the program

 @param optionsWithValue - options whose value is the next word

 @returns that word and its position, or an empty word past the end

 @example
 ```ts
 firstOperand({ args: ['-C', 'x', 'build'], optionsWithValue: new Set(['-C']) }); // { word: 'build', at: 2 }
 ```
 */
function firstOperand({
  args,
  optionsWithValue,
}: {
  readonly args: readonly string[];
  readonly optionsWithValue: ReadonlySet<string>;
},): Operand {
  for (let at = 0; at < args.length; at += 1) {
    /**
     Word read.
     */
    const word = args[at] ?? '';
    if (optionsWithValue.has(word,)) {
      at += 1;
      continue;
    }
    // `+nightly` picks a toolchain and names no subcommand.
    if (word.startsWith('-',) || word.startsWith('+',))
      continue;
    return {
      word,
      at,
    };
  }
  return {
    word: '',
    at: args.length,
  };
}

/**
 Lists the words that are no option and no option's value.

 @param args - words after the program

 @param optionsWithValue - options whose value is the next word

 @returns the operands in order

 @example
 ```ts
 operands({ args: ['--quiet', 'a.md'], optionsWithValue: new Set() }); // ['a.md']
 ```
 */
function operands({
  args,
  optionsWithValue,
}: {
  readonly args: readonly string[];
  readonly optionsWithValue: ReadonlySet<string>;
},): readonly string[] {
  /**
   Operands found.
   */
  const found: string[] = [];
  for (let at = 0; at < args.length; at += 1) {
    /**
     Word read.
     */
    const word = args[at] ?? '';
    if (optionsWithValue.has(word,))
      at += 1;
    else if (!word.startsWith('-',))
      found.push(word,);
  }
  return found;
}

/**
 Reads the values a long option carries, spelled `--name value` or `--name=value`,
 and a one-letter option, spelled `-u value`, `-uvalue` or at the end of a cluster.

 @param args - words after the program

 @param names - long spellings of the option

 @param letter - one-letter spelling, or empty text for none

 @returns every value given

 @example
 ```ts
 optionValues({ args: ['--unit=a*', '-ub'], names: ['--unit'], letter: 'u' }); // ['a*', 'b']
 ```
 */
function optionValues({
  args,
  names,
  letter,
}: {
  readonly args: readonly string[];
  readonly names: readonly string[];
  readonly letter: string;
},): readonly string[] {
  return args.flatMap(function valueAt(
    word,
    at,
  ): readonly string[] {
    /**
     Word after this one, which is the value of an option that carries none itself.
     */
    const next = args[at + 1] ?? '';
    for (const name of names) {
      if (word === name)
        return [next,];
      if (word.startsWith(`${name}=`,))
        return [word.slice(name.length + 1,),];
    }
    /**
     Whether the word is a short option or a cluster of them.
     */
    const isShort = word.startsWith('-',)
      && (!word
        .startsWith('--',));
    if ((letter === '') || (!isShort))
      return [];
    /**
     Position of the letter in a cluster such as `-eu`.
     */
    const found = word.indexOf(letter,);
    if (found === (-1))
      return [];
    return [word.slice(found + 1,) || next,];
  },);
}

//endregion Arguments

export {
  firstOperand,
  operands,
  optionValues,
};
