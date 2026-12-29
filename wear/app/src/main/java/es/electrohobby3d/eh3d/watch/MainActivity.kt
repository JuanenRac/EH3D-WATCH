// =============================================================================
// EH3D-WATCH - MainActivity.kt
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
package es.electrohobby3d.eh3d.watch

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.lifecycle.lifecycleScope

class MainActivity : ComponentActivity() {
    private lateinit var controller: Controller

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // a button covered by another app is not pressed through it
        window.decorView.filterTouchesWhenObscured = true
        controller = Controller(Vault(applicationContext), lifecycleScope) { Bridge.call(it) }
        setContent { WatchApp(controller) }
    }

    override fun onResume() {
        super.onResume()
        controller.resumed()
    }

    override fun onPause() {
        controller.paused()
        super.onPause()
    }
}
