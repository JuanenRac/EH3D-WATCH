// =============================================================================
// EH3D-WATCH - ControllerTest.kt
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
package es.electrohobby3d.eh3d.watch

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ControllerTest {
    private class Memory(var kept: Setup) : Keeper {
        override fun load() = kept
        override fun save(setup: Setup): Boolean { kept = setup; return true }
    }

    private val asked = mutableListOf<JSONObject>()

    private fun controller(setup: Setup, answer: (String) -> String = { """{"ok":true,"token":"t","machines":[],"lines":["done"]}""" }) =
        Controller(Memory(setup), CoroutineScope(Dispatchers.Unconfined), Dispatchers.Unconfined, { "en" }) { text ->
            asked += JSONObject(text)
            answer(asked.last().getString("op"))
        }

    private val ready = Setup("https://cm5.local", "ab", "key", "t")
    private val machine = MachineRow("m1", "M", "busy", true)

    @Test
    fun the_first_screen_is_what_is_missing() {
        assertEquals(Screen.SetUp, controller(Setup()).screen)
        assertEquals(Screen.Login, controller(ready.copy(token = "")).screen)
        assertEquals(Screen.Machines, controller(ready).screen)
    }

    @Test
    fun an_order_that_is_switched_off_cannot_even_be_asked() {
        val c = controller(ready)
        c.askHold(machine)
        c.askPauseAll()
        c.confirm()
        assertEquals(Screen.Machines, c.screen)
        assertTrue(asked.isEmpty())
    }

    @Test
    fun an_order_leaves_only_after_the_confirmation_and_cancel_sends_nothing() {
        val c = controller(ready.copy(softHold = true, pauseAll = true))
        c.askPauseAll()
        assertTrue(asked.isEmpty())
        c.back()
        assertTrue(asked.none { it.getString("op") == "stop_all" })
        c.askHold(machine)
        c.confirm()
        val hold = asked.last()
        assertEquals("hold", hold.getString("op"))
        assertEquals("m1", hold.getString("machine"))
        assertTrue(hold.getBoolean("confirmed"))
        assertEquals(Screen.Result(listOf("done")), c.screen)
    }

    @Test
    fun a_forgotten_session_goes_back_to_the_login() {
        val c = controller(ready) { """{"ok":false,"token":"","error":{"kind":"session","message":"m"}}""" }
        c.refresh()
        assertEquals(Screen.Login, c.screen)
        assertEquals("", c.setup.token)
    }

    @Test
    fun a_new_set_up_drops_the_session_and_a_refused_one_is_not_kept() {
        val c = controller(ready) { """{"ok":false,"token":"","error":{"kind":"setup","message":"m"}}""" }
        c.changeSetup()
        c.saveSetup("http://x", "ab", "key")
        assertEquals("https://cm5.local", c.setup.address)
        assertEquals(Screen.SetUp, c.screen)
        val good = controller(ready)
        good.saveSetup("https://other", "cd", "key2")
        assertEquals("", good.setup.token)
        assertEquals(Screen.Login, good.screen)
    }
}
