// Measurement harness for the shared Search matching-text comparison.
//
// It is compiled together with exact copies of SearchMatcher.kt and
// SearchIndexText.kt from the Android app, in their own package, so the
// Kotlin side measured here is the code the app runs on a JVM. Only this
// command-line driver is added.

package dev.monochromatic.musicplayer.core

import java.io.BufferedReader
import java.io.BufferedWriter
import java.io.FileInputStream
import java.io.FileOutputStream
import java.io.InputStreamReader
import java.io.OutputStreamWriter

private const val HEX_DIGITS: String = "0123456789abcdef"

private fun hexEncode(bytes: ByteArray): String {
    val out = StringBuilder(bytes.size * 2)
    for (byte in bytes) {
        val value = byte.toInt() and 0xFF
        out.append(HEX_DIGITS[value ushr 4])
        out.append(HEX_DIGITS[value and 0x0F])
    }
    return out.toString()
}

private fun outputTitle(name: String, buffer: TextBuffer): String {
    normalizeTitleInto(buffer, name)
    return String(buffer.chars, 0, buffer.size)
}

private fun writeNormalized(input: String, output: String) {
    val reader = BufferedReader(InputStreamReader(FileInputStream(input), Charsets.UTF_8))
    val writer = BufferedWriter(OutputStreamWriter(FileOutputStream(output), Charsets.UTF_8))
    val buffer = TextBuffer()
    while (true) {
        val line = reader.readLine() ?: break
        val untrimmed = normalizeForSearch(line)
        val title = outputTitle(line, buffer)
        writer.write(hexEncode(untrimmed.toByteArray(Charsets.UTF_8)))
        writer.write("\t")
        writer.write(hexEncode(title.toByteArray(Charsets.UTF_8)))
        writer.write("\n")
    }
    writer.flush()
}

private fun writeSweep(output: String) {
    val writer = BufferedWriter(OutputStreamWriter(FileOutputStream(output), Charsets.UTF_8))
    val buffer = TextBuffer()
    for (codePoint in 0..0x10FFFF) {
        if (codePoint in 0xD800..0xDFFF) continue
        val single = String(Character.toChars(codePoint))
        val untrimmed = normalizeForSearch(single)
        val title = outputTitle(single, buffer)
        val category = Character.getType(codePoint)
        val whitespace = if (Character.isWhitespace(codePoint)) 1 else 0
        val spaceChar = if (Character.isSpaceChar(codePoint)) 1 else 0
        writer.write(codePoint.toString(16).uppercase().padStart(4, '0'))
        writer.write("\t")
        writer.write(hexEncode(untrimmed.toByteArray(Charsets.UTF_8)))
        writer.write("\t")
        writer.write(hexEncode(title.toByteArray(Charsets.UTF_8)))
        writer.write("\t$category\t$whitespace\t$spaceChar\n")
    }
    writer.flush()
}

private fun printProbe(name: String, query: String) {
    val buffer = TextBuffer()
    val untrimmed = normalizeForSearch(name)
    val title = outputTitle(name, buffer)
    val terms = searchTerms(query)
    val tier = matchTier(title, terms)
    println("untrimmed_hex=${hexEncode(untrimmed.toByteArray(Charsets.UTF_8))}")
    println("title_hex=${hexEncode(title.toByteArray(Charsets.UTF_8))}")
    println("terms_hex=${terms.joinToString(",") { term -> hexEncode(term.toByteArray(Charsets.UTF_8)) }}")
    println("tier=${tier ?: "none"}")
}

fun main(args: Array<String>) {
    when (args.getOrNull(0)) {
        "environment" -> {
            println("JAVA_VERSION ${System.getProperty("java.version")}")
            println("KOTLIN_VERSION ${KotlinVersion.CURRENT}")
        }
        "normalize" -> {
            writeNormalized(args[1], args[2])
        }
        "sweep" -> {
            writeSweep(args[1])
        }
        "probe" -> {
            printProbe(args[1], args[2])
        }
        else -> error("usage: KotlinHarness <environment|normalize|sweep|probe> ...")
    }
}
