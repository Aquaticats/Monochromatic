// fixture texts for inspect-language-toolchain.
/**
 The script value.
 */
export const script: string = [
  '#!/bin/sh',
  '# Greet one name.',
  'greet() {',
  '  echo "hello $1"',
  '}',
  '',
  'greet "world"',
  '',
].join('\n');
/**
 The notes value.
 */
export const notes: string = [
  '# Notes',
  '',
  'See [[other]] and [the other note](other.md).',
  ''
].join('\n');
