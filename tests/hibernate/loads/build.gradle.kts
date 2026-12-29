plugins { kotlin("jvm") }
dependencies {
    api("com.querydsl:querydsl-jpa:5.1.0:jakarta")
    api("jakarta.persistence:jakarta.persistence-api:3.1.0")
    api("jakarta.validation:jakarta.validation-api:3.0.2")
    api("org.hibernate.orm:hibernate-core:6.6.4.Final")
    api("org.springframework.data:spring-data-jpa:3.4.13")
    annotationProcessor("com.querydsl:querydsl-apt:5.1.0:jakarta")
    annotationProcessor("jakarta.persistence:jakarta.persistence-api:3.1.0")
}
kotlin { compilerOptions { jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17) } }
