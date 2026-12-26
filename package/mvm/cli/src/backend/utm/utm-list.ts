/**
 Reading UTM's own list and the address of a machine UTM noted.

 Nothing here acts on a machine by its name: a row is matched by the UUID the
 note carries, never by the name a person gave the machine.

 @module
 */

import { splitWhitespace, } from '../hosts/index.ts';
import {
  utmctlOrThrow,
  runUtmctl,
} from './utmctl.ts';

//region List

/**
 One row of `utmctl list`.
 */
export type UtmListRow = {
  readonly uuid: string;
  readonly status: string;
  readonly name: string;
};

/**
 Parses `utmctl list`'s printed rows: a header line then `UUID Status Name`.

 @param text - what `utmctl list` printed

 @returns rows, in printed order

 @example
 ```ts
 parseUtmList('UUID Status Name\nA4677F4C-4705-4B34-ABF3-E8FBE2F5377B stopped mvm-probe\n'); // one row
 ```
 */
export function parseUtmList(text: string,): readonly UtmListRow[] {
  /**
   Rows parsed so far, in printed order.
   */
  const rows: UtmListRow[] = [];
  for (const line of text.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if ((trimmed === '') || trimmed.startsWith('UUID ',))
      continue;
    /**
     Whitespace-split fields, the name being everything after the status.
     */
    const [uuid, status, ...rest] = splitWhitespace(trimmed,);
    if ((uuid === undefined) || (status === undefined)
      || (rest.length === 0)) {
      throw new Error(`utmctl list printed a row that is not UUID, status and name: "${trimmed}"`,);
    }
    rows.push({
      name: rest.join(' ',),
      status,
      uuid,
    },);
  }
  return rows;
}

/**
 Asks UTM for its list.

 @param alias - SSH alias of the Mac

 @returns the listed rows

 @throws {@link UtmNoAnswerError} when UTM did not answer in time

 @example
 ```ts
 const rows = await utmList({ alias: 'm1' });
 ```
 */
export async function utmList({ alias, }: { readonly alias: string; },): Promise<readonly UtmListRow[]> {
  return parseUtmList(await utmctlOrThrow({
    alias,
    args: ['list',],
  },),);
}

/**
 Reads the address UTM answers for one machine, which is matched by its UUID.

 @param alias - SSH alias of the Mac

 @param uuid - machine's own identifier

 @returns the address, or empty text when UTM answers none yet

 @throws {@link UtmNoAnswerError} when UTM did not answer in time

 @example
 ```ts
 const address = await utmIpAddress({ alias: 'm1', uuid: 'A4677F4C-...' });
 ```
 */
export async function utmIpAddress({
  alias,
  uuid,
}: {
  readonly alias: string;
  readonly uuid: string;
},): Promise<string> {
  /**
   What `utmctl ip-address` answered; it prints `started, <address>` or `[]`.
   */
  const answer = await runUtmctl({
    alias,
    args: [
      'ip-address',
      uuid,
    ],
  },);
  if (answer.status !== 0)
    return '';
  /**
   Text after the comma when present.
   */
  /**
   Position of the comma after the status word, or negative one.
   */
  const commaAt = answer.stdout
    .indexOf(',',);
  /**
   Text after the comma when present, the whole answer otherwise.
   */
  const afterComma = (commaAt === (-1))
    ? answer.stdout
    : answer.stdout
      .slice(commaAt + 1,);
  /**
   Trimmed last field.
   */
  const candidate = afterComma.trim()
    .split('\n',)[0]
    ?.trim()
    ?? '';
  if ((candidate === '') || candidate.startsWith('[',))
    return '';
  return candidate;
}

//endregion List
