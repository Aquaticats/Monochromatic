/**
 Reads which kind of Pants target a committed BUILD file declares under one name.

 A BUILD file is Python. This reads only what that needs: strings, comments and brackets, so that text inside a string
 or a comment is never taken for a declaration, and `name="..."` of a call that is not nested in another call. A target
 whose name this cannot read for certain has no kind here, and the Pants command guard then hands the command to Pants.

 Imports only `node:` modules, because the guard runs before any dependency is installed.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- the Pants command guard and the task runner read a few committed BUILD files before any work starts. */

import {
  existsSync,
  readdirSync,
  readFileSync,
} from 'node:fs';
import {
  dirname,
  join,
} from 'node:path';

//region Sentinels

/**
 Answer of {@link targetKindInBuildText} and {@link pantsTargetKindOfAddress} when the target's kind is not known.
 */
export const NO_TARGET_KIND: unique symbol = Symbol('no single BUILD declaration names the target',);

//endregion Sentinels

//region Repository

/**
 File whose folder is the root Pants resolves `//` addresses against.
 */
export const PANTS_CONFIG_FILE = 'pants.toml';

/**
 Finds the repository root at or above a folder.

 @param start - absolute folder to search from

 @returns the folder holding `pants.toml`, or the start when no folder above it does

 @example
 ```ts
 repositoryRootOf('/repo/package/a/b');
 // '/repo'
 ```
 */
export function repositoryRootOf(start: string,): string {
  for (
    let folder = start;
    ;
    folder = dirname(folder,)
  ) {
    if (existsSync(join(
      folder,
      PANTS_CONFIG_FILE,
    ),))
      return folder;
    if (dirname(folder,) === folder)
      return start;
  }
}

//endregion Repository

//region Tokens

/**
 One word, string or other character of a BUILD file.
 */
type BuildToken = {
  readonly type: 'word' | 'string' | 'mark';
  readonly value: string;
};

/**
 Characters a Python name or keyword is made of.
 */
const WORD_CHARACTERS = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_';

/**
 Characters that separate tokens and mean nothing here.
 */
const BLANK_CHARACTERS = ' \t\r\n\\';

/**
 How many quote characters open and close a string that may hold line breaks.
 */
const LONG_QUOTE_LENGTH = 3;

/**
 {@link WORD_CHARACTERS} as a set, asked once for every character of a BUILD file.
 */
const WORDS: ReadonlySet<string> = new Set(WORD_CHARACTERS,);

/**
 {@link BLANK_CHARACTERS} as a set.
 */
const BLANKS: ReadonlySet<string> = new Set(BLANK_CHARACTERS,);

/**
 Position just past the string that starts at a quote character, and the text between its quotes as written.

 @param text - BUILD file text

 @param start - position of the opening quote

 @returns the position after the closing quote, or the end of the text for an unclosed string, and the contents

 @example
 ```ts
 stringAt({ text: '"a" b', start: 0, });
 // { end: 3, value: 'a' }
 ```
 */
function stringAt({
  text,
  start,
}: {
  readonly text: string;
  readonly start: number;
},): {
  readonly end: number;
  readonly value: string;
} {
  /**
   The quote character.
   */
  const quote = text.charAt(start,);
  /**
   Three of it, which opens a string that may hold line breaks and single quotes.
   */
  const long = quote.repeat(LONG_QUOTE_LENGTH,);
  /**
   What opens and closes this string.
   */
  const closer = text.startsWith(
    long,
    start,
  ) ? long : quote;
  for (
    let at = text.indexOf(
      closer,
      start + closer.length,
    );
    at !== (-1);
    at = text.indexOf(
      closer,
      at + 1,
    )
  ) {
    /**
     Position right before this quote.
     */
    const before = at - 1;
    /**
     Backslashes right before this quote; an odd number makes the quote part of the string.
     */
    let backslashes = 0;
    while (text.charAt(before - backslashes,) === '\\')
      backslashes += 1;
    if ((backslashes % 2) === 0)
      return {
        end: at + closer.length,
        value: text.slice(
          start + closer.length,
          at,
        ),
      };
  }
  return {
    end: text.length,
    value: text.slice(start + closer.length,),
  };
}

/**
 The words, strings and marks of a BUILD file, with comments and blanks left out.

 @param text - BUILD file text

 @returns the tokens in order

 @example
 ```ts
 [...buildTokensOf('files(name="a") # b')].map((token) => token.value);
 // ['files', '(', 'name', '=', 'a', ')']
 ```
 */
function* buildTokensOf(text: string,): Generator<BuildToken> {
  for (let at = 0; at < text.length;) {
    /**
     The character at this position.
     */
    const character = text.charAt(at,);
    if (BLANKS.has(character,)) {
      at += 1;
      continue;
    }
    if (character === '#') {
      /**
       End of the comment's line.
       */
      const lineEnd = text.indexOf(
        '\n',
        at,
      );
      at = lineEnd === (-1) ? text.length : lineEnd;
      continue;
    }
    if ((character === '"') || (character === '\'')) {
      /**
       The string that starts here.
       */
      const string = stringAt({
        text,
        start: at,
      },);
      yield {
        type: 'string',
        value: string.value,
      };
      at = string.end;
      continue;
    }
    if (WORDS.has(character,)) {
      /**
       Position just past the word.
       */
      let end = at + 1;
      while ((end < text.length) && WORDS.has(text.charAt(end,),))
        end += 1;
      yield {
        type: 'word',
        value: text.slice(
          at,
          end,
        ),
      };
      at = end;
      continue;
    }
    yield {
      type: 'mark',
      value: character,
    };
    at += 1;
  }
}

//endregion Tokens

//region Declarations

/**
 One target a BUILD file declares with a name written as a string.
 */
export type DeclaredTarget = {
  readonly kind: string;
  readonly name: string;
};

/**
 How many of the last tokens show a `name` argument: what stands before `name`, `name`, `=` and the string.
 */
const NAME_ARGUMENT_LENGTH = 4;

/**
 Every target a BUILD file's text declares with a literal name: the call's own word is its kind.

 @param text - BUILD file text

 @returns the declarations in order

 @example
 ```ts
 targetsDeclaredInBuildText('files(name="sources", sources=[])\n');
 // [{ kind: 'files', name: 'sources' }]
 ```
 */
export function targetsDeclaredInBuildText(text: string,): readonly DeclaredTarget[] {
  /**
   Declarations found so far.
   */
  const declared: DeclaredTarget[] = [];
  /**
   The last tokens seen, newest last.
   */
  const recent: BuildToken[] = [];
  /**
   How many brackets are open.
   */
  let depth = 0;
  /**
   Word of the outermost open call, empty when none is open.
   */
  let call = '';
  for (const token of buildTokensOf(text,)) {
    /**
     Whether the token ends an argument of the outermost call.
     */
    const endsArgument = (depth === 1) && (token.type === 'mark')
      && ((token.value === ',') || (token.value === ')'));
    if (endsArgument && (call !== '')) {
      /**
       What stands before `name`, `name`, `=` and the value.
       */
      const [before, keyword, equals, value,] = recent;
      if (((before?.value === '(')
        || (before?.value === ','))
        && (keyword?.value === 'name')
        && (equals?.value === '=')
        && (value?.type === 'string'))
        declared.push({
          kind: call,
          name: value.value,
        },);
    }
    if ((token.type === 'mark') && ('([{'.includes(token.value,))) {
      if (depth === 0) {
        /**
         What stands right before the bracket.
         */
        const word = recent.at(-1,);
        call = ((token.value === '(') && (word?.type === 'word')) ? word.value : '';
      }
      depth += 1;
    }
    else if ((token.type === 'mark') && (')]}'.includes(token.value,))) {
      depth = Math.max(
        depth - 1,
        0,
      );
      if (depth === 0)
        call = '';
    }
    recent.push(token,);
    if (recent.length > NAME_ARGUMENT_LENGTH)
      recent.shift();
  }
  return declared;
}

/**
 The kind of the one declaration that carries a name.

 @param declared - declarations to look through

 @param targetName - name to find

 @returns the kind, or {@link NO_TARGET_KIND} when no declaration or more than one carries the name
 */
function kindOfOnlyDeclaration({
  declared,
  targetName,
}: {
  readonly declared: readonly DeclaredTarget[];
  readonly targetName: string;
},): string | typeof NO_TARGET_KIND {
  /**
   Declarations of that name.
   */
  const named = declared.filter(function carriesName(target,) {
    return target.name === targetName;
  },);
  /**
   The first of them.
   */
  const [only,] = named;
  return ((named.length === 1) && only) ? only.kind : NO_TARGET_KIND;
}

/**
 The target kind one BUILD file's text declares for a target name.

 @param text - BUILD file text

 @param targetName - name field value to find

 @returns the kind, or {@link NO_TARGET_KIND} when no declaration or more than one carries the name

 @example
 ```ts
 targetKindInBuildText({ text: 'files(name="sources", sources=[])\n', targetName: 'sources' });
 // 'files'
 ```
 */
export function targetKindInBuildText({
  text,
  targetName,
}: {
  readonly text: string;
  readonly targetName: string;
},): string | typeof NO_TARGET_KIND {
  return kindOfOnlyDeclaration({
    declared: targetsDeclaredInBuildText(text,),
    targetName,
  },);
}

/**
 Name Pants reads as a build file beside `BUILD` itself.
 */
const BUILD_FILE_NAME = 'BUILD';

/**
 The target kind the BUILD files of one folder declare for one concrete address.

 @param address - address from the repository root, such as `//package/a/b:task` or `//:task`

 @param repositoryRoot - repository root holding `pants.toml`

 @returns the kind, or {@link NO_TARGET_KIND} when the address is not of that form, its folder is absent, or no single
 declaration carries the name

 @throws Error when a BUILD file of the folder cannot be read

 @example
 ```ts
 pantsTargetKindOfAddress({ address: '//package/mvm/cli:run', repositoryRoot: '/repo' });
 // 'run_shell_command'
 ```
 */
export function pantsTargetKindOfAddress({
  address,
  repositoryRoot,
}: {
  readonly address: string;
  readonly repositoryRoot: string;
},): string | typeof NO_TARGET_KIND {
  /**
   Position of the colon between the folder and the target name.
   */
  const colonAt = address.indexOf(':',);
  if ((!address.startsWith('//',)) || (colonAt === (-1)))
    return NO_TARGET_KIND;
  /**
   Folder that declares the target.
   */
  const folder = join(
    repositoryRoot,
    address.slice(
      '//'.length,
      colonAt,
    ),
  );
  if (!existsSync(folder,))
    return NO_TARGET_KIND;
  /**
   Declarations of every build file in the folder.
   */
  const declared = readdirSync(
    folder,
    { withFileTypes: true, },
  )
    .filter(function isBuildFile(entry,) {
      return (!entry.isDirectory())
        && ((entry.name === BUILD_FILE_NAME)
          || entry.name
            .startsWith(`${BUILD_FILE_NAME}.`,));
    },)
    .flatMap(function declarationsOf(entry,) {
      return targetsDeclaredInBuildText(readFileSync(
        join(
          folder,
          entry.name,
        ),
        'utf8',
      ),);
    },);
  return kindOfOnlyDeclaration({
    declared,
    targetName: address.slice(colonAt + 1,),
  },);
}

//endregion Declarations
