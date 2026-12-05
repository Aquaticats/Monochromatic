/**
 The control of the words a guest's reboot is asked with, and of the boot id that decides whether the machine rebooted.

 A reboot of a rented machine was asked for without root on 2026-11-30 and the guest answered
 `Call to Reboot failed: Interactive authentication required.`, with `|| true` after the request making the step report
 success; the reading that followed then read the boot before it
 (`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/measured-2026-11-29-driver-zfs-step-19/README.md`,
 "What stops the driver's own steps on a rented machine", item 1). So the words carry the backend's root words, and a
 guest that answers again on the same boot is a refusal rather than a success.

 Nothing here reaches a machine: the backend records are the one module that answers them, and every boot id is made up
 and assigned to a name first, as the branch scan asks of a value of that shape.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  GUEST_BACKENDS,
} from './mvm-guest-backend.ts';

import {
  bootIdChanged,
  bootIdIn,
  bootIdPath,
  bootIdReadLine,
  rebootRequestLine,
  sameBootRefusal,
  shownBootId,
  shownBootIdCharacters,
} from './mvm-guest-reboot-request.ts';

/**
 The guest every case of this control names, whose hostname is the one `mvm` gives a machine of that name.
 */
const GUEST_NAME = 'cl-guest-a';

/**
 The boot the request was sent in, which is a value the kernel's shape fits and no machine ever wrote.
 */
const BOOT_BEFORE = '0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5b';

/**
 The boot a real reboot would leave, which is a value the kernel's shape fits and no machine ever wrote.
 */
const BOOT_AFTER = 'a1b2c3d4-5e6f-4708-8192-a3b4c5d6e7f8';

await describe({
  name: rebootRequestLine.name,
  children: [
    it({
      name: 'asks through the backend\'s own root words on a machine whose command runs as the image\'s account',
      fn: async () => {
        /**
         The word a rented guest's reboot is asked with.
         */
        const line = rebootRequestLine({
          name: GUEST_NAME,
          backend: GUEST_BACKENDS.ovh,
        },);
        expect(line,).toContain(GUEST_BACKENDS.ovh.rootWords.join(' ',),);
        expect(line,).toContain('systemctl reboot',);
        expect(line,).toContain(`test "$(hostname)" = ${GUEST_BACKENDS.ovh.hostnameOf(GUEST_NAME,)}`,);
      },
    },),
    it({
      name: 'asks for no word of root on a backend whose guest command already runs as root',
      fn: async () => {
        /**
         The word a libvirt guest's reboot is asked with.
         */
        const line = rebootRequestLine({
          name: GUEST_NAME,
          backend: GUEST_BACKENDS.libvirt,
        },);
        // A positive control: the word is a reboot request at all, so a line that lost its whole body would not pass
        // the absence below by saying nothing.
        expect(line,).toContain('systemctl reboot',);
        expect(line,).toContain(`test "$(hostname)" = ${GUEST_BACKENDS.libvirt.hostnameOf(GUEST_NAME,)}`,);
        for (const word of GUEST_BACKENDS.ovh.rootWords) {
          expect(line,).not.toContain(word,);
        }
      },
    },),
  ],
},);

await describe({
  name: bootIdReadLine.name,
  children: [
    it({
      name: 'reads the kernel file that names the boot, after the guest\'s own name is checked',
      fn: async () => {
        /**
         The word a boot id is read with.
         */
        const line = bootIdReadLine({
          name: GUEST_NAME,
          backend: GUEST_BACKENDS.ovh,
        },);
        expect(line,).toContain(`cat ${bootIdPath}`,);
        expect(line,).toContain(`test "$(hostname)" = ${GUEST_BACKENDS.ovh.hostnameOf(GUEST_NAME,)}`,);
      },
    },),
  ],
},);

await describe({
  name: bootIdIn.name,
  children: [
    it({
      name: 'reads the answer\'s line of the kernel\'s own shape, whatever else the backend printed',
      fn: async () => {
        expect(bootIdIn({ answer: `${BOOT_BEFORE}\n`, },),).toBe(BOOT_BEFORE,);
        expect(bootIdIn({ answer: `Welcome to the guest\n  ${BOOT_BEFORE}  \n`, },),).toBe(BOOT_BEFORE,);
      },
    },),
    it({
      name: 'refuses an answer that holds no boot id, naming what it read',
      fn: async () => {
        /**
         What the refusal said.
         */
        let said = '';
        try {
          bootIdIn({ answer: 'no such file\n', },);
        }
        catch (caught) {
          said = String(caught,);
        }
        expect(said,).toContain('holds no boot id',);
        expect(said,).toContain('no such file',);
      },
    },),
  ],
},);

await describe({
  name: bootIdChanged.name,
  children: [
    it({
      name: 'reads the same boot twice as a machine that did not reboot',
      fn: async () => {
        expect(bootIdChanged({ before: BOOT_BEFORE, after: BOOT_BEFORE, },),).toBe(false,);
      },
    },),
    it({
      name: 'reads a different boot as a machine that did reboot',
      fn: async () => {
        expect(bootIdChanged({ before: BOOT_BEFORE, after: BOOT_AFTER, },),).toBe(true,);
      },
    },),
  ],
},);

await describe({
  name: sameBootRefusal.name,
  children: [
    it({
      name: 'names both boots by the first characters alone and says the machine did not reboot',
      fn: async () => {
        /**
         The refusal a guest that answered again on the boot before it is read as.
         */
        const said = sameBootRefusal({
          name: GUEST_NAME,
          before: BOOT_BEFORE,
          after: BOOT_BEFORE,
        },).message;
        /**
         The part of a boot id a refusal is allowed to carry, read from the input rather than written a second time.
         */
        const shown = BOOT_BEFORE.slice(
          0,
          shownBootIdCharacters,
        );
        expect(said,).toContain(shown,);
        expect(said,).toContain('did not reboot',);
        expect(said,).toContain(GUEST_NAME,);
        // The whole value names the machine it came from, so no refusal carries one.
        expect(said,).not.toContain(BOOT_BEFORE,);
      },
    },),
  ],
},);

await describe({
  name: shownBootId.name,
  children: [
    it({
      name: 'answers the first characters of a boot id and never the whole value',
      fn: async () => {
        expect(shownBootId({ bootId: BOOT_AFTER, },),).toBe(BOOT_AFTER.slice(0, shownBootIdCharacters,),);
        expect(shownBootId({ bootId: BOOT_AFTER, },),).not.toBe(BOOT_AFTER,);
      },
    },),
  ],
},);
