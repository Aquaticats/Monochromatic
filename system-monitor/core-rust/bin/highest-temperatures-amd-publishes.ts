#!/usr/bin/env node
/**
 Writes the highest temperature of each AMD processor into
 `src/highest_temperatures_amd_publishes.tsv`.

 Linux hides this number for every processor since Zen
 (`k10temp_is_visible` in `drivers/hwmon/k10temp.c`),
 and AMD publishes it for each model.

 Run it when AMD has brought out new processors:
 `node bin/highest-temperatures-amd-publishes.ts`
 */

import { writeFile } from 'node:fs/promises';

/** AMD's own list of all its processors, with their data inside the page. */
const LIST_OF_AMD = 'https://www.amd.com/en/products/specifications/processors.html';

/** A name and the number behind it, as the page writes them for one processor. */
const ONE_PROCESSOR = /"name":\{[^}]*?"value":"(?<name>[^"]+)"[^}]*\}(?:(?!"name":\{)[\s\S])*?"maxOperatingTemperatureTjmax":\{[^}]*?"value":"(?<degrees>[\d.]+)"/gu;

/** Signs that Linux leaves out of the name of a processor. */
const SIGNS = /[™®]/gu;

const answer = await fetch(LIST_OF_AMD,);
if (!answer.ok)
  throw new Error(`AMD answered ${String(answer.status,)} for ${LIST_OF_AMD}`,);
const page = (await answer.text()).replaceAll('&quot;', '"',).replaceAll('&#34;', '"',);

const degreesByName = new Map<string, number>();
for (const { groups, } of page.matchAll(ONE_PROCESSOR,)) {
  if (!groups?.name || !groups.degrees)
    continue;
  // "AMD Ryzen™AI Max+" has no space behind the sign, and Linux writes one.
  const name = groups.name.replaceAll(SIGNS, ' ',).replaceAll(/\s+/gu, ' ',).trim();
  degreesByName.set(name.startsWith('AMD ',) ? name : `AMD ${name}`, Number(groups.degrees,),);
}
if (degreesByName.size === 0)
  throw new Error(`no processor was found in ${LIST_OF_AMD}: AMD writes its page in another way now`,);

const rows = [...degreesByName,].toSorted(([one,], [other,],) => one.localeCompare(other, 'en', { numeric: true, },));
await writeFile(
  new URL('../src/highest_temperatures_amd_publishes.tsv', import.meta.url,),
  `${rows.map(([name, degrees,],) => `${name}\t${String(degrees,)}`).join('\n',)}\n`,
);
console.log(`${String(degreesByName.size,)} processors written`,);
