/**
 Makes one machine the way the virtual provider does: reads Google Cloud's
 priced offers, then creates from the first offer's arguments. Run as a child of
 a test, so the create sees that case's disposable home and stand-in.

 @module
 */

import {
  gcloudCreate,
  gcloudOfferArgs,
  listGcloudPricedOffers,
  readGcloudPriceList,
} from '../../../dist/final/node/index.mjs';

/**
 Name the case's create asks for.
 */
const name = 'probe';

/**
 Cheapest offer the request may try.
 */
const [offer,] = await listGcloudPricedOffers({
  args: { name, },
  prices: await readGcloudPriceList(),
},);
if (offer === undefined)
  throw new Error('the stand-in world offers no machine',);
await gcloudCreate(gcloudOfferArgs({
  args: { name, },
  offer,
},),);
