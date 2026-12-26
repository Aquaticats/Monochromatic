#!/usr/bin/env node

/**
 A step of the image check job of `.github/workflows/pnpr-publish.yml`: starts the image to check as a disposable registry. Reads
 `PNPR_VERIFY_IMAGE` and `PNPR_VERIFY_CONFIG`.

 @module
 */

import { startImageCheckRegistry, } from './image-check.ts';

await startImageCheckRegistry({ environment: process.env, },);
