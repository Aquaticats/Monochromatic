/**
 SVG parsing utilities for extracting glyph cells and path data from
 the Aquaticat master glyph strip SVG exported from Figma.
 */

import {
  ATTRIBUTE_ABSENT,
  attr,
  NOT_FOUND,
  selfClosingElements,
  svgNumberRunEnd,
  whitespaceRunEnd,
} from './svg-strip-reader.ts';

//region Types: data extracted from the master SVG

/**
 SVG fill rules a glyph path may declare.
 */
export type FillRule = 'nonzero' | 'evenodd';

/**
 Raw path data extracted from a single SVG `<path>` element.
 */
export type CellPath = {
  /**
   SVG path `d` attribute string.
   */
  readonly d: string;
  /**
   Whether this path uses stroke rather than fill.
   */
  readonly isStroked: boolean;
  /**
   Stroke width when `isStroked` is true, otherwise 0.
   */
  readonly strokeWidth: number;
  /**
   SVG fill rule, defaulting to `nonzero` when the path declares none.
   */
  readonly fillRule: FillRule;
};

/**
 One glyph cell from the horizontal strip.
 */
export type Cell = {
  /**
   Absolute X offset of this cell in the master SVG.
   */
  readonly xOffset: number;
  /**
   All path elements belonging to this cell.
   */
  readonly paths: readonly CellPath[];
};

/**
 Parser-owned cell accumulator before immutable publication.
 */
type MutableCell = {
  /**
   Absolute X offset of this cell in the master SVG.
   */
  xOffset: number;
  /**
   Path elements accumulated until next cell begins.
   */
  paths: CellPath[];
};

//endregion Types

//region Transforms

/**
 Literal that opens a `translate(...)` transform.
 */
const TRANSLATE_OPENING = 'translate(';

/**
 Reads the X offset of the first well-formed `translate(...)` transform in one attribute value.
 
 The value is searched rather than tested from its start because a transform sequence such as
 `rotate(45) translate(645)` still names the cell offset. A candidate that opens `translate(`
 without an SVG number, an optional second number, and a closing parenthesis is skipped, so a
 malformed transform earlier in the value does not hide a well-formed one later.
 
 @param transform - raw `transform` attribute value
 
 @returns numeric X offset, or 0 when no well-formed transform is present
 
 @example
 ```ts
 translateOffset('translate(645)'); // 645
 translateOffset('rotate(45) translate(12.5)'); // 12.5
 translateOffset('translate(-5)'); // -5
 translateOffset('translate(10 20)'); // 10
 ```
 */
function translateOffset(transform: string,): number {
  for (let cursor = 0; cursor < transform.length;) {
    /**
     Index of the next candidate opener.
     */
    const opening = transform.indexOf(
      TRANSLATE_OPENING,
      cursor,
    );
    if (opening === NOT_FOUND)
      return 0;
    /**
     Index the first argument begins at, after any whitespace inside the opening parenthesis.
     */
    const argumentStart = whitespaceRunEnd({
      text: transform,
      start: opening + TRANSLATE_OPENING.length,
    },);
    /**
     Index one past the X argument.
     */
    const argumentEnd = svgNumberRunEnd({
      text: transform,
      start: argumentStart,
    },);
    if (argumentEnd > argumentStart) {
      /**
       Horizontal offset the first argument names.
       */
      const xOffset = Number(transform.slice(
        argumentStart,
        argumentEnd,
      ),);
      /**
       Index the next argument or the closing parenthesis begins at.
       */
      let next = whitespaceRunEnd({
        text: transform,
        start: argumentEnd,
      },);
      /**
       Whether a separator between the X and Y arguments was present.
       */
      let hasSeparator = next > argumentEnd;
      if (transform.charAt(next,) === ',') {
        hasSeparator = true;
        next = whitespaceRunEnd({
          text: transform,
          start: next + 1,
        },);
      }
      if (transform.charAt(next,) === ')')
        return xOffset;
      if (hasSeparator) {
        /**
         Index one past the optional Y argument.
         */
        const yEnd = svgNumberRunEnd({
          text: transform,
          start: next,
        },);
        if (yEnd > next) {
          /**
           Index the closing parenthesis follows any trailing whitespace at.
           */
          const closing = whitespaceRunEnd({
            text: transform,
            start: yEnd,
          },);
          if (transform.charAt(closing,) === ')')
            return xOffset;
        }
      }
    }
    cursor = opening + 1;
  }
  return 0;
}

//endregion Transforms

/**
 Parse the master glyph strip SVG and return one {@link Cell} per glyph position.
 Cells are delimited by `<rect>` elements; all `<path>` elements between two
 consecutive rects belong to the preceding cell. Missing attributes read
 back as {@link ATTRIBUTE_ABSENT} and fall back to defaults or skip the
 path entirely.
 
 @param svgContent - full SVG file content
 
 @returns array of cells in strip order (left to right)
 
 @example
 ```ts
 const cells = parseSvg(svgContent);
 cells[0].xOffset; // X position of first glyph cell
 ```
 */
export function parseSvg(svgContent: string,): Cell[] {
  /**
   Accumulator of parsed cells, filled in strip order as `<rect>` tags are encountered.
   */
  const cells: MutableCell[] = [];

  for (const element of selfClosingElements(svgContent,)) {
    /**
     Element name (`rect` or `path`) of the element under examination.
     */
    const { tag, } = element;
    /**
     Raw attribute substring between the element name and the self-closing `/>`.
     */
    const { attrs, } = element;

    if (tag === 'rect') {
      /**
       Raw `transform` attribute value, expected to be `translate(<x>)` for cell rects.
       */
      const transform = attr({
        attrs,
        name: 'transform',
      },);
      /**
       Parsed X offset of this cell rect; falls back to 0 when no translate is present.
       */
      const xOffset = transform === ATTRIBUTE_ABSENT
        ? 0
        : translateOffset(transform,);
      cells.push({
        xOffset,
        paths: [],
      },);
      continue;
    }

    // tag === "path"
    /**
     Raw SVG path `d` attribute string for the current `<path>` element.
     */
    const d = attr({
      attrs,
      name: 'd',
    },);
    if (d === ATTRIBUTE_ABSENT)
      continue;

    /**
     Raw `stroke` attribute value used to discriminate stroked paths from filled ones.
     */
    const strokeAttr = attr({
      attrs,
      name: 'stroke',
    },);
    /**
     True when the path has a stroke but no fill, indicating it must be expanded into an outline.
     */
    const isStroked = (strokeAttr !== ATTRIBUTE_ABSENT) && (attr({
      attrs,
      name: 'fill',
    },)
      === ATTRIBUTE_ABSENT);
    /**
     Raw `stroke-width` attribute string; parsed only when the path is actually stroked.
     */
    const strokeWidthStr = attr({
      attrs,
      name: 'stroke-width',
    },);
    /**
     Numeric stroke width in SVG units; 0 for filled paths so downstream code skips expansion.
     */
    const strokeWidth = isStroked && (strokeWidthStr !== ATTRIBUTE_ABSENT)
      ? Number(strokeWidthStr,)
      : 0;
    /**
     Raw `fill-rule` attribute value; only `evenodd` changes how contours are wound.
     */
    const fillRuleAttr = attr({
      attrs,
      name: 'fill-rule',
    },);
    /**
     Fill rule this path declares, defaulting to `nonzero`.
     */
    const fillRule: FillRule = fillRuleAttr === 'evenodd'
      ? 'evenodd'
      : 'nonzero';

    /**
     Most recently pushed cell, which owns every `<path>` until the next `<rect>` appears.
     */
    const currentCell = cells.at(-1,);
    if (currentCell === undefined)
      throw new Error(`path data before the first cell rect: ${d}`,);
    currentCell.paths
      .push({
        d,
        isStroked,
        strokeWidth,
        fillRule,
      },);
  }

  return cells;
}

//region SVG path tokenization

/**
 Parsed absolute SVG path command (M/L/H/V/Z only).
 */
export type SVGPathCommand =
  | {
    readonly type: 'M';
    readonly x: number;
    readonly y: number;
  }
    | {
      readonly type: 'L';
      readonly x: number;
      readonly y: number;
    }
    | {
      readonly type: 'H';
      readonly x: number;
    }
    | {
      readonly type: 'V';
      readonly y: number;
    }
    | { readonly type: 'Z'; };

/**
 Letters that open one SVG path command, as one string rather than a set because each test is a
 single membership check on a five-letter alphabet.
 */
const PATH_COMMAND_LETTERS = 'MLHVZ';

/**
 Checks whether one character opens a path command.
 
 @param character - one character, or the empty string where an index falls outside the text
 
 @returns whether the character is one of `M`, `L`, `H`, `V`, `Z`
 
 @example
 ```ts
 isPathCommandLetter('L'); // true
 isPathCommandLetter('l'); // false
 ```
 */
function isPathCommandLetter(character: string,): boolean {
  return PATH_COMMAND_LETTERS.includes(character,);
}

/**
 Checks whether one character is an ASCII letter, the class every SVG path
 command belongs to.
 
 @param character - one character, or the empty string where an index falls outside the text
 
 @returns whether the character sits in `A` through `Z` or `a` through `z`
 
 @example
 ```ts
 isAsciiLetter('C'); // true
 isAsciiLetter('5'); // false
 ```
 */
function isAsciiLetter(character: string,): boolean {
  return ((character >= 'A') && (character <= 'Z'))
    || ((character >= 'a') && (character <= 'z'));
}

/**
 One token of a path `d` attribute: a command letter or a signed decimal.
 */
type PathToken =
  | {
    readonly kind: 'command';
    readonly letter: string;
  }
    | {
      readonly kind: 'number';
      readonly text: string;
    };

/**
 Reads every token of one path `d` attribute, in the order they appear.
 
 A command letter is one character of the five-letter alphabet; a number follows the SVG number
 grammar (an optional sign, digits with a fraction or a leading-point fraction, and an optional
 exponent). Separators and any other character are skipped one at a time, which is what makes
 `M0,0` and `M0 0` tokenize alike.
 
 @param d - SVG path data string
 
 @returns tokens in path order
 
 @example
 ```ts
 pathTokens('M0 0 L10 10 Z').length; // 6
 ```
 */
function pathTokens(d: string,): PathToken[] {
  /**
   Tokens found so far, in the order they appear.
   */
  const tokens: PathToken[] = [];
  /**
   Index the scan has reached.
   */
  let cursor = 0;
  while (cursor < d.length) {
    /**
     Character the scan is examining.
     */
    const character = d.charAt(cursor,);
    if (isPathCommandLetter(character,)) {
      tokens.push({
        kind: 'command',
        letter: character,
      },);
      cursor += 1;
      continue;
    }
    /**
     Index one past the number, or `cursor` when no number starts here.
     */
    const numberEnd = svgNumberRunEnd({
      text: d,
      start: cursor,
    },);
    if (numberEnd > cursor) {
      tokens.push({
        kind: 'number',
        text: d.slice(
          cursor,
          numberEnd,
        ),
      },);
      cursor = numberEnd;
      continue;
    }
    if (isAsciiLetter(character,)) {
      throw new Error(
        `unsupported command letter ${character} in path data: ${d}`,
      );
    }
    cursor += 1;
  }
  return tokens;
}

/**
 Tokenize an SVG path `d` attribute into absolute commands.
 Only handles M, L, H, V, Z (the commands used in the Aquaticat glyph SVG).
 
 @param d - SVG path data string
 
 @returns ordered list of path commands
 
 @example
 ```ts
 const commands = parseSvgPathD('M0 0 L10 10 Z');
 // [{ type: 'M', x: 0, y: 0 }, { type: 'L', x: 10, y: 10 }, { type: 'Z' }]
 ```
 */
export function parseSvgPathD(d: string,): SVGPathCommand[] {
  /**
   Accumulator of parsed commands, returned to the caller in path order.
   */
  const commands: SVGPathCommand[] = [];
  /**
   Tokens of the attribute, read once so a paired Y coordinate can consume the next of them.
   */
  const tokens = pathTokens(d,);
  /**
   Index of the next token the loop has not consumed.
   */
  let tokenIndex = 0;

  /**
   Last command letter seen, which determines how subsequent number tokens are consumed.
   
   Declared as `let` because the token loop reassigns it whenever a new command
   letter is matched; coordinate tokens between letters apply to whatever letter
   was set most recently.
   */
  let currentCmd = '';

  while (tokenIndex < tokens.length) {
    /**
     Token under examination, taken from its own list so the index stays the only cursor.
     */
    const token = tokens[tokenIndex];
    tokenIndex += 1;
    if (token === undefined)
      throw new Error(`path data token ${tokenIndex} is missing from its own list: ${d}`,);

    if (token.kind === 'command') {
      currentCmd = token.letter;
      if (currentCmd === 'Z')
        commands.push({ type: 'Z', },);
      continue;
    }

    /**
     Numeric value of the current number token.
     */
    const num = Number(token.text,);

    if ((currentCmd === 'M') || (currentCmd === 'L')) {
      /**
       Y coordinate token paired with the just-consumed X for M/L commands.
       */
      const yToken = tokens[tokenIndex];
      tokenIndex += 1;
      if (yToken === undefined) {
        throw new Error(
          `path data ends where a Y coordinate belongs, after ${num}: ${d}`,
        );
      }
      if (yToken.kind === 'command') {
        throw new Error(
          `expected a Y coordinate after ${num} in path data: ${d}`,
        );
      }
      commands.push({
        type: currentCmd,
        x: num,
        y: Number(yToken.text,),
      },);
      // Extra coordinate pairs after a moveto pair are implicit lineto commands.
      if (currentCmd === 'M')
        currentCmd = 'L';
    }
    else if (currentCmd === 'H') {
      commands.push({
        type: 'H',
        x: num,
      },);
    }
    else if (currentCmd === 'V') {
      commands.push({
        type: 'V',
        y: num,
      },);
    }
  }

  return commands;
}

//endregion SVG path tokenization
