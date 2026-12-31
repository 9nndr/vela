// Build wiring only: repository declarations for the Android Gradle Plugin and its
// dependencies. The app's own Gradle configuration is untouched.
pluginManagement {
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

rootProject.name = "vela-android"
include(":app")
