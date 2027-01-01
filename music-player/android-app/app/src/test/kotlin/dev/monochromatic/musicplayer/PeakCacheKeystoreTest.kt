// What:     `package dev.monochromatic.musicplayer` places these host tests beside the sealed-secret wrapper.
// Why:      the wrapper's answer decides whether the cache opens through AndroidKeyStore or only through locks.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Context` and `ApplicationProvider` give the tests a private app files directory.
// Why:      the sealed secret file lives under that directory and must be disposable in every case.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "androidx/test/core";
// ```
import android.content.Context
import androidx.test.core.app.ApplicationProvider
// What:     `SecretKey` and `SecretKeySpec` supply a plain host-JVM AES key in place of AndroidKeyStore.
// Why:      host tests can then drive a sealed file written and read with real AES-GCM without a device.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SecretKeySpec } from "javax/crypto/spec";
// ```
import javax.crypto.SecretKey
import javax.crypto.spec.SecretKeySpec
// What:     `UnrecoverableKeyException` stands for a key AndroidKeyStore reports gone or corrupt.
// Why:      the wrapper must classify it as Lost and replace it before sealing again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { UnrecoverableKeyException } from "java/security";
// ```
import java.security.UnrecoverableKeyException
// What:     `File` locates the sealed file and prepares missing or unreadable cases.
// Why:      a directory at the sealed path makes `readBytes` fail before any key is read.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from "node:fs";
// ```
import java.io.File
// What:     JUnit assertions check answers, files and log lines.
// Why:      each case pins one host-visible effect of the wrapper.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertEquals, assertFalse, assertTrue } from "node:assert";
// ```
import org.junit.After
import org.junit.Assert.assertEquals
// What:     `import org.junit.Assert.assertFalse` checks that nothing was written.
// Why:      a passing failure of the keystore must not replace a good seal.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertFalse

import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
// What:     `RobolectricTestRunner` supplies Android logging and the test SDK level.
// Why:      `android.util.Log` and the numeric keystore code branch need the Android runtime.
//
// In TS you'd write (pseudocode):
// ```ts
// // Choose the host runtime that provides platform globals.
// ```
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.shadows.ShadowLog

/** Test wrapping key bytes, distinct from the library secret bytes. */
private val WRAPPING_KEY_BYTES: ByteArray = ByteArray(32) { index -> (0x21 + index).toByte() }

/** Test library secret bytes the sealed file must return unchanged. */
private val LIBRARY_SECRET_BYTES: ByteArray = ByteArray(32) { index -> (0x41 + index).toByte() }

/** Log tag the wrapper writes its answer and failure lines under. */
private const val KEYSTORE_LOG_TAG: String = "PeakKeystore"

/** System-error numeric code used to prove the failure log carries the framework code. */
private const val SYSTEM_ERROR_CODE: Int = 4

/** Relative path of the sealed secret file inside the app's files directory. */
private const val SEALED_FILE_PATH: String = "peak-cache/secret.sealed"

/** Host fake of the AndroidKeyStore key lookups the wrapper makes. */
private class ScriptedKeyStore(
    /** Key read by `existingKey`, or null to simulate a key that is gone. */
    var key: SecretKey? = SecretKeySpec(WRAPPING_KEY_BYTES, "AES"),
) : PeakCacheKeyStore {
    /** Failure thrown by `existingKey`, or null when the key lookup answers normally. */
    var existingFailure: Exception? = null

    /** Number of times the wrapper asked for an existing key. */
    var existingChecks: Int = 0

    /** Number of times the wrapper created a new key. */
    var creates: Int = 0

    /** Number of times the wrapper deleted a lost or corrupt key. */
    var deletes: Int = 0

    /** Returns the scripted key or throws the scripted failure. */
    override fun existingKey(): SecretKey? {
        existingChecks += 1
        existingFailure?.let { failure -> throw failure }
        return key
    }

    /** Creates one plain AES key and remembers it for later reads. */
    override fun createKey(): SecretKey {
        creates += 1
        /** Fresh plain AES key standing for a newly generated AndroidKeyStore key. */
        val created = SecretKeySpec(WRAPPING_KEY_BYTES, "AES")
        key = created
        return created
    }

    /** Drops the scripted key, recording that the wrapper replaced it. */
    override fun deleteKey() {
        deletes += 1
        key = null
    }
}

/** Builds a hidden framework keystore exception carrying a numeric code, as KeystoreErrorMappingTest does. */
private fun androidKeyStoreException(errorCode: Int, message: String): Throwable {
    /** Framework class that carries the internal keystore error code. */
    val type: Class<*> = Class.forName("android.security.KeyStoreException")
    /** Hidden two-argument constructor of that framework class. */
    val constructor = type.getDeclaredConstructor(Int::class.javaPrimitiveType, String::class.java)
    constructor.isAccessible = true
    return constructor.newInstance(errorCode, message) as Throwable
}

/** Host cases of the sealed-secret wrapper's missing, unreadable and key-gone recoveries. */
@RunWith(RobolectricTestRunner::class)
class PeakCacheKeystoreTest {
    /** Application context whose private files directory holds the sealed file. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** App-private file holding the wrapped library secret. */
    private val sealedFile: File = File(context.applicationContext.filesDir, SEALED_FILE_PATH)

    /** Starts each case with no sealed file and an empty log. */
    @Before
    fun clearSealedFileAndLog() {
        if (sealedFile.exists()) {
            sealedFile.deleteRecursively()
        }
        ShadowLog.clear()
    }

    /** Removes any sealed file the case created. */
    @After
    fun removeSealedFile() {
        if (sealedFile.exists()) {
            sealedFile.deleteRecursively()
        }
    }

    /** Log messages written under the wrapper's tag. */
    private fun loggedMessages(): List<String> {
        return ShadowLog.getLogsForTag(KEYSTORE_LOG_TAG).map { line -> line.msg }
    }

    /** A missing sealed file answers Lost, logs the reason and touches no key. */
    @Test
    fun aMissingSealedFileAnswersLostAndLogsItsReason() {
        /** Fake key store that must not be asked when the file is missing. */
        val keyStore = ScriptedKeyStore()
        assertEquals(PeakKeystoreAnswer.Lost, PeakCacheKeystore.load(context, keyStore))
        assertEquals(0, keyStore.existingChecks)
        assertTrue(loggedMessages().any { message -> message.contains("answer=Lost reason=sealed_file_missing") })
    }

    /** An unreadable sealed file answers Unreachable instead of pretending the key is gone, and logs the failure class. */
    @Test
    fun anUnreadableSealedFileAnswersUnreachableAndLogsTheFailureClass() {
        sealedFile.parentFile?.mkdirs()
        assertTrue("the unreadable fixture directory is created", sealedFile.mkdir())
        /** Fake key store that must not be asked when the file cannot be read. */
        val keyStore = ScriptedKeyStore()
        assertEquals(PeakKeystoreAnswer.Unreachable, PeakCacheKeystore.load(context, keyStore))
        assertEquals(0, keyStore.existingChecks)
        assertTrue(
            "the log names the read failure class",
            loggedMessages().any { message ->
                message.contains("operation=read sealed file") && message.contains("class=java.io.FileNotFoundException")
            },
        )
        assertTrue("the log names the answer", loggedMessages().any { it.contains("answer=Unreachable") })
    }

    /** A key that is gone answers Lost, then sealing creates a key and the next load opens the secret. */
    @Test
    fun aGoneKeyAnswersLostThenSealingRecreatesItAndTheNextLoadOpens() {
        /** Fake key store of the first start that wrote the sealed file. */
        val firstKeyStore = ScriptedKeyStore()
        assertTrue(PeakCacheKeystore.seal(context, LIBRARY_SECRET_BYTES, firstKeyStore))
        /** Fake key store of the next start whose key is gone at the first load. */
        val keyStore = ScriptedKeyStore(key = null)
        assertEquals(PeakKeystoreAnswer.Lost, PeakCacheKeystore.load(context, keyStore))
        assertTrue(loggedMessages().any { message -> message.contains("answer=Lost reason=key_missing") })
        assertTrue("sealing writes a new sealed file", PeakCacheKeystore.seal(context, LIBRARY_SECRET_BYTES, keyStore))
        assertEquals(1, keyStore.creates)
        assertTrue("the sealed file exists after sealing", sealedFile.isFile)
        assertTrue(loggedMessages().any { message -> message.contains("seal written=true") })
        /** Answer from the next start's load under the recreated key. */
        val nextAnswer: PeakKeystoreAnswer = PeakCacheKeystore.load(context, keyStore)
        assertTrue("the next load opens the secret", nextAnswer is PeakKeystoreAnswer.Opened)
        assertTrue(
            "the opened secret is the one that was sealed",
            (nextAnswer as PeakKeystoreAnswer.Opened).secret.contentEquals(LIBRARY_SECRET_BYTES),
        )
    }

    /** A stored file whose wrapping key is gone answers Lost and re-sealing replaces the file under a new key. */
    @Test
    fun aStoredFileWhoseKeyIsGoneIsResealedAndOpensNextStart() {
        /** Fake key store that held the original wrapping key. */
        val firstKeyStore = ScriptedKeyStore()
        assertTrue(PeakCacheKeystore.seal(context, LIBRARY_SECRET_BYTES, firstKeyStore))
        /** Fake key store of the next start where the key is gone. */
        val lostKeyStore = ScriptedKeyStore(key = null)
        assertEquals(PeakKeystoreAnswer.Lost, PeakCacheKeystore.load(context, lostKeyStore))
        assertTrue(PeakCacheKeystore.seal(context, LIBRARY_SECRET_BYTES, lostKeyStore))
        assertEquals(1, lostKeyStore.creates)
        /** Answer from loading with the newly created key. */
        val nextAnswer: PeakKeystoreAnswer = PeakCacheKeystore.load(context, lostKeyStore)
        assertTrue(nextAnswer is PeakKeystoreAnswer.Opened)
    }

    /** A corrupt wrapping key is deleted and replaced before the recovered secret is written again. */
    @Test
    fun aCorruptWrappingKeyIsDroppedAndRecreatedBeforeSealing() {
        /** Fake key store whose existing key read reports a lost or corrupt key. */
        val keyStore = ScriptedKeyStore()
        keyStore.existingFailure = UnrecoverableKeyException("failed")
        assertTrue(PeakCacheKeystore.seal(context, LIBRARY_SECRET_BYTES, keyStore))
        assertEquals(1, keyStore.deletes)
        assertEquals(1, keyStore.creates)
        keyStore.existingFailure = null
        /** Answer from loading with the recreated key. */
        val nextAnswer: PeakKeystoreAnswer = PeakCacheKeystore.load(context, keyStore)
        assertTrue("the recreated key opens the new seal", nextAnswer is PeakKeystoreAnswer.Opened)
        assertTrue(loggedMessages().any { message -> message.contains("dropped lost_or_corrupt_wrapping_key") })
    }

    /** A key read that fails for a passing reason leaves the key and the stored seal alone, so a later start opens it. */
    @Test
    fun aPassingKeyReadFailureReplacesNeitherTheKeyNorTheSeal() {
        /** Key store whose key wrote the stored seal and stays good behind the failure. */
        val keyStore = ScriptedKeyStore()
        assertTrue(PeakCacheKeystore.seal(context, LIBRARY_SECRET_BYTES, keyStore))
        /** Failure of the system, which says nothing about the key. */
        val failure = UnrecoverableKeyException("failed")
        failure.initCause(androidKeyStoreException(SYSTEM_ERROR_CODE, "System error"))
        keyStore.existingFailure = failure
        /** Another secret, as a retry would bring it. */
        val otherSecret = ByteArray(LIBRARY_SECRET_BYTES.size)
        assertFalse("nothing is written", PeakCacheKeystore.seal(context, otherSecret, keyStore))
        assertEquals("the key is not replaced", 0, keyStore.creates)
        assertEquals("the key is not deleted", 0, keyStore.deletes)
        keyStore.existingFailure = null
        /** Answer of the next start, when the system answers again. */
        val nextAnswer: PeakKeystoreAnswer = PeakCacheKeystore.load(context, keyStore)
        assertTrue("the stored seal still opens", nextAnswer is PeakKeystoreAnswer.Opened)
        assertTrue(
            "it holds the secret it was made with",
            (nextAnswer as PeakKeystoreAnswer.Opened).secret.contentEquals(LIBRARY_SECRET_BYTES),
        )
    }

    /** The failure log names the framework exception class and its numeric keystore code. */
    @Test
    fun aFailureLogNamesItsClassAndNumericKeystoreCode() {
        ShadowLog.clear()
        sealedFile.parentFile?.mkdirs()
        sealedFile.writeBytes(ByteArray(32) { index -> index.toByte() })
        /** Failure carrying the hidden framework keystore error code. */
        val failure: Throwable = androidKeyStoreException(SYSTEM_ERROR_CODE, "System error")
        assertEquals(SYSTEM_ERROR_CODE.toString(), numericKeystoreCode(failure))
        /** Wrapped failure the wrapper catches while reading its key. */
        val wrapped = java.security.UnrecoverableKeyException("failed")
        wrapped.initCause(failure)
        /** Key store whose key read throws the wrapped framework failure. */
        val keyStore = ScriptedKeyStore()
        keyStore.existingFailure = wrapped
        assertEquals(PeakKeystoreAnswer.Unreachable, PeakCacheKeystore.load(context, keyStore))
        assertTrue(
            "the load failure line carries the class and numeric code",
            loggedMessages().any { message ->
                message.contains("class=java.security.UnrecoverableKeyException") &&
                    message.contains("code=$SYSTEM_ERROR_CODE")
            },
        )
    }
}
