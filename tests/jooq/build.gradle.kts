plugins {
    application
}
dependencies {
    implementation("org.jooq:jooq:3.19.22")
    runtimeOnly("org.slf4j:slf4j-nop:2.0.16")
}
java { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
tasks.withType<JavaCompile> { options.compilerArgs.addAll(listOf("-parameters", "-nowarn", "-Xlint:-removal")) }
application { mainClass.set("shop.Main") }
