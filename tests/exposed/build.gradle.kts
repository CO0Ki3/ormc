plugins {
    kotlin("jvm") version "2.3.20"
    application
}
val exposed = "1.6.2"
dependencies {
    implementation("org.jetbrains.exposed:exposed-core:$exposed")
    implementation("org.jetbrains.exposed:exposed-jdbc:$exposed")
    implementation("org.jetbrains.exposed:exposed-dao:$exposed")
    implementation("org.jetbrains.exposed:exposed-java-time:$exposed")
    implementation(kotlin("reflect"))
    runtimeOnly("org.slf4j:slf4j-nop:2.0.16")
}
kotlin { jvmToolchain(21) }
application { mainClass.set("shop.MainKt") }
