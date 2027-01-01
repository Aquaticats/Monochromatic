// What: `apply(from = "path")` runs the repository's shared script that switches Maven repositories when one does
// not serve a download.
// Why: the module resolves the same Android and Compose artifacts as the music player's Android app.
//
// In TS you'd write (pseudocode):
// ```ts
// import '../../gradle/switch-library-sites/switch-library-sites.gradle.kts';
// ```
pluginManagement {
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
rootProject.name = "compose-support"
include(":support")
