plugins {
    kotlin("jvm") version "2.0.21"
    application
}
val exposed = property("exposed").toString()
val minor = exposed.split(".")[1].toInt()
dependencies {
    implementation("org.jetbrains.exposed:exposed-core:$exposed")
    implementation("org.jetbrains.exposed:exposed-jdbc:$exposed")
    implementation("org.jetbrains.exposed:exposed-dao:$exposed")
    implementation(kotlin("reflect"))
    runtimeOnly("org.slf4j:slf4j-nop:2.0.16")
}
kotlin {
    jvmToolchain(21)
    sourceSets.main {
        kotlin.srcDirs("src", if (minor < 46) "before46" else "since46")
        // The same driver as for the present version.
        kotlin.srcDir("../src/main/kotlin/shop")
        kotlin.include("Driver.kt", "shop/Old.kt", "shop/Reads.kt", "shop/Run.kt")
    }
}
application { mainClass.set("shop.RunKt") }
