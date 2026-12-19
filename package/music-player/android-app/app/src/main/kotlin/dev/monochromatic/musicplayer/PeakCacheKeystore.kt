// AndroidKeyStore wrapper for the encrypted peak cache's 32-byte library secret.
// Maps every keystore outcome to one of the four cache answers:
//   Opened(secret), NeedsYou, Unreachable, or Lost.
// Uses an AES-256-GCM key held inside AndroidKeyStore with no user authentication prompt
// so launch never shows a dialog or blocks playback.

package dev.monochromatic.musicplayer

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import java.io.File
import java.security.KeyStore
import java.security.KeyStoreException
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** Normalized answer matching `truepeak_core::KeystoreAnswer`. */
sealed interface PeakKeystoreAnswer {
    /** Keystore unwrapped the 32-byte library secret. */
    data class Opened(val secret: ByteArray) : PeakKeystoreAnswer
    /** Keystore is temporarily unavailable or threw a transient error. */
    data object Unreachable : PeakKeystoreAnswer
    /** Key or wrapped blob is missing, corrupt, or came from another device. */
    data object Lost : PeakKeystoreAnswer
}

/** Manages the hardware-backed wrapping key and `peak-cache/secret.sealed`. */
object PeakCacheKeystore {
    private const val ANDROID_KEY_STORE = "AndroidKeyStore"
    private const val KEY_ALIAS = "monochromatic_peak_cache_wrap_v1"
    private const val SEALED_RELATIVE_PATH = "peak-cache/secret.sealed"
    private const val TRANSFORMATION = "AES/GCM/NoPadding"
    private const val NONCE_BYTES = 12
    private const val TAG_BITS = 128

    /** Unwrap the stored 32-byte library secret, returning a normalized [PeakKeystoreAnswer]. */
    fun load(context: Context): PeakKeystoreAnswer {
        val sealedFile = File(context.applicationContext.filesDir, SEALED_RELATIVE_PATH)
        if (!sealedFile.exists()) {
            return PeakKeystoreAnswer.Lost
        }
        val payload = try {
            sealedFile.readBytes()
        } catch (_: Exception) {
            return PeakKeystoreAnswer.Lost
        }
        if (payload.size <= NONCE_BYTES) {
            return PeakKeystoreAnswer.Lost
        }
        val key = try {
            getExistingKey()
        } catch (_: KeyStoreException) {
            return PeakKeystoreAnswer.Unreachable
        } catch (_: Exception) {
            return PeakKeystoreAnswer.Lost
        } ?: return PeakKeystoreAnswer.Lost

        return try {
            val nonce = payload.copyOfRange(0, NONCE_BYTES)
            val ciphertext = payload.copyOfRange(NONCE_BYTES, payload.size)
            val cipher = Cipher.getInstance(TRANSFORMATION)
            cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(TAG_BITS, nonce))
            val secret = cipher.doFinal(ciphertext)
            if (secret.size == 32) {
                PeakKeystoreAnswer.Opened(secret)
            } else {
                PeakKeystoreAnswer.Lost
            }
        } catch (_: Exception) {
            PeakKeystoreAnswer.Lost
        }
    }

    /** Wrap and atomically persist a 32-byte library secret under the AndroidKeyStore key. */
    fun seal(context: Context, secret: ByteArray): Boolean {
        if (secret.size != 32) {
            return false
        }
        val key = try {
            getOrCreateKey()
        } catch (_: Exception) {
            return false
        }
        return try {
            val cipher = Cipher.getInstance(TRANSFORMATION)
            cipher.init(Cipher.ENCRYPT_MODE, key)
            val iv = cipher.iv
            if (iv == null || iv.size != NONCE_BYTES) {
                return false
            }
            val ciphertext = cipher.doFinal(secret)
            val out = ByteArray(NONCE_BYTES + ciphertext.size)
            System.arraycopy(iv, 0, out, 0, NONCE_BYTES)
            System.arraycopy(ciphertext, 0, out, NONCE_BYTES, ciphertext.size)
            val sealedFile = File(context.applicationContext.filesDir, SEALED_RELATIVE_PATH)
            sealedFile.parentFile?.mkdirs()
            val tempFile = File(sealedFile.parentFile, "${sealedFile.name}.tmp")
            tempFile.writeBytes(out)
            if (!tempFile.renameTo(sealedFile)) {
                sealedFile.writeBytes(out)
                tempFile.delete()
            }
            true
        } catch (_: Exception) {
            false
        }
    }

    private fun getExistingKey(): SecretKey? {
        val store = KeyStore.getInstance(ANDROID_KEY_STORE)
        store.load(null)
        return store.getKey(KEY_ALIAS, null) as? SecretKey
    }

    private fun getOrCreateKey(): SecretKey {
        getExistingKey()?.let { existing ->
            return existing
        }
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, ANDROID_KEY_STORE)
        val spec = KeyGenParameterSpec.Builder(
            KEY_ALIAS,
            KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT,
        )
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .setUserAuthenticationRequired(false)
            .build()
        generator.init(spec)
        return generator.generateKey()
    }
}
