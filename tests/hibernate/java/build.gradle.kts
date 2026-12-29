plugins { `java-library` }
dependencies {
    implementation(project(":model"))
    api("org.springframework.data:spring-data-jpa:3.4.13")
}
