// =============================================================================
// EH3D-WATCH - Model.kt
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
package es.electrohobby3d.eh3d.watch

import org.json.JSONException
import org.json.JSONObject

/** What the watch keeps between uses, sealed. The password is never part of it. */
data class Setup(
    val address: String = "",
    val pin: String = "",
    val stationKey: String = "",
    val token: String = "",
    val softHold: Boolean = false,
    val pauseAll: Boolean = false,
    /** Seconds between two looks at the machines while the application is open; 0 is off. */
    val refreshSeconds: Int = 0,
    /** Seconds after which what was read is marked as old. */
    val staleSeconds: Int = 60,
    /** Whether the watch asks for its own Wi-Fi while the application is in front, instead of the link through the phone. Off to start with. */
    val useWifi: Boolean = false,
    /** An order left and its answer was not seen yet. */
    val pendingOrder: Boolean = false,
) {
    /** Never shows the key or the session. */
    override fun toString() = "Setup(address=$address, softHold=$softHold, pauseAll=$pauseAll, refreshSeconds=$refreshSeconds, staleSeconds=$staleSeconds, useWifi=$useWifi)"

    fun toJson(): String = JSONObject()
        .put("address", address).put("pin", pin).put("station_key", stationKey).put("token", token)
        .put("soft_hold", softHold).put("pause_all", pauseAll).put("refresh_s", refreshSeconds)
        .put("stale_s", staleSeconds).put("use_wifi", useWifi).put("pending_order", pendingOrder).toString()

    val complete: Boolean get() = address.isNotBlank() && pin.isNotBlank() && stationKey.isNotBlank()

    companion object {
        /** The times that can be chosen for the look by itself; 0 is off, the value it starts with. */
        val REFRESH_CHOICES = listOf(0, 15, 30, 60)

        /** The ages after which what was read can be marked as old, in seconds. */
        val STALE_CHOICES = listOf(30, 60, 120, 300)

        /** The kept set-up, or an empty one (with the pauses off) when it is damaged. */
        fun fromJson(text: String?): Setup = try {
            val j = JSONObject(text.orEmpty())
            Setup(j.optString("address"), j.optString("pin"), j.optString("station_key"), j.optString("token"), j.optBoolean("soft_hold", false), j.optBoolean("pause_all", false), j.optInt("refresh_s", 0).takeIf { it in REFRESH_CHOICES } ?: 0,
                j.optInt("stale_s", 60).takeIf { it in STALE_CHOICES } ?: 60, j.optBoolean("use_wifi", false), j.optBoolean("pending_order", false))
        } catch (_: JSONException) {
            Setup()
        }
    }
}

/** The requests the application makes; there is none that starts, resumes or moves anything. */
enum class Op(val word: String) { Check("check"), Find("find"), Login("login"), Status("status"), Hold("hold"), StopAll("stop_all"), Logout("logout") }

data class Extra(val name: String = "", val password: String = "", val machine: String = "", val confirmed: Boolean = false, val renew: Boolean = false, val job: String = "")

fun buildRequest(op: Op, setup: Setup, lang: String, extra: Extra = Extra()): String = JSONObject()
    .put("op", op.word).put("lang", lang)
    .put("address", setup.address.trim()).put("pin", setup.pin.trim()).put("station_key", setup.stationKey.trim()).put("token", setup.token)
    .put("soft_hold", setup.softHold).put("pause_all", setup.pauseAll)
    .put("name", extra.name).put("password", extra.password).put("machine", extra.machine)
    .put("confirmed", extra.confirmed).put("renew", extra.renew).put("job", extra.job)
    .toString()

/** [waits] is the sentence of a job that waits for the operator at the machine, or null; there is no order for such a job. */
data class MachineRow(val id: String, val name: String, val state: String, val canHold: Boolean, val waits: String? = null, val job: String = "")

/** The kind of a failure, as the logic names it. */
enum class Failure { Pin, Link, Session, Credentials, Station, Setup, Other }

data class Reply(
    val ok: Boolean,
    /** The session to keep from now on; empty when there is none, null when the answer could not be read (what is kept stays). */
    val token: String?,
    val failure: Failure? = null,
    val message: String = "",
    val machines: List<MachineRow> = emptyList(),
    val left: Int = 0,
    val lines: List<String> = emptyList(),
    /** The addresses of the servers that proved the pin, of a search. */
    val servers: List<String> = emptyList(),
    /** What was left out of the list of machines, or empty. */
    val note: String = "",
    /** The pin to keep with an address chosen from a search, or empty. */
    val pin: String = "",
)

fun parseReply(text: String): Reply = try {
    val j = JSONObject(text)
    val ok = j.getBoolean("ok")
    val error = j.optJSONObject("error")
    val machines = j.optJSONArray("machines")
    val lines = j.optJSONArray("lines")
    val servers = j.optJSONArray("servers")
    Reply(
        ok = ok,
        token = if (j.has("token")) j.getString("token") else null,
        failure = if (ok) null else Failure.entries.firstOrNull { it.name.equals(error?.optString("kind"), ignoreCase = true) } ?: Failure.Other,
        message = error?.optString("message").orEmpty(),
        machines = (0 until (machines?.length() ?: 0)).map { machines!!.getJSONObject(it) }
            .map { MachineRow(it.getString("id"), it.getString("name"), it.getString("state"), it.optBoolean("can_hold", false), if (it.isNull("waits")) null else it.getString("waits"), it.optString("job")) },
        left = j.optInt("left", 0),
        lines = (0 until (lines?.length() ?: 0)).map { lines!!.getString(it) },
        servers = (0 until (servers?.length() ?: 0)).map { servers!!.getString(it) },
        note = j.optString("note"),
        pin = j.optString("pin"),
    )
} catch (_: JSONException) {
    Reply(ok = false, token = null, failure = Failure.Other)
}
