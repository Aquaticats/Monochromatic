/**
 Moving one file into or out of a Google Cloud machine, reading and writing as
 root when the login account may not enter the path.

 The guest command runs as root and its checkout lies below `/root`, which the
 Ubuntu image `run-commit` boots closes to every other account
 (`drwx------ root:root`, read on a Compute Engine machine of
 `ubuntu-2404-lts-amd64` on 2026-12-25). The machine is entered as `ubuntu`,
 so `scp` cannot fetch a file there, and it then says `No such file or
 directory`, the words it also has for a file that is not there. Every fallback
 here therefore reads or writes as root.

 Pulling lives in `gcloud-guest-transfer-pull.ts` and pushing in
 `gcloud-guest-transfer-push.ts`, with their two ways beside them.

 @module
 */

export {
  pullFileFromGcloudMachine,
} from './gcloud-guest-transfer-pull.ts';
export {
  pushFileToGcloudMachine,
} from './gcloud-guest-transfer-push.ts';
