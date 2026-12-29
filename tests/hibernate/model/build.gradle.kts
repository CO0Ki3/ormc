plugins { `java-library` }
dependencies {
    api("com.querydsl:querydsl-jpa:5.1.0:jakarta")
    api("jakarta.persistence:jakarta.persistence-api:3.1.0")
    api("org.hibernate.orm:hibernate-core:6.6.4.Final")
    annotationProcessor("com.querydsl:querydsl-apt:5.1.0:jakarta")
    annotationProcessor("jakarta.persistence:jakarta.persistence-api:3.1.0")
}
