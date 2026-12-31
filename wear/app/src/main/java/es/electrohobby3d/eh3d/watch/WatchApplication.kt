// =============================================================================
// EH3D-WATCH - WatchApplication.kt
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
package es.electrohobby3d.eh3d.watch

import android.app.Application
import android.os.SystemClock
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob

/** Holds the controller for as long as the process lives, so that an order on its way keeps its answer when the screen is closed or made again. */
class WatchApplication : Application() {
    val controller: Controller by lazy {
        Controller(
            Vault(this), CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate),
            now = { SystemClock.elapsedRealtime() }, wifi = Wifi(this),
        ) { Bridge.call(it) }
    }
}
