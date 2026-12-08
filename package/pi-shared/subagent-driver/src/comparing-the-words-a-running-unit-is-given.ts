/**
 What a unit file on disk says and what the manager holding a copy of that unit says, compared setting by setting: the settings the
 check reads from both sides, how each side's answer is read into the words they compare as, and the settings where the two differ.

 It lives beside `checking-the-pi-plugins-rebuild-unit.ts`, which asks the manager its three questions and reports, because a file holds
 one question's worth of code; `the-pi-plugins-rebuild-unit.ts` holds the unit names and the text they are rendered from, and
 `doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md` holds the measurement this reads towards.

 @module
 */

import {
  PATH_UNIT_NAME,
  SERVICE_UNIT_NAME,
} from './the-pi-plugins-rebuild-unit.ts';

//region What the manager's words are read as

/**
 What the manager answered about a setting in words the check cannot compare, which is the one case a reading that finds no words comes
 to: an `ExecStart=` answer holding no `argv[]=` part names no program, and nothing of it is compared with the file.
 */
export const NO_WORDS_OF_THE_EXEC_START: unique symbol
  = Symbol('the manager answered ExecStart with no argv words');

/**
 One setting of a unit file whose value the manager answers about the copy it holds, with how the two are read so they compare equal.
 */
export type ComparedSetting = {
  /**
   The setting as the unit file writes it.
   */
  readonly setting: string;

  /**
   The property the manager answers it as, which is not always the setting's own name: a path unit's `PathChanged=` is its `Paths=`.
   */
  readonly property: string;

  /**
   The manager's answer as the words to compare, or the symbol that says the answer holds none of them.
   */
  readonly read: (answer: string) => string | typeof NO_WORDS_OF_THE_EXEC_START;

  /**
   The file's value as the same words.
   */
  readonly fromFile: (value: string) => string;
};

/**
 The letters a size's suffix takes, in the order each stands for one thousand and twenty-four times the one before it: `k` a kibibyte,
 `m` a mebibyte, and so on, which is how systemd reads the sizes a unit file writes as `3G`.
 */
const SIZE_SUFFIX_LETTERS: readonly string[] = [
  'k',
  'm',
  'g',
  't',
  'p',
  'e',
];

/**
 Bytes in one kibibyte, which is what the first of the suffix letters stands for and every later one multiplies.
 */
const BYTES_PER_KIBIBYTE = 1_024;

/**
 The bytes one letter of a size suffix stands for, which is how systemd reads the sizes a unit file writes as `3G`.
 */
const BYTES_PER_SUFFIX: Readonly<Record<string, number>> = Object.fromEntries(
  SIZE_SUFFIX_LETTERS.map(function bytesOf(
    letter: string,
    place: number,
  ): [
    string,
    number
  ] {
    return [
      letter,
      BYTES_PER_KIBIBYTE ** (place + 1),
    ];
  },),
);

/**
 Whether a character is one of the ten a decimal count is written in.

 @param character - the character to read

 @returns whether the character is a digit

 @example
 ```ts
 isDigit('7',); // true
 isDigit('G',); // false
 ```
 */
function isDigit(character: string,): boolean {
  return (character >= '0') && (character <= '9');
}

/**
 A size as the number of bytes the manager answers it in, or the text unchanged when it is not a size, so that `3G` in a file and
 `3221225472` from the manager compare equal.

 @param value - the size as the file writes it or as the manager answers it

 @returns the number of bytes as text, or the value unchanged

 @example
 ```ts
 bytesOrText('3G',); // '3221225472'
 bytesOrText('infinity',); // 'infinity'
 ```
 */
function bytesOrText(value: string,): string {
  /**
   The value without the spaces around it.
   */
  const theWhole = value.trim();
  /**
   The value's last character, which is a suffix letter when every character before it is a digit.
   */
  const last = theWhole.slice(-1,);
  /**
   What one of the value's units stands for, which is nothing for a value whose last character is no suffix letter.
   */
  const perUnit = BYTES_PER_SUFFIX[last.toLowerCase()];
  /**
   The characters the value's count is written in, which is all but the suffix letter when the value carries one.
   */
  const count = perUnit === undefined ? theWhole : theWhole.slice(
    0,
    -1,
  );
  if (count.length === 0) {
    return theWhole;
  }
  for (const character of count) {
    if (!isDigit(character,)) {
      return theWhole;
    }
  }
  return String(Number(count,) * (perUnit ?? 1),);
}

/**
 A setting's text without the spaces around it, which is how both sides of a comparison are read for a setting the manager answers in
 the file's own words.

 @param value - the file's value or the manager's answer

 @returns the value without the spaces around it

 @example
 ```ts
 trimmed(' continue ',); // 'continue'
 ```
 */
function trimmed(value: string,): string {
  return value.trim();
}

/**
 The words the manager would run, taken out of the `ExecStart=` answer it gives, which holds a struct: the text between `argv[]=` and
 the ` ; ` after it.

 @param answer - the manager's `ExecStart=` answer

 @returns the words, or the symbol that says the answer holds no `argv[]` part

 @example
 ```ts
 theArgv('ExecStart={ path=/bin/sh ; argv[]=/bin/sh /r/p.sh ; ignore_errors=no }',); // '/bin/sh /r/p.sh'
 ```
 */
function theArgv(answer: string,): string | typeof NO_WORDS_OF_THE_EXEC_START {
  /**
   The words the struct writes the program's own words after.
   */
  const opensWith = 'argv[]=';
  /**
   Where the answer writes those opening words, or minus one when it writes none.
   */
  const opens = answer.indexOf(opensWith,);
  if (opens === (-1)) {
    return NO_WORDS_OF_THE_EXEC_START;
  }
  /**
   Where the program's words end, which is the ` ; ` the struct writes after them.
   */
  const ends = answer.indexOf(
    ' ;',
    opens,
  );
  if (ends === (-1)) {
    return NO_WORDS_OF_THE_EXEC_START;
  }
  return answer.slice(
    opens + opensWith.length,
    ends,
  );
}

//endregion

//region The settings compared

/**
 The settings the check compares, by unit name, and the reason each is in the list: they are the words that decide what a move of main
 runs and what that run may use.

 `Description` alone is not enough, which the container measured on 2026-12-08: the file a merge had changed kept its description and
 changed its program, its swap cap, its task cap and its OOM policy, so a check that compared the description alone would have called the
 older copy the file's. A setting whose answer the manager writes in another form is read through that form: a size as bytes, a program
 as the `argv[]` of its struct
 (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).
 */
export const COMPARED_SETTINGS: Readonly<Record<string, readonly ComparedSetting[]>> = {
  [PATH_UNIT_NAME]: [
    {
      setting: 'Description',
      property: 'Description',
      read: trimmed,
      fromFile: trimmed,
    },
    {
      setting: 'PathChanged',
      property: 'Paths',
      read: trimmed,
      fromFile: function namesTheWatch(value: string,): string {
        return `${value.trim()} (PathChanged)`;
      },
    },
    {
      setting: 'Unit',
      property: 'Unit',
      read: trimmed,
      fromFile: trimmed,
    },
  ],
  [SERVICE_UNIT_NAME]: [
    {
      setting: 'Description',
      property: 'Description',
      read: trimmed,
      fromFile: trimmed,
    },
    {
      setting: 'ExecStart',
      property: 'ExecStart',
      read: theArgv,
      fromFile: trimmed,
    },
    ...[
      'MemoryMax',
      'MemorySwapMax',
    ].map(function bytesOne(setting: string,): ComparedSetting {
      return {
        setting,
        property: setting,
        read: bytesOrText,
        fromFile: bytesOrText,
      };
    },),
    {
      setting: 'OOMPolicy',
      property: 'OOMPolicy',
      read: trimmed,
      fromFile: trimmed,
    },
    {
      setting: 'TasksMax',
      property: 'TasksMax',
      read: bytesOrText,
      fromFile: bytesOrText,
    },
  ],
};

/**
 One setting where the words the manager holds are not the words the file on disk gives it.
 */
export type Disagreement = {
  /**
   The setting's own name.
   */
  readonly setting: string;

  /**
   The manager's answer about the copy it holds.
   */
  readonly theManager: string;

  /**
   What the file on disk sets it to.
   */
  readonly theFile: string;
};

/**
 What a comparison of one unit's file with the words the manager holds is given.
 */
export type AUnitAndItsWords = {
  /**
   The unit the answers are about.
   */
  readonly unitName: string;

  /**
   The unit file's text, as it is on disk.
   */
  readonly text: string;

  /**
   The manager's answers about the copy it holds.
   */
  readonly answers: ReadonlyMap<string, string>;
};

/**
 What one unit's file and the manager's copy of it disagree on, and the settings that were compared at all.
 */
export type ComparisonOfAUnit = {
  /**
   Each setting they disagree on.
   */
  readonly disagreements: readonly Disagreement[];

  /**
   The names of the settings read from both sides, which holds none for a unit the table names none of.
   */
  readonly compared: readonly string[];
};

/**
 The settings a unit file makes, by name, with the last value it gives each, which is the one the manager keeps.

 @param text - the unit file's text

 @returns each setting's name and value

 @example
 ```ts
 theSettingsIn('[Service]\nExecStart=/bin/true\n',); // Map { 'ExecStart' => '/bin/true' }
 ```
 */
export function theSettingsIn(text: string,): ReadonlyMap<string, string> {
  /**
   Each setting the file makes, the last one winning where the file names one twice.
   */
  const settings = new Map<string, string>();
  for (const line of text.split('\n',)) {
    /**
     The line without the spaces a writer indents a section's settings with.
     */
    const one = line.trim();
    /**
     Where the setting's name ends.
     */
    const equals = one.indexOf('=',);
    if ((one.length === 0)
      || one.startsWith('#',)
      || one.startsWith('[',)
      || (equals === (-1))) {
      continue;
    }
    /**
     The setting's own name, without the spaces a writer puts around it.
     */
    const name = one.slice(
      0,
      equals,
    )
      .trim();
    /**
     What the file sets it to, without those spaces.
     */
    const value = one.slice(equals + 1,)
      .trim();
    settings.set(
      name,
      value,
    );
  }
  return settings;
}

/**
 The properties the manager answered about one unit, by name.

 @param answered - what the manager said, one `property=value` line each

 @returns each property's answer

 @example
 ```ts
 theAnswersIn('OOMPolicy=continue\nTasksMax=1024\n',); // Map { 'OOMPolicy' => 'continue', 'TasksMax' => '1024' }
 ```
 */
export function theAnswersIn(answered: string,): ReadonlyMap<string, string> {
  /**
   The manager's answers, by property.
   */
  const answers = new Map<string, string>();
  for (const line of answered.split('\n',)) {
    /**
     Where the property's name ends.
     */
    const equals = line.indexOf('=',);
    if (equals === (-1)) {
      continue;
    }
    /**
     The property's own name, without the spaces the manager puts around it.
     */
    const property = line.slice(
      0,
      equals,
    )
      .trim();
    /**
     What the manager answered it with, kept as it wrote it.
     */
    const answer = line.slice(equals + 1,);
    answers.set(
      property,
      answer,
    );
  }
  return answers;
}

/**
 The settings where the manager's copy of a unit is not the file on disk, and the settings that were compared at all.

 A setting the file does not set, or one the manager answered nothing about, is compared by neither side and is not one of them, and a
 reading that finds no words to compare is skipped rather than called different: the caller reports what it can compare.

 @param unitName - the unit the answers are about

 @param text - the unit file's text, as it is on disk

 @param answers - the manager's answers about the copy it holds

 @returns each setting they disagree on, and the names of the settings read from both sides, which holds none for a unit the table names
 none of

 @example
 ```ts
 theDisagreementsOf({ unitName: SERVICE_UNIT_NAME, text, answers, },); // { disagreements: [...], compared: ['Description', ...] }
 ```
 */
export function theDisagreementsOf({
  unitName,
  text,
  answers,
}: AUnitAndItsWords,): ComparisonOfAUnit {
  /**
   What the file gives each of its settings.
   */
  const settings = theSettingsIn(text,);
  /**
   Each setting the two disagree on, one entry each.
   */
  const disagreements: Disagreement[] = [];
  /**
   The settings this comparison read from both sides.
   */
  const compared: string[] = [];
  for (const setting of COMPARED_SETTINGS[unitName] ?? []) {
    /**
     What the file sets, which nothing is compared with when the file does not set it.
     */
    const theFile = settings.get(setting.setting,);
    if (theFile === undefined) {
      continue;
    }
    /**
     The manager's answer about its copy.
     */
    const answered = answers.get(setting.property,);
    if (answered === undefined) {
      continue;
    }
    /**
     The manager's answer as the words to compare, which is the one symbol when its own answer holds none.
     */
    const theManager = setting.read(answered,);
    if ((typeof theManager) === 'symbol') {
      continue;
    }
    compared.push(setting.setting,);
    if (theManager !== setting.fromFile(theFile,)) {
      disagreements.push({
        setting: setting.setting,
        theManager: answered.trim(),
        theFile,
      },);
    }
  }
  return {
    disagreements,
    compared,
  };
}

//endregion
