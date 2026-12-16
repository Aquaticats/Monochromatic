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

    The same file gives `bind` a case for `AF_UNSPEC` (line 187) and gives `connect` one (line 430).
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

### Three sends under each network daemon's profile, 2026-11-29T19:46:44-05:00

Run by the coordinating session after the owner asked "Would switching to iwd be better?"
and "Should we eliminate NetworkManager?",
to see which sender the refusal reaches.
It is an imitation:
a script makes the send each program's source makes,
and none of the three daemons was run by it.

The three shapes:

- `inet6-family-zero`:
  an ICMPv6 raw socket and a destination whose family is zero,
  which is what libndp 1.9 does ([`libndp/libndp.c`, lines 202 to 222][libndp-send]).
- `inet6-family-set`:
  the same socket with the family set to `AF_INET6`,
  which is what libndp does with the one-line change,
  and what systemd 262.2 does for systemd-networkd
  ([`src/libsystemd-network/icmp6-util.c`, lines 90 to 104][sd-icmp6-send],
  reached for the solicitation from [`sd-ndisc.c`, lines 398 to 414][sd-ndisc-rs]).
- `packet-link-layer`:
  a packet socket and a link-layer destination,
  which is what ell 0.83 does,
  the library iwd configures a network with
  ([`ell/icmp6.c`, line 124][ell-rs-socket] opens the socket,
  and [line 219][ell-rs-send] builds the destination).

systemd's send:

```c
// systemd v262.2, src/libsystemd-network/icmp6-util.c, lines 90 to 104
int icmp6_send(int fd, const struct in6_addr *dst, const struct iovec *iov, size_t n_iov) {
        struct sockaddr_in6 sa = {
                .sin6_family = AF_INET6,
                .sin6_addr = *ASSERT_PTR(dst),
        };
        struct msghdr msg = {
                .msg_name = &sa,
                .msg_namelen = sizeof(struct sockaddr_in6),
                .msg_iov = (struct iovec*) iov,
                .msg_iovlen = n_iov,
        };

        assert(fd >= 0);

        if (sendmsg(fd, &msg, 0) < 0)
```

ell's socket and destination:

```c
// ell 0.83, ell/icmp6.c, line 124 and lines 219 to 229
    s = socket(AF_PACKET, SOCK_DGRAM | SOCK_CLOEXEC, htons(ETH_P_IPV6));

    struct sockaddr_ll dst = {
        .sll_family = AF_PACKET,
        .sll_protocol = htons(ETH_P_IPV6),
        .sll_ifindex = ifindex,
        .sll_addr = LLADDR_LINKLOCAL_ALLROUTERS_INIT,
        .sll_halen = 6,
    };
    struct msghdr msg = {
        .msg_name = &dst,
        .msg_namelen = sizeof(dst),
        .msg_iov = iov,
```

The script,
fed on standard input because the enforced profiles refuse to open a file under the home folder:

```python
# send-one-router-solicitation-three-ways.py
# One router solicitation on a throwaway link, sent the way libndp 1.9 sends it (an IPv6 raw socket and a
# destination whose family is zero), the same with the family set, and the way ell 0.83 sends it (a packet
# socket and a link-layer destination). Prints only the arm and the errno name.
import ctypes, errno, socket, struct, sys

arm, ifname = sys.argv[1], sys.argv[2]
ifindex = socket.if_nametoindex(ifname)
libc = ctypes.CDLL(None, use_errno=True)
ALL_ROUTERS = socket.inet_pton(socket.AF_INET6, "ff02::2")
solicitation = struct.pack("!BBHI", 133, 0, 0, 0)

def send(fd, payload, sockaddr):
    buf = ctypes.create_string_buffer(payload, len(payload))
    sa = ctypes.create_string_buffer(sockaddr, len(sockaddr))
    r = libc.sendto(fd, buf, len(payload), 0, sa, len(sockaddr))
    if r < 0:
        e = ctypes.get_errno()
        return "refused: " + errno.errorcode.get(e, str(e))
    return "sent %d bytes" % r

if arm in ("inet6-family-zero", "inet6-family-set"):
    s = socket.socket(socket.AF_INET6, socket.SOCK_RAW, socket.IPPROTO_ICMPV6)
    s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_MULTICAST_HOPS, 255)
    family = 0 if arm == "inet6-family-zero" else socket.AF_INET6
    # struct sockaddr_in6: family, port, flowinfo, address, scope id
    sockaddr = struct.pack("=HHI16sI", family, 0, 0, ALL_ROUTERS, ifindex)
    print(arm, "->", send(s.fileno(), solicitation, sockaddr))
elif arm == "packet-link-layer":
    ETH_P_IPV6 = 0x86DD
    s = socket.socket(socket.AF_PACKET, socket.SOCK_DGRAM, socket.htons(ETH_P_IPV6))
    header = struct.pack("!IHBB16s16s", 6 << 28, len(solicitation), socket.IPPROTO_ICMPV6, 255, bytes(16), ALL_ROUTERS)
    # struct sockaddr_ll: family, protocol, ifindex, hatype, pkttype, halen, addr[8]
    sockaddr = struct.pack("=HHiHBB8s", socket.AF_PACKET, socket.htons(ETH_P_IPV6), ifindex, 0, 0, 6, bytes.fromhex("333300000002") + bytes(2))
    print(arm, "->", send(s.fileno(), header + solicitation, sockaddr))
else:
    sys.exit("unknown arm")
```

The run,
on a pair of virtual links in a network namespace that ended with its shell:

```sh
# as root, in one shell started with: unshare --net -- bash
ip link add v0 type veth peer name v1 && ip link set v0 up && ip link set v1 up && sleep 3
python3 -I - inet6-family-zero v0 < send-one-router-solicitation-three-ways.py
aa-exec --profile=NetworkManager -- python3 -I - inet6-family-zero v0 < send-one-router-solicitation-three-ways.py
# and so on, for each of the three shapes under each profile
```

What it printed,
the profile first:

```text
unconfined         inet6-family-zero -> sent 8 bytes
unconfined         inet6-family-set -> sent 8 bytes
unconfined         packet-link-layer -> sent 48 bytes
NetworkManager     inet6-family-zero -> refused: EAFNOSUPPORT
NetworkManager     inet6-family-set -> sent 8 bytes
NetworkManager     packet-link-layer -> sent 48 bytes
systemd-networkd   inet6-family-zero -> refused: EAFNOSUPPORT
systemd-networkd   inet6-family-set -> sent 8 bytes
systemd-networkd   packet-link-layer -> sent 48 bytes
iwd                inet6-family-zero -> refused: EAFNOSUPPORT
iwd                inet6-family-set -> sent 8 bytes
iwd                packet-link-layer -> sent 48 bytes
```

The profiles' modes at that moment:
NetworkManager and systemd-networkd in enforce mode,
iwd in complain mode.
The positive control is the first line of each profile's three:
the probe shows a refusal where one is expected,
so its "sent" lines are not a probe that cannot fail.

Limits:

- It is the send's shape and no daemon.
  iwd needs a radio,
  and neither iwd nor systemd-networkd was started.
- A send that returns its byte count left the socket;
  nothing on the virtual link answered it.
- A profile named `wpa_supplicant` was asked for and does not exist under that name,
  so that arm did not run.

### Catalogue: what works

- A send with the family zero from an unconfined task.
- A send with the family set to `AF_INET6`,
  under every profile tried.
- A send with the family zero under a profile whose file has no `abi` line.
- `ndptool` with no profile.
- libndp 1.9 built with `sin6.sin6_family = AF_INET6;` added,
  under the complain-mode profile
  ("libndp with the family set").
- A send over a packet socket with a link-layer destination,
  which is ell's and so iwd's way,
  under NetworkManager's,
  systemd-networkd's and iwd's profiles
  ("Three sends under each network daemon's profile").
- A send with the family set,
  under NetworkManager's own profile and under systemd-networkd's,
  both in enforce mode,
  in the same run.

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
- A send with the family zero under NetworkManager's own profile and under systemd-networkd's,
  both in enforce mode,
  and under iwd's in complain mode,
  from the script of "Three sends under each network daemon's profile".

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
best first,
as the coordinating session set it on 2026-11-29 after reading iwd's and systemd's senders:

1.  libndp with the family set;
2.  the profile compiled without the newer network class;
3.  systemd-networkd configuring the addresses in NetworkManager's place;
4.  iwd configuring the addresses behind NetworkManager;
5.  iwd alone;
6.  a solicitation sent beside NetworkManager;
7.  NetworkManager outside its profile;
8.  leaving it.

libndp with the family set ranks over the profile change
because it mends the call that is wrong and leaves the profile whole,
where the profile change gives up part of the profile's mediation to keep the wrong call working.
The profile change ranks over systemd-networkd
because both restore every solicitation,
and the profile change keeps the desktop's only network control,
which systemd-networkd gives up on this machine.
systemd-networkd ranks over iwd behind NetworkManager
because its released sender sets the family,
its profile is enforced,
and it can keep an address that does not carry the hardware address,
where ell forms the address from the hardware address and iwd's profile is in complain mode;
iwd behind NetworkManager keeps the desktop's network control,
so this pair turns on a preference no measurement here settles.
iwd behind NetworkManager ranks over iwd alone
because it keeps that control and the unit four services wait on for the network.
iwd alone ranks over a solicitation sent beside NetworkManager
because it restores every solicitation the configuring program makes,
at the start and before a lifetime runs out,
where the helper covers only the moments it is hooked to.
The helper ranks over NetworkManager outside its profile
because it keeps NetworkManager confined.
NetworkManager outside its profile ranks over leaving it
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

### The distribution's package with the line, built and ready to install

Prepared 2026-11-29T21:18:53-05:00,
the second the build ended.
Not installed and not approved:
the owner declares completion.

What was done:
the distribution's own recipe was taken from its packaging repository,
given the one line of the change in section `The distribution's package with the line, built and ready to install` as a patch,
built in a container from the distribution's own image as an unprivileged user with `makepkg`,
proved to set the destination's family against the unchanged 1.9-1.1 as its control,
and compared with that package field by field.
What is open:
it is not installed,
NetworkManager has not run with it,
and no AppArmor profile was touched.
The install is the coordinating session's,
and the commands for it and for the rollback are handed over beside the package.

#### The recipe, and what the distribution's build adds to it

The recipe is Arch Linux's,
in `archlinux/packaging/packages/libndp`,
at [commit `1626a3c7e6ab`, "Reduce differences to lib32-libndp"][pkg-commit],
of 2024-07-03T09:48:10+02:00.
That commit was the tip of the repository seven minutes before the package `cachyos-extra-znver4` ships was built
(`1.9-1.1`,
build date 1719993310,
2024-07-03T07:55:10Z),
and its `PKGBUILD` is still the file at the tip on 2026-11-29.
The commit before it,
[`59dcea27`, "1.9-1"][pkg-1-9-1],
differs only in `cd $pkgname` becoming `cd libndp` and in the layout of `depends=(glibc)`,
which the built files cannot show,
so either names the same package.
The recipe is one file at that commit,
and [GitLab serves its `PKGBUILD` as plain text at that commit][pkg-file],
which is the block in section `The recipe, and what the distribution's build adds to it`.
An automated browser meets that site's Anubis challenge instead,
so the block was checked against the file GitLab answered and against the
commit's own object in a clone of the repository:

```sh
# Maintainer: Jan Alexander Steffens (heftig) <heftig@archlinux.org>

pkgname=libndp
pkgver=1.9
pkgrel=1
pkgdesc="Library for Neighbor Discovery Protocol"
url="http://libndp.org/"
arch=(x86_64)
license=(LGPL-2.1-or-later)
depends=(
  glibc
)
makedepends=(git)
source=("git+https://github.com/jpirko/libndp#tag=v$pkgver")
b2sums=('150f2bc4d0e67c44a694f6c6d0fb7f6927f7af2a8467b39fd77a41c0f5abb9df28d99432e444cff7328d0c8cd514516216d777cc416cfed3bb4cfa62007d6173')

prepare() {
  cd libndp
  ./autogen.sh
}

build() {
  local configure_options=(
    --prefix=/usr
    --sysconfdir=/etc
    --localstatedir=/var
    --libexecdir=/usr/lib
    --disable-static
  )

  cd libndp
  ./configure "${configure_options[@]}"
  make
}

check() {
  cd libndp
  make check
}

package() {
  cd libndp
  make DESTDIR="$pkgdir" install
}

# vim:set sw=2 sts=-1 et:
```

`cachyos-extra-znver4` publishes no `libndp` directory of its own:
`CachyOS/CachyOS-PKGBUILDs` has none,
and `git log --all -- '*libndp*'` in that repository answers nothing.
So the package is a rebuild of Arch's recipe,
and what its build adds is on the package,
not in the recipe.

- The release number:
  `1.9-1.1` where Arch builds `1.9-1`.
  Arch's `extra` database,
  fetched on 2026-11-29,
  carries `libndp-1.9-1`,
  and `cachyos-extra-znver4`'s carries `libndp-1.9-1.1`.
  The suffix is CachyOS's habit for a rebuild of an Arch recipe,
  measured on three packages the same day:
  `libndp 1.9-1` against `libndp 1.9-1.1`,
  `openssl 4.1.0-1` against `openssl 4.1.0-1.1`,
  and `ncurses 6.6-2` against `ncurses 6.6-2.1`.
  A package CachyOS builds from its own recipe carries no suffix:
  `glibc 2.44+r78+gfcfb867c58ab-1` is the same version in both places.
- The architecture the package records:
  `x86_64_v4`,
  where the recipe says `arch=(x86_64)`.
  CachyOS's `makepkg` has a `PACKAGECARCH` knob for that field,
  commented as `#PACKAGECARCH="x86_64"` in `/etc/makepkg.conf`,
  which sets what the package records while the compile runs with the recipe's `CARCH`.
  What the distribution's build server passes to it is not published.
- The compile flags:
  these are the build host's `/etc/makepkg.conf` and neither package records them.
  What else built the distribution's is in its own `.BUILDINFO`,
  and it was not the CachyOS image:
  `buildtool = devtools`,
  `buildtoolver = 1:1.2.0-2-any`,
  `startdir = /startdir`,
  `options = debug`,
  and a set of Arch's generic packages,
  among them `gcc-14.1.1+r58+gfc9fb69ad62-1-x86_64` and `glibc-2.39+r52+gf8e4623421-1-x86_64`.
  The field says `x86_64_v4` and the compiler that filled it was Arch's own.

#### The change, as the patch the recipe applies

One line,
the same one both open pull requests carry ([#32][ndp-32],
[#33][ndp-33]),
and nothing else in the source:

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

It applies to the v1.9 tree
(`git apply --check` against `2730638bf88984b09531813974f9bd14e1a50165`),
and the build's `prepare()` prints `patching file libndp/libndp.c` once.
The recipe's whole difference from the distribution's is this,
a comment naming the source and a checksum line:

```diff
--- a/PKGBUILD
+++ b/PKGBUILD
@@ -1,8 +1,20 @@
 # Maintainer: Jan Alexander Steffens (heftig) <heftig@archlinux.org>
+#
+# The distribution's recipe, unchanged but for the release number and one
+# patch.  Source: archlinux/packaging/packages/libndp, commit
+# 1626a3c7e6ab724e403b313332ea6aa9eda76e38 (2024-07-03T09:48:10+02:00),
+# the tip of that repository when cachyos-extra-znver4 built 1.9-1.1
+# (its build date is 2024-07-03T07:55:10Z), and still the PKGBUILD at the
+# tip today.  pkgrel gains a level so pacman takes this package as newer
+# than 1.9-1.1 and still as older than any later release of the
+# distribution's.
+#
+# The patch sets the destination's address family in mysendto6, the one
+# line both open libndp pull requests carry (jpirko/libndp#32, #33).
 
 pkgname=libndp
 pkgver=1.9
-pkgrel=1
+pkgrel=1.2
 pkgdesc="Library for Neighbor Discovery Protocol"
 url="http://libndp.org/"
 arch=(x86_64)
@@ -11,11 +23,14 @@
   glibc
 )
 makedepends=(git)
-source=("git+https://github.com/jpirko/libndp#tag=v$pkgver")
-b2sums=('150f2bc4d0e67c44a694f6c6d0fb7f6927f7af2a8467b39fd77a41c0f5abb9df28d99432e444cff7328d0c8cd514516216d777cc416cfed3bb4cfa62007d6173')
+source=("git+https://github.com/jpirko/libndp#tag=v$pkgver"
+        "libndp-1.9-set-sin6-family.patch")
+b2sums=('150f2bc4d0e67c44a694f6c6d0fb7f6927f7af2a8467b39fd77a41c0f5abb9df28d99432e444cff7328d0c8cd514516216d777cc416cfed3bb4cfa62007d6173'
+        '6161e251defe38804ebb685d42974063b841948ad33272bab0c123707b896c16c6e1280974c657217dfde9f7aa6ada03c1c1ee5366b6f620c105aa574356263d')
 
 prepare() {
   cd libndp
+  patch --batch --forward --strip=1 --input="$srcdir/libndp-1.9-set-sin6-family.patch"
   ./autogen.sh
 }
 
```

#### The release number, and what the distribution's next release does to it

`1.9-1.2`.
The number has to be above `1.9-1.1` and below whatever the distribution ships next,
and pacman's grammar for it admits one point only:
the first number tried,
`1.1.1`,
was refused by `makepkg` with

```text
==> ERROR: pkgrel must be of the form 'integer[.integer]', not 1.1.1.
```

so `1.2` is the one step in section `The release number, and what the distribution's next release does to it` `1.1` that stays under `2`.

`vercmp`,
which is what pacman compares versions with,
on that number:

```text
vercmp 1.9-1.2 1.9-1.1  -> 1
vercmp 1.9-1.2 1.9-1.2  -> 0
vercmp 1.9-1.2 1.9-2    -> -1
vercmp 1.9-1.2 1.9-2.1  -> -1
vercmp 1.9-1.2 1.10-1   -> -1
vercmp 1.9-1.2 1.10-1.1 -> -1
```

`1.9-2` is the next `pkgrel` Arch could give the same source,
`1.9-2.1` the CachyOS rebuild of that,
and `1.10-1` the next upstream release with Arch's rebuild of it as `1.10-1.1`.
Any of them replaces this package on the next `pacman --sync --sysupgrade`,
with or without the line,
and nothing on the machine says which until the wait is seen again.

#### The build

- The image:
  `docker.io/cachyos/cachyos-v4:latest`,
  `sha256:bf95b0f6e8d7ca6f10008b6a3cd27b3613bbd3ca5e4984a47785270c85ff1a`,
  the entry `doc/decision/container-base-distro.md` gives for a host whose CPU
  reports `x86-64-v4 (supported, searched)`
  (`/lib64/ld-linux-x86-64.so.2 --help`).
- The run:
  `podman run --rm --cpus=3 --memory=3g --pids-limit=512 --blkio-weight=10`,
  inside a `systemd-run --user --scope` of this repository's agent slice,
  with the recipe mounted read-only.
  No host package was installed,
  removed or changed.
- As an unprivileged user:
  the tools were installed as the container's own root,
  and `makepkg` ran as the image's account `nobody`,
  with `HOME` and `TMPDIR` in a folder of its own inside the container.
- Two settings were written into the container's `/etc/makepkg.conf` and its flags were left as they are:
  `PACKAGECARCH="x86_64_v4"`,
  so both packages record the same architecture,
  and `PACKAGER="local build of the distribution recipe"`,
  the free-text line both packages carry.
  The flags stayed the image's own,
  `-march=native -O3` with `lto` in `OPTIONS`.
- Wall time:
  274 seconds from `podman run` to the container's exit.
  The package's own clock puts the build at 1796004868
  and its end at 2026-11-29T21:18:53-05:00.
- Both sources passed their `b2sums`,
  the patch applied once,
  `make check` ran,
  and `makepkg` ended with `==> Finished making: libndp 1.9-1.2 (Mon Nov 30 02:18:53 2026)`.
- The package:
  `libndp-1.9-1.2-x86_64_v4.pkg.tar.zst`,
  23705 bytes,
  sha256 `260efdcf66f56af3008f01492cd044dadfa104b175ff29126f88da0c47c7883b`.
  The package it replaces is `libndp-1.9-1.1-x86_64_v4.pkg.tar.zst`,
  20317 bytes,
  sha256 `f8a1eadc4638e5e001e65cac97f6265e22f2dc3110b66d904199150b51c6b887`,
  which is the sha256 `cachyos-extra-znver4`'s database gives for it.

Two failures came before the package,
both of this round's own:

- `useradd` does not work in that image.
  It answers `useradd: failure while writing changes to /etc/passwd`
  while a plain `O_EXCL` create under `/etc` by the same process succeeds,
  and `strace` shows its one failing call is
  `openat(AT_FDCWD, "/etc/passwd.cioMaV3x8", O_RDWR|O_CREAT|O_EXCL, 0600) = -1 EACCES (Permission denied)`,
  where the six letters after the point are `useradd`'s own random suffix.
  The image's own `nobody` account carried the build instead.
  Why that call is refused was not established:
  `/var/log/audit/audit.log` is not readable by this account,
  and `journalctl --dmesg` held no AppArmor line for the minutes around it.
- `makepkg --log` writes no per-function log while `LOGDEST` is unset,
  so the file the build script copied afterwards did not exist and that last line of the script failed;
  the build itself had finished.
  What is kept is the container's whole console output.

#### The proof, with its control first

One container with a network namespace of its own,
its uplink brought down before either arm,
and a `veth` pair created inside it whose link-local address the run waits for:
without that address the kernel answers `EADDRNOTAVAIL` and no arm shows anything.

The control is the distribution's package,
unpacked into a prefix of its own and run first:

```text
--- control: the distribution's libndp 1.9-1.1, unchanged
sendto(3, "\205\0\0\0\0\0\0\0", 8, 0, {sa_family=AF_UNSPEC, sa_data="\0\0\0\0\0\0\377\2\0\0\0\0\0\0\0\0\0\0\0\0\0\2\4\0\0\0"}, 28) = 8
+++ exited with 0 +++
exit 0
```

and then this round's package the same way:

```text
--- this round's libndp 1.9-1.2, with the family set
sendto(3, "\205\0\0\0\0\0\0\0", 8, 0, {sa_family=AF_INET6, sin6_port=htons(0), sin6_flowinfo=htonl(0), inet_pton(AF_INET6, "ff02::2", &sin6_addr), sin6_scope_id=if_nametoindex("v0")}, 28) = 8
+++ exited with 0 +++
exit 0
```

Each arm ran
`env LD_LIBRARY_PATH=<the arm's prefix>/usr/lib strace --trace=sendto --signal=none <the arm's prefix>/usr/bin/ndptool --msg-type=rs --ifname=v0 send`.

Both arms return the byte count,
so the only difference the probe shows is the destination it read,
and the control is what proves the probe can show an unset family at all.
AppArmor is not part of this proof and no profile was loaded:
the send is refused by the kernel only for a confined task,
and the task in this container is unconfined.
The refusals under the profiles above are a separate run.

#### Nothing else differs, and each difference found

Measured on the two package files in the same container:

- The file list is identical,
  line for line:
  `.BUILDINFO`,
  `.MTREE`,
  `.PKGINFO`,
  `usr/bin/ndptool`,
  `usr/include/ndp.h`,
  `usr/lib/libndp.so`,
  `usr/lib/libndp.so.0`,
  `usr/lib/libndp.so.0.3.0`,
  `usr/lib/pkgconfig/libndp.pc`,
  `usr/share/man/man8/ndptool.8.gz`,
  and the directories above them.
  `diff` between the two sorted lists prints nothing.
- The soname is `libndp.so.0` in both (`readelf --dynamic`).
- The dynamic,
  defined symbols are the same 78 names in both
  (`nm --dynamic --defined-only`,
  sorted,
  `diff` prints nothing).
- `depends` is `glibc` and `provides` is empty in both:
  each package's `.PKGINFO` carries `depend = glibc` and no `provides` line.

The differences,
each with where it shows:

- The version,
  `1.9-1.1` and `1.9-1.2`,
  as chosen above.
- The compiler:
  the built library's `.comment` says `GCC: (GNU) 16.2.1 20261122`,
  the distribution's says `GCC: (GNU) 14.1.1 20240522`,
  and their `.text` sections measure 0x1fda bytes and 0x1eea bytes.
  So the machine code differs by more than the one line's,
  for a reason neither package records:
  the flags each compiler was given.
  Neither library uses AVX-512 registers
  (`objdump --disassemble` counts no `zmm` in either).
- `.gnu_debuglink`:
  the distribution's library has that section and this build's does not,
  because its build ran with `options = debug` and this image's `/etc/makepkg.conf` has `!debug`.
  The distribution ships no debug package of it,
  so what that link pointed at is not in the repository either.
- `builddate`,
  `packager`,
  `size` (58664 and 62616 bytes),
  and `.BUILDINFO`'s `buildtool`,
  `buildtoolver`,
  `startdir`,
  `pkgbuild_sha256sum`,
  `options` and `installed` list:
  build metadata,
  and no part of it is read when the package is installed.
- The architecture is `x86_64_v4` in both,
  which is why `PACKAGECARCH` was set for this build.

The install itself was rehearsed in a throwaway container that carries the two
signature lines this machine's `/etc/pacman.conf` has,
`SigLevel` at `Required DatabaseOptional`,
`LocalFileSigLevel` at `Optional`.
`pacman --upgrade` of 1.9-1.1 and then of 1.9-1.2 shows the second as an upgrade,
`pacman --query libndp` answers `libndp 1.9-1.2`,
and `pacman --query --check libndp` answers `libndp: 15 total files, 0 missing files`.
So the package file needs no signature and no dependency change to install.

#### What was not done

- Not installed on this machine,
  and no host package was installed or removed for the build,
  the proof or the rehearsal.
- NetworkManager has not run with this library.
  The library reaches it when it next starts,
  which the owner's answer puts at the next boot.
- No AppArmor profile was loaded or recompiled,
  and no profile was part of the proof.
- No unit,
  connection or setting was changed.
- The distribution's build server's `makepkg.conf` was not read,
  because it is not published.
  The compile flags behind `1.9-1.1` are therefore stated as unrecorded and nothing is inferred from them.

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

### Another program configures the addresses: read from source and imitated, never run

Three forms.
In each,
the program that sends the solicitation is no longer libndp inside NetworkManager.
None was run:
each rests on the source cited here and on the imitation in "Three sends under each network daemon's profile".

What decides who sends.
NetworkManager builds its libndp sender for every device,
whatever supplies Wi-Fi
([`src/core/devices/nm-device.c`, lines 13105 to 13119][nm-ndisc-new]):

```c
// NetworkManager 1.58.1, src/core/devices/nm-device.c, line 13119
priv->ipac6_data.ndisc = nm_lndp_ndisc_new(&config);
```

Its iwd device skips that only when iwd says it configures the network itself
([`src/core/devices/wifi/nm-device-iwd.c`, lines 2499 to 2524][nm-iwd-stage3];
the flag is read from iwd at [`nm-iwd-manager.c`, lines 1756 to 1775][nm-iwd-netconfig]):

```c
// NetworkManager 1.58.1, src/core/devices/wifi/nm-device-iwd.c, lines 2506 to 2513
    if (!nm_iwd_manager_get_netconfig_enabled(nm_iwd_manager_get())) {
        NMDeviceClass *device_class = NM_DEVICE_CLASS(nm_device_iwd_parent_class);

        if (device_class->act_stage3_ip_config)
            device_class->act_stage3_ip_config(device, addr_family);

        return;
    }
```

#### systemd-networkd in NetworkManager's place

Wi-Fi stays with wpa_supplicant or goes to iwd,
and systemd-networkd configures the addresses.
systemd-networkd's sender sets the family,
and that shape was sent under systemd-networkd's enforced profile.
`systemd.network(5)` as installed gives `IPv6PrivacyExtensions=` and `Token=`
for an address that does not carry the hardware address;
left unset,
`Token=` "means the EUI-64 algorithm will be used".

Trade-offs,
each measured on the host on 2026-11-29 unless it says otherwise:

- The desktop loses its network control.
  `plasma-nm` is the only one installed,
  it requires `libnm`,
  and `plasmashell` has `libnm` mapped.
  `steam` has it mapped too;
  what it uses it for was not read.
- `NetworkManager-wait-online.service` is what four services wait on through `network-online.target`
  (a keyring sync,
  a mirror ranking,
  a virus-signature update and `incus.service`).
  `systemd-networkd-wait-online.service` exists and is disabled.
- NetworkManager's connectivity check goes
  (`20-connectivity.conf`).
- NetworkManager holds one stored connection,
  the Wi-Fi network,
  whose secret it stores itself;
  the VPN client's tunnel shows in it only as an interface made elsewhere.
  The secret has to move into the Wi-Fi daemon's own store.
- The switch drops the one physical link,
  which every running agent,
  round and rented machine's session uses.
- No file under `package/` in this repository calls `nmcli` or NetworkManager.
- The VPN client's daemon names neither NetworkManager nor `nmcli` in its source,
  and sets DNS through `resolvectl` and `resolv.conf`.
  How it behaves beside systemd-networkd was not run.

#### iwd configuring the addresses behind NetworkManager

`wifi.backend=iwd` in NetworkManager and `EnableNetworkConfiguration=true` in iwd.
ell then sends the solicitation over a packet socket,
and NetworkManager takes the addresses from iwd.

Trade-offs:

- ell forms the address from the hardware address and offers nothing else
  ([`ell/netconfig.c`, line 744][ell-slaac];
  the address is read from the interface at [line 1981][ell-mac]):

  ```c
  // ell 0.83, ell/netconfig.c, lines 760 to 768
      /* EUI-64-based Interface Identifier (RFC2464 Section 4) */
      addr[ 8] = nc->mac[0] ^ 0x02;
      addr[ 9] = nc->mac[1];
      addr[10] = nc->mac[2];
      addr[11] = 0xff;
      addr[12] = 0xfe;
      addr[13] = nc->mac[3];
      addr[14] = nc->mac[4];
      addr[15] = nc->mac[5];
  ```

  On this machine the Wi-Fi link uses the card's permanent hardware address,
  and neither of its global IPv6 addresses is formed from it today.
  iwd's `AddressRandomization` changes the address ell reads,
  and with it the hardware address the access point sees.
- `NetworkManager.conf(5)` as installed calls the backend "iwd (experimental)".
- iwd's profile is in complain mode,
  where wpa_supplicant runs under an enforced one.
- ell turns the kernel's own router handling off for the interface
  (`netconfig.c`,
  line 1379:
  `netconfig_proc_write_ipv6_uint_setting(nc, "accept_ra", 0);`),
  as NetworkManager does.
- Its DHCPv6 send sets the family
  ([`ell/dhcp6-transport.c`, line 89][ell-dhcp6]:
  `addr.sin6_family = AF_INET6;` at line 93),
  so a router that sets the managed flag does not bring the refusal back.

#### iwd alone

iwd with `EnableNetworkConfiguration=true` and no NetworkManager.
The sender and the address are as in "iwd configuring the addresses behind NetworkManager",
the losses as in "systemd-networkd in NetworkManager's place",
and nothing then stands behind `network-online.target`.
iwd's package ships `iwctl` and no graphical control,
and none is installed.

### Leaving it

IPv6 keeps arriving with the router's next unasked advertisement,
after as long as that takes:
eighty-four seconds on one boot,
and nine minutes and twenty-seven seconds on the next.
The repair unit for the VPN client's rules mends what was built in that window,
and nothing else that starts in it is mended.

## What does not work

- NetworkManager's Wi-Fi backend set to iwd,
  with nothing else changed.
  Read from source and not run:
  NetworkManager's iwd device hands address configuration to its parent class unless iwd configures the network itself
  ([`nm-device-iwd.c`, lines 2499 to 2524][nm-iwd-stage3]),
  and the parent builds the libndp sender
  ([`nm-device.c`, lines 13105 to 13119][nm-ndisc-new]),
  so the same call is refused.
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
  and [`4890a8b1a9df`, "apparmor: check address length before reading AF_UNSPEC bind address"][k-commit-bind].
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

## Installed on this machine, 2026-11-29T22:08:09-05:00

Unapproved and non-final.
Written 2026-11-29T22:08:50-05:00 by the coordinating session,
which installed the package the section "The distribution's package with the line,
built and ready to install" describes,
on the owner's answer of 2026-11-29,
"Install the library fix (Recommended)".

### What was checked before the install

The session read the recipe,
the patch,
the build script and the round's report whole,
and then checked for itself:

- the distribution's recipe,
  fetched again from Arch Linux's packaging repository at commit `1626a3c7e6ab724e403b313332ea6aa9eda76e38`,
  with the round's recipe difference applied,
  is byte for byte the recipe the package was built from;
- the build log shows the source and the patch pass their checksums and the patch applied to `libndp/libndp.c`;
- the package holds the same files,
  modes and owners as the distribution's `1.9-1.1`,
  and no install script;
- the copy kept for rolling back is byte for byte the file in pacman's cache;
- each package's `ndptool`,
  unpacked into a folder of its own and run under `strace` in a throwaway user and network namespace on a `veth` pair,
  the distribution's first as the control:

```text
--- old
sendto(3, "\205\0\0\0\0\0\0\0", 8, 0, {sa_family=AF_UNSPEC, sa_data="\0\0\0\0\0\0\377\2\0\0\0\0\0\0\0\0\0\0\0\0\0\2\3\0\0\0"}, 28) = 8
+++ exited with 0 +++
--- new
sendto(3, "\205\0\0\0\0\0\0\0", 8, 0, {sa_family=AF_INET6, sin6_port=htons(0), sin6_flowinfo=htonl(0), inet_pton(AF_INET6, "ff02::2", &sin6_addr), sin6_scope_id=if_nametoindex("v0")}, 28) = 8
+++ exited with 0 +++
```

### The install

```text
sudo pacman --upgrade --noconfirm ~/aur/libndp-with-the-address-family-set/libndp-1.9-1.2-x86_64_v4.pkg.tar.zst

[2026-11-29T22:07:49-0500] [PACMAN] Running 'pacman --upgrade --noconfirm ~/aur/libndp-with-the-address-family-set/libndp-1.9-1.2-x
[2026-11-29T22:08:09-0500] [ALPM] upgraded libndp (1.9-1.1 -> 1.9-1.2)

libndp 1.9-1.2
libndp: 15 total files, 0 missing files
installed library's sha256 equals the package's: yes
NetworkManager: active, same process: yes, started Sun Nov 29 10:19:17 2026
the library it has mapped: libndp.so.0.3.0 (deleted);
network still up: 200
```

NetworkManager was not restarted:
it keeps the old library mapped until it next starts,
which the owner's answer puts at the next boot.

### Where the files are kept

`~/aur/libndp-with-the-address-family-set/` holds the recipe,
the patch,
both packages,
the round's `install-and-roll-back.md` and its checksums.
To go back:
`sudo pacman --upgrade ~/aur/libndp-with-the-address-family-set/libndp-1.9-1.1-x86_64_v4.pkg.tar.zst`,
which also takes effect when NetworkManager next starts.

### Open

- Read at the next boot whether NetworkManager's journal still holds "failure sending router solicitation"
  (the boot of 2026-11-29 had 113 by 18:53:30) and when the IPv6 default route arrives.
- The distribution's next `libndp` replaces this package,
  with or without the line;
  the same reading after that upgrade says which.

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
[pkg-commit]: https://gitlab.archlinux.org/archlinux/packaging/packages/libndp/-/commit/1626a3c7e6ab724e403b313332ea6aa9eda76e38
[pkg-file]: https://gitlab.archlinux.org/archlinux/packaging/packages/libndp/-/raw/1626a3c7e6ab724e403b313332ea6aa9eda76e38/PKGBUILD
[pkg-1-9-1]: https://gitlab.archlinux.org/archlinux/packaging/packages/libndp/-/commit/59dcea27024fae11e22ca23ffd8a7e03f79f0fc2
[ndp-submitting]: https://github.com/jpirko/libndp/blob/2730638bf88984b09531813974f9bd14e1a50165/SubmittingPatches
[nm-ndisc-new]: https://github.com/NetworkManager/NetworkManager/blob/7406dfbcc35beed79bf2734e3e7376ead320bd99/src/core/devices/nm-device.c#L13105-L13119
[nm-iwd-stage3]: https://github.com/NetworkManager/NetworkManager/blob/7406dfbcc35beed79bf2734e3e7376ead320bd99/src/core/devices/wifi/nm-device-iwd.c#L2499-L2524
[nm-iwd-netconfig]: https://github.com/NetworkManager/NetworkManager/blob/7406dfbcc35beed79bf2734e3e7376ead320bd99/src/core/devices/wifi/nm-iwd-manager.c#L1756-L1775
[sd-icmp6-send]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/libsystemd-network/icmp6-util.c#L90-L104
[sd-ndisc-rs]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/libsystemd-network/sd-ndisc.c#L398-L414
[ell-rs-socket]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/icmp6.c#124
[ell-rs-send]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/icmp6.c#219
[ell-slaac]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#744
[ell-mac]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#1981
[ell-dhcp6]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/dhcp6-transport.c#89
