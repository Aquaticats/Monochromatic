#!/usr/bin/env node

/**
 Puts the highest Android NDK of GitHub's machines into the SDK `chromapm install` made, for `//:prepare.android` and the
 daily update. On a computer that holds that version already it changes nothing.

 Reads `.cache/chromapm.env.json` of the folder it runs in, which `chromapm install` writes.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/give-the-android-sdk-githubs-highest-ndk.ts
 ```
 */

import { giveTheSdkGithubsNdk, } from './android-ndk-highest-on-github.ts';
import { runStep, } from './github-actions-step-support.ts';
import { declaredAndroidSdk, } from './music-player-android-job-lock.ts';

await runStep(async function giveTheNdk(): Promise<void> {
  await giveTheSdkGithubsNdk({
    sdk: await declaredAndroidSdk(),
    environment: process.env,
  },);
},);
