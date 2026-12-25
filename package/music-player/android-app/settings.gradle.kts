pluginManagement {
    // What:     `apply(from = "path")` runs another Gradle script file here, the path read from this file's folder.
    // Why:      The script switches this build between Maven Central and Google's copy of it when one of the two does
    //           not serve a download. It stands in this first block of the file so that it is in place before Gradle
    //           looks for any plugin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // import '../../gradle/switch-library-sites/switch-library-sites';
    // ```
    apply(from = "../../gradle/switch-library-sites/switch-library-sites.gradle.kts")
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}
rootProject.name = "music-player"
include(":app")
