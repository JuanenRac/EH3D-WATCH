// =============================================================================
// EH3D-WATCH - Controller.kt
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
package es.electrohobby3d.eh3d.watch

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import java.util.Locale
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

sealed interface Screen {
    data object SetUp : Screen
    data object Login : Screen
    data object Machines : Screen
    data object Options : Screen
    /** The question before an order: [machine] is null for the pause of every machine. */
    data class Confirm(val machine: MachineRow?) : Screen
    data class Result(val lines: List<String>) : Screen
}

/** Where the set-up is kept. */
interface Keeper {
    fun load(): Setup
    fun save(setup: Setup): Boolean
}

/** What the screen shows and what it asks of the logic. One request at a time: while one is on its way, the buttons do nothing. */
class Controller(
    private val keeper: Keeper,
    private val scope: CoroutineScope,
    private val io: CoroutineDispatcher = Dispatchers.IO,
    private val lang: () -> String = { Locale.getDefault().toLanguageTag() },
    private val call: (String) -> String,
) {
    var setup by mutableStateOf(keeper.load())
        private set
    var screen: Screen by mutableStateOf(firstScreen(setup))
        private set
    var busy by mutableStateOf(false)
        private set
    var machines by mutableStateOf<List<MachineRow>>(emptyList())
        private set
    var left by mutableStateOf(0)
        private set
    /** The failure of the last request, or null. The list of machines is cleared with it: old states are never shown as current. */
    var failure by mutableStateOf<Reply?>(null)
        private set

    private var renewed = false

    private fun keep(next: Setup) {
        setup = next
        keeper.save(next)
    }

    private fun run(op: Op, extra: Extra = Extra(), then: (Reply) -> Unit) {
        if (busy) return
        busy = true
        failure = null
        scope.launch {
            val request = buildRequest(op, setup, lang(), extra)
            // an order that left is not forgotten because the screen closed
            val reply = withContext(NonCancellable + io) { parseReply(runCatching { call(request) }.getOrDefault("")) }
            reply.token?.let { if (it != setup.token) keep(setup.copy(token = it)) }
            busy = false
            if (!reply.ok) {
                failure = reply
                machines = emptyList()
                left = 0
            }
            then(reply)
        }
    }

    fun resumed() {
        if (screen == Screen.Machines) refresh()
    }

    /** A new set-up: the session of the old one is dropped. */
    fun saveSetup(address: String, pin: String, stationKey: String) {
        if (busy) return
        val next = setup.copy(address = address.trim(), pin = pin.trim(), stationKey = stationKey.trim(), token = "")
        busy = true
        failure = null
        scope.launch {
            val reply = withContext(io) { parseReply(runCatching { call(buildRequest(Op.Check, next, lang())) }.getOrDefault("")) }
            busy = false
            if (reply.ok) {
                keep(next)
                machines = emptyList()
                screen = Screen.Login
            } else {
                failure = reply
            }
        }
    }

    fun login(name: String, password: String) = run(Op.Login, Extra(name = name, password = password)) {
        if (it.ok) {
            screen = Screen.Machines
            refresh()
        }
    }

    fun refresh() = run(Op.Status, Extra(renew = !renewed)) {
        if (it.ok) {
            renewed = true
            machines = it.machines
            left = it.left
        } else if (it.failure == Failure.Session) {
            screen = Screen.Login
        }
    }

    fun askHold(machine: MachineRow) {
        if (!busy && setup.softHold && machine.canHold) screen = Screen.Confirm(machine)
    }

    fun askPauseAll() {
        if (!busy && setup.pauseAll) screen = Screen.Confirm(null)
    }

    /** The person said yes to the question on the screen; nothing is ordered from anywhere else. */
    fun confirm() {
        val question = screen as? Screen.Confirm ?: return
        val machine = question.machine
        val op = if (machine == null) Op.StopAll else Op.Hold
        run(op, Extra(machine = machine?.id.orEmpty(), confirmed = true)) {
            // a failed order has no lines: the screen shows its failure
            screen = if (!it.ok && it.failure == Failure.Session) Screen.Login else Screen.Result(it.lines)
        }
    }

    fun logout() = run(Op.Logout) {
        machines = emptyList()
        keep(setup.copy(token = ""))
        screen = Screen.Login
    }

    fun options() { if (!busy) screen = Screen.Options }

    fun changeSetup() {
        if (busy) return
        failure = null
        screen = Screen.SetUp
    }

    fun switches(softHold: Boolean = setup.softHold, pauseAll: Boolean = setup.pauseAll) = keep(setup.copy(softHold = softHold, pauseAll = pauseAll))

    /** The back gesture; false when there is nowhere to go back to. */
    fun back(): Boolean {
        if (busy) return true
        val to = when (screen) {
            is Screen.Confirm, is Screen.Result, Screen.Options -> if (setup.token.isEmpty()) Screen.Login else Screen.Machines
            Screen.SetUp -> if (!setup.complete) return false else if (setup.token.isEmpty()) Screen.Login else Screen.Machines
            Screen.Login, Screen.Machines -> return false
        }
        failure = null
        screen = to
        if (to == Screen.Machines) refresh()
        return true
    }

    companion object {
        fun firstScreen(setup: Setup): Screen = when {
            !setup.complete -> Screen.SetUp
            setup.token.isEmpty() -> Screen.Login
            else -> Screen.Machines
        }
    }
}
