pluginManagement {
    repositories {
        // Maven central rate limits GitHub runners
        maven {
            name = "google-maven-central-mirror"
            url = uri("https://maven-central.storage-download.googleapis.com/maven2/")
        }

        gradlePluginPortal()
    }
}

rootProject.name = "pico_limbo_java_wrapper"
include("wrapper")
