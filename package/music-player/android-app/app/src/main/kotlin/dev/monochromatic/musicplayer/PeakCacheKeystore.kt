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
    /** Name of the Android keystore provider that holds the wrapping key. */
    private const val ANDROID_KEY_STORE = "AndroidKeyStore"

    /** Alias of the AES wrapping key inside [ANDROID_KEY_STORE]. */
    private const val KEY_ALIAS = "monochromatic_peak_cache_wrap_v1"

    /** App-private path of the wrapped library secret under the files directory. */
    private const val SEALED_RELATIVE_PATH = "peak-cache/secret.sealed"

    /** Cipher transformation used to wrap and unwrap the library secret. */
    private const val TRANSFORMATION = "AES/GCM/NoPadding"

    /** Length of the GCM nonce stored at the start of the sealed secret file. */
    private const val NONCE_BYTES = 12

    /** Length of the GCM authentication tag in bits. */
    private const val TAG_BITS = 128

    /** Length of the library secret in bytes. */
    internal const val SECRET_BYTES: Int = 32

    /** Unwrap the stored 32-byte library secret, returning a normalized [PeakKeystoreAnswer]. */
    fun load(context: Context): PeakKeystoreAnswer {
        /** App-private file that holds the wrapped library secret. */
        val sealedFile = File(context.applicationContext.filesDir, SEALED_RELATIVE_PATH)
        if (!sealedFile.exists()) {
            return PeakKeystoreAnswer.Lost
        }
        /** Bytes of the sealed secret file: nonce followed by ciphertext. */
        val payload = try {
            sealedFile.readBytes()
        } catch (_: Exception) {
            return PeakKeystoreAnswer.Lost
        }
        if (payload.size <= NONCE_BYTES) {
            return PeakKeystoreAnswer.Lost
        }
        /** Existing wrapping key, or null when the keystore has none. */
        val key = try {
            getExistingKey()
        } catch (_: KeyStoreException) {
            return PeakKeystoreAnswer.Unreachable
        } catch (_: Exception) {
            return PeakKeystoreAnswer.Lost
        } ?: return PeakKeystoreAnswer.Lost

        return try {
            /** Nonce prefix of the sealed secret file. */
            val nonce = payload.copyOfRange(0, NONCE_BYTES)
            /** Ciphertext and authentication tag after the nonce. */
            val ciphertext = payload.copyOfRange(NONCE_BYTES, payload.size)
            /** Cipher configured to unwrap the stored secret. */
            val cipher = Cipher.getInstance(TRANSFORMATION)
            cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(TAG_BITS, nonce))
            /** Unwrapped library secret bytes. */
            val secret = cipher.doFinal(ciphertext)
            if (secret.size == SECRET_BYTES) {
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
        if (secret.size != SECRET_BYTES) {
            return false
        }
        /** Wrapping key from the keystore, created on first use. */
        val key = try {
            getOrCreateKey()
        } catch (_: Exception) {
            return false
        }
        return try {
            /** Cipher configured to wrap the library secret. */
            val cipher = Cipher.getInstance(TRANSFORMATION)
            cipher.init(Cipher.ENCRYPT_MODE, key)
            /** Random nonce chosen by the cipher for this wrap. */
            val iv = cipher.iv
            if (iv == null || iv.size != NONCE_BYTES) {
                return false
            }
            /** Wrapped secret bytes with the GCM authentication tag. */
            val ciphertext = cipher.doFinal(secret)
            /** Nonce followed by [ciphertext], the format [load] reads. */
            val out = ByteArray(NONCE_BYTES + ciphertext.size)
            System.arraycopy(iv, 0, out, 0, NONCE_BYTES)
            System.arraycopy(ciphertext, 0, out, NONCE_BYTES, ciphertext.size)
            /** App-private file that holds the wrapped library secret. */
            val sealedFile = File(context.applicationContext.filesDir, SEALED_RELATIVE_PATH)
            sealedFile.parentFile?.mkdirs()
            /** Temporary sibling written before the rename replaces the old secret. */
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

    /** Returns the existing AndroidKeyStore wrapping key, or null when none has been created yet. */
    private fun getExistingKey(): SecretKey? {
        /** Handle to the AndroidKeyStore provider. */
        val store = KeyStore.getInstance(ANDROID_KEY_STORE)
        store.load(null)
        return store.getKey(KEY_ALIAS, null) as? SecretKey
    }

    /** Returns the existing wrapping key, creating the no-prompt AES-256-GCM key on first use. */
    private fun getOrCreateKey(): SecretKey {
        getExistingKey()?.let { existing ->
            return existing
        }
        /** Generator for the AES wrapping key in [ANDROID_KEY_STORE]. */
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, ANDROID_KEY_STORE)
        /** Key specification for a non-authenticated AES-256-GCM wrapping key. */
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
