/**
 Comment-driven mutation suppression.

 Syntax, mirroring the repo's oxlint disable-comment shape:

 ```ts
 // mutation-test-disable-next-line string, boolean -- reason
 // mutation-test-disable-next-line equality:>=, conditional:"false" -- reason
 // mutation-test-disable-file regex -- reason
 ```

 Family lists are optional (bare directives suppress every family).
 A family may carry one exact replacement after a colon, and then the
 directive hides only the mutants that replace the code with exactly that
 text; a bare family name keeps meaning every replacement of that family.
 Repeating a family with several replacements hides each of them, and a
 bare mention of the family wins over its restricted mentions.

 A replacement is written either bare, as a run of characters without
 whitespace, commas, or double quotes, or as a JSON string literal, which can
 hold any text (commas, colons, spaces, ` -- `, newlines, and the empty
 string as `""`). A bare replacement that is empty, or that contains a double
 quote, is rejected with a diagnostic instead of guessed at.

 Reasons after `--` are optional but land in the report so ignored
 mutants stay auditable.

 @example
 ```ts
 const rules = suppressionRules({ comments, table });
 suppressionReason({ rules, line: 4, operator: 'string', replacement: "''" });
 ```
 */

import { positionAt, } from './lines.ts';
import {
  FILE_DIRECTIVE,
  foldEntries,
  NEXT_LINE_DIRECTIVE,
  parseDirectiveTail,
  type ParsedComment,
  type SuppressionRule,
} from './suppression-directive.ts';
import type { OperatorName, } from './types.ts';

export type {
  ParsedComment,
  SuppressionRule,
} from './suppression-directive.ts';

//region Rule extraction

/**
 Parses suppression rules out of a file's comments.

 @param options - Parsed comments and the file's line-start table.

 @returns Parsed rules, possibly empty.

 @throws Error when a directive names an unknown family or holds a
 replacement that cannot be read.

 @example
 ```ts
 suppressionRules({ comments: result.comments, table: lineStarts(source) });
 ```
 */
export function suppressionRules(options: {
  readonly comments: readonly ParsedComment[];
  readonly table: readonly number[];
},): readonly SuppressionRule[] {
  return options.comments
    .flatMap(function toRules(comment,): readonly SuppressionRule[] {
    /**
     Comment text without leading whitespace.
     */
      const text = comment.value
        .trim();

      if (text.startsWith(NEXT_LINE_DIRECTIVE,)) {
      /**
       Families and reason after the next-line keyword.
       */
        const tail = parseDirectiveTail(text.slice(NEXT_LINE_DIRECTIVE.length,),);
        return [{
          line: positionAt({
            table: options.table,
            offset: comment.start,
          },)
            .line
            + 1,
          ...foldEntries(tail.entries,),
          reason: tail.reason,
        },];
      }

      if (text.startsWith(FILE_DIRECTIVE,)) {
      /**
       Families and reason after the file-level keyword.
       */
        const tail = parseDirectiveTail(text.slice(FILE_DIRECTIVE.length,),);
        return [{
          ...foldEntries(tail.entries,),
          reason: tail.reason,
        },];
      }

      return [];
    },);
}

//endregion Rule extraction

//region Rule matching

/**
 Finds every suppression rule covering one mutant.

 Returns matches instead of a nullable reason so absence stays a plain
 empty array at call sites.

 @param options - Parsed rules plus the mutant's line, family, and exact
 replacement text.

 @returns Matching rules, empty when the mutant is not suppressed.

 @example
 ```ts
 matchingSuppressions({ rules, line: 4, operator: 'string', replacement: "''" });
 ```
 */
export function matchingSuppressions(options: {
  readonly rules: readonly SuppressionRule[];
  readonly line: number;
  readonly operator: OperatorName;
  readonly replacement: string;
},): readonly SuppressionRule[] {
  return options.rules
    .filter(function matches(rule,): boolean {
      if ((rule.line !== undefined) && (rule.line !== options.line))
        return false;

      if (rule.families
        .size
        === 0)
        return true;

      if (!rule.families
        .has(options.operator,))
        return false;

      /**
       Replacements the rule is restricted to for this family, absent when
       it hides every replacement.
       */
      const restricted = rule.replacements
        .get(options.operator,);

      return (restricted === undefined)
        || restricted.has(options.replacement,);
    },);
}

//endregion Rule matching
