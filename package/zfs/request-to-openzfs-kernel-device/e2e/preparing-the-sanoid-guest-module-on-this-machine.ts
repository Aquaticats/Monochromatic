// Installing the two Sanoid releases the Sanoid coverage guest module compares.

import {
  SUITE_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  guest,
} from './running-a-command-on-the-guest.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

/**
 The URL of the measured Sanoid release the guest driver installs.
 */
const SANOID_URL = 'https://github.com/jimsalterjrs/sanoid/archive/refs/tags/v2.3.0.tar.gz';
/**
 The sha256 the guest driver requires for the measured Sanoid release archive.
 */
const SANOID_SHA256 = '1d8735a271a34ec87ea46313a66f6f20bd38b583886924574d3c1f72ea173620';
/**
 The Ubuntu 24.04 Sanoid 2.2.0 package the guest driver keeps as its control release.
 */
const SANOID_CONTROL_URL = 'https://archive.ubuntu.com/ubuntu/pool/universe/s/sanoid/sanoid_2.2.0-1_all.deb';
/**
 The sha256 Ubuntu's package list of 24.04 names for that control package.
 */
const SANOID_CONTROL_SHA256 = '1d86ea281d5194a7d0247d67f7f4f2b2c5caab003cd820b52d4f770223e34061';

/**
 Install the measured Sanoid 2.3.0 archive and the Ubuntu 24.04 Sanoid 2.2.0 control on this runner.

 @param options - run options

 @example
 ```ts
 await prepareSanoidOnThisMachine(options);
 ```
 */
export async function prepareSanoidOnThisMachine(options: Options,): Promise<void> {
  /**
   The script that installs both Sanoid releases and verifies their versions.
   */
  const script = [
    'set -eu',
    'export DEBIAN_FRONTEND=noninteractive',
    'apt-get --option Acquire::Retries=2 --yes install libconfig-inifiles-perl libcapture-tiny-perl > /root/sanoid-install.log 2>&1',
    `curl --fail --location --retry 3 --max-time 600 --output /root/sanoid-control.deb ${SANOID_CONTROL_URL} >> /root/sanoid-install.log 2>&1`,
    String.raw`printf '%s  %s\n' ${SANOID_CONTROL_SHA256} /root/sanoid-control.deb | sha256sum --check --strict - >> /root/sanoid-install.log 2>&1`,
    'rm --recursive --force /root/sanoid-control',
    'dpkg-deb --extract /root/sanoid-control.deb /root/sanoid-control',
    'install --directory --mode=0755 /usr/share/sanoid',
    'install --mode=0755 /root/sanoid-control/usr/sbin/sanoid /usr/sbin/sanoid',
    'install --mode=0644 /root/sanoid-control/usr/share/sanoid/sanoid.defaults.conf /usr/share/sanoid/sanoid.defaults.conf',
    'installed_version=$(/usr/sbin/sanoid --version)',
    'echo "installed $installed_version at /usr/sbin/sanoid" >> /root/sanoid-install.log',
    'case "$installed_version" in *2.2*) ;; *) echo "the control is not 2.2: $installed_version" >&2; exit 1;; esac',
    `curl --fail --location --retry 3 --max-time 600 --output /root/sanoid-2.3.0.tar.gz ${SANOID_URL} >> /root/sanoid-install.log 2>&1`,
    String.raw`printf '%s  %s\n' ${SANOID_SHA256} /root/sanoid-2.3.0.tar.gz | sha256sum --check --strict - >> /root/sanoid-install.log 2>&1`,
    'tar --extract --gzip --file /root/sanoid-2.3.0.tar.gz --directory /opt',
    'measured=$(perl /opt/sanoid-2.3.0/sanoid --version)',
    'case "$measured" in *2.3.0*) ;; *) echo "the archive is not 2.3.0: $measured" >&2; exit 1;; esac',
    'echo "measured $measured from the archive" >> /root/sanoid-install.log',
    'tail --lines=6 /root/sanoid-install.log',
  ].join('\n',);
  await guest({
    options,
    script,
    log: 'joined-module-sanoid.log',
    timeout: SUITE_TIMEOUT_MS,
  },);
}
