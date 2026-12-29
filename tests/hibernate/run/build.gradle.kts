plugins { application }
dependencies {
    implementation(project(":model"))
    implementation(project(":java"))
    implementation(project(":kotlin"))
    implementation(project(":loads"))
    runtimeOnly("com.h2database:h2:2.3.232")
    runtimeOnly("org.slf4j:slf4j-nop:2.0.16")
}
application { mainClass.set("shop.run.Main") }
