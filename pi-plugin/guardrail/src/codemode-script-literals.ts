/**
 Reads the string and template literals one JavaScript script spells.
 
 Code mode runs a script a model wrote, and a guard that reads its text needs
 the literals rather than the source: a command the script builds at run time is
 a template literal or a joined string, while a comment or an identifier that
 spells the same words is not.
 
 This reader is a scanner, not a JavaScript parser:
 it knows comments, escapes, quoted literals, and template substitutions,
 and it treats a slash as arithmetic rather than as the start of a regular
 expression, which the guard's README names as a limit.
 
 @module
 */

import {
  ASTERISK as asteriskCharacter,
  blockCommentEnd as blockCommentEndAt,
  lineCommentEnd as lineCommentEndAt,
  PLUS as plusOperator,
  QUOTED_DELIMITERS as quotedDelimiters,
  quotedLiteralEnd as quotedLiteralEndAt,
  scanTemplate as scanTemplateAt,
  SLASH as slashCharacter,
  TEMPLATE_DELIMITER as templateDelimiter,
  UNTERMINATED as unterminatedScan,
} from './codemode-template-scan.ts';

export {
  blockCommentEnd,
  lineCommentEnd,
  quotedLiteralEnd,
  scanTemplate,
  substitutionEnd,
} from './codemode-template-scan.ts';

//region Types

/**
 One literal a script spells.
 */
type ScriptLiteral = {
  /**
   Whether the literal is a template, which may hold substitutions.
   */
  readonly isTemplate: boolean;
  /**
   Text the literal copies, with each substitution replaced by a space.
   */
  readonly text: string;
  /**
   Whether a template holds a substitution, so the script computes part of its text.
   */
  readonly holdsSubstitution: boolean;
  /**
   Whether the literal stands beside a `+`, so the script joins its text to another value.
   */
  readonly joinedWithPlus: boolean;
};

//endregion Types

//region Literal reads

/**
 Reports whether the character at one offset is part of the source rather than spacing.
 
 @param character - character to inspect
 
 @returns whether the character is neither whitespace nor a line break
 
 @example
 ```ts
 isSignificantCharacter('+'); // true
 isSignificantCharacter(' '); // false
 ```
 */
function isSignificantCharacter(character: string,): boolean {
  return character.trim() !== '';
}

/**
 Reads the operator standing just before or just after a literal.
 
 @param source - script text being read
 
 @param from - offset to start the search at
 
 @param step - direction to search in
 
 @returns the first significant character that way, or undefined when the source ends first
 
 @example
 ```ts
 operatorBeside({ source: `'a' + b`, from: 4, step: 1, }); // '+'
 ```
 */
function operatorBeside({
  source,
  from,
  step,
}: {
  readonly source: string;
  readonly from: number;
  readonly step: number;
},): string {
  return (function readsCharacters(): string {
    for (let offset = from; (offset >= 0) && (offset < source.length); offset += step) {
      /**
       Character at the inspected offset.
       */
      const character = source[offset] ?? '';
      if (isSignificantCharacter(character,))
        return character;
    }
    return '';
  })();
}

/**
 Reads every string and template literal a script spells.
 
 @param source - script text a model wrote
 
 @returns the literals in reading order
 
 @example
 ```ts
 scriptLiterals(`const c = \`rm -rf \${d}\`;`); // [{ isTemplate: true, text: 'rm -rf  ', holdsSubstitution: true, joinedWithPlus: false }]
 ```
 */
function scriptLiterals(source: string,): readonly ScriptLiteral[] {
  /**
   Literals read so far.
   */
  const literals: ScriptLiteral[] = [];
  for (let offset = 0; offset < source.length; offset += 1) {
    /**
     Character at the inspected offset.
     */
    const character = source[offset];
    if ((character === slashCharacter) && (source[offset + 1] === slashCharacter)) {
      offset = lineCommentEndAt({
        source,
        from: offset + 2,
      },);
      continue;
    }
    if ((character === slashCharacter) && (source[offset + 1] === asteriskCharacter)) {
      offset = blockCommentEndAt({
        source,
        from: offset + 2,
      },) - 1;
      continue;
    }
    if (quotedDelimiters.has(character ?? '',)) {
      /**
       Offset just past the literal's closing quote, or -1 when none closes.
       */
      const end = quotedLiteralEndAt({
        source,
        from: offset + 1,
      },);
      /**
       Offset where the literal stops, which a missing quote puts at the source end.
       */
      const literalEnd = end === unterminatedScan
        ? source.length
        : end;
      literals.push({
        isTemplate: false,
        text: source.slice(
          offset + 1,
          Math.max(
            literalEnd - 1,
            offset + 1,
          ),
        ),
        holdsSubstitution: false,
        joinedWithPlus: standsBesidePlus({
          source,
          start: offset,
          end: literalEnd,
        },),
      },);
      offset = literalEnd - 1;
      continue;
    }
    if (character !== templateDelimiter)
      continue;
    /**
     The template literal that starts at this backtick.
     */
    const template = scanTemplateAt({
      source,
      from: offset + 1,
    },);
    literals.push({
      isTemplate: true,
      text: template.text,
      holdsSubstitution: template.holdsSubstitution,
      joinedWithPlus: standsBesidePlus({
        source,
        start: offset,
        end: template.end,
      },),
    },);
    offset = template.end - 1;
  }
  return literals;
}

/**
 Reports whether a literal stands beside a `+` operator.
 
 @param source - script text being read
 
 @param start - offset of the literal's opening delimiter
 
 @param end - offset just past the literal's closing delimiter
 
 @returns whether a `+` sits directly before or after the literal
 
 @example
 ```ts
 standsBesidePlus({ source: `'rm' + d`, start: 0, end: 4, }); // true
 ```
 */
function standsBesidePlus({
  source,
  start,
  end,
}: {
  readonly source: string;
  readonly start: number;
  readonly end: number;
},): boolean {
  return (operatorBeside({
    source,
    from: start - 1,
    step: -1,
  },) === plusOperator)
    || (operatorBeside({
      source,
      from: end,
      step: 1,
    },) === plusOperator);
}

//endregion Literal reads

export {
  isSignificantCharacter,
  scriptLiterals,
  standsBesidePlus,
};
export type { ScriptLiteral, };
