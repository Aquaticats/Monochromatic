/**
 Parses rule blocks from Markdown: headers, continuation lines and malformed header candidates.
 */

import {
  countRuleBody,
} from './agents-rules-count.ts';
import {
  RULE_CODE_LENGTH,
  RULE_CODE_SEPARATOR,
  type MalformedCandidate,
  type ParsedDocument,
  type RuleDefinition,
  type RuleDocument,
} from './agents-rules-types.ts';

/**
 Marks a line with no malformed rule-header token.
 */
export const NO_MALFORMED_TOKEN: unique symbol = Symbol('text is not a malformed rule-header token',);

/**
 One contiguous paragraph outside headings and code fences.
 */
type Block = {
  readonly line: number;
  readonly lines: readonly string[];
};

/**
 Whether one character is an uppercase letter or a digit of a rule code.

 @param character - one UTF-16 code unit

 @returns whether the character is allowed in a rule code
 */
function isCodeCharacter(character: string,): boolean {
  return ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'));
}

/**
 Whether a line opens or closes a Markdown code fence.

 @param line - one line of Markdown

 @returns whether the line is a fence delimiter
 */
function isFenceLine(line: string,): boolean {
  /**
   Line without its leading whitespace, where a fence delimiter starts.
   */
  const trimmed = line.trimStart();
  return trimmed.startsWith('```',) || trimmed.startsWith('~~~',);
}

/**
 Whether a line is a Markdown heading.

 @param line - one line of Markdown

 @returns whether the line opens a heading
 */
function isHeadingLine(line: string,): boolean {
  return line.trimStart()
    .startsWith('#',);
}

/**
 Whether a line is one valid rule header: exactly three code characters and a colon.

 @param line - one line of Markdown

 @returns whether the line is a rule header
 */
function isRuleHeader(line: string,): boolean {
  if (line.length !== (RULE_CODE_LENGTH + 1)) return false;
  if (line[RULE_CODE_LENGTH] !== RULE_CODE_SEPARATOR) return false;
  for (const character of line.slice(
    0,
    RULE_CODE_LENGTH,
  )) {
    if (!isCodeCharacter(character,)) return false;
  }
  return true;
}

/**
 The token before the colon when a line is a malformed rule-header candidate.

 @param line - one line of Markdown

 @returns the uppercase token, or {@link NO_MALFORMED_TOKEN}

 @example
 ```ts
 malformedTokenOf('AB:');
 ```
 */
export function malformedTokenOf(line: string,): string | typeof NO_MALFORMED_TOKEN {
  if (!line.endsWith(':',)) return NO_MALFORMED_TOKEN;
  /**
   Text before the colon.
   */
  const token = line.slice(
    0,
    -1,
  );
  if (token.length === 0) return NO_MALFORMED_TOKEN;
  for (const character of token) {
    if ((!isCodeCharacter(character,)) && (character !== '_')) return NO_MALFORMED_TOKEN;
  }
  return token;
}

/**
 Splits text into lines, reading CRLF as one line ending.

 @param text - whole document text

 @returns the document's lines
 */
function linesOf(text: string,): string[] {
  /**
   Document text with CRLF line endings turned into LF.
   */
  const normalized = text.replaceAll(
    '\r\n',
    '\n',
  );
  return normalized.split('\n',);
}

/**
 Collects the contiguous blocks of a Markdown document outside headings and fences.

 @param lines - document lines

 @returns each block with its first line number
 */
function blocksOf(lines: readonly string[],): Block[] {
  /**
   Accumulated blocks and the open block's state.
   */
  const state = {
    blocks: [] as Block[],
    current: [] as string[],
    line: 0,
    inFence: false,
  };
  /**
   Closes the open block when one is open.
   */
  function flush(): void {
    if (state.current
      .length
      > 0) {
      state.blocks
        .push({
          line: state.line,
          lines: state.current,
        },);
      state.current = [];
    }
  }
  for (let index = 0; index < lines.length; index += 1) {
    /**
     Current line of the document.
     */
    const line = lines[index] ?? '';
    if (isFenceLine(line,)) {
      flush();
      state.inFence = !state.inFence;
      continue;
    }
    if (state.inFence) continue;
    if ((line.trim() === '') || isHeadingLine(line,)) {
      flush();
      continue;
    }
    if (state.current
      .length
      === 0) state.line = index + 1;
    state.current
      .push(line,);
  }
  flush();
  return state.blocks;
}

/**
 Parses the rule blocks and malformed header candidates of one document.

 @param document - Markdown document

 @returns its rules and malformed candidate lines

 @example
 ```ts
 parseDocument({ document: { path: 'AGENTS.md', text: 'TST:\nbody\n' } });
 ```
 */
export function parseDocument({ document, }: { readonly document: RuleDocument; },): ParsedDocument {
  /**
   Rule blocks found in this document.
   */
  const rules: RuleDefinition[] = [];
  /**
   Malformed header candidates found in this document.
   */
  const candidates: MalformedCandidate[] = [];
  for (const block of blocksOf(linesOf(document.text,),)) {
    /**
     First line of the block.
     */
    const first = block.lines[0] ?? '';
    if (isRuleHeader(first,)) {
      /**
       Word and grapheme counts of the rule body.
       */
      const counts = countRuleBody({ lines: block.lines, },);
      rules.push({
        file: document.path,
        line: block.line,
        code: first.slice(
          0,
          RULE_CODE_LENGTH,
        ),
        words: counts.words,
        graphemes: counts.graphemes,
      },);
      for (let index = 1; index
        < block.lines
          .length; index += 1) {
        /**
         One continuation line of the rule block.
         */
        const line = block.lines[index] ?? '';
        if (isRuleHeader(line,)) {
          candidates.push({
            line: block.line + index,
            token: line.slice(
              0,
              RULE_CODE_LENGTH,
            ),
            detail: 'a rule continuation line looks like a rule header; separate rules with a blank line',
          },);
        }
      }
      continue;
    }
    /**
     Candidate malformed header token, when the block starts with one.
     */
    const token = malformedTokenOf(first,);
    if (token !== NO_MALFORMED_TOKEN) {
      candidates.push({
        line: block.line,
        token,
        detail: `malformed rule code "${token}": a rule code is exactly three uppercase letters or digits followed by a colon`,
      },);
    }
  }
  return {
    rules,
    malformed: candidates,
  };
}
