/**
 The options of `podman` 6.2.1 and of the container commands this package's guard reads, whether each takes a value, and the long
 name each option is known by.

 Read from the installed man pages of podman 6.2.1: `/usr/share/man/man1/podman.1.gz` for the global options,
 `/usr/share/man/man1/podman-{stop,kill,rm,pause,restart}.1.gz` for the lifecycle commands, and the `podman-container` and `podman-ps`
 pages for their `container` forms and the filters a listing reads. A parser that must know which words are options and which are an
 option's value cannot guess: `podman stop --time own --all x` reads `own` as its time value, and `podman --root /x stop y` names a
 storage root rather than a container, so the guard reads each option by its own arity.

 @module
 */

//region Types

/**
 What one option of `podman` takes besides its own word.
 */
export type PodmanOptionArity = 'none' | 'value';

/**
 One spelling of an option: the long name it is recorded under and whether it takes a value.
 */
export type PodmanOption = {
  /**
   The long name this option is recorded under, so its short spelling and its long spelling read as one option.
   */
  readonly name: string;

  /**
   Whether the option takes a value, either the rest of its own word after an equals sign or the next word.
   */
  readonly arity: PodmanOptionArity;
};

//endregion Types

//region Global options

/**
 The global options every `podman` command reads before its subcommand, and the ones a subcommand still reads after its own word.
 */
export const GLOBAL_OPTIONS_OF_PODMAN: Readonly<Record<string, PodmanOption>> = {
  '--cdi-spec-dir': {
    name: '--cdi-spec-dir',
    arity: 'value',
  },
  '--cgroup-manager': {
    name: '--cgroup-manager',
    arity: 'value',
  },
  '--config': {
    name: '--config',
    arity: 'value',
  },
  '--conmon': {
    name: '--conmon',
    arity: 'value',
  },
  '--connection': {
    name: '--connection',
    arity: 'value',
  },
  '-c': {
    name: '--connection',
    arity: 'value',
  },
  '--events-backend': {
    name: '--events-backend',
    arity: 'value',
  },
  '--help': {
    name: '--help',
    arity: 'none',
  },
  '-h': {
    name: '--help',
    arity: 'none',
  },
  '--hooks-dir': {
    name: '--hooks-dir',
    arity: 'value',
  },
  '--identity': {
    name: '--identity',
    arity: 'value',
  },
  '--imagestore': {
    name: '--imagestore',
    arity: 'value',
  },
  '--log-level': {
    name: '--log-level',
    arity: 'value',
  },
  '--module': {
    name: '--module',
    arity: 'value',
  },
  '--network-config-dir': {
    name: '--network-config-dir',
    arity: 'value',
  },
  '--out': {
    name: '--out',
    arity: 'value',
  },
  '--remote': {
    name: '--remote',
    arity: 'none',
  },
  '-r': {
    name: '--remote',
    arity: 'none',
  },
  '--root': {
    name: '--root',
    arity: 'value',
  },
  '--runroot': {
    name: '--runroot',
    arity: 'value',
  },
  '--runtime': {
    name: '--runtime',
    arity: 'value',
  },
  '--runtime-flag': {
    name: '--runtime-flag',
    arity: 'value',
  },
  '--ssh': {
    name: '--ssh',
    arity: 'value',
  },
  '--storage-driver': {
    name: '--storage-driver',
    arity: 'value',
  },
  '--storage-opt': {
    name: '--storage-opt',
    arity: 'value',
  },
  '--syslog': {
    name: '--syslog',
    arity: 'none',
  },
  '--tls-ca': {
    name: '--tls-ca',
    arity: 'value',
  },
  '--tls-cert': {
    name: '--tls-cert',
    arity: 'value',
  },
  '--tls-details': {
    name: '--tls-details',
    arity: 'value',
  },
  '--tls-key': {
    name: '--tls-key',
    arity: 'value',
  },
  '--tmpdir': {
    name: '--tmpdir',
    arity: 'value',
  },
  '--transient-store': {
    name: '--transient-store',
    arity: 'none',
  },
  '--url': {
    name: '--url',
    arity: 'value',
  },
  '--version': {
    name: '--version',
    arity: 'none',
  },
  '-v': {
    name: '--version',
    arity: 'none',
  },
  '--volumepath': {
    name: '--volumepath',
    arity: 'value',
  },
};

//endregion Global options

//region Lifecycle options

/**
 The options of each container lifecycle command this guard reads, keyed by every spelling the command accepts.

 `podman rm` gives `-f` to `--force` and takes `--filter` only in its long spelling; the other commands that filter give `-f` to
 `--filter`, and `podman kill`'s page names no filter option, which this table records while still reading `--filter` so a call
 spelled that way cannot pass unread.
 */
export const OPTIONS_OF_A_PODMAN_LIFECYCLE_COMMAND: Readonly<
  Record<'stop' | 'kill' | 'rm' | 'pause' | 'restart', Readonly<Record<string, PodmanOption>>>
  > = {
    stop: {
      '--all': {
        name: '--all',
        arity: 'none',
      },
      '-a': {
        name: '--all',
        arity: 'none',
      },
      '--cidfile': {
        name: '--cidfile',
        arity: 'value',
      },
      '--filter': {
        name: '--filter',
        arity: 'value',
      },
      '-f': {
        name: '--filter',
        arity: 'value',
      },
      '--help': {
        name: '--help',
        arity: 'none',
      },
      '-h': {
        name: '--help',
        arity: 'none',
      },
      '--ignore': {
        name: '--ignore',
        arity: 'none',
      },
      '-i': {
        name: '--ignore',
        arity: 'none',
      },
      '--latest': {
        name: '--latest',
        arity: 'none',
      },
      '-l': {
        name: '--latest',
        arity: 'none',
      },
      '--time': {
        name: '--time',
        arity: 'value',
      },
      '-t': {
        name: '--time',
        arity: 'value',
      },
    },
    kill: {
      '--all': {
        name: '--all',
        arity: 'none',
      },
      '-a': {
        name: '--all',
        arity: 'none',
      },
      '--cidfile': {
        name: '--cidfile',
        arity: 'value',
      },
      '--filter': {
        name: '--filter',
        arity: 'value',
      },
      '--help': {
        name: '--help',
        arity: 'none',
      },
      '-h': {
        name: '--help',
        arity: 'none',
      },
      '--latest': {
        name: '--latest',
        arity: 'none',
      },
      '-l': {
        name: '--latest',
        arity: 'none',
      },
      '--signal': {
        name: '--signal',
        arity: 'value',
      },
      '-s': {
        name: '--signal',
        arity: 'value',
      },
    },
    rm: {
      '--all': {
        name: '--all',
        arity: 'none',
      },
      '-a': {
        name: '--all',
        arity: 'none',
      },
      '--cidfile': {
        name: '--cidfile',
        arity: 'value',
      },
      '--depend': {
        name: '--depend',
        arity: 'none',
      },
      '--filter': {
        name: '--filter',
        arity: 'value',
      },
      '--force': {
        name: '--force',
        arity: 'none',
      },
      '-f': {
        name: '--force',
        arity: 'none',
      },
      '--help': {
        name: '--help',
        arity: 'none',
      },
      '-h': {
        name: '--help',
        arity: 'none',
      },
      '--ignore': {
        name: '--ignore',
        arity: 'none',
      },
      '-i': {
        name: '--ignore',
        arity: 'none',
      },
      '--latest': {
        name: '--latest',
        arity: 'none',
      },
      '-l': {
        name: '--latest',
        arity: 'none',
      },
      '--time': {
        name: '--time',
        arity: 'value',
      },
      '-t': {
        name: '--time',
        arity: 'value',
      },
      '--volumes': {
        name: '--volumes',
        arity: 'none',
      },
      '-v': {
        name: '--volumes',
        arity: 'none',
      },
    },
    pause: {
      '--all': {
        name: '--all',
        arity: 'none',
      },
      '-a': {
        name: '--all',
        arity: 'none',
      },
      '--cidfile': {
        name: '--cidfile',
        arity: 'value',
      },
      '--filter': {
        name: '--filter',
        arity: 'value',
      },
      '-f': {
        name: '--filter',
        arity: 'value',
      },
      '--help': {
        name: '--help',
        arity: 'none',
      },
      '-h': {
        name: '--help',
        arity: 'none',
      },
      '--latest': {
        name: '--latest',
        arity: 'none',
      },
      '-l': {
        name: '--latest',
        arity: 'none',
      },
    },
    restart: {
      '--all': {
        name: '--all',
        arity: 'none',
      },
      '-a': {
        name: '--all',
        arity: 'none',
      },
      '--cidfile': {
        name: '--cidfile',
        arity: 'value',
      },
      '--filter': {
        name: '--filter',
        arity: 'value',
      },
      '-f': {
        name: '--filter',
        arity: 'value',
      },
      '--help': {
        name: '--help',
        arity: 'none',
      },
      '-h': {
        name: '--help',
        arity: 'none',
      },
      '--latest': {
        name: '--latest',
        arity: 'none',
      },
      '-l': {
        name: '--latest',
        arity: 'none',
      },
      '--running': {
        name: '--running',
        arity: 'none',
      },
      '--time': {
        name: '--time',
        arity: 'value',
      },
      '-t': {
        name: '--time',
        arity: 'value',
      },
    },
  };

//endregion Lifecycle options
