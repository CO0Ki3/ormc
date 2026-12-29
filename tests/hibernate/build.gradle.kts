plugins { kotlin("jvm") version "2.2.21" apply false }
subprojects {
    repositories { mavenCentral() }
    plugins.withType<JavaPlugin> {
        extensions.configure<JavaPluginExtension> { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
    }
}
