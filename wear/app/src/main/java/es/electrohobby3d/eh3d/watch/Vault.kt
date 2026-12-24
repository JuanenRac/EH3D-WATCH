// =============================================================================
// EH3D-WATCH - Vault.kt
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
package es.electrohobby3d.eh3d.watch

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Keeps the set-up (address, pin, key of the station, session) sealed with AES-GCM by a key made inside the Android Keystore, which does not leave the watch. The backups of the
 * app are off. A text that cannot be opened is dropped: the watch is set up again.
 */
class Vault(context: Context) : Keeper {
    private val preferences = context.getSharedPreferences("eh3d-watch", Context.MODE_PRIVATE)

    private fun key(): SecretKey {
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (store.getKey(ALIAS, null) as? SecretKey)?.let { return it }
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        generator.init(
            KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).setKeySize(256).build(),
        )
        return generator.generateKey()
    }

    override fun load(): Setup {
        val sealed = preferences.getString(NAME, null) ?: return Setup()
        val plain = runCatching {
            val bytes = Base64.decode(sealed, Base64.NO_WRAP)
            val cipher = Cipher.getInstance(TRANSFORM).apply { init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, bytes, 0, IV_BYTES)) }
            String(cipher.doFinal(bytes, IV_BYTES, bytes.size - IV_BYTES), Charsets.UTF_8)
        }.getOrNull()
        return Setup.fromJson(plain)
    }

    /** False when the watch could not seal it: nothing is written in clear. */
    override fun save(setup: Setup): Boolean = runCatching {
        val cipher = Cipher.getInstance(TRANSFORM).apply { init(Cipher.ENCRYPT_MODE, key()) }
        val sealed = cipher.iv + cipher.doFinal(setup.toJson().toByteArray(Charsets.UTF_8))
        preferences.edit().putString(NAME, Base64.encodeToString(sealed, Base64.NO_WRAP)).apply()
    }.onFailure { preferences.edit().remove(NAME).apply() }.isSuccess

    private companion object {
        const val ALIAS = "eh3d-watch"
        const val NAME = "setup"
        const val TRANSFORM = "AES/GCM/NoPadding"
        const val IV_BYTES = 12
    }
}
