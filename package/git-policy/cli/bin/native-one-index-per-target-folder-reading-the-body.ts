/**
 The body of one old index read into its carried `mod` lines and `use` items, and every other line as one finding.

 A `mod` line's block is every comment, doc and attribute line directly above it, with no blank line between. A `use` item
 runs to the line that closes its braces and ends it with `;`; one whose braces never close is a line this reading cannot
 read, and one that is not public is code in the index (`package/linter/monochromatic-lint/README.md`, section "Index
 files hold only the index").
 */
import type {
  LineFinding,
  OldItem,
} from './native-one-index-per-target-folder-parts.ts';
import {
  modDeclarationOf,
  readUseItem,
  useLineOf,
  useModuleOf,
} from './native-one-index-per-target-folder-reading-the-lines.ts';

//region The characters one body line is walked by

/**
 The two characters a comment line opens with.
 */
const COMMENT_PREFIX = '//';

/**
 The two characters an attribute line opens with.
 */
const ATTRIBUTE_PREFIX = '#[';

/**
 The three characters an inner attribute line opens with.
 */
const INNER_ATTRIBUTE_PREFIX = '#![';

/**
 The position no line stands at, which an unopened comment block answers.
 */
const NOT_FOUND = -1;

//endregion

//region Reading the body

/**
 Whether one line is a comment or an attribute, which stands above the item it belongs to.

 @param line - one line of the old index's body

 @returns whether the line starts a comment, an attribute or an inner attribute

 @example
 ```ts
 isCommentOrAttribute({ line: '/// The module\'s own facts.' }); // true
 ```
 */
function isCommentOrAttribute({ line, }: {
  readonly line: string;
},): boolean {
  /**
   The line's own text, without the spaces around it.
   */
  const text = line.trim();
  return text.startsWith(COMMENT_PREFIX,)
    || text.startsWith(ATTRIBUTE_PREFIX,)
    || text.startsWith(INNER_ATTRIBUTE_PREFIX,);
}

/**
 Reads the old index's body into its carried `mod` lines and `use` items, and every other line as a finding.

 A `mod` line's block is every comment, doc and attribute line directly above it, with no blank line between. A `use`
 item runs to the line that closes its braces and ends it with `;`; one whose braces never close is a line this reading
 cannot read, and one that is not public is code in the index.

 @param lines - the old index's lines

 @param from - the body's first line

 @returns the carried items, in the old order, and every finding, in line order

 @example
 ```ts
 readBody({ lines, from: 468 });
 ```
 */
export function readBody({
  lines,
  from,
}: {
  readonly lines: readonly string[];
  readonly from: number;
},): {
  readonly items: readonly OldItem[];
  readonly findings: readonly LineFinding[];
} {
  /**
   The carried items, in the old order.
   */
  const items: OldItem[] = [];
  /**
   The findings, in line order.
   */
  const findings: LineFinding[] = [];
  /**
   Every comment, doc and attribute line above the next item, in order.
   */
  const block: string[] = [];
  /**
   The position of the first line of the block being read, or {@link NOT_FOUND} when no block is open.
   */
  const blockStart = {
    line: NOT_FOUND,
  };
  /**
   The position of the next line to read.
   */
  const cursor = {
    position: from,
  };
  while (cursor.position < lines.length) {
    /**
     The line this position holds.
     */
    const line = lines[cursor.position] ?? '';
    /**
     The line's number, counting the file's first line as 1.
     */
    const number = cursor.position + 1;
    if (line.trim() === '') {
      block.length = 0;
      blockStart.line = NOT_FOUND;
      cursor.position += 1;
      continue;
    }
    if (isCommentOrAttribute({ line, },)) {
      if (blockStart.line === NOT_FOUND) blockStart.line = cursor.position;
      block.push(line,);
      cursor.position += 1;
      continue;
    }
    /**
     The module this line declares, and empty when it declares none.
     */
    const declaration = modDeclarationOf({ line, },);
    if (declaration !== '') {
      items.push({
        kind: 'mod',
        line: number,
        declaration: line,
        block: [...block,],
        name: declaration,
      },);
      block.length = 0;
      blockStart.line = NOT_FOUND;
      cursor.position += 1;
      continue;
    }
    /**
     What this line says about being a `use` item.
     */
    const useLine = useLineOf({ line, },);
    if (!useLine.isUse) {
      findings.push({
        line: number,
        text: line,
        block: [...block,],
        reason: 'code in the index',
      },);
      block.length = 0;
      blockStart.line = NOT_FOUND;
      cursor.position += 1;
      continue;
    }
    /**
     The whole `use` item this line opens.
     */
    const item = readUseItem({
      lines,
      from: cursor.position,
    },);
    /**
     Every line the reading took for the item.
     */
    const itemLines = item.lines;
    /**
     The item's whole text, which its finding carries when the item is refused.
     */
    const itemText = itemLines.join('\n',);
    if (item.kind === 'unclosed') {
      findings.push({
        line: number,
        text: itemText,
        block: [...block,],
        reason: 'cannot be read',
      },);
      block.length = 0;
      blockStart.line = NOT_FOUND;
      /**
       The position after the item's last line, so the lines it took are never read twice.
       */
      const afterItem = cursor.position + itemLines.length;
      cursor.position = afterItem;
      continue;
    }
    if (useLine.isPublic) {
      items.push({
        kind: 'use',
        line: number,
        block: [...block,],
        lines: item.lines,
        module: useModuleOf({ lines: item.lines, },),
      },);
    }
    else {
      findings.push({
        line: number,
        text: itemText,
        block: [...block,],
        reason: 'code in the index',
      },);
    }
    block.length = 0;
    blockStart.line = NOT_FOUND;
    cursor.position = item.end;
  }
  if (blockStart.line !== NOT_FOUND) {
    for (let position = blockStart.line; position < lines.length; position += 1) {
      findings.push({
        line: position + 1,
        text: lines[position] ?? '',
        block: [],
        reason: 'cannot be read',
      },);
    }
  }
  return {
    items,
    findings,
  };
}


//endregion
