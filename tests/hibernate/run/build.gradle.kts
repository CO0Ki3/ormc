plugins { application }
dependencies {
    implementation(project(":model"))
    implementation(project(":java"))
    implementation(project(":kotlin"))
    implementation(project(":loads"))
    implementation(project(":saves"))
    implementation(project(":flushes"))
    // `@CreatedDate` needs it.
    runtimeOnly("org.springframework:spring-aspects:6.2.15")
    runtimeOnly("com.h2database:h2:2.3.232")
    // With them, Hibernate knows what `@NotNull` means.
    runtimeOnly("org.hibernate.validator:hibernate-validator:8.0.1.Final")
    runtimeOnly("org.glassfish.expressly:expressly:5.0.0")
    runtimeOnly("org.slf4j:slf4j-nop:2.0.16")
}
application { mainClass.set("shop.run.Main") }
