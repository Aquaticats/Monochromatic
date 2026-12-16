#!/usr/bin/env node
// Counts this machine's action ids by what the policy files answer for an active
// session, and by whether the shipped rule refuses them. Read-only: it parses the
// files and runs the rule's own text with a stand-in polkit.
//
// Usage: node the-policy-directory-by-answer.ts <the-rule-file> [directory]

import { readdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';

const rulePath = process.argv[2];
const directory = process.argv[3] ?? '/usr/share/polkit-1/actions';

const source = await readFile(rulePath, 'utf8');
const rules = [];
const polkit = {
  Result: { NOT_HANDLED: 'not-handled', NO: 'no', YES: 'yes' },
  addRule(one) {
    rules.push(one);
  },
  spawn() {
    return 'run\n';
  },
  log() {},
};
new Function('polkit', source)(polkit);

const names = (await readdir(directory)).filter((name) => name.endsWith('.policy')).sort();
const entries = [];
for (const name of names) {
  const xml = await readFile(join(directory, name), 'utf8');
  for (const match of xml.matchAll(/<action\s+id="([^"]+)"\s*>([\s\S]*?)<\/action>/g)) {
    const active = /<allow_active>([^<]+)<\/allow_active>/.exec(match[2]);
    const service = match[1].split('.').slice(0, 3).join('.');
    entries.push({ id: match[1], active: active?.[1] ?? 'absent', service });
  }
}

/** The rule's answer for one id, with the helper told to answer "run". */
function refused(id) {
  for (const rule of rules) {
    if (rule({ id }, { uid: 1000, pid: 1 }) === 'no') return true;
  }
  return false;
}

/** Counts one class of ids by what the files answer for an active session. */
function tally(list) {
  const counts = new Map();
  for (const entry of list) counts.set(entry.active, (counts.get(entry.active) ?? 0) + 1);
  return [...counts.entries()].sort().map(([answer, count]) => `${answer} ${count}`).join(', ');
}

const refusedEntries = entries.filter((entry) => refused(entry.id));
const leftEntries = entries.filter((entry) => !refused(entry.id));

console.log(`rule file: ${rulePath}`);
console.log(`policy directory: ${directory}`);
console.log(`policy files: ${names.length}`);
console.log(`action ids: ${entries.length}`);
console.log('');
console.log(`refused by the rule: ${refusedEntries.length} (${tally(refusedEntries)})`);
console.log(`left by the rule: ${leftEntries.length} (${tally(leftEntries)})`);
console.log('');

const services = new Map();
for (const entry of refusedEntries) {
  services.set(entry.service, (services.get(entry.service) ?? 0) + 1);
}
console.log('=== the refused ids, by service');
for (const [service, count] of [...services.entries()].sort()) console.log(`  ${count}  ${service}`);
console.log('');
console.log('=== the refused ids allowed with no prompt for an active session');
const silent = refusedEntries.filter((entry) => entry.active === 'yes');
console.log(`count: ${silent.length}`);
for (const entry of silent) console.log(`  ${entry.id}`);
console.log('');
console.log('=== the ids left by the rule that ask for a password for an active session');
const asking = leftEntries.filter((entry) => entry.active === 'auth_admin_keep' || entry.active === 'auth_admin');
console.log(`count: ${asking.length}`);
for (const entry of asking) console.log(`  ${entry.id}`);
