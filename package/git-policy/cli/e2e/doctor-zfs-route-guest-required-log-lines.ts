/**
 Log lines that prove the ZFS doctor guest exercised every expected case.
 */

/**
 The lines a green arm must print, one per claim it makes.
 */
export const GREEN_MARKERS: readonly string[] = [
  'DOCTOR-GUEST group-one-passes',
  'DOCTOR-GUEST group-two-passes',
  'DOCTOR-GUEST group-three-passes',
  'DOCTOR-GUEST unloaded-key-is-a-finding',
  'DOCTOR-GUEST container-canmount-is-a-finding',
  'DOCTOR-GUEST nested-row-is-a-finding',
  'DOCTOR-GUEST misfiled-record-is-a-finding',
  'DOCTOR-GUEST staging-forms-are-removed-and-nothing-else-is',
  'DOCTOR-GUEST rename-grant-is-a-finding',
  'DOCTOR-GUEST readiness-from-another-boot-is-a-finding',
  'DOCTOR-GUEST unread-step-facts-are-unknown',
  'DOCTOR-GUEST snapdir-visible-is-a-finding',
  'DOCTOR-GUEST snapdir-hidden-is-a-finding',
  'DOCTOR-GUEST snapdir-default-is-a-finding',
  'DOCTOR-GUEST snapdir-follows-the-container',
  'DOCTOR-GUEST-REMOVAL healthy-lines-pass',
  'DOCTOR-GUEST-REMOVAL lost-lock-is-a-finding',
  'DOCTOR-GUEST-REMOVAL written-lock-passes-and-the-line-wrote-nothing',
  'DOCTOR-GUEST-REMOVAL foreign-lock-is-a-finding',
  'DOCTOR-GUEST-REMOVAL interrupt-state-is-a-finding',
  'DOCTOR-GUEST-REMOVAL blocked-removal-names-the-holder',
  'DOCTOR-GUEST-REMOVAL lost-snapshot-is-a-finding',
  'DOCTOR-GUEST-REMOVAL origin-mark-is-a-finding',
  'DOCTOR-GUEST-REMOVAL pruned-registration-is-a-finding',
  'DOCTOR-GUEST-REMOVAL retention-names-its-fields',
  'CLONE-FACTS-GUEST mounted-clone-passes',
  'CLONE-FACTS-GUEST unmounted-clone-passes',
  'CLONE-FACTS-GUEST staged-clone-is-a-staging-finding',
  'CLONE-FACTS-GUEST stopped-removal-stands-with-its-plan',
  'CLONE-FACTS-GUEST marked-origin-is-a-finding',
  'CLONE-FACTS-GUEST held-clone-names-its-namespace-and-task',
  'CLONE-FACTS-GUEST gather-writes-nothing',
];
