// Tasks both libraries share: build kenning-ffi for this machine and
// generate the Kotlin bindings from it with the workspace's uniffi-bindgen.
// The generated code is the same for the JVM and Android; only the native
// libraries packed with it differ.

import org.gradle.internal.os.OperatingSystem

// Versions in one place, for both libraries, so AGP and Kotlin load in one
// class loader.
plugins {
    kotlin("jvm") version "2.5.0" apply false
    id("com.android.library") version "9.5.3" apply false
    id("com.vanniktech.maven.publish") version "0.37.0" apply false
}

val repoRoot: File = rootDir.resolve("../..").canonicalFile
val cargo: String = providers.environmentVariable("CARGO").getOrElse("cargo")

val os: OperatingSystem = OperatingSystem.current()
val hostLibrary: String = os.getSharedLibraryName("kenning_ffi")

/** JNA's folder name for this machine, where it looks on the classpath. */
val hostJnaPrefix: String = run {
    val arch = when (val a = System.getProperty("os.arch")) {
        "amd64", "x86_64" -> "x86-64"
        "aarch64", "arm64" -> "aarch64"
        else -> error("no JNA prefix for os.arch $a")
    }
    when {
        os.isWindows -> "win32-$arch"
        os.isMacOsX -> "darwin-$arch"
        else -> "linux-$arch"
    }
}

extra["hostLibrary"] = hostLibrary
extra["hostJnaPrefix"] = hostJnaPrefix
extra["hostLibraryFile"] = repoRoot.resolve("target/release/$hostLibrary")

val cargoBuildHost by tasks.registering(Exec::class) {
    description = "Builds kenning-ffi for this machine (cargo is incremental, so this always runs)."
    workingDir = repoRoot
    commandLine(cargo, "build", "-p", "kenning-ffi", "--release", "--locked")
}

val generateKotlin by tasks.registering(Exec::class) {
    description = "Generates the Kotlin bindings from the kenning-ffi library."
    dependsOn(cargoBuildHost)
    val out = layout.buildDirectory.dir("generated/uniffi/kotlin")
    outputs.dir(out)
    workingDir = repoRoot
    doFirst { out.get().asFile.deleteRecursively() }
    commandLine(
        cargo, "run", "-q", "-p", "uniffi-bindgen", "--release", "--locked", "--",
        "generate", "target/release/$hostLibrary",
        "--language", "kotlin", "--no-format",
        "--out-dir", out.get().asFile.absolutePath,
    )
}
