/**
 Calls the Google Cloud sizes listing directly and prints its lines as JSON. Run
 as a child of a test, so the machine types it keeps land in that case's
 disposable cache folder: the folder is fixed when mvm's code is loaded.

 @module
 */

import { gcloudSizes, } from '../../../dist/final/node/index.mjs';

/**
 What the direct call answered.
 */
const answer = await gcloudSizes({},);
/**
 The lines as one JSON value.
 */
const printed = JSON.stringify(answer.lines,);
process
  .stdout
  .write(printed,);
