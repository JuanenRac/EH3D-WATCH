// =============================================================================
// EH3D-WATCH - ManifestTest.kt
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
package es.electrohobby3d.eh3d.watch

import java.io.File
import org.junit.Assert.assertTrue
import org.junit.Test

class ManifestTest {
    // the server of the workshop is on the local network, and from Android 17 an app that targets it needs the permission to reach it
    @Test
    fun the_permission_of_the_local_network_is_declared() {
        val manifest = File("src/main/AndroidManifest.xml").readText()
        assertTrue(manifest.contains("\"android.permission.ACCESS_LOCAL_NETWORK\""))
    }
}
