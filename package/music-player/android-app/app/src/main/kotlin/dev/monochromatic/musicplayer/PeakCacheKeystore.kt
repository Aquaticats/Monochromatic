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
// What:     `Log` writes every keystore failure class and numeric code for the app log.
// Why:      The cache previously returned Lost without recording which failure caused it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log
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
// What:     `RequiresApi` marks the helper that uses the API 33 keystore error accessors.
// Why:      the hidden framework class's public accessors exist only from API 33,
//           while earlier releases classify the same error by its message.
//
// In TS you'd write (pseudocode):
// ```ts
// // No annotation needed; the runtime branch checks the platform version.
// ```
import androidx.annotation.RequiresApi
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
    internal const val ANDROID_KEY_STORE = "AndroidKeyStore"

    /** Alias of the AES wrapping key inside [ANDROID_KEY_STORE]. */
    internal const val KEY_ALIAS = "monochromatic_peak_cache_wrap_v1"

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

    /** Log tag for every keystore answer, failure class and seal result. */
    private const val LOG_TAG: String = "PeakKeystore"

    /** Unwrap the stored 32-byte library secret, returning a normalized [PeakKeystoreAnswer]. */
    fun load(context: Context): PeakKeystoreAnswer {
        return load(context, AndroidPeakCacheKeyStore)
    }

    /** Unwrap the stored secret through [keyStore], so host tests can drive every key state. */
    internal fun load(context: Context, keyStore: PeakCacheKeyStore): PeakKeystoreAnswer {
        /** App-private file that holds the wrapped library secret. */
        val sealedFile = File(context.applicationContext.filesDir, SEALED_RELATIVE_PATH)
        if (!sealedFile.exists()) {
            Log.i(LOG_TAG, "keystore answer=Lost reason=sealed_file_missing")
            return PeakKeystoreAnswer.Lost
        }
        /** Bytes of the sealed secret file: nonce followed by ciphertext. */
        val payload = try {
            sealedFile.readBytes()
        } catch (expectedFailure: Exception) {
            logFailure("read sealed file", expectedFailure)
            /** Classification of the read failure: transient I/O keeps the keystore retrying. */
            val answer: PeakKeystoreAnswer = classifyKeystoreFailure(expectedFailure)
            Log.i(LOG_TAG, "keystore answer=${answerName(answer)} reason=read_failed")
            return answer
        }
        if (payload.size <= NONCE_BYTES) {
            Log.i(LOG_TAG, "keystore answer=Lost reason=sealed_file_short")
            return PeakKeystoreAnswer.Lost
        }
        /** Existing wrapping key, or null when the keystore has none. */
        val key: SecretKey? = try {
            keyStore.existingKey()
        } catch (expectedFailure: Exception) {
            logFailure("read key", expectedFailure)
            /** Classification of the key-read failure: a lost key is gone for good. */
            val answer: PeakKeystoreAnswer = classifyKeystoreFailure(expectedFailure)
            Log.i(LOG_TAG, "keystore answer=${answerName(answer)} reason=key_failed")
            return answer
        }
        if (key == null) {
            Log.i(LOG_TAG, "keystore answer=Lost reason=key_missing")
            return PeakKeystoreAnswer.Lost
        }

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
                Log.i(LOG_TAG, "keystore answer=Opened reason=unwrapped")
                PeakKeystoreAnswer.Opened(secret)
            } else {
                Log.i(LOG_TAG, "keystore answer=Lost reason=secret_size")
                PeakKeystoreAnswer.Lost
            }
        } catch (expectedFailure: Exception) {
            logFailure("unwrap sealed secret", expectedFailure)
            /** Classification of the unwrap failure under the existing wrapping key. */
            val answer: PeakKeystoreAnswer = classifyKeystoreFailure(expectedFailure)
            Log.i(LOG_TAG, "keystore answer=${answerName(answer)} reason=unwrap_failed")
            answer
        }
    }

    /** Wrap and atomically persist a 32-byte library secret under the AndroidKeyStore key. */
    fun seal(context: Context, secret: ByteArray): Boolean {
        return seal(context, secret, AndroidPeakCacheKeyStore)
    }

    /** Wrap and persist [secret] through [keyStore], recovering a key that is gone or corrupt. */
    internal fun seal(context: Context, secret: ByteArray, keyStore: PeakCacheKeyStore): Boolean {
        if (secret.size != SECRET_BYTES) {
            Log.w(LOG_TAG, "seal written=false reason=secret_size")
            return false
        }
        /** Wrapping key that will encrypt the secret, or null before one was found or made. */
        var key: SecretKey? = null
        try {
            key = keyStore.existingKey()
        } catch (expectedFailure: Exception) {
            logFailure("read key for seal", expectedFailure)
            if (classifyKeystoreFailure(expectedFailure) == PeakKeystoreAnswer.Lost) {
                try {
                    keyStore.deleteKey()
                    Log.i(LOG_TAG, "seal dropped lost_or_corrupt_wrapping_key")
                } catch (expectedFailure: Exception) {
                    logFailure("delete lost wrapping key", expectedFailure)
                }
            } else {
                Log.w(LOG_TAG, "seal written=false reason=key_read_failed")
                return false
            }
        }
        if (key == null) {
            key = try {
                keyStore.createKey()
            } catch (expectedFailure: Exception) {
                logFailure("create wrapping key", expectedFailure)
                Log.w(LOG_TAG, "seal written=false reason=key_create_failed")
                return false
            }
        }
        return try {
            /** Cipher configured to wrap the library secret. */
            val cipher = Cipher.getInstance(TRANSFORMATION)
            cipher.init(Cipher.ENCRYPT_MODE, key)
            /** Random nonce chosen by the cipher for this wrap. */
            val iv = cipher.iv
            if (iv == null || iv.size != NONCE_BYTES) {
                Log.w(LOG_TAG, "seal written=false reason=bad_nonce")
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
            Log.i(LOG_TAG, "seal written=true")
            true
        } catch (expectedFailure: Exception) {
            logFailure("seal secret", expectedFailure)
            Log.w(LOG_TAG, "seal written=false reason=write_failed")
            false
        }
    }

    /** Names one keystore answer without exposing any secret. */
    private fun answerName(answer: PeakKeystoreAnswer): String {
        return when (answer) {
            is PeakKeystoreAnswer.Opened -> "Opened"
            PeakKeystoreAnswer.Unreachable -> "Unreachable"
            PeakKeystoreAnswer.Lost -> "Lost"
        }
    }

    /** Logs one caught failure's class names and numeric keystore code without its message or path. */
    private fun logFailure(operation: String, expectedFailure: Exception) {
        /** Nearest cause class name, or none. */
        val causeClass: String = expectedFailure.cause?.javaClass?.name ?: "none"
        Log.w(
            LOG_TAG,
            "keystore failure operation=$operation class=${expectedFailure.javaClass.name} " +
                "cause=$causeClass code=${numericKeystoreCode(expectedFailure)}",
        )
    }
}

/**
 * What:     `interface PeakCacheKeyStore` gives the sealed-file code one way to find, make and drop its wrapping key.
// Why:      production uses AndroidKeyStore, while host tests supply a plain JCE key to drive a missing or corrupt key.
//
// In TS you'd write (pseudocode):
// ```ts
// interface PeakCacheKeyStore { existingKey(): SecretKey | null; createKey(): SecretKey; deleteKey(): void; }
// ```
 */
internal interface PeakCacheKeyStore {
    /** Returns the existing wrapping key, or null when none exists. */
    fun existingKey(): SecretKey?

    /** Creates and returns a fresh wrapping key. */
    fun createKey(): SecretKey

    /** Deletes the wrapping key so a corrupt one can be replaced. */
    fun deleteKey()
}

/**
 * What:     `AndroidPeakCacheKeyStore` is the production wrapper over AndroidKeyStore and its AES alias.
// Why:      it keeps every AndroidKeyStore call in one place behind [PeakCacheKeyStore].
//
// In TS you'd write (pseudocode):
// ```ts
// const AndroidPeakCacheKeyStore = { existingKey, createKey, deleteKey };
// ```
 */
private object AndroidPeakCacheKeyStore : PeakCacheKeyStore {
    /** Returns the existing AndroidKeyStore wrapping key, or null when none has been created yet. */
    override fun existingKey(): SecretKey? {
        /** Handle to the AndroidKeyStore provider. */
        val store = KeyStore.getInstance(PeakCacheKeystore.ANDROID_KEY_STORE)
        store.load(null)
        return store.getKey(PeakCacheKeystore.KEY_ALIAS, null) as? SecretKey
    }

    /** Creates the no-prompt AES-256-GCM wrapping key in AndroidKeyStore. */
    override fun createKey(): SecretKey {
        /** Generator for the AES wrapping key in [PeakCacheKeystore.ANDROID_KEY_STORE]. */
        val generator = KeyGenerator.getInstance(
            KeyProperties.KEY_ALGORITHM_AES,
            PeakCacheKeystore.ANDROID_KEY_STORE,
        )
        /** Key specification for a non-authenticated AES-256-GCM wrapping key. */
        val spec = KeyGenParameterSpec.Builder(
            PeakCacheKeystore.KEY_ALIAS,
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

    /** Deletes the wrapping key alias from AndroidKeyStore. */
    override fun deleteKey() {
        /** Handle to the AndroidKeyStore provider. */
        val store = KeyStore.getInstance(PeakCacheKeystore.ANDROID_KEY_STORE)
        store.load(null)
        store.deleteEntry(PeakCacheKeystore.KEY_ALIAS)
    }
}

/**
 * What:     `numericKeystoreCode(error)` finds the framework keystore numeric code in a failure's cause chain.
// Why:      the log names the class and numeric code the phone keystore answered, on API 33 and later.
//
// In TS you'd write (pseudocode):
// ```ts
// function numericKeystoreCode(error: Error): string { /* walk causes for KeyStoreException code */ }
// ```
 */
internal fun numericKeystoreCode(error: Throwable): String {
    /** Current throwable while walking the cause chain. */
    var current: Throwable? = error
    while (current != null) {
        if (isAndroidKeyStoreException(current)) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                return (current as AndroidKeyStoreException).getNumericErrorCode().toString()
            }
            return "pre33"
        }
        current = current.cause
    }
    return "none"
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
/** Maps one thrown keystore failure to its cache answer. */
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
/** Answers one throwable without walking its own cause first. */
private fun classifyDirectKeystoreFailure(error: Throwable): PeakKeystoreAnswer? {
    if (isAndroidKeyStoreException(error)) {
        return classifyAndroidKeyStoreException(error)
    }
    return when (error) {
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
/** Walks a throwable's causes for the first recognized failure. */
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

// What:     `ANDROID_KEY_STORE_EXCEPTION_CLASS` is the binary class name of the framework's
//           internal keystore error.
// Why:      public API metadata exposes that class only from API 33,
//           so earlier releases recognize its cause by name and message without naming the type.
//
// In TS you'd write (pseudocode):
// ```ts
// const ANDROID_KEY_STORE_EXCEPTION_CLASS = "android.security.KeyStoreException";
// ```
/** Binary name of the framework's internal keystore error class. */
private const val ANDROID_KEY_STORE_EXCEPTION_CLASS: String = "android.security.KeyStoreException"

// What:     `isAndroidKeyStoreException(error)` tells whether `error` is the framework's
//           internal keystore error.
// Why:      checking the class name works on every supported release without a NewApi reference.
//
// In TS you'd write (pseudocode):
// ```ts
// const isAndroidKeyStoreException = (error: Error): boolean => error.constructor.name === "KeyStoreException";
// ```
/** Returns whether [error] is the framework's internal keystore error. */
private fun isAndroidKeyStoreException(error: Throwable): Boolean {
    return error.javaClass.name == ANDROID_KEY_STORE_EXCEPTION_CLASS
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
/** Separates a system or busy keystore failure from a key gone for good. */
private fun classifyAndroidKeyStoreException(error: Throwable): PeakKeystoreAnswer {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        return classifyModernAndroidKeyStoreException(error)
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

// What:     `classifyModernAndroidKeyStoreException(error)` reads the API 33 numeric error code.
// Why:      the numeric code separates key-gone codes from system and transient keystore failures.
//
// In TS you'd write (pseudocode):
// ```ts
// function classifyModernAndroidKeyStoreException(error: AndroidKeyStoreException): PeakKeystoreAnswer {
//   return [6, 7, 14].includes(error.getNumericErrorCode()) ? "LOST" : "UNREACHABLE";
// }
// ```
/** Classifies an API 33 keystore error by its numeric public code. */
@RequiresApi(Build.VERSION_CODES.TIRAMISU)
private fun classifyModernAndroidKeyStoreException(error: Throwable): PeakKeystoreAnswer {
    /** Typed framework exception whose numeric code this release exposes. */
    val keyStoreError: AndroidKeyStoreException = error as AndroidKeyStoreException
    /** Numeric public error code the framework publishes for this internal code. */
    val code: Int = keyStoreError.getNumericErrorCode()
    return when (code) {
        AndroidKeyStoreException.ERROR_KEY_DOES_NOT_EXIST,
        AndroidKeyStoreException.ERROR_KEY_CORRUPTED,
        AndroidKeyStoreException.ERROR_KEY_NOT_TEMPORALLY_VALID,
        -> PeakKeystoreAnswer.Lost
        else -> PeakKeystoreAnswer.Unreachable
    }
}
