import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    kotlin("jvm")
    id("com.vanniktech.maven.publish")
}

val generateKotlin = rootProject.tasks.named("generateKotlin")
val hostJnaPrefix = rootProject.extra["hostJnaPrefix"] as String
val hostLibraryFile = rootProject.extra["hostLibraryFile"] as File

// The native libraries in the jar, in JNA's folders (win32-x86-64/...).
// A release passes -Pkenning.natives=<dir> with one folder per platform,
// built on each; otherwise the jar carries only this machine's.
val nativesDir = providers.gradleProperty("kenning.natives")

val hostNatives by tasks.registering(Copy::class) {
    dependsOn(rootProject.tasks.named("cargoBuildHost"))
    from(hostLibraryFile)
    into(layout.buildDirectory.dir("natives/$hostJnaPrefix"))
}

sourceSets {
    main {
        kotlin.srcDir(generateKotlin)
        resources.srcDir(
            if (nativesDir.isPresent) {
                files(nativesDir)
            } else {
                files(layout.buildDirectory.dir("natives")).builtBy(hostNatives)
            },
        )
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_11
        // The generated code is UniFFI's, not ours to tidy.
        suppressWarnings = true
    }
}

java {
    sourceCompatibility = JavaVersion.VERSION_11
    targetCompatibility = JavaVersion.VERSION_11
}

dependencies {
    api("net.java.dev.jna:jna:5.19.1")
    testImplementation(kotlin("test"))
    testImplementation("org.tomlj:tomlj:2.2.0")
    testRuntimeOnly("org.junit.platform:junit-platform-launcher")
}

tasks.test {
    useJUnitPlatform()
    systemProperty("kenning.corpus", rootDir.resolve("../../spec/corpus/lookalikes.toml").canonicalPath)
}

mavenPublishing {
    publishToMavenCentral()
    if (providers.gradleProperty("signingInMemoryKey").isPresent) {
        signAllPublications()
    }
    coordinates(artifactId = "kenning-engine-jvm")
    pom {
        name = "Kenning engine for the JVM"
    }
}
