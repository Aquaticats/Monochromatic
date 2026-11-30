// Reads a rules file's own idiom by evaluating only its predicate, then tests it
// against every action id of the installed policy files.
import { readFileSync, readdirSync } from 'node:fs';
const dir = process.argv[2];
const ruleFile = process.argv[3];
const src = readFileSync(ruleFile, 'utf8');
const body = src.slice(src.indexOf('var '), src.indexOf('polkit.addRule'));
const polkit = { log(){}, Result:{NO:'no', NOT_HANDLED:null}, spawn(){ return 'leave'; } };
const fn = new Function('polkit', body + '\nreturn isRefusedAction;')(polkit);
const ids = [];
for (const f of readdirSync(dir)) {
  if (!f.endsWith('.policy')) continue;
  const s = readFileSync(dir + '/' + f, 'utf8');
  for (const m of s.matchAll(/<action id="([^"]+)"/g)) ids.push(m[1]);
}
const out = { total: ids.length, refused: [], notRefused: [] };
for (const id of ids.sort()) (fn(id) ? out.refused : out.notRefused).push(id);
console.log(JSON.stringify({ total: out.total, refusedCount: out.refused.length,
  refused: out.refused, notRefusedPowerLike: out.notRefused.filter(i => /login1\.(power-off|reboot|halt|suspend|hibernate|set-reboot)/.test(i)) }, null, 1));
