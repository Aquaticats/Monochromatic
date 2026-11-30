#!/usr/bin/env node
// Runs a polkit rule file's own text over every action id in a policy directory,
// with a stand-in polkit, and prints which ids the rule answers NO for.
//
// The stand-in is not a stand-in for polkit's behaviour: the question here is only
// which action ids the shipped text refuses, which its own code decides. The
// helper is stubbed to answer "run", so every id that reaches the helper is one the
// rule lists, and the answer NO then says the rule refuses it.
//
// Usage: node coverage-of-a-rule.mjs <the-rule-file> [directory]

import { readdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';

const rulePath = process.argv[2];
const directory = process.argv[3] ?? '/usr/share/polkit-1/actions';

const source = await readFile(rulePath, 'utf8');
const rules = [];
const polkit = {
  Result: { NOT_HANDLED: 'not-handled', NO: 'no', YES: 'yes' },
  addRule(one) { rules.push(one); },
  spawn() { return 'run\n'; },
  log() {},
};
new Function('polkit', source)(polkit);

const names = (await readdir(directory)).filter((name) => name.endsWith('.policy')).sort();
const ids = [];
for (const name of names) {
  const xml = await readFile(join(directory, name), 'utf8');
  for (const match of xml.matchAll(/<action\s+id="([^"]+)"\s*>/g)) ids.push(match[1]);
}

const refused = [];
for (const id of ids) {
  let answer = 'not-handled';
  for (const rule of rules) {
    const one = rule({ id }, { uid: 1000, pid: 1 });
    if (one !== 'not-handled') { answer = one; break; }
  }
  // The same id asked by an account the rule does not match must be left alone.
  let other = 'not-handled';
  for (const rule of rules) {
    const one = rule({ id }, { uid: 1001, pid: 1 });
    if (one !== 'not-handled') { other = one; break; }
  }
  if (other !== 'not-handled') {
    process.stdout.write(`THE UID TEST LEAKED for ${id}: uid 1001 answered ${other}\n`);
  }
  if (answer === 'no') refused.push(id);
}

const line = (text) => process.stdout.write(`${text}\n`);
line(`rule file: ${rulePath}`);
line(`policy directory: ${directory}`);
line(`rules the file adds: ${rules.length}`);
line(`action ids read: ${ids.length}`);
line(`refused for uid 1000: ${refused.length}`);
line(`left alone for uid 1000: ${ids.length - refused.length}`);
line('');
line('refused ids:');
for (const id of refused) line(`  ${id}`);
