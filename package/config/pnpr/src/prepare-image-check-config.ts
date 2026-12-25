#!/usr/bin/env node

/**
 A step of the image check job of `.github/workflows/pnpr-publish.yml`: writes the disposable registry's configuration and names it in the
 step's `config` output. Run from the repository root with `PNPR_VERIFY_IMAGE`, `GITHUB_REF` and `GITHUB_OUTPUT`.

 @module
 */

import { homedir, } from 'node:os';

import { prepareImageCheckConfig, } from './image-check.ts';

await prepareImageCheckConfig({
  environment: process.env,
  home: homedir(),
  repository: process.cwd(),
},);
