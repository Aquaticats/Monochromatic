// Reads two files and compares name, reasoning and input beside the two numbers; no network, no provider call.
import { readFileSync } from 'node:fs';
const root = process.argv[2] ?? process.cwd(); // the repository root
const catalogPath = `${root}/package/pi-plugin/neuralwatt/node_modules/@earendil-works/pi-ai/dist/providers/data/qwen-token-plan-individual.json`;
const tablePath = `${root}/package/agent-harness-shared/qwen-token-plan-individual-listing/src/model-facts.data.ts`;
const catalog = new Map(Object.values(JSON.parse(readFileSync(catalogPath, 'utf8'))['openai-completions']).map((m) => [m.id, m]));
const text = readFileSync(tablePath, 'utf8');
const rowRe = new RegExp(String.raw`\{\s*(?:\/\/[^\n]*\n\s*)*id:\s*'([^']+)',\s*name:\s*'([^']+)',\s*kind:\s*'chat',([\s\S]*?)\n  \},`, 'g');
let m;
while ((m = rowRe.exec(text)) !== null) {
  const [, id, name, body] = m;
  const c = catalog.get(id);
  if (!c) { console.log('ABSENT', id); continue; }
  const inputs = /input:\s*\[([^\]]*)\]/.exec(body)[1].match(/'([^']+)'/g).map((s) => s.slice(1, -1));
  const reasoning = /reasoning:\s*(true|false)/.exec(body)[1] === 'true';
  const sameInput = JSON.stringify(inputs) === JSON.stringify(c.input);
  console.log(id, 'name', name === c.name ? 'same' : `DIFF table=${name} catalog=${c.name}`, '| input', sameInput ? 'same' : `DIFF ${inputs} vs ${c.input}`, '| reasoning', reasoning === c.reasoning ? 'same' : 'DIFF');
}
