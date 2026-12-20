// AndroidKeyStore wrapper for the encrypted peak cache's 32-byte library secret.
// Maps every keystore outcome to one of the four cache answers:
//   Opened(secret), NeedsYou, Unreachable, or Lost.
// Uses an AES-256-GCM key held inside AndroidKeyStore with no user authentication prompt
// so launch never shows a dialog or blocks playback.

package dev.monochromatic.musicplayer

// What:     `Context` supplies the app-private files directory the sealed secret lives in.
// Why:      The wrapper only needs that directory, never an activity or service reference.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context
// What:     `Build.VERSION.SDK_INT` names the release level whose exception methods exist.
// Why:      The newer `android.security.KeyStoreException` accessors exist only from API 33,
//           while `minSdk` is 26 and earlier releases carry the same error as message text.
//
// In TS you'd write (pseudocode):
// ```ts
// const sdkInt = Build.VERSION.SDK_INT;
// ```
import android.os.Build
// What:     The keystore exception classes name the concrete failures reading and using a key throw.
// Why:      Each class means either a key gone for good or a keystore temporarily unavailable.
//
// In TS you'd write (pseudocode):
// ```ts
// import {
//   KeyExpiredException, KeyNotYetValidException, KeyPermanentlyInvalidatedException,
//   UserNotAuthenticatedException,
// } from "android/security/keystore";
// ```
import android.security.keystore.KeyExpiredException
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyNotYetValidException
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.KeyProperties
import android.security.keystore.UserNotAuthenticatedException
// What:     `KeyStoreException` is the framework class carrying an internal keystore error code.
// Why:      Provider failures often wrap it as the cause of an unrecoverable-key exception.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { KeyStoreException as AndroidKeyStoreException } from "android/security";
// ```
import android.security.KeyStoreException as AndroidKeyStoreException
// What:     `File` is the JVM path type for the sealed secret file.
// Why:      The wrapped blob is a plain app-private file beside the cache generations.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from "node:fs";
// ```
import java.io.File
// What:     `IOException` can be thrown while loading a keystore from data.
// Why:      An I/O load failure means the keystore did not answer, so it is Unreachable.
//
// In TS you'd write (pseudocode):
// ```ts
// import { IOException } from "java/io";
// ```
import java.io.IOException
// What:     The JCA security exceptions name key-store and key-use failures.
// Why:      Their class and cause decide whether retrying or a new store is right.
//
// In TS you'd write (pseudocode):
// ```ts
// import {
//   InvalidAlgorithmParameterException, InvalidKeyException, KeyStoreException,
//   NoSuchAlgorithmException, ProviderException, UnrecoverableKeyException,
// } from "java/security";
// ```
import java.security.InvalidAlgorithmParameterException
import java.security.InvalidKeyException
import java.security.KeyStore
import java.security.KeyStoreException
import java.security.NoSuchAlgorithmException
import java.security.ProviderException
import java.security.UnrecoverableKeyException
import java.security.cert.CertificateException
// What:     The cipher exceptions name decryption and parameter failures.
// Why:      A failed authentication tag or padding means the sealed blob is unusable under this key.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AEADBadTagException, BadPaddingException, IllegalBlockSizeException } from "javax/crypto";
// ```
import javax.crypto.AEADBadTagException
import javax.crypto.BadPaddingException
import javax.crypto.Cipher
import javax.crypto.IllegalBlockSizeException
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
        } catch (error: Exception) {
            return classifyKeystoreFailure(error)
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
        } catch (error: Exception) {
            classifyKeystoreFailure(error)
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

// What:     `classifyKeystoreFailure(error)` maps one thrown keystore failure to the
//           cache's four-way answer.
// Why:      Loading, reading a key and using it throw different classes, and only
//           temporary unavailability may become `Unreachable` while a key gone for good is `Lost`.
//
// In TS you'd write (pseudocode):
// ```ts
// function classifyKeystoreFailure(error: Error): PeakKeystoreAnswer {
//   return error instanceof KeyStoreException ? "UNREACHABLE" : "LOST";
// }
// ```
internal fun classifyKeystoreFailure(error: Throwable): PeakKeystoreAnswer {
    /** Answer the failure itself or its nearest recognized cause gives, or null when unrecognized. */
    val direct: PeakKeystoreAnswer? = classifyDirectKeystoreFailure(error)
    if (direct != null) {
        return direct
    }
    return PeakKeystoreAnswer.Unreachable
}

// What:     `classifyDirectKeystoreFailure(error)` answers one throwable without walking its
//           own cause first.
// Why:      A wrapper exception asks its cause chain, while a direct key or provider error
//           gives its answer at once.
//
// In TS you'd write (pseudocode):
// ```ts
// function classifyDirectKeystoreFailure(error: Error): PeakKeystoreAnswer | null { /* when chain */ }
// ```
private fun classifyDirectKeystoreFailure(error: Throwable): PeakKeystoreAnswer? {
    return when (error) {
        is AndroidKeyStoreException -> classifyAndroidKeyStoreException(error)
        is KeyPermanentlyInvalidatedException -> PeakKeystoreAnswer.Lost
        is KeyExpiredException -> PeakKeystoreAnswer.Lost
        is KeyNotYetValidException -> PeakKeystoreAnswer.Unreachable
        is UserNotAuthenticatedException -> PeakKeystoreAnswer.Unreachable
        is UnrecoverableKeyException -> classifyCauseChain(error.cause) ?: PeakKeystoreAnswer.Lost
        is InvalidKeyException -> classifyCauseChain(error.cause) ?: PeakKeystoreAnswer.Lost
        is AEADBadTagException -> PeakKeystoreAnswer.Lost
        is BadPaddingException -> PeakKeystoreAnswer.Lost
        is IllegalBlockSizeException -> classifyCauseChain(error.cause) ?: PeakKeystoreAnswer.Lost
        is InvalidAlgorithmParameterException -> PeakKeystoreAnswer.Lost
        is IllegalArgumentException -> PeakKeystoreAnswer.Lost
        is ProviderException -> PeakKeystoreAnswer.Unreachable
        is IllegalStateException -> PeakKeystoreAnswer.Unreachable
        is IOException -> PeakKeystoreAnswer.Unreachable
        is CertificateException -> PeakKeystoreAnswer.Unreachable
        is NoSuchAlgorithmException -> PeakKeystoreAnswer.Unreachable
        is KeyStoreException -> PeakKeystoreAnswer.Unreachable
        else -> null
    }
}

// What:     `classifyCauseChain(cause)` walks a throwable's causes for the first recognized
//           failure.
// Why:      Android wraps its internal keystore error in `UnrecoverableKeyException`,
//           `InvalidKeyException` and `IllegalBlockSizeException`.
//
// In TS you'd write (pseudocode):
// ```ts
// function classifyCauseChain(cause: Error | null): PeakKeystoreAnswer | null {
//   for (let current = cause; current !== null; current = current.cause) {
//     const answer = classifyDirectKeystoreFailure(current);
//     if (answer !== null) return answer;
//   }
//   return null;
// }
// ```
private fun classifyCauseChain(cause: Throwable?): PeakKeystoreAnswer? {
    /** Current throwable while walking the cause chain from nearest to root. */
    var current: Throwable? = cause
    while (current != null) {
        /** Answer of the current cause, or null when its class is unknown. */
        val answer: PeakKeystoreAnswer? = classifyDirectKeystoreFailure(current)
        if (answer != null) {
            return answer
        }
        current = current.cause
    }
    return null
}

// What:     `classifyAndroidKeyStoreException(error)` separates a system or busy keystore
//           from a key that is missing, corrupted or permanently invalidated.
// Why:      Before API 33 the public accessors do not exist, so earlier releases use the
//           exact messages the framework maps its error codes to.
//
// In TS you'd write (pseudocode):
// ```ts
// function classifyAndroidKeyStoreException(error: AndroidKeyStoreException): PeakKeystoreAnswer {
//   if (Build.VERSION.SDK_INT >= 33) return isGoneCode(error.getNumericErrorCode()) ? "LOST" : "UNREACHABLE";
//   return isGoneMessage(error.message) ? "LOST" : "UNREACHABLE";
// }
// ```
private fun classifyAndroidKeyStoreException(error: AndroidKeyStoreException): PeakKeystoreAnswer {
    if (Build.VERSION.SDK_INT >= 33) {
        /** Numeric public error code the framework publishes for this internal code. */
        val code: Int = error.getNumericErrorCode()
        return when (code) {
            AndroidKeyStoreException.ERROR_KEY_DOES_NOT_EXIST,
            AndroidKeyStoreException.ERROR_KEY_CORRUPTED,
            AndroidKeyStoreException.ERROR_KEY_NOT_TEMPORALLY_VALID,
            -> PeakKeystoreAnswer.Lost
            else -> PeakKeystoreAnswer.Unreachable
        }
    }
    /** Message the pre-33 framework wrote when mapping the internal error code. */
    val message: String = error.message.orEmpty()
    return when (message) {
        "Key not found",
        "Key blob corrupted",
        "Key permanently invalidated",
        "Invalid key blob",
        "Key expired",
        -> PeakKeystoreAnswer.Lost
        else -> PeakKeystoreAnswer.Unreachable
    }
}
