pluginManagement {
    // What:     `apply(from = "path")` runs another Gradle script file here, the path read from this file's folder.
    // Why:      The script switches this build between Maven Central and Google's copy of it when one of the two does
    //           not serve a download.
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
rootProject.name = "compose-from-slint-compile-test"
include(":app")
