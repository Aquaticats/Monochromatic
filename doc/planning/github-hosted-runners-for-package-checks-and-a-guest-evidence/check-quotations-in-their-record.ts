// Finds every passage the page quotes from a record of this repository in that record, with whitespace
// collapsed on both sides.
//
// The passages are listed in a JSON file beside this script, one entry per quotation, with the file it
// must be found in. A quotation that is not in its file is printed as ABSENT, which is the failure the
// check exists for. This is deliberately a list and not a scan of every double-quoted run: the page also
// quotes GitHub's pages and its own earlier text, and a scan cannot tell those apart from a record.
//
// Read-only. Used 2026-11-29 for
// doc/planning/github-hosted-runners-for-package-checks-and-a-guest.md, whose quotations it lists in
// quotations-of-records.json beside it.
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';

// Run as a file, so argv[1] is this script and the two arguments follow it.
const [pagePath, listPath] = process.argv.slice(2);
if (pagePath === undefined || listPath === undefined)
  throw new Error('usage: node check-quotations-in-their-record.ts <the page> <the list of quotations>');
const pageWhole = await readFile(pagePath as string, 'utf8');
const list = JSON.parse(await readFile(listPath as string, 'utf8')) as { record: string; quote: string; alsoInPage: boolean; }[];

/**
 Collapse a passage for comparison: drop the blockquote markers a record's own quoted answers carry, drop the
 emphasis and code markers a page adds around a quotation, and collapse whitespace.
 */
const collapse = (text: string): string =>
  text.split('\n')
    .map((line) => line.replace(/^\s*(>\s*)+/, ''))
    .join(' ')
    .replace(/[*`]/g, '')
    .replace(/\s+/g, ' ')
    .trim();
const page = collapse(pageWhole);
const rows: { record: string; quote: string; inRecord: boolean; inPage: boolean; }[] = [];

for (const entry of list) {
  // Each record path is written from this repository's root, so every entry may be checked here.
  const record = collapse(await readFile(resolve(entry.record as string), 'utf8'));
  const quote = collapse(entry.quote);
  rows.push({
    record: entry.record,
    quote,
    inRecord: record.includes(quote),
    inPage: page.includes(quote),
  });
}

const inRecord = rows.filter((row) => row.inRecord).length;
const inPage = rows.filter((row) => row.inPage).length;
process.stdout.write(`${JSON.stringify({
  quotations: rows.length,
  foundInTheirRecord: inRecord,
  absentFromTheirRecord: rows.length - inRecord,
  foundInThePage: inPage,
}, undefined, 1,)}\n`,);
for (const row of rows)
  if (!row.inRecord || !row.inPage)
    process.stdout.write(`${row.inRecord ? 'in record' : 'ABSENT FROM RECORD'}, ${row.inPage ? 'in the page' : 'ABSENT FROM PAGE'}\t${row.record}\t${row.quote.slice(0, 100)}\n`,);
