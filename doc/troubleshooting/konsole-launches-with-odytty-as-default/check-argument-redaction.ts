/**
 Run with `node check-argument-redaction.ts`. The production entry point has
 no dependencies outside the installed Node runtime.

 @module
 */
import { deepStrictEqual, } from 'node:assert';
import { test, } from 'node:test';
import { sanitizeArguments, } from './sanitize-arguments.ts';

const hidden = '[redacted]';

await test('keeps caller clues, argument boundaries and empty values', () => {
  const args = ['-e', 'arch-update', '--hold', '--gui', '', 'two words', 'quote"\n;',];
  deepStrictEqual(sanitizeArguments(args,), args,);
},);

await test('masks even a short high-entropy span surrounded by repeated characters', () => {
  const justBelow = 'abcdefghijk';
  const justAbove = 'abcdefghijkl';
  const padding = 'a'.repeat(justAbove.length ** 2,);
  const embedded = padding + justAbove + padding;
  const mixed = 'f29gL4Ye/a1PNk_8b7uC';
  const original = Object.freeze([justBelow, justAbove, embedded, mixed, '--input=' + mixed, 'next',],);
  deepStrictEqual(sanitizeArguments(original,), [justBelow, hidden, hidden, hidden, hidden, 'next',],);
},);

await test('handles Unicode symbols, undecodable input, and short low-entropy secrets', () => {
  const args = ['🔒'.repeat('repeat'.length,), 'αβγδεζηθικλμ', '\uFFFD', '-p', '123', '--pim=4',
    '--password', 'aa', '--token=x', '-paaa', 'API_KEY=a', 'sh', '-c', 'pw=aa', 'next',];
  deepStrictEqual(sanitizeArguments(args,), [args[0], hidden, hidden, '-p', hidden, hidden,
    '--password', hidden, hidden, hidden, hidden, 'sh', '-c', hidden, 'next',],);
},);

await test('does not let a preceding redaction cancel a sensitive switch', () => {
  deepStrictEqual(sanitizeArguments(['--token', '-p', 'aa', '--gui',],), ['--token', hidden, hidden, '--gui',],);
},);
