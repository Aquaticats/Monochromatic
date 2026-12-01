#!/usr/bin/env node
// Runs the shipped rule's own text over every action id of a policy directory, with
// a stand-in polkit, and prints what it answers in four arms:
//
//   run        the helper answers "run"       (a request from inside a run's group)
//   leave      the helper answers "leave"     (a request from outside every group)
//   thrown     the helper could not run
//   unreadable the helper could not read the control group
//
// The stand-in is not a stand-in for polkit's behaviour: the question is which action
// ids the shipped text refuses and which it leaves, which its own code decides. The
// helper's answers are the arms' only input, and the helper's own text is exercised
// separately, on a machine that has polkit.
//
// Usage: node coverage-of-the-rule-and-its-failure-arms.ts <the-rule-file> [directory]

import { readdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';

const rulePath = process.argv[2];
const directory = process.argv[3] ?? '/usr/share/polkit-1/actions';

const source = await readFile(rulePath, 'utf8');

/** Runs the rule text with one stand-in polkit whose spawn answers as told. */
function answersWith(spawn) {
  const rules = [];
  const logged = [];
  const polkit = {
    Result: { NOT_HANDLED: 'not-handled', NO: 'no', YES: 'yes' },
    addRule(one) {
      rules.push(one);
    },
    spawn,
    log(line) {
      logged.push(line);
    },
  };
  new Function('polkit', source)(polkit);
  return {
    logged,
    ask(id) {
      let answer = 'not-handled';
      for (const rule of rules) {
        const one = rule({ id }, { uid: 1000, pid: 1 });
        if (one !== 'not-handled') {
          answer = one;
          break;
        }
      }
      return answer;
    },
  };
}

const names = (await readdir(directory)).filter((name) => name.endsWith('.policy')).sort();
const ids = [];
const allowActive = new Map();
for (const name of names) {
  const xml = await readFile(join(directory, name), 'utf8');
  for (const match of xml.matchAll(/<action\s+id="([^"]+)"\s*>([\s\S]*?)<\/action>/g)) {
    ids.push(match[1]);
    const active = /<allow_active>([^<]+)<\/allow_active>/.exec(match[2]);
    allowActive.set(match[1], active?.[1] ?? 'absent');
  }
}

const arms = {
  run: answersWith(() => 'run\n'),
  leave: answersWith(() => 'leave\n'),
  thrown: answersWith(() => {
    throw new Error('stand-in: the helper did not run');
  }),
  unreadable: answersWith(() => 'unreadable\n'),
};

/** Says which ids one arm answers "no" for. */
function refusedBy(arm) {
  return ids.filter((id) => arms[arm].ask(id) === 'no');
}

const refused = refusedBy('run');
const refusedWhenThrown = refusedBy('thrown');
const refusedWhenUnreadable = refusedBy('unreadable');

console.log(`rule file: ${rulePath}`);
console.log(`policy directory: ${directory}`);
console.log(`policy files: ${names.length}`);
console.log(`action ids: ${ids.length}`);
console.log('');

console.log('=== the arm where the helper answers "run"');
console.log(`refused: ${refused.length}`);
console.log(`left: ${ids.length - refused.length}`);
for (const id of refused) console.log(`  no  ${id}`);
console.log('');

console.log('=== the ids that end or stop the machine, by this machine\'s policy files');
for (const id of refused) {
  if (allowActive.get(id) === 'yes') console.log(`  allow_active=yes  ${id}`);
}
console.log('');

console.log('=== the arm where the helper answers "leave"');
console.log(`refused: ${ids.filter((id) => arms.leave.ask(id) === 'no').length}`);
console.log('');

console.log('=== the arm where the helper could not run');
console.log(`refused: ${refusedWhenThrown.length}`);
for (const id of refusedWhenThrown) console.log(`  no  ${id}`);
console.log(`of those, allowed with no prompt today: ${refusedWhenThrown.filter((id) => allowActive.get(id) === 'yes').length}`);
console.log(`listed ids answered as before the rule: ${refused.length - refusedWhenThrown.length}`);
console.log(`ids outside the list answered "no": ${refusedWhenThrown.filter((id) => !refused.includes(id)).length}`);
console.log(`log lines this arm writes: ${arms.thrown.logged.length}`);
console.log('');

console.log('=== the arm where the helper could not read the control group');
console.log(`refused: ${refusedWhenUnreadable.length}`);
console.log(`the same twelve as the arm above: ${String(refusedWhenUnreadable.join()) === String(refusedWhenThrown.join())}`);
console.log(`log lines this arm writes: ${arms.unreadable.logged.length}`);
console.log('');

console.log('=== the listed ids that are allowed with no prompt today');
const silent = refused.filter((id) => allowActive.get(id) === 'yes');
console.log(`count: ${silent.length}`);
for (const id of silent) console.log(`  ${id}`);
