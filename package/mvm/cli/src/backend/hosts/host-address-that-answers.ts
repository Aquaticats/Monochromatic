/**
 The address of a host's name that answers, and the OpenSSH options that hand
 that address to `ssh`.

 `ssh` tries the addresses of a name one after another, each up to its
 `ConnectTimeout`, so a name whose first addresses do not answer uses up the
 whole bound of a call before an address that answers is tried (`#7378`).
 Before a call connects, this module asks every address of the name at the same
 time for a plain TCP connection and hands `ssh` the first that stands, with
 `HostName` and `HostKeyAlias` so that the account's known host key still
 counts. An alias whose configuration names `ProxyJump` or `ProxyCommand`
 stays as it is today.

 The name is asked again within the call's bound until an address stands,
 with the IPv4-only answer included, because a name can give only dead
 addresses on one look and a living one on the next. The address that answered
 is remembered for the rest of the process, one `mvm` call.

 @module
 */

export {
  HOST_ADDRESSES_ENV,
  lookupHostAddresses,
  type HostAddress,
  type HostAddressFamily,
} from './host-address-lookup.ts';
export {
  answeringAddressOfName,
  HOST_NAME_HAS_NO_ADDRESS,
  NO_HOST_ADDRESS_ANSWERED,
  type HostAddressAttempt,
  type HostAddressLookup,
  type HostAddressOpen,
} from './host-address-connection.ts';
export {
  hostReach,
  type HostReach,
} from './host-address-reach.ts';
