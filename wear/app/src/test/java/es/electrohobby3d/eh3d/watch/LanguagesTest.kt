// =============================================================================
// EH3D-WATCH - LanguagesTest.kt
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
package es.electrohobby3d.eh3d.watch

import java.io.File
import javax.xml.parsers.DocumentBuilderFactory
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.w3c.dom.Element

class LanguagesTest {
    private fun strings(folder: String): Map<String, String> {
        val file = File("src/main/res/$folder/strings.xml")
        val nodes = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(file).getElementsByTagName("string")
        return (0 until nodes.length).map { nodes.item(it) as Element }
            .filter { it.getAttribute("translatable") != "false" }
            .associate { it.getAttribute("name") to it.textContent }
    }

    // the folder of each language and the words of "emergency" its questions must hold
    private val languages = mapOf(
        "values" to "emergency", "values-es" to "emergencia", "values-de" to "Nothalt", "values-fr" to "d\\'urgence",
        "values-it" to "emergenza", "values-ja" to "非常停止", "values-zh" to "紧急停止", "values-pt" to "emergência",
    )

    @Test
    fun the_eight_languages_have_every_sentence() {
        val english = strings("values")
        for (folder in languages.keys) {
            val texts = strings(folder)
            assertEquals(folder, english.keys, texts.keys)
            assertTrue(folder, texts.values.all { it.isNotBlank() })
        }
    }

    @Test
    fun every_question_before_an_order_says_it_is_not_an_emergency_stop() {
        for ((folder, word) in languages) {
            val texts = strings(folder)
            assertTrue(folder, texts.getValue("confirm_hold").contains(word))
            assertTrue(folder, texts.getValue("confirm_all").contains(word))
        }
    }
}
