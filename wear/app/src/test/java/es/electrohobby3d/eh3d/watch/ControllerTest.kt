// =============================================================================
// EH3D-WATCH - ControllerTest.kt
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
package es.electrohobby3d.eh3d.watch

import kotlin.coroutines.CoroutineContext
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.cancel
import kotlinx.coroutines.channels.Channel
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

    /** A controller whose times pass only when the test says so: each thing sent to [time] ends one wait. */
    private fun timed(setup: Setup, time: Channel<Unit>) =
        Controller(Memory(setup), CoroutineScope(Dispatchers.Unconfined), Dispatchers.Unconfined, { "en" }, { time.receive() }) { text ->
            asked += JSONObject(text)
            """{"ok":true,"token":"t","machines":[]}"""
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
    fun a_job_that_waits_is_told_and_its_pause_can_be_asked() {
        val c = controller(ready.copy(softHold = true))
        val waits = machine.copy(waits = "go")
        c.tap(waits)
        assertEquals(Screen.Waiting(waits), c.screen)
        assertTrue(asked.isEmpty())
        c.askHold(waits)
        assertEquals(Screen.Confirm(waits), c.screen)
        c.confirm()
        assertEquals("hold", asked.last().getString("op"))
        assertEquals("m1", asked.last().getString("machine"))
    }

    @Test
    fun the_answer_of_an_order_is_kept_when_the_scope_is_cancelled_on_the_way() {
        val scope = CoroutineScope(Dispatchers.Unconfined + Job())
        val memory = Memory(ready.copy(softHold = true))
        // another dispatcher than the one of the scope, as on the watch
        val other = object : CoroutineDispatcher() {
            override fun dispatch(context: CoroutineContext, block: Runnable) = block.run()
        }
        val c = Controller(memory, scope, other, { "en" }) {
            scope.cancel()
            """{"ok":true,"token":"renewed","lines":["done"]}"""
        }
        c.askHold(machine)
        c.confirm()
        assertEquals("renewed", memory.kept.token)
        assertEquals(Screen.Result(listOf("done")), c.screen)
    }

    @Test
    fun the_machines_are_looked_at_again_only_when_chosen_and_in_front() {
        val time = Channel<Unit>(Channel.UNLIMITED)
        val off = timed(ready, time)
        off.resumed()
        time.trySend(Unit)
        assertEquals(1, asked.size)

        val c = timed(ready.copy(refreshSeconds = 15), Channel<Unit>(Channel.UNLIMITED).also { it.trySend(Unit) })
        asked.clear()
        c.resumed()
        // the look of coming to the front and the one of the time that passed; neither is an order
        assertEquals(listOf("status", "status"), asked.map { it.getString("op") })
        c.paused()
        c.options()
        c.refreshEvery(30)
        assertEquals(30, c.setup.refreshSeconds)
        assertEquals(2, asked.size)
    }

    @Test
    fun a_search_sends_only_the_pin_and_keeps_the_session() {
        val c = controller(ready) { """{"ok":true,"token":"","servers":["https://a:443"]}""" }
        c.changeSetup()
        c.find("  ")
        assertTrue(asked.isEmpty())
        c.find("ab")
        assertEquals("find", asked.last().getString("op"))
        assertEquals("", asked.last().getString("station_key"))
        assertEquals("", asked.last().getString("token"))
        assertEquals(listOf("https://a:443"), c.found)
        assertEquals("t", c.setup.token)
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
