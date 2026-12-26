/**
 A small Gradle build that downloads from the stand-in sites: one library on each road Gradle has to a download, which
 are a plugin of the settings file, a classpath of the build file's `buildscript` block, a plugin of the build file and
 a dependency of its own.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 The script under test, which stands beside the folder of this file.
 */
export const SCRIPT: string = join(
  import.meta.dirname,
  '..',
  'switch-library-sites.gradle.kts',
);

/**
 The two builds of this repository that apply the script, each with the Gradle its wrapper names.
 */
export const BUILDS: {
  readonly androidApp: string;
  readonly kotlinLinter: string;
} = {
  androidApp: join(
    import.meta.dirname,
    '..',
    '..',
    '..',
    'music-player',
    'android-app',
  ),
  kotlinLinter: join(
    import.meta.dirname,
    '..',
    '..',
    '..',
    'linter',
    'kotlin',
  ),
};

/**
 How long the stand-in build waits for a site before giving the connection up, in milliseconds. Gradle's own is 30
 seconds, which would make every case with a hanging site take that long; this is long enough for a site on this machine.
 */
export const SITE_TIMEOUT_MILLISECONDS = 3_000;

/**
 Writes the stand-in build. Every repository it declares is the first site, and the script under test brings the
 second; `standin.portal` names a repository asked for plugins before them.

 @param folder - folder of the build

 @param address - the first site's address

 @example
 ```ts
 await writeStandInBuild({ folder, address: site.address, });
 ```
 */
export async function writeStandInBuild({
  folder,
  address,
}: {
  readonly folder: string;
  readonly address: string;
},): Promise<void> {
  /**
   The declaration of the one repository, as each block of the build writes it.
   */
  const repository = `maven {
            url = uri("${address}")
            isAllowInsecureProtocol = true
        }`;
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    join(
      folder,
      'settings.gradle.kts',
    ),
    `pluginManagement {
    if (System.getProperty("standin.withoutScript") == null) apply(from = "${SCRIPT}")
    repositories {
        System.getProperty("standin.portal")?.let { portal ->
            maven {
                url = uri(portal)
                isAllowInsecureProtocol = true
            }
        }
        ${repository}
    }
}
plugins { id("test.standin.settingsplugin") version "1.0" }
dependencyResolutionManagement {
    repositories {
        ${repository}
    }
}
rootProject.name = "stand-in"
`,
  );
  await writeFile(
    join(
      folder,
      'build.gradle.kts',
    ),
    `buildscript {
    repositories {
        ${repository}
    }
    dependencies { classpath("test.standin:lib:1.0") }
}
plugins { id("test.standin.plugin") version "1.0" }
val standin by configurations.creating
dependencies {
    standin("test.standin:lib:1.0")
    System.getProperty("standin.alsoAsk")?.let { standin(it) }
}
tasks.register("resolve") {
    val files = standin
    doLast { println("resolved=" + files.files.map { it.name + ":" + it.length() }.sorted()) }
}
`,
  );
}

/**
 The Java settings every stand-in build runs under: where the two sites are, and how long to wait for one.

 @param sites - the two sites' addresses, the one asked first first

 @returns the arguments

 @example
 ```ts
 siteArgumentsOf(['http://127.0.0.1:1/', 'http://127.0.0.1:2/']);
 ```
 */
export function siteArgumentsOf(sites: readonly string[],): readonly string[] {
  return [
    `-Dmonochromatic.librarySites=${sites.join(',',)}`,
    `-Dorg.gradle.internal.http.socketTimeout=${String(SITE_TIMEOUT_MILLISECONDS,)}`,
    `-Dorg.gradle.internal.http.connectionTimeout=${String(SITE_TIMEOUT_MILLISECONDS,)}`,
  ];
}
