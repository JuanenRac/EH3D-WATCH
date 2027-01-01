// =============================================================================
// EH3D-WATCH - Screens.kt
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
package es.electrohobby3d.eh3d.watch

import android.content.pm.PackageManager
import android.os.Build
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.wear.compose.foundation.lazy.ScalingLazyColumn
import androidx.wear.compose.foundation.lazy.ScalingLazyListScope
import androidx.wear.compose.material.Chip
import androidx.wear.compose.material.ChipDefaults
import androidx.wear.compose.material.MaterialTheme
import androidx.wear.compose.material.Switch
import androidx.wear.compose.material.Text
import androidx.wear.compose.material.ToggleChip
import kotlinx.coroutines.delay

@Composable
fun WatchApp(controller: Controller) {
    MaterialTheme {
        Box(Modifier.fillMaxSize().background(Color.Black)) {
            val screen = controller.screen
            BackHandler(enabled = controller.searching || screen != Screen.Login && screen != Screen.Machines && (screen != Screen.SetUp || controller.setup.complete)) { controller.back() }
            when (screen) {
                Screen.SetUp -> SetUpScreen(controller)
                Screen.Login -> LoginScreen(controller)
                Screen.Machines -> MachinesScreen(controller)
                Screen.Options -> OptionsScreen(controller)
                is Screen.Waiting -> WaitingScreen(controller, screen.machine)
                is Screen.Confirm -> ConfirmScreen(controller, screen.machine)
                is Screen.Result -> ResultScreen(controller, screen.lines)
                Screen.Unanswered -> UnansweredScreen(controller)
            }
        }
    }
}

@Composable
private fun Page(content: ScalingLazyListScope.() -> Unit) {
    ScalingLazyColumn(modifier = Modifier.fillMaxSize(), horizontalAlignment = Alignment.CenterHorizontally, content = content)
}

private fun ScalingLazyListScope.line(text: String, colour: Color = Color.White) {
    item { Text(text, color = colour, textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth().padding(horizontal = 8.dp)) }
}

private fun ScalingLazyListScope.action(text: Int, enabled: Boolean, main: Boolean = false, onClick: () -> Unit) {
    item {
        Chip(
            label = { Text(stringResource(text), maxLines = 3) },
            onClick = onClick,
            enabled = enabled,
            colors = if (main) ChipDefaults.primaryChipColors() else ChipDefaults.secondaryChipColors(),
            modifier = Modifier.fillMaxWidth(),
        )
    }
}

/** What to say about a failure: the ones the person can act on have their own sentence, the rest are the words of the logic. */
private fun ScalingLazyListScope.failure(reply: Reply?, noLocalNetwork: String? = null) {
    if (reply == null) return
    // without the permission of the local network the server cannot be reached, whatever the error says
    if (noLocalNetwork != null && reply.failure == Failure.Link) line(noLocalNetwork, Color(0xFFFF8A65))
    val own = when (reply.failure) {
        Failure.Pin -> R.string.error_pin
        Failure.Setup -> R.string.error_setup
        Failure.Station -> R.string.error_station
        Failure.Credentials -> R.string.error_credentials
        else -> if (reply.message.isEmpty()) R.string.error_other else null
    }
    item {
        Text(own?.let { stringResource(it) } ?: reply.message, color = Color(0xFFFF8A65), textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth().padding(horizontal = 8.dp))
    }
}

private fun ScalingLazyListScope.field(label: Int, value: String, onChange: (String) -> Unit, secret: Boolean = false, type: KeyboardType = KeyboardType.Ascii) {
    item {
        val name = stringResource(label)
        Text(name, color = Color(0xFFFFB000), fontSize = 12.sp)
    }
    item {
        val name = stringResource(label)
        BasicTextField(
            value = value,
            onValueChange = { onChange(it.take(400)) },
            singleLine = true,
            textStyle = TextStyle(color = Color.White, fontSize = 14.sp),
            cursorBrush = SolidColor(Color.White),
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.None, autoCorrectEnabled = false, keyboardType = if (secret) KeyboardType.Password else type),
            visualTransformation = if (secret) PasswordVisualTransformation() else VisualTransformation.None,
            modifier = Modifier.fillMaxWidth().background(Color(0xFF2A2A2A)).padding(10.dp).semantics { contentDescription = name },
        )
    }
}

@Composable
private fun SetUpScreen(controller: Controller) {
    var address by remember { mutableStateOf(controller.setup.address.ifEmpty { "https://" }) }
    var pin by remember { mutableStateOf(controller.setup.pin) }
    var key by remember { mutableStateOf(controller.setup.stationKey) }
    val failed = controller.failure
    val busy = controller.busy
    val title = stringResource(R.string.setup_title)
    val hint = stringResource(R.string.setup_hint)
    val pairHint = stringResource(R.string.setup_pair_hint)
    val none = stringResource(R.string.found_none)
    val found = controller.found
    val noNetwork = localNetworkWarning()
    val working = stringResource(R.string.working)
    val notSaved = stringResource(R.string.not_saved)
    Page {
        line(title)
        line(hint, Color.LightGray)
        line(pairHint, Color.LightGray)
        field(R.string.fingerprint, pin, { pin = it })
        action(R.string.find_server, !busy && pin.isNotBlank()) { controller.find(pin) }
        if (busy) line(working)
        if (controller.unsaved) line(notSaved, Color(0xFFFF8A65))
        if (found != null && found.isEmpty()) line(none)
        found?.forEach { server ->
            item {
                Chip(
                    label = { Text(server, maxLines = 3) },
                    onClick = {
                        address = server
                        if (controller.foundPin.isNotEmpty()) pin = controller.foundPin
                    },
                    enabled = !busy,
                    colors = ChipDefaults.secondaryChipColors(),
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        }
        field(R.string.address, address, { address = it }, type = KeyboardType.Uri)
        field(R.string.station_key, key, { key = it }, secret = true)
        failure(failed, noNetwork)
        action(R.string.save, !busy, main = true) { controller.saveSetup(address, pin, key) }
    }
}

@Composable
private fun LoginScreen(controller: Controller) {
    var name by remember { mutableStateOf("") }
    // kept only while this screen is shown
    var password by remember { mutableStateOf("") }
    val failed = controller.failure
    val busy = controller.busy
    val working = stringResource(R.string.working)
    val noNetwork = localNetworkWarning()
    val notSaved = stringResource(R.string.not_saved)
    Page {
        if (controller.unsaved) line(notSaved, Color(0xFFFF8A65))
        field(R.string.name, name, { name = it })
        field(R.string.password, password, { password = it }, secret = true)
        failure(failed, noNetwork)
        if (busy) line(working)
        action(R.string.log_in, !busy && name.isNotBlank() && password.isNotEmpty(), main = true) {
            controller.login(name, password)
            password = ""
        }
        action(R.string.change_setup, !busy) { controller.changeSetup() }
    }
}

@Composable
private fun MachinesScreen(controller: Controller) {
    val failed = controller.failure
    val busy = controller.busy
    val rows = controller.machines
    val left = controller.left
    val working = stringResource(R.string.working)
    val none = stringResource(R.string.no_machines)
    val hidden = stringResource(R.string.more_hidden, left)
    val waiting = rows.count { it.waits != null }
    val waitingText = stringResource(R.string.waiting_count, waiting)
    val noNetwork = localNetworkWarning()
    val note = controller.note
    // once a second, so that the age on the screen moves
    var second by remember { mutableStateOf(0) }
    LaunchedEffect(Unit) {
        while (true) {
            delay(1000)
            second++
        }
    }
    val age = second.let { controller.ageSeconds() }
    val old = second.let { controller.isOld() }
    val ageText = if (age == null) null else stringResource(if (old) R.string.read_old else R.string.read_age, age.toInt())
    val notSaved = stringResource(R.string.not_saved)
    Page {
        if (busy) line(working)
        if (controller.unsaved) line(notSaved, Color(0xFFFF8A65))
        if (ageText != null && rows.isNotEmpty()) line(ageText, if (old) Color(0xFFFF8A65) else Color.LightGray)
        if (waiting > 0) line(waitingText, Color(0xFFFFB000))
        failure(failed, noNetwork)
        if (!busy && failed == null && rows.isEmpty() && note.isEmpty()) line(none)
        rows.forEach { machine ->
            item {
                Chip(
                    label = { Text(machine.name, maxLines = 2) },
                    secondaryLabel = { Text(machine.state, maxLines = 2) },
                    onClick = { controller.tap(machine) },
                    enabled = !busy,
                    colors = if (machine.waits == null) ChipDefaults.secondaryChipColors() else ChipDefaults.chipColors(backgroundColor = Color(0xFF6B3A00)),
                    modifier = Modifier.fillMaxWidth().alpha(if (old) 0.5f else 1f),
                )
            }
        }
        if (left > 0) line(hidden)
        if (note.isNotEmpty()) line(note, Color(0xFFFFB000))
        if (controller.setup.pauseAll) action(R.string.pause_all, !busy, main = true) { controller.askPauseAll() }
        action(R.string.refresh, !busy) { controller.refresh() }
        action(R.string.options, !busy) { controller.options() }
    }
}

@Composable
private fun OptionsScreen(controller: Controller) {
    val busy = controller.busy
    val setup = controller.setup
    Page {
        item {
            ToggleChip(
                checked = setup.softHold,
                onCheckedChange = { controller.switches(softHold = it) },
                label = { Text(stringResource(R.string.soft_hold_switch), maxLines = 3) },
                toggleControl = { Switch(checked = setup.softHold) },
                modifier = Modifier.fillMaxWidth(),
            )
        }
        item {
            ToggleChip(
                checked = setup.pauseAll,
                onCheckedChange = { controller.switches(pauseAll = it) },
                label = { Text(stringResource(R.string.pause_all_switch), maxLines = 3) },
                toggleControl = { Switch(checked = setup.pauseAll) },
                modifier = Modifier.fillMaxWidth(),
            )
        }
        item {
            val every = setup.refreshSeconds
            val choices = Setup.REFRESH_CHOICES
            Chip(
                label = { Text(if (every == 0) stringResource(R.string.refresh_off) else stringResource(R.string.refresh_every, every), maxLines = 3) },
                onClick = { controller.refreshEvery(choices[(choices.indexOf(every) + 1) % choices.size]) },
                enabled = !busy,
                colors = ChipDefaults.secondaryChipColors(),
                modifier = Modifier.fillMaxWidth(),
            )
        }
        item {
            val after = setup.staleSeconds
            val choices = Setup.STALE_CHOICES
            Chip(
                label = { Text(stringResource(R.string.stale_after, after), maxLines = 3) },
                onClick = { controller.staleAfter(choices[(choices.indexOf(after) + 1) % choices.size]) },
                enabled = !busy,
                colors = ChipDefaults.secondaryChipColors(),
                modifier = Modifier.fillMaxWidth(),
            )
        }
        item {
            ToggleChip(
                checked = setup.useWifi,
                onCheckedChange = { controller.wifiSwitch(it) },
                label = { Text(stringResource(R.string.use_wifi_switch), maxLines = 3) },
                toggleControl = { Switch(checked = setup.useWifi) },
                modifier = Modifier.fillMaxWidth(),
            )
        }
        action(R.string.log_out, !busy && setup.token.isNotEmpty()) { controller.logout() }
        action(R.string.change_setup, !busy) { controller.changeSetup() }
        action(R.string.back, !busy) { controller.back() }
    }
}

@Composable
private fun ConfirmScreen(controller: Controller, machine: MachineRow?) {
    val busy = controller.busy
    val question = if (machine == null) stringResource(R.string.confirm_all) else stringResource(R.string.confirm_hold, machine.name)
    val working = stringResource(R.string.working)
    Page {
        line(question)
        if (busy) line(working)
        action(R.string.confirm, !busy, main = true) { controller.confirm() }
        action(R.string.cancel, !busy) { controller.back() }
    }
}

/** A job that waits for the operator: what it waits for, and its pause when that is switched on. The question itself is answered only at the machine. */
@Composable
private fun WaitingScreen(controller: Controller, machine: MachineRow) {
    Page {
        line(machine.name)
        line(machine.state, Color(0xFFFFB000))
        line(machine.waits.orEmpty())
        if (controller.setup.softHold && machine.canHold) action(R.string.pause_job, !controller.busy, main = true) { controller.askHold(machine) }
        action(R.string.back, true) { controller.back() }
    }
}

@Composable
private fun ResultScreen(controller: Controller, lines: List<String>) {
    val failed = controller.failure
    Page {
        failure(failed)
        lines.forEach { line(it) }
        action(R.string.back, true) { controller.back() }
    }
}

@Composable
private fun UnansweredScreen(controller: Controller) {
    val text = stringResource(R.string.order_unanswered)
    Page {
        line(text, Color(0xFFFF8A65))
        action(R.string.back, true) { controller.seenUnanswered() }
    }
}

/** The sentence to add to a failure of the link while the permission of the local network is missing, or null. */
@Composable
private fun localNetworkWarning(): String? {
    val context = LocalContext.current
    val granted = context.checkSelfPermission(LocalNetwork.PERMISSION) == PackageManager.PERMISSION_GRANTED
    val text = stringResource(R.string.no_local_network)
    return if (LocalNetwork.missing(Build.VERSION.SDK_INT, granted)) text else null
}
