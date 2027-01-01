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
import kotlinx.coroutines.Job
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

sealed interface Screen {
    data object SetUp : Screen
    data object Login : Screen
    data object Machines : Screen
    data object Options : Screen
    /** A job that waits for the operator at the machine: only told, nothing can be ordered from here. */
    data class Waiting(val machine: MachineRow) : Screen
    /** The question before an order: [machine] is null for the pause of every machine. */
    data class Confirm(val machine: MachineRow?) : Screen
    data class Result(val lines: List<String>) : Screen
    /** An order left and the application ended before its answer: it is not known whether the machines were paused. */
    data object Unanswered : Screen
}

/** Where the set-up is kept. */
interface Keeper {
    fun load(): Setup
    fun save(setup: Setup): Boolean
}

/** The Wi-Fi of the watch, asked for while it is wanted and given back when it is not. */
interface WifiHold {
    fun hold()
    fun release()
}

private object NoWifi : WifiHold {
    override fun hold() {}
    override fun release() {}
}

/** What the screen shows and what it asks of the logic. One request at a time: while one is on its way, the buttons do nothing. */
class Controller(
    private val keeper: Keeper,
    private val scope: CoroutineScope,
    private val io: CoroutineDispatcher = Dispatchers.IO,
    private val lang: () -> String = { Locale.getDefault().toLanguageTag() },
    private val wait: suspend (Long) -> Unit = { delay(it) },
    /** Milliseconds that only rise; the watch gives the ones that also run while it sleeps. */
    private val now: () -> Long = { System.nanoTime() / 1_000_000 },
    private val wifi: WifiHold = NoWifi,
    private val call: (String) -> String,
) {
    var setup by mutableStateOf(keeper.load())
        private set
    var screen: Screen by mutableStateOf(if (setup.pendingOrder) Screen.Unanswered else firstScreen(setup))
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

    /** The servers that proved the pin in the last search, or null when there was none. */
    var found by mutableStateOf<List<String>?>(null)
        private set

    /** The pin to write when one of [found] is chosen, or empty. */
    var foundPin by mutableStateOf("")
        private set

    /** Whether a search is on its way; the back gesture gives it up. */
    var searching by mutableStateOf(false)
        private set

    /** Counts the searches, so that the answer of one that was given up is dropped. */
    private var searches = 0

    /** The watch could not seal the set-up: it is used while the application is open and asked for again afterwards. */
    var unsaved by mutableStateOf(false)
        private set

    /** What the last read of the machines left out, or empty. */
    var note by mutableStateOf("")
        private set

    private var readAt by mutableStateOf<Long?>(null)

    /** Seconds since the machines on the screen were read, or null when none were. */
    fun ageSeconds(): Long? = readAt?.let { (now() - it) / 1000 }

    /** Whether what is on the screen is too old to be taken as the state of now. */
    fun isOld(): Boolean = (ageSeconds() ?: 0) >= setup.staleSeconds

    private fun show(reply: Reply) {
        machines = reply.machines
        left = reply.left
        note = reply.note
        readAt = if (reply.ok) now() else null
    }

    private var renewedAt: Long? = null
    private var open = false
    private var ticking: Job? = null

    /** Counts the requests of the person, so that the answer of a look by itself that started before one is dropped. */
    private var asked = 0

    private fun keep(next: Setup) {
        setup = next
        unsaved = !keeper.save(next)
    }

    private fun run(op: Op, extra: Extra = Extra(), then: (Reply) -> Unit) {
        if (busy) return
        asked++
        busy = true
        failure = null
        val order = op == Op.Hold || op == Op.StopAll
        // written before it leaves: if the application ends before the answer, the next start says so
        if (order) keep(setup.copy(pendingOrder = true))
        scope.launch {
            // an order that left is not forgotten because the screen closed: neither the call nor what is done with its answer is cancelled
            withContext(NonCancellable) {
                val request = buildRequest(op, setup, lang(), extra)
                val reply = withContext(io) { parseReply(runCatching { call(request) }.getOrDefault("")) }
                reply.token?.let { if (it != setup.token) keep(setup.copy(token = it)) }
                if (order) keep(setup.copy(pendingOrder = false))
                busy = false
                if (!reply.ok) {
                    failure = reply
                    machines = emptyList()
                    left = 0
                    note = ""
                    readAt = null
                }
                then(reply)
            }
        }
    }

    fun resumed() {
        open = true
        holdWifi()
        if (screen == Screen.Machines) refresh()
        tick()
    }

    /** The application is no longer in front: nothing is asked by itself until it is again. */
    fun paused() {
        open = false
        holdWifi()
        tick()
    }

    private fun holdWifi() {
        if (open && setup.useWifi) wifi.hold() else wifi.release()
    }

    fun wifiSwitch(on: Boolean) {
        keep(setup.copy(useWifi = on))
        holdWifi()
    }

    fun staleAfter(seconds: Int) {
        if (seconds in Setup.STALE_CHOICES) keep(setup.copy(staleSeconds = seconds))
    }

    /** The person has read that an order got no answer. */
    fun seenUnanswered() {
        keep(setup.copy(pendingOrder = false))
        screen = firstScreen(setup)
        if (screen == Screen.Machines) refresh()
    }

    fun refreshEvery(seconds: Int) {
        if (seconds !in Setup.REFRESH_CHOICES) return
        keep(setup.copy(refreshSeconds = seconds))
        tick()
    }

    private fun tick() {
        ticking?.cancel()
        val every = setup.refreshSeconds
        if (!open || every == 0) return
        ticking = scope.launch {
            while (true) {
                wait(every * 1000L)
                lookAgain()
            }
        }
    }

    /** One look by itself: only while the list is shown, never at the same time as a request of the person, and it sends no order. */
    private suspend fun lookAgain() {
        if (busy || screen != Screen.Machines) return
        val mine = asked
        val request = buildRequest(Op.Status, setup, lang())
        val reply = withContext(io) { parseReply(runCatching { call(request) }.getOrDefault("")) }
        if (mine != asked || busy || screen != Screen.Machines) return
        reply.token?.let { if (it != setup.token) keep(setup.copy(token = it)) }
        failure = if (reply.ok) null else reply
        show(reply)
        if (reply.failure == Failure.Session) screen = Screen.Login
    }

    /** Looks for the servers that prove the pin written in the set-up; nothing of the person or of the station is sent. */
    fun find(pin: String) {
        if (busy || pin.isBlank()) return
        busy = true
        failure = null
        found = null
        foundPin = ""
        searching = true
        val mine = ++searches
        scope.launch {
            val request = buildRequest(Op.Find, Setup(pin = pin.trim()), lang())
            val reply = withContext(io) { parseReply(runCatching { call(request) }.getOrDefault("")) }
            if (mine != searches) return@launch
            searching = false
            busy = false
            if (reply.ok) {
                foundPin = reply.pin
                found = reply.servers
            } else {
                failure = reply
            }
        }
    }

    /** A new set-up: the session of the old one is dropped. */
    fun saveSetup(address: String, pin: String, stationKey: String) {
        if (busy) return
        val next = setup.copy(address = address.trim(), pin = pin.trim(), stationKey = stationKey.trim(), token = "")
        asked++
        busy = true
        failure = null
        scope.launch {
            val reply = withContext(io) { parseReply(runCatching { call(buildRequest(Op.Check, next, lang())) }.getOrDefault("")) }
            // the session of the old set-up is closed on its server; a server that cannot be reached does not hold the new set-up back
            if (reply.ok && setup.token.isNotEmpty()) {
                val out = buildRequest(Op.Logout, setup, lang())
                withContext(io) { runCatching { call(out) } }
            }
            busy = false
            if (reply.ok) {
                keep(next)
                machines = emptyList()
                note = ""
                readAt = null
                found = null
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

    /** A session lasts some hours on the server and the application may live longer: it is renewed again when the last renewal is old. */
    fun refresh() {
        val due = renewedAt.let { it == null || now() - it >= RENEW_AFTER_MS }
        run(Op.Status, Extra(renew = due)) {
            if (it.ok) {
                if (due) renewedAt = now()
                show(it)
            } else if (it.failure == Failure.Session) {
                screen = Screen.Login
            }
        }
    }

    /** A machine of the list was touched: a job that waits is told, with its pause on that screen; a running one is offered its pause when that is switched on. */
    fun tap(machine: MachineRow) {
        if (machine.waits == null) askHold(machine) else if (!busy) screen = Screen.Waiting(machine)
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
        // the job that was on the screen goes with the order: another one is not paused in its place
        run(op, Extra(machine = machine?.id.orEmpty(), confirmed = true, job = machine?.job.orEmpty())) {
            // a failed order has no lines: the screen shows its failure
            screen = if (!it.ok && it.failure == Failure.Session) Screen.Login else Screen.Result(it.lines)
        }
    }

    fun logout() = run(Op.Logout) {
        machines = emptyList()
        note = ""
        readAt = null
        keep(setup.copy(token = ""))
        screen = Screen.Login
    }

    fun options() { if (!busy) screen = Screen.Options }

    fun changeSetup() {
        if (busy) return
        failure = null
        found = null
        screen = Screen.SetUp
    }

    fun switches(softHold: Boolean = setup.softHold, pauseAll: Boolean = setup.pauseAll) = keep(setup.copy(softHold = softHold, pauseAll = pauseAll))

    /** The back gesture; false when there is nowhere to go back to. */
    fun back(): Boolean {
        if (searching) {
            searches++
            searching = false
            busy = false
            return true
        }
        if (busy) return true
        if (screen == Screen.Unanswered) {
            seenUnanswered()
            return true
        }
        val to = when (screen) {
            is Screen.Confirm, is Screen.Result, is Screen.Waiting, Screen.Options -> if (setup.token.isEmpty()) Screen.Login else Screen.Machines
            Screen.SetUp -> if (!setup.complete) return false else if (setup.token.isEmpty()) Screen.Login else Screen.Machines
            Screen.Login, Screen.Machines, Screen.Unanswered -> return false
        }
        failure = null
        screen = to
        if (to == Screen.Machines) refresh()
        return true
    }

    companion object {
        private const val RENEW_AFTER_MS = 3_600_000L

        fun firstScreen(setup: Setup): Screen = when {
            !setup.complete -> Screen.SetUp
            setup.token.isEmpty() -> Screen.Login
            else -> Screen.Machines
        }
    }
}
