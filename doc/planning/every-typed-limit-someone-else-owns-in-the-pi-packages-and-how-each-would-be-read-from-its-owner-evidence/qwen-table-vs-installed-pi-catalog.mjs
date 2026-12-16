// Run from the repository root: node <this file> .
// Reads two files and compares; no network, no provider call.
import { readFileSync } from 'node:fs';
const root = process.argv[2] ?? process.cwd(); // the repository root
const catalogPath = `${root}/package/pi-plugin/neuralwatt/node_modules/@earendil-works/pi-ai/dist/providers/data/qwen-token-plan-individual.json`;
const tablePath = `${root}/package/agent-harness-shared/qwen-token-plan-individual-listing/src/model-facts.data.ts`;
const catalogJson = JSON.parse(readFileSync(catalogPath, 'utf8'));
const catalogRows = Object.values(catalogJson['openai-completions']).filter((m) => m.type === 'chat' || true);
const catalog = new Map(catalogRows.map((m) => [m.id, m]));
const pkg = JSON.parse(readFileSync(catalogPath.replace(/dist\/providers.*/, 'package.json'), 'utf8'));
console.log('pi-ai version', pkg.version);
console.log('catalog models', catalog.size, [...catalog.keys()].join(' '));
// Parse the table's rows by regexp without executing repository code.
const text = readFileSync(tablePath, 'utf8');
const rows = [];
const rowRe = new RegExp(String.raw`\{\s*(?:\/\/[^\n]*\n\s*)*id:\s*'([^']+)',[\s\S]*?kind:\s*'([^']+)',([\s\S]*?)\n  \},`, 'g');
let m;
while ((m = rowRe.exec(text)) !== null) {
  const [, id, kind, body] = m;
  const cw = /contextWindow:\s*([0-9_]+)/.exec(body);
  const mt = /maxTokens:\s*([0-9_]+)/.exec(body);
  rows.push({ id, kind, contextWindow: cw ? Number(cw[1].replaceAll('_', '')) : undefined, maxTokens: mt ? Number(mt[1].replaceAll('_', '')) : undefined });
}
console.log('table rows parsed', rows.length, 'kinds', [...new Set(rows.map((r) => r.kind))].join(','));
const chat = rows.filter((r) => r.kind === 'chat');
console.log('table chat rows', chat.length);
let equal = 0;
for (const r of chat) {
  const c = catalog.get(r.id);
  if (c === undefined) { console.log('ABSENT in catalog:', r.id, r.contextWindow, r.maxTokens); continue; }
  const same = c.contextWindow === r.contextWindow && c.maxTokens === r.maxTokens;
  if (same) equal++;
  console.log(same ? 'equal ' : 'DIFFER', r.id, 'table', r.contextWindow, r.maxTokens, 'catalog', c.contextWindow, c.maxTokens);
}
console.log('equal in both numbers', equal);
for (const [id, c] of catalog) if (!chat.some((r) => r.id === id)) console.log('in catalog, not in table chat rows:', id, c.contextWindow, c.maxTokens, 'type', c.type);
