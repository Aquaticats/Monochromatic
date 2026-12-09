/**
 The suite name every `describe` call of one unit test file gives itself, read from the file's text, and the files of one
 folder whose every suite is given nothing.

 A file's suite name is what a passing run prints a `[PASS]` line under, and a file whose every suite is given nothing
 prints no such line at all: the harness writes a suite's `PASS` line at `debug` where its name is empty
 (`package/test-harness/core/src/describe.ts:382`) and a per-test `PASS` line is `debug` too
 (`package/test-harness/core/src/it.ts:89`), so the exit status is the only evidence such a file ran.

 The text is read as `the-code-a-unit-test-file-is-read-as.ts` answers it, which is its code with every comment blanked
 and every string literal's content blanked and its quotes kept. A suite's name is therefore the two quotes of an empty
 literal and nothing else, so the word `describe` a doc comment or a fixture string writes is no suite of the file.

 What the reading cannot see: a call a file reaches through another name (`const suite = describe;`), a suite whose name
 is computed (such a name counts as a name, though it could be empty at run time), and a suite a run skips (a skipped suite
 writes a `SKIP` line and no `PASS` line, and the skip stands nowhere in the text).
 */
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join } from 'node:path';

import {
  LINE_END,
  LITERAL_QUOTES,
  afterSpaces,
  codeOf,
  isIdentifierCharacter,
} from './the-code-a-unit-test-file-is-read-as.ts';

//region The words a suite's name is read between

/**
 The name every unit test file of this repository ends with, which a package's `test:unit` task discovers
 (`package/git-policy/cli/bin/native-check-ran-what-it-says.ts`).
 */
export const UNIT_TEST_FILE_END = '.unit.test.ts';

/**
 The word a suite is described with.
 */
const DESCRIBE = 'describe';

/**
 The property a suite's name stands after.
 */
const NAME_PROPERTY = 'name';

/**
 The character a property's name follows.
 */
const PROPERTY_SEPARATOR = ':';

/**
 The characters that open a group of code: an object, a call or an array.
 */
const GROUP_OPENERS = '{([';

/**
 The characters that close a group of code.
 */
const GROUP_CLOSERS = '})]';

//endregion The words a suite's name is read between

//region What one reading answers

/**
 One `describe` call's name, as a source text writes it.
 */
export type ASuiteName = {
  /**
   Line of the source the call's opening parenthesis stands on, counting from one.
   */
  readonly line: number;
  /**
   Whether the name is a string literal that writes nothing.
   */
  readonly empty: boolean;
};

/**
 Whether one call is a `describe` call the reading follows, with the name it writes.
 */
type TheNameOfADescribeCall = {
  /**
   Whether this is a call the reading follows.
   */
  readonly found: boolean;
  /**
   Line of the source the call's opening parenthesis stands on, counting from one, which is zero when no call was found.
   */
  readonly line: number;
  /**
   Whether the name is a string literal that writes nothing, which is false when no call was found.
   */
  readonly empty: boolean;
};

/**
 Whether one options object holds the property asked for, with the position just after its colon.
 */
type ThePropertyOfAnObject = {
  /**
   Whether the object holds the property at its own level.
   */
  readonly found: boolean;
  /**
   The position just after the property's colon, which is zero when the object holds no such property.
   */
  readonly after: number;
};

/**
 Whether one file gives every suite nothing, with the line that says so.
 */
type AFinding = {
  /**
   Whether the file gives every suite nothing, which is what a finding says.
   */
  readonly found: boolean;
  /**
   The line naming the file and the line its own suite stands on, which is empty when the file gives a suite a name.
   */
  readonly text: string;
};

/**
 The result of reading one folder: the unit test files it holds, and one finding for each of them whose every suite
 writes nothing.
 */
export type TheUnitTestFilesOfAFolder = {
  /**
   The file names the reading took, in code unit order.
   */
  readonly files: readonly string[];
  /**
   One line for each file whose every `describe` is given nothing, each naming the file and the line.
   */
  readonly findings: readonly string[];
};

//endregion What one reading answers

//region The names one text's suites give

/**
 Whether the value at one position of the code is a string literal that writes nothing.

 @param code - the code the value stands in

 @param at - the position of the value's first character

 @returns whether the value is an empty literal
 */
function isAnEmptyLiteral({
  code,
  at,
}: {
  readonly code: string;
  readonly at: number;
},): boolean {
  /**
   The quote the value begins with, which is no quote for a value that is no literal.
   */
  const quote = code.charAt(at,);
  return LITERAL_QUOTES.includes(quote,) && (code.charAt(at + 1,) === quote);
}

/**
 Where one options object's property stands, at that object's own level.

 A property of a nested object, or of an array the object holds, stands at a deeper level and is no answer to this
 question.

 @param code - the code the object stands in

 @param from - the position just after the object's opening brace

 @param property - the property's own name

 @returns whether the object holds the property, and the position just after its colon

 @example
 ```ts
 const found = afterPropertyOf({ code: "{ name: '' }", from: 1, property: 'name' });
 ```
 */
export function afterPropertyOf({
  code,
  from,
  property,
}: {
  readonly code: string;
  readonly from: number;
  readonly property: string;
},): ThePropertyOfAnObject {
  /**
   Where the walk stands, and how many groups of code it has opened and not closed.
   */
  const walked = {
    at: from,
    level: 1,
  };
  while (walked.at < code.length) {
    /**
     The character the walk stands on.
     */
    const character = code.charAt(walked.at,);
    if (GROUP_OPENERS.includes(character,)) {
      walked.level += 1;
      walked.at += 1;
      continue;
    }
    if (GROUP_CLOSERS.includes(character,)) {
      walked.level -= 1;
      if (walked.level === 0)
        return {
          found: false,
          after: 0,
        };
      walked.at += 1;
      continue;
    }
    if ((walked.level === 1)
      && code.startsWith(
        property,
        walked.at,
      )
      && (!isIdentifierCharacter({ character: code.charAt(walked.at - 1,), },))
      && (!isIdentifierCharacter({ character: code.charAt(walked.at + property.length,), },))
    ) {
      /**
       The position just after the property's colon, or the position of whatever character follows its name.
       */
      const colon = afterSpaces({
        text: code,
        from: walked.at + property.length,
      },);
      if (code.charAt(colon,) === PROPERTY_SEPARATOR) {
        return {
          found: true,
          after: colon + 1,
        };
      }
    }
    walked.at += 1;
  }
  return {
    found: false,
    after: 0,
  };
}

/**
 The name one `describe` call's options object gives, or that the call holds no options object this reading follows.

 A name that is no string literal counts as a name: the reading cannot know whether a computed name writes nothing, so it
 keeps a suite it cannot judge rather than failing a file on a guess.

 @param code - the code the call stands in

 @param from - the position just after the word `describe`

 @returns whether this is a call the reading follows, with the name it writes

 @example
 ```ts
 const name = nameOfDescribeCall({ code: "describe({ name: '', children: [] })", from: 8 });
 ```
 */
export function nameOfDescribeCall({
  code,
  from,
}: {
  readonly code: string;
  readonly from: number;
},): TheNameOfADescribeCall {
  /**
   The position of the call's opening parenthesis.
   */
  const open = afterSpaces({
    text: code,
    from,
  },);
  if (code.charAt(open,) !== '(')
    return {
      found: false,
      line: 0,
      empty: false,
    };
  /**
   The position of the options object's opening brace.
   */
  const brace = afterSpaces({
    text: code,
    from: open + 1,
  },);
  if (code.charAt(brace,) !== '{')
    return {
      found: false,
      line: 0,
      empty: false,
    };
  /**
   Where the object's name property stands.
   */
  const property = afterPropertyOf({
    code,
    from: brace + 1,
    property: NAME_PROPERTY,
  },);
  if (!property.found)
    return {
      found: false,
      line: 0,
      empty: false,
    };
  /**
   The position of the name's value.
   */
  const value = afterSpaces({
    text: code,
    from: property.after,
  },);
  return {
    found: true,
    line: code.slice(
      0,
      open,
    )
      .split(LINE_END,)
      .length,
    empty: isAnEmptyLiteral({
      code,
      at: value,
    },),
  };
}

/**
 Every `describe` call's name one source text writes, in the order the text writes them.

 @param text - the source text to read

 @returns the name of each call the reading follows

 @example
 ```ts
 const names = suiteNamesIn({ text: "await describe({ name: 'a suite', children: [] });" });
 ```
 */
export function suiteNamesIn({ text }: { readonly text: string; },): readonly ASuiteName[] {
  /**
   The text's code, which the reading walks.
   */
  const code = codeOf({ text, },);
  /**
   The names found so far.
   */
  const names: ASuiteName[] = [];
  /**
   Where the walk of the code stands, at the word `describe` it found.
   */
  const walked = { at: code.indexOf(DESCRIBE,), };
  while (walked.at >= 0) {
    if ((!isIdentifierCharacter({ character: code.charAt(walked.at - 1,), },))
      && (!isIdentifierCharacter({ character: code.charAt(walked.at + DESCRIBE.length,), },))
    ) {
      /**
       The name this call writes.
       */
      const name = nameOfDescribeCall({
        code,
        from: walked.at + DESCRIBE.length,
      },);
      if (name.found)
        names.push({
          line: name.line,
          empty: name.empty,
        },);
    }
    walked.at = code.indexOf(
      DESCRIBE,
      walked.at + DESCRIBE.length,
    );
  }
  return names;
}

//endregion The names one text's suites give

//region The files one folder holds

/**
 The finding one file deserves, which is the line naming it and the line its own suite stands on.

 @param folder - absolute path of the folder the file stands in

 @param file - the file's name inside that folder

 @returns the finding, or that the file gives a suite a name

 @throws Error when the file cannot be read
 */
async function findingOfFile({
  folder,
  file,
}: {
  readonly folder: string;
  readonly file: string;
},): Promise<AFinding> {
  /**
   The file's path, which the finding names and the reading opens.
   */
  const path = join(
    folder,
    file,
  );
  /**
   The text of the file.
   */
  const text = await readFile(
    path,
    'utf8',
  );
  /**
   The names the file's suites give.
   */
  const names = suiteNamesIn({ text, },);
  if (names.some(function isNamed(name,) {
    return !name.empty;
  },))
    return {
      found: false,
      text: '',
    };
  /**
   The name of the file's own suite, which is the first the text writes, or nothing when the text writes no suite.
   */
  const [first,] = names;
  return {
    found: true,
    text: first === undefined
      ? `${path}: declares no describe, so a passing run of it prints no line with [PASS]`
      : `${path}:${String(first.line,)} gives every describe nothing, so a passing run of it prints no line with [PASS]; give its suite a name that says what the file tests`,
  };
}

/**
 The unit test files of one folder, and one finding for each of them whose every suite writes nothing.

 A link is no file of the folder, as it is no file to any walk of a tree here (`AGENTS.md` rule `LYD`), so only a
 regular file is read.

 @param folder - absolute path of the folder whose unit test files are read

 @returns the file names read, and one finding for each file whose every suite writes nothing

 @throws Error when the folder or one of its files cannot be read

 @example
 ```ts
 const read = await readTheUnitTestFilesOf({ folder: '/repo/package/git-policy/cli/bin' });
 ```
 */
export async function readTheUnitTestFilesOf({
  folder,
}: {
  readonly folder: string;
},): Promise<TheUnitTestFilesOfAFolder> {
  /**
   The folder's entries.
   */
  const entries = await readdir(
    folder,
    { withFileTypes: true, },
  );
  /**
   The unit test file names, in code unit order.
   */
  const files = entries
    .filter(function isUnitTestFile(entry,) {
      return (entry.isFile())
        && (entry.name
          .endsWith(UNIT_TEST_FILE_END,));
    },)
    .map(function itsName(entry,) {
      return entry.name;
    },)
    .toSorted();
  /**
   Every file's reading, taken at once.
   */
  const readings = await Promise.all(files.map(function oneFile(file,) {
    return findingOfFile({
      folder,
      file,
    },);
  },),);
  /**
   The findings found among those readings.
   */
  const findings = readings
    .filter(function isAFinding(reading,) {
      return reading.found;
    },)
    .map(function itsText(reading,) {
      return reading.text;
    },);
  return {
    files,
    findings,
  };
}

//endregion The files one folder holds
