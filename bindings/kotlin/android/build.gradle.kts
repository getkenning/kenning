// The Android library: the same generated Kotlin as the JVM one, with
// kenning-ffi built by cargo-ndk for the four Android ABIs. Needs the
// Android SDK and NDK, cargo-ndk (cargo install cargo-ndk) and the Rust
// targets (rustup target add aarch64-linux-android armv7-linux-androideabi
// i686-linux-android x86_64-linux-android).

plugins {
    id("com.android.library")
    id("com.vanniktech.maven.publish")
}

val repoRoot: File = rootDir.resolve("../..").canonicalFile
val cargo: String = providers.environmentVariable("CARGO").getOrElse("cargo")
val hostLibrary = rootProject.extra["hostLibrary"] as String

/** A command that writes into a directory AGP chooses (see onVariants). */
abstract class ExecInto : Exec() {
    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty
}

val generateKotlin by tasks.registering(ExecInto::class) {
    description = "Generates the Kotlin bindings from the kenning-ffi library."
    dependsOn(rootProject.tasks.named("cargoBuildHost"))
    workingDir = repoRoot
    // Locals only: the configuration cache cannot keep the script itself.
    val out = outputDir
    val library = "target/release/$hostLibrary"
    executable = cargo
    argumentProviders.add(CommandLineArgumentProvider {
        listOf(
            "run", "-q", "-p", "uniffi-bindgen", "--release", "--locked", "--",
            "generate", library,
            "--language", "kotlin", "--no-format",
            "--out-dir", out.get().asFile.absolutePath,
        )
    })
}

val cargoNdk by tasks.registering(ExecInto::class) {
    description = "Builds kenning-ffi for the Android ABIs (cargo is incremental, so this always runs)."
    outputs.upToDateWhen { false }
    workingDir = repoRoot
    val out = outputDir
    executable = cargo
    argumentProviders.add(CommandLineArgumentProvider {
        listOf(
            "ndk", "-t", "armeabi-v7a", "-t", "arm64-v8a", "-t", "x86", "-t", "x86_64",
            "-o", out.get().asFile.absolutePath,
            "build", "-p", "kenning-ffi", "--release", "--locked",
        )
    })
}

android {
    namespace = "io.github.getkenning.engine"
    compileSdk = 36

    defaultConfig {
        minSdk = 24
        consumerProguardFiles("consumer-rules.pro")
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_11
        targetCompatibility = JavaVersion.VERSION_11
    }
}

androidComponents {
    onVariants { variant ->
        variant.sources.kotlin?.addGeneratedSourceDirectory(generateKotlin, ExecInto::outputDir)
        variant.sources.jniLibs?.addGeneratedSourceDirectory(cargoNdk, ExecInto::outputDir)
    }
}

dependencies {
    // JNA's Android build carries its own native part per ABI.
    api("net.java.dev.jna:jna:5.19.1@aar")
}

mavenPublishing {
    publishToMavenCentral()
    if (providers.gradleProperty("signingInMemoryKey").isPresent) {
        signAllPublications()
    }
    coordinates(artifactId = "kenning-engine-android")
    pom {
        name = "Kenning engine for Android"
    }
}
