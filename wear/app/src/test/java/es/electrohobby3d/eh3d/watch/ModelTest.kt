// =============================================================================
// EH3D-WATCH - ModelTest.kt
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
package es.electrohobby3d.eh3d.watch

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ModelTest {
    private val setup = Setup("https://cm5.local", "ab", "eh3dst_secret", "session", softHold = true)

    @Test
    fun a_set_up_is_kept_and_read_back() {
        assertEquals(setup, Setup.fromJson(setup.toJson()))
        for (damaged in listOf(null, "", "not json")) assertEquals(Setup(), Setup.fromJson(damaged))
    }

    @Test
    fun the_pauses_are_off_unless_switched_on() {
        assertFalse(Setup().softHold)
        assertFalse(Setup.fromJson("{}").pauseAll)
    }

    @Test
    fun the_text_of_a_set_up_shows_no_secret() {
        assertFalse(setup.toString().contains("eh3dst_secret"))
        assertFalse(setup.toString().contains("session"))
    }

    @Test
    fun no_request_starts_or_moves_anything() {
        assertEquals(listOf("check", "find", "login", "status", "hold", "stop_all", "logout"), Op.entries.map { it.word })
    }

    @Test
    fun a_request_carries_the_set_up_and_is_not_confirmed_by_itself() {
        val request = JSONObject(buildRequest(Op.Hold, setup, "es-ES", Extra(machine = "m1")))
        assertEquals("hold", request.getString("op"))
        assertEquals("es-ES", request.getString("lang"))
        assertEquals("m1", request.getString("machine"))
        assertFalse(request.getBoolean("confirmed"))
    }

    @Test
    fun an_answer_is_read_with_its_machines_and_lines() {
        val reply = parseReply("""{"ok":true,"token":"t","machines":[{"id":"m","name":"M","state":"busy 4%","can_hold":true}],"left":2,"lines":["a","b"]}""")
        assertTrue(reply.ok)
        assertEquals("t", reply.token)
        assertEquals(listOf(MachineRow("m", "M", "busy 4%", true)), reply.machines)
        assertEquals(2, reply.left)
        assertEquals(listOf("a", "b"), reply.lines)
    }

    @Test
    fun the_look_by_itself_is_off_unless_one_of_its_times_is_chosen() {
        assertEquals(0, Setup().refreshSeconds)
        assertEquals(30, Setup.fromJson(setup.copy(refreshSeconds = 30).toJson()).refreshSeconds)
        assertEquals(0, Setup.fromJson("""{"refresh_s":1}""").refreshSeconds)
    }

    @Test
    fun a_job_that_waits_and_the_servers_of_a_search_are_read() {
        val reply = parseReply("""{"ok":true,"token":"","machines":[{"id":"m","name":"M","state":"s","waits":"go"},{"id":"n","name":"N","state":"s","waits":null}],"servers":["https://a:443"]}""")
        assertEquals(listOf("go", null), reply.machines.map { it.waits })
        assertEquals(listOf("https://a:443"), reply.servers)
    }

    @Test
    fun a_failure_has_its_kind_and_a_damaged_answer_keeps_the_session() {
        val pin = parseReply("""{"ok":false,"token":"","error":{"kind":"pin","code":"x","message":"m"}}""")
        assertEquals(Failure.Pin, pin.failure)
        assertEquals("", pin.token)
        assertEquals(Failure.Other, parseReply("""{"ok":false,"error":{"kind":"new"}}""").failure)
        for (damaged in listOf("", "[]", "{}")) {
            val reply = parseReply(damaged)
            assertFalse(reply.ok)
            assertNull(reply.token)
        }
    }
}
