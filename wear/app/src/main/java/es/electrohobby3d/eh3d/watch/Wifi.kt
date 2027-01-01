// =============================================================================
// EH3D-WATCH - Wifi.kt
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
package es.electrohobby3d.eh3d.watch

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest

/**
 * Asks the system for the Wi-Fi of the watch and sends the connections of the application through it. Wear OS otherwise carries them through the phone, which
 * may be on another network than the server of the workshop. Not tried on a real watch.
 */
class Wifi(context: Context) : WifiHold {
    private val manager = context.getSystemService(ConnectivityManager::class.java)
    private var asked: ConnectivityManager.NetworkCallback? = null

    override fun hold() {
        if (asked != null) return
        val callback = object : ConnectivityManager.NetworkCallback() {
            override fun onAvailable(network: Network) {
                manager.bindProcessToNetwork(network)
            }

            override fun onLost(network: Network) {
                manager.bindProcessToNetwork(null)
            }
        }
        val request = NetworkRequest.Builder().addTransportType(NetworkCapabilities.TRANSPORT_WIFI).build()
        if (runCatching { manager.requestNetwork(request, callback) }.isSuccess) asked = callback
    }

    override fun release() {
        val callback = asked ?: return
        asked = null
        runCatching { manager.unregisterNetworkCallback(callback) }
        manager.bindProcessToNetwork(null)
    }
}
