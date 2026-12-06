/**
 The guest drivers a host-side check of this folder starts, with the class of error each throws for a listing it cannot
 use.

 What:  one list, so the check that holds what a driver does with a listing and the control that holds the home a
        driver's children are given start the same drivers rather than two copies of the same three names.
 Why:   a driver added here is covered by both files without either naming it again, and a check that started a driver
        this list does not hold would be a check nothing here follows.

 @example
 ```ts
 const driver = THE_GUEST_DRIVERS_A_HOST_SIDE_CHECK_STARTS[0];
 ```
 */

/**
 One end-to-end guest driver, and the class of error it throws for a listing it cannot use.
 */
export type GuestDriver = {
  /**
   The driver's file, inside this file's own folder.
   */
  readonly file: string;
  /**
   The name of the class the driver throws, which is part of what it prints and what its check keeps.
   */
  readonly errorName: string;
};

/**
 The three drivers whose handling of a listing a round mended, with the error class each already throws.

 The doctor driver throws a plain `Error` and the other two throw the guest drivers' own `GuestDriverError`; the cases
 hold each class rather than tidying the three into one, because a caller of a driver may have told them apart.
 */
export const THE_GUEST_DRIVERS_A_HOST_SIDE_CHECK_STARTS: readonly GuestDriver[] = [
  {
    file: 'doctor-zfs-route-guest.ts',
    errorName: 'Error',
  },
  {
    file: 'shutdown-unmount-guest.ts',
    errorName: 'GuestDriverError',
  },
  {
    file: 'sanoid-coverage-guest.ts',
    errorName: 'GuestDriverError',
  },
];
