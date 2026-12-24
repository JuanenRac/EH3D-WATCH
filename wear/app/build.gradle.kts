// =============================================================================
// EH3D-WATCH - wear/app/build.gradle.kts
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
plugins { id("com.android.application"); id("org.jetbrains.kotlin.plugin.compose") }

// The version is the one of the manifest of the project, read here so that the two never differ.
val manifest = groovy.json.JsonSlurper().parse(rootProject.file("../eh3d.project.json")) as Map<*, *>
val manifestVersion = manifest["version"] as String
// x.y.z or x.y.z.w as a number that only rises: 0.0.2 is 200
val manifestCode = manifestVersion.split(".").map { it.toInt() }.let { p -> p[0] * 1_000_000 + p[1] * 10_000 + p[2] * 100 + p.getOrElse(3) { 0 } }

android {
    namespace = "es.electrohobby3d.eh3d.watch"
    compileSdk { version = release(37) { minorApiLevel = 1 } }
    defaultConfig {
        applicationId = "es.electrohobby3d.eh3d.watch"
        // Wear OS 3 and later
        minSdk = 30
        targetSdk = 37
        versionCode = manifestCode
        versionName = manifestVersion
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }
    buildFeatures { compose = true }
    // the eight languages of the suite and no other
    androidResources { localeFilters += listOf("en", "es", "de", "fr", "it", "ja", "zh", "pt") }
    // The release is shrunk (R8). It is not signed here: the APK is signed afterwards with the key of the maintainer, kept outside the repository.
    buildTypes { release { isMinifyEnabled = true; isShrinkResources = true; proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro") } }
    lint { warningsAsErrors = true; abortOnError = true; checkDependencies = false; lintConfig = file("lint.xml") }
}

dependencies {
    implementation(platform("androidx.compose:compose-bom:2026.11.01"))
    implementation("androidx.activity:activity-compose:1.12.0")
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.wear.compose:compose-foundation:1.7.2")
    implementation("androidx.wear.compose:compose-material:1.7.2")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.11.0")
    testImplementation("junit:junit:4.13.2")
    // the org.json of Android does nothing in local tests
    testImplementation("org.json:json:20260814")
    androidTestImplementation("androidx.test:runner:1.7.0")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
}
