#!/usr/bin/env node

/**
 A step of the image check job of `.github/workflows/pnpr-publish.yml`: publishes one package into the disposable registry with this
 job's own workload identity and checks what the registry refuses and keeps. Needs `id-token: write`.

 @module
 */

import { verifyImagePublish, } from './image-publish-verification.ts';

await verifyImagePublish({
  environment: process.env,
  say: function say(line,) {
    process.stdout
      .write(`${line}\n`,);
  },
},);
