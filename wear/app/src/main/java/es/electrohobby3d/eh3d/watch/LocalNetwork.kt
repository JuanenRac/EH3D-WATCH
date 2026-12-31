// =============================================================================
// EH3D-WATCH - LocalNetwork.kt
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
package es.electrohobby3d.eh3d.watch

/** The permission of the local network: from Android 17 (API 37) an app that targets it cannot reach a device of the Wi-Fi without it, and the server of the workshop is one. */
object LocalNetwork {
    const val PERMISSION = "android.permission.ACCESS_LOCAL_NETWORK"
    const val SINCE_SDK = 37

    /** True when the system asks for the permission and it has not been given. */
    fun missing(sdk: Int, granted: Boolean): Boolean = sdk >= SINCE_SDK && !granted
}
