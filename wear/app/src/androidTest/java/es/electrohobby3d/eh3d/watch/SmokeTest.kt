// =============================================================================
// EH3D-WATCH - SmokeTest.kt
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
package es.electrohobby3d.eh3d.watch

import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** On an emulator: the application opens, the native library answers and the set-up is sealed and read back. No server is involved. */
@RunWith(AndroidJUnit4::class)
class SmokeTest {
    private val setup = Setup("https://192.0.2.7", "ab".repeat(32), "eh3dst_test")

    @Test
    fun the_application_opens() {
        ActivityScenario.launch(MainActivity::class.java).use { assertTrue(it.state.isAtLeast(androidx.lifecycle.Lifecycle.State.RESUMED)) }
    }

    @Test
    fun the_logic_answers_from_the_native_library() {
        assertTrue(parseReply(Bridge.call(buildRequest(Op.Check, setup, "en"))).ok)
        assertEquals(Failure.Session, parseReply(Bridge.call(buildRequest(Op.Status, setup, "en"))).failure)
    }

    @Test
    fun the_set_up_is_sealed_and_read_back() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val vault = Vault(context)
        assertTrue(vault.save(setup))
        assertEquals(setup, vault.load())
        val kept = context.getSharedPreferences("eh3d-watch", android.content.Context.MODE_PRIVATE).all.values.joinToString()
        assertTrue(!kept.contains("eh3dst_test"))
        vault.save(Setup())
    }
}
