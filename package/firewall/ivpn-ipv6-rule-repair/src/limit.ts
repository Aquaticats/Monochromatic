// Every number, name and duration this program uses, in one place, so a limit is read where it was chosen.
//
// The names marked `splittun.sh` are IVPN's own, read from `daemon/References/Linux/etc/splittun.sh` at tag
// `v3.15.15`; the package README and `doc/what-ivpn-writes-and-what-this-repairs.md` cite each one by line.

/**
 Name every line this program writes carries, so a reader of the journal knows which unit said it.
 */
export const PROGRAM_NAME = 'ivpn-ipv6-rule-repair';

/**
 The program that reads and edits the IPv6 rules.
 */
export const IP6TABLES = '/usr/sbin/ip6tables';

/**
 The program that reads the IPv4 rules, which are the client's own model of the same build.
 */
export const IPTABLES = '/usr/sbin/iptables';

/**
 The program that reads the IPv6 default route.
 */
export const IP = '/usr/sbin/ip';

/**
 Where Linux lists this machine's interfaces, one folder each, under the name a rule names.
 */
export const INTERFACE_FOLDER = '/sys/class/net';

/**
 The filter table, which holds the two chains that carry the group's packets.
 */
export const FILTER_TABLE = 'filter';

/**
 The table holding the chain whose one rule rewrites the source address.
 */
export const NAT_TABLE = 'nat';

/**
 The table whose chains this program only requires to exist: the client writes them, and their presence is
 the sign that the split tunnel is on (`splittun.sh:200-202`).
 */
export const MANGLE_TABLE = 'mangle';

/**
 The filter chains IVPN's script fills for packets leaving and arriving (`splittun.sh:40-41`).
 */
export const CHAIN_OUTPUT = 'IVPN_ST_OUTPUT';
/**
 The filter chain for packets arriving at this machine.
 */
export const CHAIN_INPUT = 'IVPN_ST_INPUT';

/**
 The chain IVPN's script fills in the nat table and in the mangle table (`splittun.sh:36`, `:39`).
 */
export const CHAIN_POSTROUTING = 'IVPN_ST_POSTROUTING';

/**
 The prerouting chain of the mangle table, which the repair never reads further than its name
 (`splittun.sh:38`).
 */
export const CHAIN_PREROUTING = 'IVPN_ST_PREROUTING';

/**
 The mangle chains IVPN's script declares, all three of which the repair requires and never edits
 (`splittun.sh:200-202`).
 */
export const MANGLE_CHAINS: readonly string[] = [
  CHAIN_POSTROUTING,
  CHAIN_OUTPUT,
  CHAIN_PREROUTING,
];

/**
 The word a whole-table listing puts in front of each user chain's name.
 */
export const CHAIN_DECLARATION = '-N';

/**
 The word a whole-table listing puts in front of each rule.
 */
export const RULE_APPEND = '-A';

/**
 The word that inserts a rule at a position.
 */
export const INSERT_RULE = '-I';

/**
 The word that replaces the rule at a position with the words after it.
 Replacing neither adds a rule nor removes one, which is why the interface repair uses it: a client rebuild
 between the read and the write leaves either the rule this program writes or the rule it replaced, and
 never two rules and never none.
 */
export const REPLACE_RULE = '-R';

/**
 The word that removes the first rule matching the words after it.
 */
export const DELETE_RULE = '-D';

/**
 The mark IVPN's script sets on the group's packets (`splittun.sh:60`), as a listing prints it.
 */
export const SPLITTUN_MARK = '0xca6c';

/**
 IVPN's IPv6 policy rule that sends marked packets into the split-tunnel table, as `ip -6 rule show` prints it.
 */
export const IVPN_MARK_RULE = 'from all fwmark 0xca6c lookup ivpn-exclude-tbl';

/**
 The main-table lookup without its default route, which lets a marked packet reach an on-link house route.
 */
export const SUPPRESSION_RULE = 'from all lookup main suppress_prefixlength 0';

/**
 The protocol tag this package gives its own suppression rule, so no pass removes or moves a rule another writer made.
 201 is wg-quicker's tag, so this package uses 202.
 */
export const OUR_RULE_PROTOCOL = '202';


/**
 The match IVPN's script uses for the split tunnel's cgroup (`splittun.sh:28`), the word that introduces a
 match module, and the flag carrying the classid. The classid itself is never assumed: it is read from the
 chains, because it is a number the client's script may change between releases.
 */
export const CGROUP_MATCH = 'cgroup';
/**
 The word that introduces a match module.
 */
export const MATCH_WORD = '-m';
/**
 The flag whose next word is the group's classid.
 */
export const CGROUP_FLAG = '--cgroup';

/**
 The token a listing prints between `-m cgroup` and `--cgroup` in inverse mode (`splittun.sh:190-192`).
 */
export const INVERSE_TOKEN = '!';

/**
 The flags whose next word is a name: an interface, its mark, or the device of a route.
 */
export const OUT_INTERFACE_FLAG = '-o';
/**
 The flag whose next word is an arriving packet's interface.
 */
export const IN_INTERFACE_FLAG = '-i';
/**
 The flag whose next word is the mark a rule matches.
 */
export const MARK_FLAG = '--mark';
/**
 The word an `ip route` line puts before an interface name.
 */
export const ROUTE_DEVICE_WORD = 'dev';

/**
 The interface the script always lets through, so a group's loopback traffic is never dropped
 (`splittun.sh:248-249`).
 */
export const LOOPBACK_DEVICE = 'lo';

/**
 The port whose lookups IVPN's script lets out before it marks a packet (`splittun.sh:236-237`).
 */
export const DNS_PORT = '53';

/**
 The targets IVPN's script ends a rule with.
 */
export const TARGET_MASQUERADE = 'MASQUERADE';
/**
 The target that lets a packet through.
 */
export const TARGET_ACCEPT = 'ACCEPT';
/**
 The target that drops a packet.
 */
export const TARGET_DROP = 'DROP';
/**
 The target that ends a chain's walk for a packet.
 */
export const TARGET_RETURN = 'RETURN';

/**
 Seconds one call may wait for the other writers of the rules.
 IVPN's script waits two (`splittun.sh:44`), and this program waits longer so its own edit is not refused
 while the client's script holds the lock through a rebuild.
 */
export const LOCK_WAIT_SECONDS = '5';

/**
 Milliseconds one whole pass may take before it stops and says so.
 The timer starts a pass every minute, and half a minute leaves the minute's other half to the client and to
 the pass after this one.
 */
export const PASS_DEADLINE_MILLISECONDS = 30_000;

/**
 Milliseconds in a second, which turns the deadline above into the number `AbortSignal.timeout` takes.
 */
export const MILLISECONDS_PER_SECOND = 1_000;

/**
 Bytes of one command's output kept.
 A whole-table listing of a machine's rules is a few thousand bytes; the cap stops a runaway listing from
 filling the unit's memory.
 */
export const MAX_OUTPUT_BYTES = 1_048_576;

/**
 How many rounds of reading, deciding and editing one pass runs before it gives up.
 One round repairs the interface and adds the group's drop rule, and the second settles a client rebuild
 that landed inside the first; the third covers a rebuild inside the second.
 */
export const MAX_ROUNDS = 3;

/**
 Exit status of a pass that could not read the machine, so the unit records a failure, and of every other
 end, a refusal and a pass that changed nothing included.
 */
export const EXIT_FAILED = 1;
/**
 Exit status of a pass that ended without failing.
 */
export const EXIT_OK = 0;

/**
 The levels this program tags its lines with.
 */
export const LEVEL_INFO = 'info';
/**
 The level of a line only a reader asking for detail sees.
 */
export const LEVEL_DEBUG = 'debug';
/**
 The level of a line that says what was refused or what kept changing.
 */
export const LEVEL_WARN = 'warn';
/**
 The level of a line that says the pass could not read the machine.
 */
export const LEVEL_ERROR = 'error';
