pluginManagement {
    apply(from = "../../../gradle/switch-library-sites/switch-library-sites.gradle.kts")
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
rootProject.name = "compose-conformance"
include(":app")
