import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  detectHypervisor,
  isVmNameChar,
  parseVmsyncConfig,
  stripJsoncComments,
  validateName,
  vmConfigPath,
  vmDir,
} from '../dist/final/node/index.mjs';

//region validateName: rejects unsafe VM names, accepts safe ones

await describe({
  name: '',
  children: [
    describe({
      name: validateName.name,
      children: [
        it({
          name: 'accepts simple alphanumeric name',
          fn: async () => {
            expect(() => {
              validateName('alpine',);
            },)
              .not
              .toThrow();
          },
        },),

        it({
          name: 'accepts name with hyphens and underscores',
          fn: async () => {
            expect(() => {
              validateName('my-vm_01',);
            },)
              .not
              .toThrow();
          },
        },),

        it({
          name: 'accepts single character name',
          fn: async () => {
            expect(() => {
              validateName('a',);
            },)
              .not
              .toThrow();
          },
        },),

        it({
          name: 'accepts name starting with digit',
          fn: async () => {
            expect(() => {
              validateName('9test',);
            },)
              .not
              .toThrow();
          },
        },),

        it({
          name: 'rejects name starting with hyphen',
          fn: async () => {
            expect(() => {
              validateName('-bad',);
            },)
              .toThrow('invalid VM name',);
          },
        },),

        it({
          name: 'rejects name starting with underscore',
          fn: async () => {
            expect(() => {
              validateName('_bad',);
            },)
              .toThrow('invalid VM name',);
          },
        },),

        it({
          name: 'rejects path traversal',
          fn: async () => {
            expect(() => {
              validateName('../evil',);
            },)
              .toThrow('invalid VM name',);
          },
        },),

        it({
          name: 'rejects name with spaces',
          fn: async () => {
            expect(() => {
              validateName('my vm',);
            },)
              .toThrow('invalid VM name',);
          },
        },),

        it({
          name: 'rejects name with dots',
          fn: async () => {
            expect(() => {
              validateName('my.vm',);
            },)
              .toThrow('invalid VM name',);
          },
        },),

        it({
          name: 'rejects empty string',
          fn: async () => {
            expect(() => {
              validateName('',);
            },)
              .toThrow('invalid VM name',);
          },
        },),

        it({
          name: 'rejects name with slashes',
          fn: async () => {
            expect(() => {
              validateName('a/b',);
            },)
              .toThrow('invalid VM name',);
          },
        },),
      ],
    },),

    //endregion validateName

    //region isVmNameChar: the single owner of the allowed-name-character policy

    describe({
      name: isVmNameChar.name,
      children: [
        ...['a', 'Z', '0', '_', '-',].map(function mapAllowed(c,) {
          return it({
            name: `accepts ${c}`,
            fn: async () => {
              expect(isVmNameChar(c,),).toBe(true,);
            },
          },);
        },),
        ...[' ', '.', '/', '~', '!', '+', '=', 'é',].map(function mapRejected(c,) {
          return it({
            name: `rejects ${JSON.stringify(c,)}`,
            fn: async () => {
              expect(isVmNameChar(c,),).toBe(false,);
            },
          },);
        },),
      ],
    },),

    //endregion isVmNameChar

    //region stripJsoncComments: removes comments while preserving string content

    describe({
      name: stripJsoncComments.name,
      children: [
        it({
          name: 'returns plain JSON unchanged',
          fn: async () => {
            const input = '{"a": 1, "b": "hello"}';
            expect(stripJsoncComments(input,),).toBe(input,);
          },
        },),

        it({
          name: 'strips single-line comment',
          fn: async () => {
            const input = '{"a": 1 // comment\n}';
            expect(stripJsoncComments(input,),).toBe('{"a": 1 \n}',);
          },
        },),

        it({
          name: 'strips multi-line comment',
          fn: async () => {
            const input = '{"a": /* block */ 1}';
            expect(stripJsoncComments(input,),).toBe('{"a":  1}',);
          },
        },),

        it({
          name: 'preserves comment-like content inside strings',
          fn: async () => {
            const input = '{"url": "http://example.com"}';
            expect(stripJsoncComments(input,),).toBe(input,);
          },
        },),

        it({
          name: 'preserves double-slash inside strings',
          fn: async () => {
            const input = '{"msg": "see // this"}';
            expect(stripJsoncComments(input,),).toBe(input,);
          },
        },),

        it({
          name: 'preserves block comment syntax inside strings',
          fn: async () => {
            const input = '{"msg": "a /* b */ c"}';
            expect(stripJsoncComments(input,),).toBe(input,);
          },
        },),

        it({
          name: 'handles escaped quotes inside strings',
          fn: async () => {
            const input = String.raw`{"msg": "say \"hello\""}`;
            expect(stripJsoncComments(input,),).toBe(input,);
          },
        },),

        it({
          name: 'closes a block comment whose body starts with a slash',
          fn: async () => {
            const input = '{/*/*/ "a": 1}';
            const stripped = stripJsoncComments(input,);
            expect(stripped,).toBe('{ "a": 1}',);
            expect(() => {
              JSON.parse(stripped,);
            },)
              .not
              .toThrow();
          },
        },),

        it({
          name: 'closes a block comment whose body starts with two slashes',
          fn: async () => {
            expect(stripJsoncComments('{"a": /*// x */ 1}',),).toBe('{"a":  1}',);
          },
        },),

        it({
          name: 'consumes an unterminated block comment to end of input',
          fn: async () => {
            expect(stripJsoncComments('{"a": /* never closed',),).toBe('{"a": ',);
          },
        },),

        it({
          name: 'strips multiple single-line comments',
          fn: async () => {
            const input = '{\n// first\n"a": 1,\n// second\n"b": 2\n}';
            const expected = '{\n\n"a": 1,\n\n"b": 2\n}';
            expect(stripJsoncComments(input,),).toBe(expected,);
          },
        },),

        it({
          name: 'strips trailing comment after value',
          fn: async () => {
            const input = '{"a": 1} // trailing';
            expect(stripJsoncComments(input,),).toBe('{"a": 1} ',);
          },
        },),

        it({
          name: 'handles empty input',
          fn: async () => {
            expect(stripJsoncComments('',),).toBe('',);
          },
        },),

        it({
          name: 'result is valid JSON after stripping JSONC comments',
          fn: async () => {
            const input = `{
  // VM name
  "name": "alpine",
  /* disk size in bytes */
  "size": 1024
}`;
            const stripped = stripJsoncComments(input,);
            expect(() => {
              JSON.parse(stripped,);
            },)
              .not
              .toThrow();
            const parsed = JSON.parse(stripped,) as { name: string; size: number; };
            expect(parsed.name,).toBe('alpine',);
            expect(parsed.size,).toBe(1_024,);
          },
        },),
      ],
    },),

    //endregion stripJsoncComments

    //region vmDir / vmConfigPath: path construction from VM name

    describe({
      name: vmDir.name,
      children: [
        it({
          name: 'appends name to data directory',
          fn: async () => {
            const result = vmDir('alpine',);
            expect(result.endsWith('vmsync/alpine',),).toBe(true,);
          },
        },),

        it({
          name: 'handles name with hyphens',
          fn: async () => {
            const result = vmDir('fedora-dev',);
            expect(result.endsWith('vmsync/fedora-dev',),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: vmConfigPath.name,
      children: [
        it({
          name: 'appends config filename to VM directory',
          fn: async () => {
            const result = vmConfigPath('alpine',);
            expect(result.endsWith('vmsync/alpine/vmsync.jsonc',),).toBe(true,);
          },
        },),
      ],
    },),

    //endregion vmDir / vmConfigPath

    //region detectHypervisor: platform-based hypervisor detection

    describe({
      name: detectHypervisor.name,
      children: [
        it({
          name: 'returns kvm on linux',
          fn: async () => {
            // The test environment is Linux, so this should return 'kvm'
            expect(detectHypervisor(),).toBe('kvm',);
          },
        },),
      ],
    },),
    //endregion detectHypervisor
  ],
},);

//region parseVmsyncConfig: validates the parsed JSONC shape and names the file and field

/**
 A complete valid config object, as JSON text.
 */
const VALID_CONFIG_JSON = JSON.stringify({
  name: 'alpine',
  importedFrom: '/tmp/alpine.qcow2',
  importedAt: '2026-01-01T00:00:00.000Z',
  diskSizeBytes: 1_048_576,
  boot: {
    memory: '4G',
    cpus: 4,
  },
  state: {
    lastBootHypervisor: 'kvm',
    lastBootAt: '2026-01-01T01:00:00.000Z',
    synced: true,
    checksums: {
      qcow2: 'sha256:base',
      vhdx: 'sha256:vhdx',
    },
  },
},);

/** Config file path used in every validation error assertion. */
const CONFIG_PATH = '/data/vmsync/alpine/vmsync.jsonc';

/**
 Builds config JSON from a starting object and one mutation.

 @param mutate - mutation applied to the base parsed config

 @returns JSON text with the mutation applied
 */
function configJsonWith({
  mutate,
}: {
  readonly mutate: (config: Record<string, unknown>,) => void;
}): string {
  const config = JSON.parse(VALID_CONFIG_JSON,) as Record<string, unknown>;
  mutate(config,);
  return JSON.stringify(config,);
}

await describe({
  name: parseVmsyncConfig.name,
  children: [
    it({
      name: 'accepts a complete config and keeps both optional boot fields',
      fn: async () => {
        const config = parseVmsyncConfig({
          filePath: CONFIG_PATH,
          source: VALID_CONFIG_JSON,
        },);
        expect(config.name,).toBe('alpine',);
        expect(config.boot.memory,).toBe('4G',);
        expect(config.boot.cpus,).toBe(4,);
        expect(config.state.lastBootHypervisor,).toBe('kvm',);
        expect(config.state.lastBootAt,).toBe('2026-01-01T01:00:00.000Z',);
      },
    },),

    it({
      name: 'accepts JSONC comments as the README advertises',
      fn: async () => {
        const source = `{
  // VM identity
  "name": "alpine",
  "importedFrom": "/tmp/alpine.qcow2",
  "importedAt": "2026-01-01T00:00:00.000Z",
  "diskSizeBytes": 1048576,
  "boot": { "memory": "4G", "cpus": 4 },
  "state": {
    "synced": true,
    "checksums": { "qcow2": "sha256:base", "vhdx": "sha256:vhdx" }
  }
}`;
        const config = parseVmsyncConfig({
          filePath: CONFIG_PATH,
          source,
        },);
        expect(config.name,).toBe('alpine',);
        expect(config.state.lastBootHypervisor,).toBeUndefined();
      },
    },),

    it({
      name: 'names the config file when the text is not valid JSONC',
      fn: async () => {
        expect(() => {
          parseVmsyncConfig({
            filePath: CONFIG_PATH,
            source: '{ bad json',
          },);
        },).toThrow(CONFIG_PATH,);
      },
    },),

    ...[
      {
        field: 'boot',
        source: configJsonWith({
          mutate: function dropBoot(config,) {
            delete config.boot;
          },
        },),
      },
      {
        field: 'state',
        source: configJsonWith({
          mutate: function wrongState(config,) {
            config.state = [];
          },
        },),
      },
      {
        field: 'boot.memory',
        source: configJsonWith({
          mutate: function wrongMemory(config,) {
            (config.boot as Record<string, unknown>).memory = 4;
          },
        },),
      },
      {
        field: 'boot.cpus',
        source: configJsonWith({
          mutate: function wrongCpus(config,) {
            (config.boot as Record<string, unknown>).cpus = 0;
          },
        },),
      },
      {
        field: 'diskSizeBytes',
        source: configJsonWith({
          mutate: function wrongDiskSize(config,) {
            config.diskSizeBytes = 'big';
          },
        },),
      },
      {
        field: 'state.checksums.qcow2',
        source: configJsonWith({
          mutate: function dropChecksum(config,) {
            const state = config.state as Record<string, unknown>;
            delete (state.checksums as Record<string, unknown>).qcow2;
          },
        },),
      },
      {
        field: 'state.synced',
        source: configJsonWith({
          mutate: function wrongSynced(config,) {
            (config.state as Record<string, unknown>).synced = 'yes';
          },
        },),
      },
      {
        field: 'state.lastBootHypervisor',
        source: configJsonWith({
          mutate: function wrongHypervisor(config,) {
            (config.state as Record<string, unknown>).lastBootHypervisor = 'xen';
          },
        },),
      },
      {
        field: 'state.lastBootAt',
        source: configJsonWith({
          mutate: function wrongBootAt(config,) {
            (config.state as Record<string, unknown>).lastBootAt = 42;
          },
        },),
      },
    ].map(function mapInvalidCase({
      field,
      source,
    }) {
      return it({
        name: `rejects a config whose ${field} is missing or has the wrong type`,
        fn: async () => {
          let message = '';
          try {
            parseVmsyncConfig({
              filePath: CONFIG_PATH,
              source,
            },);
          }
          catch (error) {
            if (!Error.isError(error,))
              throw error;
            const { message: errorMessage, } = error;
            message = errorMessage;
          }
          expect(message,).toContain(CONFIG_PATH,);
          expect(message,).toContain(field,);
        },
      },);
    },),
  ],
},);

//endregion parseVmsyncConfig
