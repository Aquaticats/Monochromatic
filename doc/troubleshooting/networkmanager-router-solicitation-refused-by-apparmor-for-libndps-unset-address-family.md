# NetworkManager 1.58 under an AppArmor profile cannot send a router solicitation on Linux 7.3: libndp 1.9 leaves the destination's address family unset, and AppArmor answers `EAFNOSUPPORT`

Status at 2026-11-29T19:22:37-05:00:
agent-written from one machine,
a CachyOS desktop on Wi-Fi;
not reviewed and not approved by the owner,
who declares completion.
What was done:
the host was measured without changing a setting,
the three sources were read at the installed releases,
the failure was reproduced in a throwaway network namespace,
and a one-line change to libndp was built and run there.
What is open:
no fix is applied,
nothing is filed,
and each way of ending it waits for the owner.

The measurements used four temporary kernel probes in a tracing instance of their own,
one `strace` attached to NetworkManager for nine seconds,
and two router solicitations sent by hand on the real link.
The probes and the instance were removed at 2026-11-29T19:03:46-05:00.
No setting,
rule,
unit or connection was changed,
and the VPN stayed connected.

## Symptom

NetworkManager's journal carries this warning,
here with the interface and a pointer masked:

```text
<warn>  ndisc[<pointer>,"<interface>"]: solicit: failure sending router solicitation: Address family not supported by protocol (97)
```

It is read with `journalctl --boot --unit=NetworkManager.service --output=cat`.
On the boot of 2026-11-29 it had been written 113 times by 18:53:30,
for one interface,
the Wi-Fi one.

What a person meets is IPv6 arriving late after the link comes up:

- On the boot of 2026-11-29 the device entered `ip-config` at 05:19:33,
  the first solicitation failed at 05:19:34,
  the device was `activated` over IPv4 at 05:19:35,
  and NetworkManager set the connection as the default for IPv6 at 05:29:01,
  nine minutes and twenty-seven seconds after the failed solicitation.
- On the boot before it,
  `ip-config` at 04:56:40,
  the failure at 04:56:41,
  and the IPv6 default at 04:58:05,
  eighty-four seconds later.

In both the IPv6 configuration arrived with the router's next advertisement that nobody had asked for.
A program that sets itself up in the meantime sees a machine with no IPv6 route.
On 2026-11-29 the VPN client built its firewall rules in that window
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"IPv6 on this machine:
a repair unit keeps the VPN client's IPv6 rules right,
and the two block rules are added"),
and [the split-tunnel record](ivpn-3-15-inverse-split-tunnel-overrides-wireguard.md) is the client's own.

The warning's times have a shape that reads like a retry every few minutes and is not one:

- one line when the connection starts;
- none for the first hour of NetworkManager's life;
- from then on one line for every router advertisement that arrives.
  The 111 gaps between the lines after the first hour run from 203 s to 728 s,
  with a median of 412 s,
  which is the router's own spacing of its advertisements.

"The journal's shape" under "Root cause" gives the code that makes it so.

`ndptool`,
libndp's own command,
fails the same way when it runs under a profile:

```text
Failed to send message
Command failed "Address family not supported by protocol"
```

What is absent is as much a part of the symptom:
AppArmor writes no line for it.
`/var/log/audit/audit.log` and its rotated file hold no AppArmor line that names NetworkManager for that boot.

## Root cause

Two defects meet.
libndp hands the kernel a destination whose address family field is zero.
The raw IPv6 protocol accepts that,
and since Linux 7.3 AppArmor refuses it before the protocol is asked,
for any task whose profile is compiled for the newer network mediation.

### The call chain

1.  NetworkManager's solicitation timer calls `send_rs`,
    which hands a router solicitation to libndp and turns libndp's error number into the logged text
    ([`src/core/ndisc/nm-lndp-ndisc.c`, lines 91 to 122, at release 1.58.1][nm-send-rs]):

    ```c
    // src/core/ndisc/nm-lndp-ndisc.c, lines 106 to 121
        ndp_msg_ifindex_set(msg, nm_ndisc_get_ifindex(ndisc));

        errsv = ndp_msg_send(priv->ndp, msg);
        ndp_msg_destroy(msg);
        if (errsv) {
            errsv = nm_errno_native(errsv);
            g_set_error(error,
                        NM_UTILS_ERROR,
                        NM_UTILS_ERROR_UNKNOWN,
                        "%s (%d)",
                        nm_strerror_native(errsv),
                        errsv);
            return FALSE;
        }

        return TRUE;
    ```

2.  libndp's `ndp_msg_send` ends in `mysendto6`,
    which zeroes a `sockaddr_in6`,
    fills in the address and the interface,
    and never sets `sin6_family`
    ([`libndp/libndp.c`, lines 202 to 222, at release 1.9][libndp-send]):

    ```c
    // libndp/libndp.c, lines 202 to 222
    static int mysendto6(int sockfd, void *buf, size_t buflen, int flags,
    		     struct in6_addr *addr, uint32_t ifindex)
    {
    	struct sockaddr_in6 sin6;
    	ssize_t ret;

    	memset(&sin6, 0, sizeof(sin6));
    	memcpy(&sin6.sin6_addr, addr, sizeof(sin6.sin6_addr));
    	sin6.sin6_scope_id = ifindex;
    resend:
    	ret = sendto(sockfd, buf, buflen, flags, &sin6, sizeof(sin6));
    	if (ret == -1) {
    		switch(errno) {
    		case EINTR:
    			goto resend;
    		default:
    			return -errno;
    		}
    	}
    	return 0;
    }
    ```

    `ipv6(7)` of man-pages 6.20 says of that structure:
    "sin6_family is always set to AF_INET6".

3.  The call as NetworkManager made it,
    read with `strace --attach=<its process> --trace=sendto`:

    ```text
    sendto(24, "\205\0\0\0\0\0\0\0", 8, 0, {sa_family=AF_UNSPEC, sa_data="\0\0\0\0\0\0\377\2\0\0\0\0\0\0\0\0\0\0\0\0\0\2\2\0\0\0"}, 28) = -1 EAFNOSUPPORT (Address family not supported by protocol)
    ```

    Descriptor 24 is the one raw ICMPv6 socket on the machine,
    by `ss --ipv6 --raw --processes`.

4.  In the kernel,
    AppArmor's hook for a send hands every IPv4 and IPv6 socket to `aa_inet_msg_perm`
    ([`security/apparmor/lsm.c`, lines 1463 to 1489, at the distribution's tag `cachyos-7.3.6-3`][k-lsm]):

    ```c
    // security/apparmor/lsm.c, lines 1463 to 1479
    static int aa_sock_msg_perm(const char *op, u32 request, struct socket *sock,
    			    struct msghdr *msg, int size)
    {
    	AA_BUG(!sock);
    	AA_BUG(!sock->sk);
    	AA_BUG(!msg);
    	AA_BUG(in_interrupt());

    	/* PF_UNIX goes through unix_may_send */
    	switch (sock->sk->sk_family) {
    	case PF_UNIX:
    		return 0;
    	case PF_INET:
    	case PF_INET6:
    		return aa_inet_msg_perm(op, request, sock, msg, size);
    	}

    ```

5.  `aa_inet_msg_perm` maps the message's destination before it asks any profile
    ([`security/apparmor/af_inet.c`, lines 471 to 484][k-msg-perm]):

    ```c
    // security/apparmor/af_inet.c, lines 471 to 484
    int aa_inet_msg_perm(const char *op, u32 request, struct socket *sock,
    		     struct msghdr *msg, int size)
    {
    	struct stored_match_addr laddr;
    	struct match_addr raddr;

    	/* do we need early bailout for !family ... */
    	return sk_has_perm2(sock->sk, op, request, profile, ad,
    			    map_sock_addr(sock, ADDR_LOCAL, &laddr, &ad),
    			    map_addr(msg->msg_name, msg->msg_namelen, 0,
    				     ADDR_REMOTE, &raddr, &ad),
    			    profile_remote_perm(profile, sock->sk, request,
    						&raddr, &laddr.maddr, &ad));
    }
    ```

6.  `map_addr` knows two families and answers the error for every other,
    zero included
    ([`security/apparmor/af_inet.c`, lines 93 to 143][k-map-addr]):

    ```c
    // security/apparmor/af_inet.c, lines 116 to 135
    	switch (addr->sa_family) {
    	case AF_INET:
    		addr4 = (struct sockaddr_in *)addr;
    		if (addrlen < sizeof(struct sockaddr_in))
    			return -EINVAL;
    		maddr->port = addr4->sin_port;
    		maddr->addrp = (char *)&addr4->sin_addr.s_addr;
    		maddr->len = 4;
    		break;
    	case AF_INET6:
    		addr6 = (struct sockaddr_in6 *)addr;
    		if (addrlen < SIN6_LEN_RFC2133)
    			return -EINVAL;
    		maddr->port = addr6->sin6_port;
    		maddr->addrp = (char *)&addr6->sin6_addr.s6_addr;
    		maddr->len = 16;
    		break;
    	default:
    		return -EAFNOSUPPORT;
    	}
    ```

    The same file gives `bind` a case for `AF_UNSPEC` (line 187)
    and gives `connect` one (line 430).
    The mapping of a message's destination has none.

7.  The protocol the socket belongs to would have taken the address.
    The raw IPv6 send refuses a family only when it is set and is not IPv6
    ([`net/ipv6/raw.c`, lines 787 to 792][k-raw]):

    ```c
    // net/ipv6/raw.c, lines 787 to 792
    	if (sin6) {
    		if (addr_len < SIN6_LEN_RFC2133)
    			return -EINVAL;

    		if (sin6->sin6_family && sin6->sin6_family != AF_INET6)
    			return -EAFNOSUPPORT;
    ```

### Why a profile in complain mode is refused too, and an unconfined task is not

The macro that `aa_inet_msg_perm` expands to runs both mappings first
and walks the label's profiles only when both answered zero
([`security/apparmor/af_inet.c`, lines 333 to 350][k-macro]):

```c
// security/apparmor/af_inet.c, lines 333 to 348
#define label_sk_has_perm2(CRED, LABEL, SOCKSK, OP, REQUEST, PROFILE, AAD, XXXX, YYYY, CALLBACKFN) \
({								\
	int __EERROR = 0;					\
	if (label_mediates(LABEL, AA_CLASS_NET)) {		\
		struct aa_profile *PROFILE;			\
		DEFINE_AUDIT_SK(AAD, OP, CRED, SOCKSK);		\
		(AAD).subj_cred = (CRED);			\
		(AAD).request = (REQUEST);			\
		__EERROR = (XXXX);				\
		if (__EERROR == 0) {				\
			__EERROR = (YYYY);			\
			if (__EERROR == 0) {			\
				__EERROR = fn_for_each(LABEL, PROFILE,	\
						       (CALLBACKFN));	\
			}						\
		}							\
```

So the error leaves before a profile's rules or its mode are read:
no rule allows the send,
and complain mode does not let it through.
The whole block is skipped when the label does not mediate the network class,
which is the case for an unconfined task
and for a profile compiled without the newer network feature.
"Catalogue:
what works" and "Catalogue:
what fails" under "Verification" hold a run of each.

### The journal's shape

NetworkManager warns only when the error text differs from the last one it kept,
and logs a repeat at debug level
([`src/core/ndisc/nm-ndisc.c`, lines 914 to 926][nm-maybe-warn]):

```c
// src/core/ndisc/nm-ndisc.c, lines 914 to 926
#define _MAYBE_WARN(...)                                                   \
    G_STMT_START                                                           \
    {                                                                      \
        gboolean _different_message;                                       \
                                                                           \
        _different_message = !nm_streq0(priv->last_error, error->message); \
        _NMLOG(_different_message ? LOGL_WARN : LOGL_DEBUG, __VA_ARGS__);  \
        if (_different_message) {                                          \
            nm_clear_g_free(&priv->last_error);                            \
            priv->last_error = g_strdup(error->message);                   \
        }                                                                  \
    }                                                                      \
    G_STMT_END
```

An arriving advertisement clears the kept text and schedules the next solicitation between two bounds,
both counted from the last solicitation that succeeded
([`src/core/ndisc/nm-ndisc.c`, lines 1829 to 1862][nm-ra-received]):

```c
// src/core/ndisc/nm-ndisc.c, lines 1848 to 1851
     */
    pre_expiry_msec = NM_CLAMP(calc_pre_expiry_rs_msec(ndisc),
                               priv->last_rs_msec + RFC7559_IRT * 1000,
                               priv->last_rs_msec + RFC7559_MRT * 1000);
```

`last_rs_msec` is written only after a solicitation was sent
([lines 947 to 972 of the same file][nm-solicit-timer]),
which does not happen while every solicitation is refused,
so it keeps its initial zero and both bounds are counted from the start of NetworkManager's clock.
`RFC7559_MRT` is 3600 seconds.
For NetworkManager's first hour the next attempt is therefore set at the one-hour mark,
and after it the upper bound lies in the past,
so every advertisement is followed at once by an attempt,
whose failure is a warning again because the advertisement cleared the kept text.
NetworkManager started at 05:19:17 on 2026-11-29,
and the second warning of that boot is at 06:19:16.

### Since when

`security/apparmor/af_inet.c` is the kernel's own file and no patch of the distribution.
It is absent at the tags `v6.17`,
`v6.18`,
`v6.19`,
`v7.0`,
`v7.1` and `v7.2` of `torvalds/linux`,
and present at `v7.3`,
where it arrived with
[`89ac6aa752ec`, "apparmor: push inet mediation into profile callbacks, and improve auditing"][k-commit-inet]
of 2026-08-11.
The file at the distribution's tag is byte for byte the file on `torvalds/linux` `master` on 2026-11-29,
and `map_addr` has no `AF_UNSPEC` case there,
nor on the `apparmor-next` branch of AppArmor's own kernel tree read the same day.
Kernels before 7.3 that carry the mediation out of tree behave the same:
the reporter of [AppArmor issue 645][aa-645] measured it on Ubuntu's 6.8.

When this machine first met it was not established.
Its journal keeps two boots,
and both show the failure.

### A reading that was wrong

The task this record began from read the lines as a failure that recurs every five to nine minutes,
and asked whether the VPN client's firewall rules,
OpenSnitch,
or an address family disabled on an interface answer the error.
None is on the path:

- the lines follow the router's advertisements ("The journal's shape");
- the error is returned by `aa_inet_msg_perm`,
  and in nine refused calls of NetworkManager the raw IPv6 send was reached in none
  ("What the kernel probes saw");
- the failure reproduces in a new network namespace that holds one `veth` pair,
  no firewall rule and no VPN;
- `disable_ipv6` is 0 on every interface of the host.

## Verification

### Versions under test

- `networkmanager 1.58.1-3`;
  source read at the tag `1.58.1`,
  commit `7406dfbcc35beed79bf2734e3e7376ead320bd99`.
- `libndp 1.9-1.1`;
  source read at the tag `v1.9`,
  commit `2730638bf88984b09531813974f9bd14e1a50165`,
  which is also the head of the default branch on 2026-11-29.
- `linux-cachyos 7.3.6-3`;
  source read at `CachyOS/linux`,
  tag `cachyos-7.3.6-3`,
  commit `79ed98e5e0696bedb8509178ea844aaf9888e27a`.
- AppArmor parser 4.1.8.
  NetworkManager runs under the profile `NetworkManager` in enforce mode.
  The profile's file opens with `abi <abi/4.0>,`,
  allows `network inet6 raw,` and `capability net_raw,`,
  and belongs to no package:
  it comes from the local rollout of
  [the AppArmor enforcement record](cachyos-apparmor-enforcement-workload-tuning.md).
- NetworkManager's unit sets no `RestrictAddressFamilies`,
  no `SystemCallFilter` and no `IPAddressDeny`.

### Harness

The probe sends one router solicitation twice on a raw ICMPv6 socket,
first with the family zero as libndp sends it,
then with the family set:

```python
# send-one-router-solicitation-with-a-chosen-sockaddr-family.py
"""Send one ICMPv6 router solicitation to the all-routers group on one interface, twice:
once with the destination sockaddr's family left 0 (what libndp 1.9's mysendto6 passes),
once with it set to AF_INET6. Prints what sendto(2) answered for each. Needs CAP_NET_RAW.
"""
import ctypes, errno, os, socket, struct, sys

# the link-local all-routers multicast group of RFC 4291, section 2.7.1, as its sixteen bytes
ALL_ROUTERS = bytes([0xFF, 0x02] + [0] * 13 + [0x02])

def main() -> None:
    interface = sys.argv[1]
    index = socket.if_nametoindex(interface)
    sock = socket.socket(socket.AF_INET6, socket.SOCK_RAW, socket.IPPROTO_ICMPV6)
    sock.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_MULTICAST_HOPS, 255)
    # type 133 (router solicitation), code 0, checksum (the kernel fills it for ICMPv6), reserved
    packet = struct.pack("!BBHI", 133, 0, 0, 0)
    libc = ctypes.CDLL(None, use_errno=True)
    label = open("/proc/self/attr/current").read().strip()
    for name, family in (("family 0 (as libndp sends)", 0), ("family AF_INET6", socket.AF_INET6)):
        # struct sockaddr_in6: family, port, flow information, address, scope id
        address = struct.pack("=HHI16sI", family, 0, 0, ALL_ROUTERS, index)
        ctypes.set_errno(0)
        sent = libc.sendto(sock.fileno(), packet, len(packet), 0, address, len(address))
        code = ctypes.get_errno()
        answer = f"sent {sent} bytes" if sent >= 0 else f"refused: {errno.errorcode.get(code, code)} ({code}) {os.strerror(code)}"
        print(f"[{label}] {interface}: sendto with {name}: {answer}")

main()
```

It ran as root in a network namespace of its own,
so nothing of it reached the host's network:

```sh
# as root, in one shell started with: unshare --net -- bash
ip link add v0 type veth peer name v1 && ip link set lo up && ip link set v0 up && ip link set v1 up
sleep 3
python3 -I send-one-router-solicitation-with-a-chosen-sockaddr-family.py v0
aa-exec --profile=avahi-browse -- python3 -I send-one-router-solicitation-with-a-chosen-sockaddr-family.py v0
aa-exec --profile=lxc-container-default -- python3 -I send-one-router-solicitation-with-a-chosen-sockaddr-family.py v0
ndptool --msg-type=rs --ifname=v0 send
aa-exec --profile=avahi-browse -- ndptool --msg-type=rs --ifname=v0 send
```

`avahi-browse` is a profile of this machine that is loaded in complain mode and compiled for `abi/4.0`.
`lxc-container-default` is loaded in enforce mode from a file with no `abi` line.
Neither was changed;
`aa-exec` only starts one command under a profile that is already loaded.

Its output at 2026-11-29T19:17:06-05:00:

```text
--- no profile
[unconfined] v0: sendto with family 0 (as libndp sends): sent 8 bytes
[unconfined] v0: sendto with family AF_INET6: sent 8 bytes
--- a complain-mode profile compiled for abi 4.0 (avahi-browse)
[avahi-browse (complain)] v0: sendto with family 0 (as libndp sends): refused: EAFNOSUPPORT (97) Address family not supported by protocol
[avahi-browse (complain)] v0: sendto with family AF_INET6: sent 8 bytes
--- an enforce-mode profile whose file has no abi line (lxc-container-default)
[lxc-container-default (enforce)] v0: sendto with family 0 (as libndp sends): sent 8 bytes
[lxc-container-default (enforce)] v0: sendto with family AF_INET6: sent 8 bytes
--- libndp as installed (ndptool), no profile, then under the complain-mode profile
exit 0
Failed to send message
Command failed "Address family not supported by protocol"
exit 1
```

### Catalogue: what works

- A send with the family zero from an unconfined task.
- A send with the family set to `AF_INET6`,
  under every profile tried.
- A send with the family zero under a profile whose file has no `abi` line.
- `ndptool` with no profile.
- libndp 1.9 built with `sin6.sin6_family = AF_INET6;` added,
  under the complain-mode profile
  ("libndp with the family set").

### Catalogue: what fails

Each with `EAFNOSUPPORT`,
error 97:

- NetworkManager's own solicitation,
  on the host,
  under its enforce-mode profile.
- A send with the family zero under a profile compiled for `abi/4.0`,
  in complain mode.
- `ndptool` as installed,
  under that profile.
- libndp 1.9 built from its release source unchanged,
  under that profile.

### What the kernel probes saw

Four return probes were defined through `/sys/kernel/tracing/kprobe_events`,
on `aa_inet_msg_perm`,
`security_socket_sendmsg`,
`rawv6_sendmsg` and `__sys_sendto`,
and enabled in a tracing instance of their own,
filtered to NetworkManager's process
and for one run to the shell that ran the probe.

- NetworkManager,
  in the six minutes the probes stood:
  nine returns of -97 from `aa_inet_msg_perm` to `apparmor_socket_sendmsg`,
  and no return from `rawv6_sendmsg` at all.
  One of them:

  ```text
  NetworkManager-2422    [001] ..... 49140.638004: aa_inet_msg_perm_ret: (apparmor_socket_sendmsg+0x47/0x120 <- aa_inet_msg_perm) ret=-97
  ```

- The probe's arms,
  as the positive control:
  every send that succeeded shows `rawv6_sendmsg` returning 8,
  and each refused send shows `aa_inet_msg_perm` returning -97 with no `rawv6_sendmsg` line beside it.

`perf probe` could not define the probes on this machine
(`Relocated base symbol is not found! Check /proc/sys/kernel/kptr_restrict`),
and `perf trace` of NetworkManager's `sendto` calls wrote no line;
the tracing file system and `strace` gave the answers.

### One solicitation on the real link

A second probe of the same shape,
with the family set,
sent one solicitation on the Wi-Fi interface from an unconfined root shell
and waited for a message of type 134.
The router answered in 7 ms at 2026-11-29T19:02:48-05:00 and in 5 ms on a second run.
NetworkManager took each answer,
and at once tried a solicitation of its own,
which failed and was logged at 19:02:48,
with two retries four and eight seconds later in the probes.

So the network answers a solicitation in milliseconds,
and the wait of minutes is the solicitation that is not sent.

## Verified workarounds

None is applied.
Each was taken as far as a run in a throwaway namespace or a read of the host allows,
and each says where that stopped.

Ranking,
best first:

1.  libndp with the family set;
2.  the profile compiled without the newer network class;
3.  a solicitation sent beside NetworkManager;
4.  NetworkManager outside its profile;
5.  leaving it.

The first ranks over the second
because it mends the call that is wrong and leaves the profile whole,
where the second gives up part of the profile's mediation to keep the wrong call working.
The second ranks over the third
because it restores every solicitation NetworkManager makes,
at the start and before a lifetime runs out,
where the third covers only the moments it is hooked to.
The third ranks over the fourth
because it keeps NetworkManager confined.
The fourth ranks over leaving it
because it ends the wait.

### libndp with the family set, built and run in a namespace, not installed

The change is the one both open pull requests of libndp carry:

```diff
--- a/libndp/libndp.c
+++ b/libndp/libndp.c
@@ -206,6 +206,7 @@ static int mysendto6(int sockfd, void *buf, size_t buflen, int flags,
 	ssize_t ret;
 
 	memset(&sin6, 0, sizeof(sin6));
+	sin6.sin6_family = AF_INET6;
 	memcpy(&sin6.sin6_addr, addr, sizeof(sin6.sin6_addr));
 	sin6.sin6_scope_id = ifindex;
 resend:
```

Release 1.9 was built twice under the scratch folder,
unchanged and with that line
(`./autogen.sh`,
`./configure --disable-shared --enable-static`,
`make`),
and each build's `ndptool` sent a solicitation in the namespace under the complain-mode profile,
with `strace --trace=sendto` in front:

```text
--- unchanged
sendto(3, "\205\0\0\0\0\0\0\0", 8, 0, {sa_family=AF_UNSPEC, sa_data="\0\0\0\0\0\0\377\2\0\0\0\0\0\0\0\0\0\0\0\0\0\2\3\0\0\0"}, 28) = -1 EAFNOSUPPORT (Address family not supported by protocol)
Command failed "Address family not supported by protocol"
exit 1
--- with the line
sendto(3, "\205\0\0\0\0\0\0\0", 8, 0, {sa_family=AF_INET6, sin6_port=htons(0), sin6_flowinfo=htonl(0), inet_pton(AF_INET6, "<the all-routers group>", &sin6_addr), sin6_scope_id=if_nametoindex("v0")}, 28) = 8
exit 0
```

The address in the second line is replaced by its name here.
The changed build also sends with no profile.

How it would reach the machine,
not done:
the distribution's `libndp` package rebuilt with the line and installed over `libndp 1.9-1.1`,
then NetworkManager restarted,
since it is the one process that has the library mapped and the one package that needs it.

Trade-offs:

- It stores a locally built system library.
  The next `libndp` the distribution ships replaces it,
  with or without the line,
  and nothing on the machine says which.
- Restarting NetworkManager drops the connection and makes it again,
  so the VPN client reconnects and builds its rules anew.
  Waiting for the next boot avoids that and leaves the wait in place until then.
- What was run is `ndptool` in a namespace.
  NetworkManager with the changed library was not run.

### The profile compiled without the newer network class, shown on another profile only

A profile whose file has no `abi` line is compiled for the parser's default feature set,
and the probe's send with the family zero went through under one in enforce mode
("Harness").
The feature files under `/etc/apparmor.d/abi/` agree with that:
`3.0` and `4.0` name `network_v8`,
and the two `kernel-5.4` files do not.
[AppArmor issue 645][aa-645] reports the same of a profile with and without its `abi` line.

Trade-offs:

- NetworkManager's profile was not recompiled or reloaded;
  the run is of another profile.
  Which `abi` file equals the parser's default was not read.
- The profile would lose,
  for NetworkManager,
  whatever else `abi/4.0` mediates and the older feature set does not.
  The main profile's network rules name families and socket types and no address,
  so they ask for nothing the newer class adds.
- The profile's file belongs to the rollout,
  whose next run writes `abi <abi/4.0>,` back.
- A profile is reloaded for it,
  and the running NetworkManager keeps the profile it has until it is replaced.

### A solicitation sent beside NetworkManager, measured by hand only

An unconfined program that sends one well-formed solicitation when the link comes up gets the router's answer in milliseconds,
and NetworkManager acts on the answer
("One solicitation on the real link").

Trade-offs:

- It stores a program and whatever starts it,
  a unit or a dispatcher script,
  under `/etc` or in a package of this repository.
  Neither was written.
- NetworkManager's own solicitations keep failing,
  so the solicitation it sends before a lifetime runs out is still lost,
  and the machine keeps relying on the router's unasked advertisements for that.
- It was measured on a link that was already up.
  The moment a link comes up was not measured,
  because that needs a reconnect.

### NetworkManager outside its profile, shown by the unconfined arm

An unconfined task's send goes through with the family zero
("Catalogue:
what works").

Trade-offs:

- NetworkManager loses its confinement whole.
  `AGENTS.md` has an AppArmor denial answered by widening a profile and never by moving the work,
  and no widening reaches this refusal
  ("What does not work").
- Not run on NetworkManager.

### Leaving it

IPv6 keeps arriving with the router's next unasked advertisement,
after as long as that takes:
eighty-four seconds on one boot,
and nine minutes and twenty-seven seconds on the next.
The repair unit for the VPN client's rules mends what was built in that window,
and nothing else that starts in it is mended.

## What does not work

- A rule in the profile's `local/` file.
  The profile already allows `network inet6 raw,`,
  and the refusal is returned before any rule is read:
  a profile in complain mode,
  which denies nothing,
  refuses the same send.
- A capability.
  The unit's bounding set and the profile both hold `net_raw`,
  and the socket exists and receives.
- A change to the VPN client's rules,
  to OpenSnitch,
  or to the firewall.
  None is on the path
  ("A reading that was wrong").
- The kernel's own solicitation settings.
  `accept_ra` is 0 on the interface while NetworkManager manages it,
  and the kernel sends a solicitation of its own only where it accepts advertisements
  ([`net/ipv6/addrconf.c`, lines 4385 to 4390][k-addrconf]:
  `ipv6_accept_ra(ifp->idev) &&`),
  so `router_solicitations` and its neighbours decide nothing here.
- Looking for the denial.
  The audit log holds no AppArmor line that names NetworkManager for the boot,
  and none that names the complain-mode profile for the minutes of the runs.
  The source agrees:
  the error returns from the mapping,
  before the profile callbacks in which a decision is audited.
  The audit system's own counter read 103 lost records,
  so the log's silence alone would prove less.

## Upstream filing decision

Nothing was filed,
commented or posted.
Both defects are already reported upstream,
so no new issue is drafted.

### Out-of-scope list and duplicate search

`.out-of-scope/` holds eleven entries;
none covers NetworkManager,
libndp or AppArmor.

Searched on 2026-11-29 between 19:05 and 19:11 (-05:00):

- `jpirko/libndp`,
  `gh search issues` and `gh search prs`,
  open and closed,
  for `sin6_family`,
  `EAFNOSUPPORT`,
  `apparmor`,
  `Address family not supported` and `sendto`:
  [issue 31][ndp-31],
  "`mysendto6()` constructs a `sockaddr_in6` but leaves `sin6_family` unset/`AF_UNSPEC`",
  opened 2026-05-31,
  open,
  no comment;
  [pull request 32][ndp-32] of 2026-09-10 and [pull request 33][ndp-33] of 2026-10-05,
  both open,
  both the one line,
  neither with a comment or a review.
  Read in full.
- `apparmor/apparmor` on GitLab,
  by its issue search,
  for `EAFNOSUPPORT`,
  `AF_UNSPEC`,
  `Address family not supported` and `sendmsg`:
  [issue 645][aa-645],
  "sendto without family results in EAFNOSUPPORT (Address family not supported by protocol)",
  opened 2026-06-16,
  open,
  status "To do",
  four notes,
  no linked merge request.
  Read in full.
  Its reproduction is an IPv4 datagram socket on Ubuntu's 6.8 kernel.
  The maintainer's replies there:
  ["AF_UNSPEC should work, as long as the socket has a family specified, which this does."][aa-645-should]
  and
  ["definitely a bug in apparmor's handling of AF_UNSPEC, it is not handling it correctly in the case of disconnected sockets."][aa-645-bug]
- `NetworkManager/NetworkManager` on freedesktop's GitLab,
  for `failure sending router solicitation`,
  `Address family not supported`,
  `apparmor` and `sin6_family`:
  twelve and three hits for the middle two,
  none about this,
  by every one of their titles.
- `roddhjav/apparmor.d`,
  for `router solicitation`,
  `EAFNOSUPPORT`,
  `libndp`,
  `Address family not supported` and `NetworkManager ipv6`:
  one closed hit for `libndp`,
  about another matter.
- Arch's packaging trackers of `libndp` and `networkmanager`,
  and three repositories of the distribution,
  for the same words:
  nothing.

### Work in progress

- libndp:
  the default branch's newest commit is the 1.9 release of 2024-06-28,
  and the repository was last pushed that day.
  Its eight most recently closed pull requests were all closed unmerged.
  [`SubmittingPatches`][ndp-submitting] asks for patches by mail:
  it opens "Send changes to libndp as patches to" the project's list,
  with a copy to the maintainer.
  Whether the line was mailed there was not searched.
- AppArmor:
  the kernel file's history on `torvalds/linux` holds four commits.
  The two newest,
  both of 2026-10-29,
  are about `AF_UNSPEC`:
  [`049760746597`, "apparmor: mediate AF_UNSPEC socket disconnects"][k-commit-disconnect],
  and
  [`4890a8b1a9df`, "apparmor: check address length before reading AF_UNSPEC bind address"][k-commit-bind].
  They change `connect` and `bind`.
  Neither changes the mapping of a message's destination.
  So the maintainer is working in this file now,
  and the send path is not in what has landed.

### The six constraints

For libndp:

1.  Its fault:
    yes.
    It passes a socket address with no family,
    against `ipv6(7)`.
2.  It can fix it:
    yes,
    one line.
3.  It supports the use:
    yes;
    sending a solicitation is what `ndp_msg_send` is for.
4.  It would welcome the contribution:
    not by the route the open pull requests took.
    The project's stated intake is mail,
    and no pull request on GitHub was merged among the eight read.
    No policy on AI-assisted work was found
    (`README`,
    `SubmittingPatches`,
    `COPYING`;
    there is no `CONTRIBUTING` and no `.github`).
5.  It will likely fix it:
    no signal either way.
    No maintainer has answered the issue or either pull request.
6.  A prototype exists and passes:
    yes,
    the pull requests' line,
    built and run here against the unchanged build.

For AppArmor:

1.  Its fault:
    yes,
    in the maintainer's own words.
2.  It can fix it:
    yes;
    `bind` and `connect` already received their `AF_UNSPEC` cases.
3.  It supports the use:
    yes,
    "AF_UNSPEC should work".
4.  It would welcome the contribution:
    the issue is open and answered,
    and a patch with an `Assisted-by: LLM` trailer was taken into this file on 2026-10-29
    ([`4890a8b1a9df`][k-commit-bind]).
    No contribution file was found at the path fetched
    (`CONTRIBUTING.md` on `master` answered 404).
5.  It will likely fix it:
    yes by its status and by the maintainer's two recent commits beside it.
6.  A prototype exists and passes:
    no.
    A change to the kernel is proved by building and booting it,
    and this record's limits were a read-only host and a throwaway namespace.
    None was written.

### Risk to the poster

A comment carries the poster's account in front of maintainers and strangers.
An agent-written comment that a maintainer judges low-effort is what trust and block lists exist for,
and such a judgement can follow a person to other projects.
A reproduction,
a source trace and a tested line lower that risk and do not remove it.
No trust or block-list system was found in `jpirko/libndp` at commit `2730638bf889`
(no workflow folder,
no list file),
and no such marker was seen on AppArmor's issue 645;
neither search is a guarantee,
and the live repositories are read again on the day of posting.
Posting is the poster's decision.

### Readiness check

Run on 2026-11-29.

1.  Release lines:
    libndp has one,
    1.9,
    which is also its default branch;
    tested.
    The kernel was tested at 7.3.6 only;
    `v7.3`,
    `master` and `apparmor-next` were read and not run.
2.  Prior art:
    read,
    under "Out-of-scope list and duplicate search" and "Work in progress".
3.  Intake:
    libndp asks for mail,
    and a comment on GitHub is outside it.
    AppArmor's issue takes notes.
4.  Automation on a new comment:
    not read.
5.  The searches of the day:
    run,
    with their queries in this section.
    The cited code is on libndp's default branch and on the kernel's.
6.  The reproduction as written:
    run,
    under "Harness",
    with its output.
7.  A reproduction others can run on a clean machine:
    not made.
    A hosted runner does not boot Linux 7.3 with a profile loaded,
    and the reporter of issue 645 already holds a reproduction for the kernels a runner has.
8.  Verdict:
    no recommendation to post is made.
    For AppArmor the sixth constraint is unmet,
    by the blocker named there.
    For libndp what advances the fix is mail to its list,
    which carries a sign-off only its sender can give.

### Draft comment for AppArmor issue 645

Do not post as-is.
What it adds to the thread:
the kernels the thread does not name,
the line,
a second kind of socket and a widely installed victim,
and that complain mode is refused.

~~~md
This also bites mainline now, and on raw IPv6 sockets, which makes NetworkManager's IPv6 autoconfiguration wait for an unsolicited router advertisement on any system that confines it.

Where: `map_addr()` in `security/apparmor/af_inet.c` has cases for `AF_INET` and `AF_INET6` and returns `-EAFNOSUPPORT` for anything else, `AF_UNSPEC` included ([lines 116 to 135 at the tag I run](https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/af_inet.c#L93-L143)). `aa_inet_msg_perm()` calls it on `msg->msg_name` ([lines 471 to 484](https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/af_inet.c#L471-L484)). `bind_map_addr()` and `aa_inet_connect_perm()` in the same file do handle `AF_UNSPEC`; the message path does not.

Kernels: Linux 7.3.6 (tested). The same `map_addr()` is in `v7.3`, in `torvalds/linux` `master` and in `apparmor-next` as of 2026-11-29 (read, not run). The file is not in `v7.2`.

A second reproducer: libndp leaves `sin6_family` zero in `mysendto6()` ([source](https://github.com/jpirko/libndp/blob/2730638bf88984b09531813974f9bd14e1a50165/libndp/libndp.c#L202-L222), [their issue](https://github.com/jpirko/libndp/issues/31)). The raw IPv6 protocol accepts that ([`rawv6_sendmsg`](https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/net/ipv6/raw.c#L787-L792)). Under a profile with `abi <abi/4.0>`:

```
$ aa-exec --profile=<a loaded profile> -- ndptool --msg-type=rs --ifname=v0 send
Failed to send message
Command failed "Address family not supported by protocol"
```

NetworkManager sends its router solicitations through libndp, so under a profile it logs `solicit: failure sending router solicitation: Address family not supported by protocol (97)` and never solicits.

Complain mode is refused as well. The profile I used for that run is loaded in complain mode. The mapping runs before the profiles are walked ([`label_sk_has_perm2`](https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/af_inet.c#L333-L350)), so nothing is audited and nothing is allowed.

A kretprobe on `aa_inet_msg_perm` shows it returning -97 to `apparmor_socket_sendmsg`, with `rawv6_sendmsg` not reached.

I have not written or tested a kernel change. This comment was prepared with AI assistance; these runs are from one machine.
~~~

Fields only the poster can answer:
whether the runs were repeated by a person,
which the last sentence would then say.

### Draft comment for libndp pull request 33

Do not post as-is.
It adds a tested result on a mainline kernel and the kernel version,
which the thread does not have.
It does not reach the project's stated intake.

~~~md
Tested on Linux 7.3.6 with AppArmor: release 1.9 built unchanged fails under a confined profile, and the same source with this line sends.

```
# unchanged
sendto(3, "\205\0\0\0\0\0\0\0", 8, 0, {sa_family=AF_UNSPEC, ...}, 28) = -1 EAFNOSUPPORT (Address family not supported by protocol)
# with this change
sendto(3, "\205\0\0\0\0\0\0\0", 8, 0, {sa_family=AF_INET6, ...}, 28) = 8
```

Since Linux 7.3 the refusing code is in mainline ([`map_addr()` in `security/apparmor/af_inet.c`](https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/af_inet.c#L93-L143)), so NetworkManager under any AppArmor profile compiled for a recent policy ABI cannot solicit routers. AppArmor tracks its side as [issue 645](https://gitlab.com/apparmor/apparmor/-/issues/645).

`SubmittingPatches` asks for patches by mail to the list; I have not checked whether this one was sent there. This comment was prepared with AI assistance.
~~~

[nm-send-rs]: https://github.com/NetworkManager/NetworkManager/blob/7406dfbcc35beed79bf2734e3e7376ead320bd99/src/core/ndisc/nm-lndp-ndisc.c#L91-L122
[nm-maybe-warn]: https://github.com/NetworkManager/NetworkManager/blob/7406dfbcc35beed79bf2734e3e7376ead320bd99/src/core/ndisc/nm-ndisc.c#L914-L926
[nm-solicit-timer]: https://github.com/NetworkManager/NetworkManager/blob/7406dfbcc35beed79bf2734e3e7376ead320bd99/src/core/ndisc/nm-ndisc.c#L947-L972
[nm-ra-received]: https://github.com/NetworkManager/NetworkManager/blob/7406dfbcc35beed79bf2734e3e7376ead320bd99/src/core/ndisc/nm-ndisc.c#L1829-L1862
[libndp-send]: https://github.com/jpirko/libndp/blob/2730638bf88984b09531813974f9bd14e1a50165/libndp/libndp.c#L202-L222
[k-lsm]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/lsm.c#L1463-L1489
[k-msg-perm]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/af_inet.c#L471-L484
[k-map-addr]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/af_inet.c#L93-L143
[k-macro]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/af_inet.c#L333-L350
[k-raw]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/net/ipv6/raw.c#L787-L792
[k-addrconf]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/net/ipv6/addrconf.c#L4385-L4390
[k-commit-inet]: https://github.com/torvalds/linux/commit/89ac6aa752ec8b7b43d8d88a3e7719d1868d582a
[k-commit-disconnect]: https://github.com/torvalds/linux/commit/049760746597cfd054c181fe850531be3c1e7358
[k-commit-bind]: https://github.com/torvalds/linux/commit/4890a8b1a9df880dd188adb8b8e8fab107ad69d9
[aa-645]: https://gitlab.com/apparmor/apparmor/-/issues/645
[aa-645-should]: https://gitlab.com/apparmor/apparmor/-/issues/645#note_3460300889
[aa-645-bug]: https://gitlab.com/apparmor/apparmor/-/issues/645#note_3470789321
[ndp-31]: https://github.com/jpirko/libndp/issues/31
[ndp-32]: https://github.com/jpirko/libndp/pull/32
[ndp-33]: https://github.com/jpirko/libndp/pull/33
[ndp-submitting]: https://github.com/jpirko/libndp/blob/2730638bf88984b09531813974f9bd14e1a50165/SubmittingPatches
