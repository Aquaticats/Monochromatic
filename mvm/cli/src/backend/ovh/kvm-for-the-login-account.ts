/**
 Making `/dev/kvm` usable on an OVHcloud instance for a job that needs it.

 OVHcloud says for no size whether its guest has the device: a `d2-4` had it on
 2026-12-25, and no other size was looked at. So a create whose job needs KVM looks
 for the device once the instance answers, and an instance without it is deleted
 like any other that could not be made ready.

 @module
 */

import {
  OPEN_KVM_RULE,
  OPEN_KVM_RULE_PATH,
} from '../kvm-device-open-to-every-account.ts';
import { sshExec, } from './ssh.ts';

/**
 What the instance runs: it ends with a status other than zero when the device is
 missing or the login account still cannot write to it.
 */
const OPEN_KVM_LINE: string = [
  'test -e /dev/kvm',
  `echo '${OPEN_KVM_RULE}' | sudo tee ${OPEN_KVM_RULE_PATH} > /dev/null`,
  'sudo udevadm control --reload',
  'sudo udevadm trigger --name-match=kvm --settle',
  'test -w /dev/kvm',
].join(' && ',);

/**
 Lets the login account of an instance open `/dev/kvm`.

 @param ip - public IPv4 the instance answers on

 @param user - login account of its image

 @throws Error when the instance has no `/dev/kvm` the account can use

 @example
 ```ts
 await openKvmForTheLoginAccount({ ip: '192.0.2.10', user: 'ubuntu' });
 ```
 */
export async function openKvmForTheLoginAccount({
  ip,
  user,
}: {
  readonly ip: string;
  readonly user: string;
},): Promise<void> {
  /**
   What the instance answered.
   */
  const answer = await sshExec({
    ip,
    user,
    words: [OPEN_KVM_LINE,],
  },);
  if (answer.exitCode !== 0) {
    /**
     What the instance said on standard error, often nothing.
     */
    const said = answer.stderr
      .trim();
    throw new Error(
      `the job needs KVM, and this instance has no /dev/kvm that ${user} can use; a d2-4 had one on 2026-12-25, which mvm create takes with --server-type d2-4; --backend gcloud has such machines too${
        (said === '') ? '' : ` (${said})`
      }`,
    );
  }
}
