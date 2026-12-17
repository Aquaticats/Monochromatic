// Checks every quotation the proposal uses against the file it names.
// Whitespace is normalised in both, because a quotation may wrap across lines in its source.
// Run from the worktree root: node package/linter/monochromatic-lint/doc/dylint-driver-proposal-evidence-2026-11-28/scripts/check-quotations.ts

import { readFile, } from 'node:fs/promises';

/**
 Folder holding the quotation list, resolved from this script's own URL.
 */
const here: string = new URL(
  '.',
  import.meta.url,
).pathname;

/**
 Maximum characters of each quotation printed on a matched line, as the earlier script printed them.
 */
const PRINTED_QUOTE_CHARACTERS = 60;

/**
 One tab-separated row of the quotation list: the file it quotes and the quoted text.
 */
type Quotation = {
  readonly source: string;
  readonly quote: string;
};

/**
 Splits one quotation row at its first tab into source path and quotation.

 @param line - one non-empty row of `quotations.tsv`

 @returns the source path and the quotation after the first tab
 */
function parseQuotation({ line, }: { readonly line: string; },): Quotation {
  /**
   Offset of the first tab separating the source path from the quotation.
   */
  const separator: number = line.indexOf('\t',);
  return {
    source: line.slice(
      0,
      separator,
    ),
    quote: line.slice(separator + 1,),
  };
}

/**
 Sentinel standing for a source file that could not be read.
 */
const MISSING_SOURCE: unique symbol = Symbol('quoted source file could not be read');

/**
 Normalises a quotation and its source text by dropping Markdown quote markers and collapsing whitespace.

 @param text - text to normalise

 @returns the normalised text
 */
function normalise({ text, }: { readonly text: string; },): string {
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed quote-marker and whitespace patterns over short quotation text; both scan linearly with no nested quantifiers
  return text.replaceAll(
    /^> ?/gmu,
    '',
  )
    .replaceAll(
    /\s+/gu,
    ' ',
    )
    .trim();
}

/**
 Reads one quoted source file, returning the unreadable sentinel when it cannot be read.

 @param source - path of the source file

 @returns the file text or the unreadable sentinel
 */
async function readSource({ source, }: { readonly source: string; },): Promise<string | typeof MISSING_SOURCE> {
  try {
    return await readFile(
      source,
      'utf8',
    );
  }
  catch (error) {
    return MISSING_SOURCE;
  }
}

/**
 Prints one matched or missing quotation and returns whether it matched.

 @param quotation - the source path and text to check

 @returns true when the source holds the quotation after normalisation
 */
async function checkQuotation({ quotation, }: { readonly quotation: Quotation; },): Promise<boolean> {
  /**
   Text of the quoted source file, or the sentinel when it could not be read.
   */
  const sourceText: string | typeof MISSING_SOURCE = await readSource({ source: quotation.source, },);
  if (sourceText === MISSING_SOURCE) {
    process.stderr
      .write(`MISSING FILE ${quotation.source}\n`,);
    return false;
  }
  /**
   Whether the source holds the quotation after normalisation.
   */
  const matched: boolean = normalise({ text: sourceText, },)
    .includes(normalise({ text: quotation.quote, },),);
  if (matched) {
    /**
     Quotation text truncated to the printed prefix.
     */
    const printedQuote: string = quotation.quote
      .slice(
      0,
      PRINTED_QUOTE_CHARACTERS,
      );
    process.stdout
      .write(`ok   ${quotation.source}: ${printedQuote}\n`,);
    return true;
  }
  process.stderr
    .write(`MISS ${quotation.source}: ${quotation.quote}\n`,);
  return false;
}

/**
 Reads the quotation list and checks every row in order, then prints the total matched.

 @returns the failure count, so the caller can set a failing exit status
 */
async function countFailures(): Promise<number> {
  /**
   Non-empty rows of the quotation list, in file order.
   */
  const lines: readonly string[] = (await readFile(
    `${here}quotations.tsv`,
    'utf8',
  ))
    .split('\n',)
    .filter(function nonEmpty(line: string,): boolean { return line !== ''; },);
  /**
   Rows that did not match their source file.
   */
  let failures: number = 0;
  for (const line of lines) {
    /**
     Quotation parsed from this row.
     */
    const quotation: Quotation = parseQuotation({ line, },);
    /**
     Whether this row matched its source file.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- output lines follow the quotation file's row order
    const matched: boolean = await checkQuotation({ quotation, },);
    if (!matched) {
      failures += 1;
    }
  }
  process.stdout
    .write(`${lines.length - failures} of ${lines.length} quotations matched\n`,);
  return failures;
}

/**
 Failure count of this run, used only to choose the process exit status.
 */
const exitFailures: number = await countFailures();
if (exitFailures > 0) {
  process.exitCode = 1;
}
