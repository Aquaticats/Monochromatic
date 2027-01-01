// Holds the candidate archive, captions and catalog to what each page renders: a declared preview matches the frame,
// caption and catalog; the context-menu caption and catalog count the rendered action rows; and every catalog row
// keeps its table's column count. Probes prove each scanner can see a defect before its silence is trusted.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { runInNewContext } from 'node:vm';

const root = import.meta.dirname;
const candidatesDirectory = join(root, 'candidates');
const catalog = readFileSync(join(root, 'candidates.md'), 'utf8');
const decisions = readFileSync(join(root, 'decisions.md'), 'utf8');

const readCandidate = name => readFileSync(join(candidatesDirectory, `${name}.dc.html`), 'utf8');

//region Table structure

function parseTables(markdown) {
  const lines = markdown.split('\n');
  const tables = [];
  let table = null;
  let pending = null;
  for (const [index, line] of lines.entries()) {
    if (line.includes('<table>')) {
      table = { line: index + 1, headerCells: 0, rows: [] };
      tables.push(table);
      continue;
    }
    if (line.includes('</table>')) {
      table = null;
      pending = null;
      continue;
    }
    if (table === null) continue;
    if (line.includes('<tr>')) {
      pending = { line: index + 1, lines: [line] };
      continue;
    }
    if (pending === null) continue;
    pending.lines.push(line);
    if (!line.includes('</tr>')) continue;
    const block = pending.lines.join('\n');
    const headers = [...block.matchAll(/<th>([\s\S]*?)<\/th>/gu)].map(match => match[1]);
    const cells = [...block.matchAll(/<td>([\s\S]*?)<\/td>/gu)].map(match => match[1]);
    if (headers.length > 0) table.headerCells = headers.length;
    else if (cells.length > 0) table.rows.push({ line: pending.line, cells });
    pending = null;
  }
  return tables;
}

function misalignedRows(markdown) {
  const findings = [];
  for (const table of parseTables(markdown)) {
    for (const row of table.rows) {
      if (row.cells.length !== table.headerCells) {
        findings.push({
          line: row.line,
          expected: table.headerCells,
          found: row.cells.length,
          name: row.cells[0].replace(/<\/?[^>]+>/gu, '').trim()
        });
      }
    }
  }
  return findings;
}

const tableProbe = misalignedRows('<table>\n<thead>\n<tr>\n<th>A</th>\n<th>B</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>one</td>\n<td>two</td>\n<td>three</td>\n</tr>\n</tbody>\n</table>\n');
if ((tableProbe.length !== 1) || (tableProbe[0].expected !== 2) || (tableProbe[0].found !== 3)) {
  throw new Error(`The table scanner did not find a three-cell row in a two-column table; it found ${tableProbe.length}.`);
}

const tables = parseTables(catalog);

function catalogRow(name) {
  for (const table of tables) {
    for (const row of table.rows) {
      if (row.cells[0].includes(`**${name}**`)) return row;
    }
  }
  return null;
}

//endregion

//region Preview and caption dimensions

function previewSize(html) {
  const props = /<script type="text\/x-dc"[^>]*data-props="([^"]*)"/u.exec(html)?.[1];
  if (props === undefined) return null;
  const decoded = props.replaceAll('&quot;', '"').replaceAll('&amp;', '&');
  const parsed = JSON.parse(decoded);
  const preview = parsed.$preview;
  if (preview === null || preview === undefined) return null;
  return { width: preview.width, height: preview.height };
}

function sizeFromText(text) {
  const match = /(\d+)×(\d+)(?:dp)?/u.exec(text);
  if (match === null) return null;
  return { width: Number(match[1]), height: Number(match[2]) };
}

function catalogSize(name) {
  const row = catalogRow(name);
  if (row === null) return null;
  return sizeFromText(row.cells[1]);
}

function captionText(html) {
  const match = /<div style="[^"]*font-family:ui-monospace,monospace">([\s\S]*?)<\/div>/u.exec(html);
  return match === null ? '' : match[1].replace(/<[^>]+>/gu, '');
}

function frameSize(html) {
  const match = /width:(\d+)px;height:(\d+)px;transform:scale/u.exec(html);
  if (match === null) return null;
  return { width: Number(match[1]), height: Number(match[2]) };
}

const previewProbe = previewSize('<script type="text/x-dc" data-dc-script data-props="{&quot;$preview&quot;:{&quot;width&quot;:1,&quot;height&quot;:2}}"></script>');
if ((previewProbe?.width !== 1) || (previewProbe?.height !== 2)) {
  throw new Error(`The preview scanner did not read a declared preview; it read ${JSON.stringify(previewProbe)}.`);
}

//endregion

//region Context menu rows

function ctxActionRows(html) {
  return html.split('\n').filter(line => line.includes('min-height:48px;padding:0 12px')).length;
}

const countWords = new Map([
  ['zero', 0], ['one', 1], ['two', 2], ['three', 3], ['four', 4], ['five', 5],
  ['six', 6], ['seven', 7], ['eight', 8], ['nine', 9], ['ten', 10]
]);
const wordForCount = new Map([...countWords].map(([word, count]) => [count, word]));

function decisionD7() {
  const start = decisions.indexOf('### D7.');
  if (start === -1) return '';
  const rest = decisions.slice(start);
  const end = rest.indexOf('\n### ', start + 1);
  return end === -1 ? rest : rest.slice(0, end);
}

//endregion

//region First-run scanning rows

function renderFirstRun(html) {
  const match = /<script type="text\/x-dc"[^>]*data-dc-script[^>]*>([\s\S]*?)<\/script>/u.exec(html);
  if (match === null) throw new Error('The first-run-a mockup has no component script.');
  const timers = [];
  class StubLogic {
    setState(update) {
      const next = typeof update === 'function' ? update(this.state) : update;
      this.state = { ...this.state, ...next };
    }
  }
  const context = {
    DCLogic: StubLogic,
    window: { innerWidth: 411, innerHeight: 1019, addEventListener() {}, removeEventListener() {} },
    setInterval(fn) { timers.push(fn); return timers.length; },
    clearInterval() {},
  };
  runInNewContext(`${match[1]}\n;globalThis.Component = Component;`, context);
  const component = new context.Component();
  component.componentDidMount();
  return {
    component,
    tick() { for (const fn of timers) fn(); },
  };
}

function peakRows(values) {
  return values.tracks.filter(track => track.sub.includes('dBTP')).length;
}

const allAtOnceProbe = renderFirstRun('<script type="text/x-dc" data-dc-script data-props="{}">class Component extends DCLogic { state = { mode: "prompt", pref: null }; componentDidMount() {} renderVals() { const on = this.state.mode === "scanning" || this.state.pref === "always"; return { tracks: [{ sub: on ? "4:35 · −1.2 dBTP" : "4:35" }, { sub: on ? "5:12 · −0.8 dBTP" : "5:12" }], scanOnce: () => this.setState({ mode: "scanning", pref: "once" }) }; } }</script>');
allAtOnceProbe.component.renderVals().scanOnce();
const probeRows = allAtOnceProbe.component.renderVals().tracks.length;
if (peakRows(allAtOnceProbe.component.renderVals()) !== probeRows) {
  throw new Error('The first-run probe did not observe an all-at-once script lighting every row.');
}

//endregion

//region Findings

const findings = [];

for (const { line, expected, found, name } of misalignedRows(catalog)) {
  findings.push(`candidates.md:${line}: ${name} has ${found} cells in a ${expected}-column table`);
}

for (const name of ['cover-a', 'cover-b']) {
  const html = readCandidate(name);
  const preview = previewSize(html);
  const catalogDimensions = catalogSize(name);
  const captionDimensions = sizeFromText(captionText(html));
  if (preview === null || catalogDimensions === null || captionDimensions === null) {
    findings.push(`${name}: missing preview, caption size or catalog size`);
    continue;
  }
  const expected = { ...catalogDimensions };
  if ((captionDimensions.width !== expected.width) || (captionDimensions.height !== expected.height)) {
    findings.push(`${name}: caption ${captionDimensions.width}x${captionDimensions.height} differs from catalog ${expected.width}x${expected.height}`);
  }
  if ((preview.width !== expected.width) || (preview.height !== expected.height)) {
    findings.push(`${name}: $preview ${preview.width}x${preview.height} differs from caption and catalog ${expected.width}x${expected.height}`);
  }
}

for (const name of ['desc-d', 'desc-e', 'desc-f', 'desc-g']) {
  const html = readCandidate(name);
  const preview = previewSize(html);
  const catalogDimensions = catalogSize(name);
  const frameDimensions = frameSize(html);
  if (preview === null || catalogDimensions === null || frameDimensions === null) {
    findings.push(`${name}: missing preview, frame size or catalog size`);
    continue;
  }
  const expected = { ...frameDimensions };
  if ((catalogDimensions.width !== expected.width) || (catalogDimensions.height !== expected.height)) {
    findings.push(`${name}: catalog ${catalogDimensions.width}x${catalogDimensions.height} differs from frame ${expected.width}x${expected.height}`);
  }
  if ((preview.width !== expected.width) || (preview.height !== expected.height)) {
    findings.push(`${name}: $preview ${preview.width}x${preview.height} differs from frame and catalog ${expected.width}x${expected.height}`);
  }
}

const ctxHtml = readCandidate('ctx-b');
const ctxRows = ctxActionRows(ctxHtml);
const expectedWord = wordForCount.get(ctxRows);
if (expectedWord === undefined) {
  findings.push(`ctx-b: unexpected action row count ${ctxRows}`);
} else {
  const captionWord = /CTX-B[^A-Za-z0-9]+(\w+) items/u.exec(captionText(ctxHtml))?.[1];
  if (captionWord !== expectedWord) {
    findings.push(`ctx-b: caption says ${String(captionWord)} items but the card renders ${ctxRows} action rows (${expectedWord})`);
  }
  const row = catalogRow('ctx-b');
  const catalogWord = row === null ? undefined : /(\w+) items in three groups/u.exec(row.cells[2])?.[1];
  if (catalogWord !== expectedWord) {
    findings.push(`ctx-b: catalog says ${String(catalogWord)} items but the card renders ${ctxRows} action rows (${expectedWord})`);
  }
  const decisionWord = /(\w+) items in three groups/u.exec(decisionD7())?.[1]?.toLowerCase();
  if (decisionWord !== expectedWord) {
    findings.push(`ctx-b: decisions.md D7 says ${String(decisionWord)} items but the card renders ${ctxRows} action rows (${expectedWord})`);
  }
}

const arrivalsAfterOneTick = 1;
const arrivalsAfterTwoTicks = arrivalsAfterOneTick + 1;
const firstRun = renderFirstRun(readCandidate('first-run-a'));
firstRun.component.renderVals().scanOnce();
firstRun.tick();
const firstTickRows = peakRows(firstRun.component.renderVals());
const secondTick = renderFirstRun(readCandidate('first-run-a'));
secondTick.component.renderVals().scanOnce();
secondTick.tick();
secondTick.tick();
const secondTickRows = peakRows(secondTick.component.renderVals());
const totalFirstRunRows = secondTick.component.renderVals().tracks.length;
if (totalFirstRunRows <= arrivalsAfterTwoTicks) {
  findings.push(`first-run-a: renderVals exposes ${totalFirstRunRows} row(s), too few to observe per-arrival progress`);
} else if (firstTickRows !== arrivalsAfterOneTick) {
  findings.push(`first-run-a: after the first scan tick ${firstTickRows} of ${totalFirstRunRows} rows show dBTP; the caption promises arrivals one row at a time`);
} else if (secondTickRows !== arrivalsAfterTwoTicks) {
  findings.push(`first-run-a: after the second scan tick ${secondTickRows} of ${totalFirstRunRows} rows show dBTP; each tick should add one arrival`);
}

if (findings.length > 0) {
  throw new Error(`Candidate catalog and captions disagree with the rendered pages:\n${findings.join('\n')}`);
}
console.log('Candidate catalog and captions agree with every checked page.');
