/**
 Temporary measurement support for the Android app check: installs a Gradle init script that records each task's start
 and end, turns Gradle's profile report on, and reports the machine's size.

 This file belongs to the trial branch only and is deleted with it.
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  homedir,
  availableParallelism,
  totalmem,
} from 'node:os';
import { join, } from 'node:path';

/**
 The Groovy init script Gradle reads from `~/.gradle/init.d`.
 */
const INIT_SCRIPT_LINES: readonly string[] = [
  'def disable = System.getenv("MP_TIMING_DISABLE")',
  'if (disable == "1") {',
  '    return',
  '}',
  '',
  'def arm = System.getenv("MP_TIMING_ARM")',
  'if (arm == null || arm.isEmpty()) {',
  '    arm = "baseline"',
  '}',
  '',
  'def timingFile = new File(gradle.startParameter.projectDir, "build/gradle-task-timing-" + arm + ".log")',
  'timingFile.parentFile.mkdirs()',
  'timingFile.text = ""',
  '',
  'def lock = new Object()',
  'def emit = { String line ->',
  '    synchronized (lock) {',
  '        timingFile.append(line + "\\n", "UTF-8")',
  '    }',
  '    println("GRADLE_TIMING " + line)',
  '}',
  'def now = { -> new Date().toInstant().toString() }',
  'def nowMs = { -> System.currentTimeMillis() }',
  '',
  'emit("INIT_LOADED " + now() + " epoch_ms=" + nowMs())',
  'gradle.startParameter.profile = true',
  '',
  'gradle.beforeSettings { settings ->',
  '    emit("BEFORE_SETTINGS " + now() + " epoch_ms=" + nowMs())',
  '}',
  'gradle.settingsEvaluated { settings ->',
  '    emit("SETTINGS_EVALUATED " + now() + " epoch_ms=" + nowMs())',
  '}',
  'gradle.projectsLoaded { g ->',
  '    emit("PROJECTS_LOADED " + now() + " epoch_ms=" + nowMs())',
  '}',
  'gradle.projectsEvaluated { g ->',
  '    emit("PROJECTS_EVALUATED " + now() + " epoch_ms=" + nowMs())',
  '}',
  '',
  'def forksText = System.getenv("MP_TIMING_FORKS")',
  'if (forksText != null && !forksText.isEmpty()) {',
  '    def forks = Integer.parseInt(forksText)',
  '    gradle.projectsEvaluated { g ->',
  '        g.rootProject.allprojects { project ->',
  '            project.tasks.withType(org.gradle.api.tasks.testing.Test).configureEach { testTask ->',
  '                testTask.maxParallelForks = forks',
  '            }',
  '        }',
  '    }',
  '}',
  '',
  'gradle.buildFinished { result ->',
  '    emit("BUILD_FINISHED " + now() + " epoch_ms=" + nowMs() + " failure=" + (result.failure == null ? "none" : result.failure.getClass().getName()))',
  '}',
  '',
  'gradle.taskGraph.whenReady { graph ->',
  '    emit("GRAPH_READY " + now() + " epoch_ms=" + nowMs() + " tasks=" + graph.allTasks.size())',
  '    graph.allTasks.each { task ->',
  '        emit("TASK_PLANNED " + task.path)',
  '    }',
  '}',
  'gradle.taskGraph.beforeTask { task ->',
  '    emit("TASK_START " + now() + " epoch_ms=" + nowMs() + " " + task.path)',
  '}',
  'gradle.taskGraph.afterTask { task, state ->',
  '    def outcome',
  '    if (state.failure != null) {',
  '        outcome = "FAILED"',
  '    } else if (state.upToDate) {',
  '        outcome = "UP-TO-DATE"',
  '    } else if (state.skipped) {',
  '        outcome = "SKIPPED(" + state.skipMessage + ")"',
  '    } else if (state.didWork) {',
  '        outcome = "EXECUTED"',
  '    } else {',
  '        outcome = "NO-WORK"',
  '    }',
  '    emit("TASK_END " + now() + " epoch_ms=" + nowMs() + " " + task.path + " " + outcome)',
  '}',
  '',
];

/**
 Installs the Gradle timing init script in the Gradle user home the runner inherits.

 @returns the path of the init script written
 */
export async function installGradleTimingInitScript(): Promise<string> {
  const folder = join(
    homedir(),
    '.gradle',
    'init.d',
  );
  const path = join(
    folder,
    'music-player-gradle-timing.gradle',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    path,
    `${INIT_SCRIPT_LINES.join('\n',)}\n`,
    'utf8',
  );
  return path;
}

/**
 One line naming the machine the leg ran on.

 @returns the line
 */
export function machineTimingLine(): string {
  return `Android app timing host: processors=${String(availableParallelism(),)} total_memory_bytes=${String(totalmem(),)}`;
}
