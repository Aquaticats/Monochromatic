
import { readFileSync, writeFileSync } from 'node:fs';
const [pagesPath, outPath] = process.argv.slice(2);
const pages = readFileSync(pagesPath, 'utf8').split('\n').map((s) => s.trim()).filter(Boolean);
const stripTags = (h: string) => h.replace(/<script[\s\S]*?<\/script>/g, ' ').replace(/<style[\s\S]*?<\/style>/g, ' ').replace(/<[^>]*>/g, ' ').replace(/&#39;/g, "'").replace(/&amp;/g, '&').replace(/&quot;/g, '"').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/\s+/g, ' ').trim();
const out: Record<string, unknown> = {};
for (const p of pages) {
  try {
    const res = await fetch('https://aquati.cat' + p, { redirect: 'follow', signal: AbortSignal.timeout(20000) });
    const body = await res.text();
    out[p] = {
      status: res.status,
      lastModified: res.headers.get('last-modified'),
      type: res.headers.get('content-type'),
      title: (body.match(/<title>([\s\S]*?)<\/title>/) ?? [])[1] ?? null,
      lang: (body.match(/<html[^>]*lang="([^"]*)"/) ?? [])[1] ?? null,
      textLength: stripTags(body).length,
      text: res.status === 200 ? stripTags(body).slice(0, 20000) : '',
      links: [...body.matchAll(/href="([^"]*)"/g)].map((m) => m[1]),
    };
  } catch (error) {
    out[p] = { error: String(error) };
  }
  await new Promise((r) => setTimeout(r, 150));
}
writeFileSync(outPath, JSON.stringify(out));
process.stderr.write('done ' + pages.length + '\n');
