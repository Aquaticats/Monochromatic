#!/usr/bin/env node
// Reads every action of /usr/share/polkit-1/actions and answers, by the rule the
// page carries, how many ids it refuses, how many it leaves, and what each of
// those answers for an active local session.
//
// The parse is a plain read of the policy files. Nothing here asks polkit, the
// login manager or the system service manager anything.
//
// Usage: node parse-policy.mjs [directory]

import { readdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';

const directory = process.argv[2] ?? '/usr/share/polkit-1/actions';

// The page's measured-once list: the five verbs with both sibling suffixes, the
// four set-reboot-* ids, the system manager's own six, and pkexec's id.
const POWER_VERBS = /^org\.freedesktop\.login1\.(power-off|reboot|halt|suspend|hibernate)(-multiple-sessions|-ignore-inhibit)?$/;
const LOGIN_PREFIXES = ['org.freedesktop.login1.set-reboot-'];
const SYSTEM_PREFIXES = ['org.freedesktop.systemd1.'];
const EXACT = ['org.freedesktop.policykit.exec'];

// The gate read's added option, which widens the list to every password request
// of systemd's other services.
const OTHER_SYSTEMD_SERVICES = [
  'hostname1', 'home1', 'import1', 'locale1', 'machine1',
  'network1', 'portable1', 'resolve1', 'sysupdate1', 'timedate1', 'timesync1',
];
const LOGIN1_OUTSIDE_THE_VERBS = [
  'manage', 'set-user-linger', 'attach-device',
  'flush-devices', 'lock-sessions', 'set-wall-message',
];

function isRefused(id) {
  if (EXACT.includes(id)) return true;
  if (SYSTEM_PREFIXES.some((prefix) => id.startsWith(prefix))) return true;
  if (LOGIN_PREFIXES.some((prefix) => id.startsWith(prefix))) return true;
  return POWER_VERBS.test(id);
}

function isRefusedWidened(id) {
  if (isRefused(id)) return true;
  if (OTHER_SYSTEMD_SERVICES.some((service) => id.startsWith(`org.freedesktop.${service}.`))) return true;
  return LOGIN1_OUTSIDE_THE_VERBS.some((verb) => id === `org.freedesktop.login1.${verb}`);
}

function value(xml, tag) {
  const found = xml.match(new RegExp(`<${tag}>\\s*([^<\\s]+)\\s*</${tag}>`));
  return found ? found[1] : null;
}

// A challenge is what reaches an agent, so the ids that ask for one are the ids
// that can put a dialog on the screen.
function classOfActive(allowActive) {
  if (allowActive === null) return 'none-stated';
  if (allowActive === 'yes') return 'yes';
  if (allowActive === 'no') return 'no';
  if (allowActive?.startsWith('auth_admin')) return 'auth_admin';
  if (allowActive?.startsWith('auth_self')) return 'auth_self';
  return allowActive;
}

const names = (await readdir(directory)).filter((name) => name.endsWith('.policy')).sort();
const actions = [];
for (const name of names) {
  const xml = await readFile(join(directory, name), 'utf8');
  for (const match of xml.matchAll(/<action\s+id="([^"]+)"\s*>([\s\S]*?)<\/action>/g)) {
    const body = match[2];
    actions.push({
      id: match[1],
      file: name,
      allowAny: value(body, 'allow_any'),
      allowInactive: value(body, 'allow_inactive'),
      allowActive: value(body, 'allow_active'),
      impliedBy: [...body.matchAll(/<annotate\s+key="org\.freedesktop\.policykit\.imply"\s*>\s*([^<\s]+)\s*<\/annotate>/g)].map((m) => m[1]),
    });
  }
}

const refused = actions.filter((action) => isRefused(action.id));
const widened = actions.filter((action) => isRefusedWidened(action.id));
const left = actions.filter((action) => !isRefused(action.id));

const tally = (list) => {
  const counts = new Map();
  for (const action of list) {
    const kind = classOfActive(action.allowActive);
    counts.set(kind, (counts.get(kind) ?? 0) + 1);
  }
  return [...counts.entries()].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]));
};

const line = (text) => process.stdout.write(`${text}\n`);

line(`directory: ${directory}`);
line(`policy files: ${names.length}`);
line(`action ids: ${actions.length}`);
line('');

line(`refused by the page's list: ${refused.length}`);
for (const action of refused) line(`  ${action.id}\tallow_active=${action.allowActive}\t${action.file}`);
line('');

line(`left by the page's list: ${left.length}`);
for (const [kind, count] of tally(left)) line(`  ${kind}\t${count}`);
line('');

const dialogsLeft = left.filter((action) => classOfActive(action.allowActive).startsWith('auth_'));
line(`left ones that ask for a password in an active session: ${dialogsLeft.length}`);
const byService = new Map();
for (const action of dialogsLeft) {
  const parts = action.id.split('.');
  const handle = parts.slice(0, 3).join('.');
  byService.set(handle, (byService.get(handle) ?? 0) + 1);
}
for (const [handle, count] of [...byService.entries()].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))) {
  line(`  ${handle}\t${count}`);
}
line('');

const systemdHandles = new Set([
  ...OTHER_SYSTEMD_SERVICES.map((service) => `org.freedesktop.${service}`),
  'org.freedesktop.login1',
]);
const systemdDialogs = dialogsLeft.filter((action) => {
  const handle = action.id.split('.').slice(0, 3).join('.');
  if (!systemdHandles.has(handle)) return false;
  if (handle !== 'org.freedesktop.login1') return true;
  const verb = action.id.slice('org.freedesktop.login1.'.length);
  return LOGIN1_OUTSIDE_THE_VERBS.includes(verb);
});
line(`of those, in systemd's own services as the widened option names them: ${systemdDialogs.length}`);
for (const action of systemdDialogs) line(`  ${action.id}\tallow_active=${action.allowActive}`);
line('');

line(`refused by the widened list: ${widened.length}`);
const widenedOnly = widened.filter((action) => !isRefused(action.id));
line(`  added by the widening: ${widenedOnly.length}`);
const widenedAllowedToday = widenedOnly.filter((action) => classOfActive(action.allowActive) === 'yes');
line(`  of the added, allowed with no prompt today: ${widenedAllowedToday.length}`);
for (const action of widenedAllowedToday) line(`    ${action.id}\tallow_active=${action.allowActive}`);
line('');

line('implied-action annotations that target one of the page\'s 26 ids:');
const refusedIds = new Set(refused.map((action) => action.id));
for (const action of actions) {
  for (const target of action.impliedBy) {
    if (refusedIds.has(target)) {
      line(`  ${action.id} implies ${target}\t(implyer in the list: ${refusedIds.has(action.id)})\tallow_active=${action.allowActive}`);
    }
  }
}
line('');

line('every id whose allow_active is yes, outside the refused list:');
for (const action of left.filter((entry) => classOfActive(entry.allowActive) === 'yes')) {
  line(`  ${action.id}\t${action.file}`);
}

line('');
line('every id under the eleven service prefixes the widening names, whether or not it asks for a password:');
let prefixTotal = 0;
let prefixAuth = 0;
let prefixYes = 0;
for (const service of OTHER_SYSTEMD_SERVICES) {
  const mine = actions.filter((action) => action.id.startsWith(`org.freedesktop.${service}.`));
  const auth = mine.filter((action) => classOfActive(action.allowActive).startsWith('auth_'));
  const yes = mine.filter((action) => classOfActive(action.allowActive) === 'yes');
  prefixTotal += mine.length;
  prefixAuth += auth.length;
  prefixYes += yes.length;
  line(`  ${service}\tall=${mine.length}\tauth=${auth.length}\tyes=${yes.length}`);
}
line(`  total under the eleven prefixes: all=${prefixTotal} auth=${prefixAuth} yes=${prefixYes}`);
line('');
line('the six login-manager actions the widening adds beside the five verbs:');
for (const verb of LOGIN1_OUTSIDE_THE_VERBS) {
  const found = actions.find((action) => action.id === `org.freedesktop.login1.${verb}`);
  line(`  ${found ? found.id : `org.freedesktop.login1.${verb} (absent)`}\tallow_active=${found ? found.allowActive : 'absent'}`);
}
line('');
const allowedSilently = refused.filter((action) => classOfActive(action.allowActive) === 'yes');
line(`the listed ids that are allowed with no prompt today: ${allowedSilently.length}`);
for (const action of allowedSilently) line(`  ${action.id}`);
