plugins { kotlin("jvm") }
dependencies { implementation(project(":model")) }
kotlin { compilerOptions { jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17) } }
