// What:     `package dev.monochromatic.musicplayer` places these host tests beside the
//           keystore wrapper whose failure mapping they pin.
// Why:      The cache's answer decides whether the player retries or starts a new store,
//           so every exception class the wrapper maps needs an asserted answer.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     The Android keystore exception imports name the concrete framework failures
//           the wrapper maps.
// Why:      Each mapped class is constructed here and checked against its expected answer.
//
// In TS you'd write (pseudocode):
// ```ts
// import {
//   KeyExpiredException, KeyNotYetValidException, KeyPermanentlyInvalidatedException,
//   UserNotAuthenticatedException, BackendBusyException, StrongBoxUnavailableException,
// } from "android/security/keystore";
// ```
import android.os.Build
import android.security.keystore.BackendBusyException
import android.security.keystore.KeyExpiredException
import android.security.keystore.KeyNotYetValidException
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.StrongBoxUnavailableException
import android.security.keystore.UserNotAuthenticatedException

// What:     The standard security imports name the JCA exceptions loading, reading and
//           using the key throw.
// Why:      The tests construct each class so the mapping is checked against the real type.
//
// In TS you'd write (pseudocode):
// ```ts
// import { KeyStoreException, ProviderException, UnrecoverableKeyException } from "java/security";
// ```
import java.io.IOException
import java.security.InvalidAlgorithmParameterException
import java.security.InvalidKeyException
import java.security.KeyStoreException
import java.security.NoSuchAlgorithmException
import java.security.ProviderException
import java.security.UnrecoverableKeyException
import java.security.cert.CertificateException
import javax.crypto.AEADBadTagException
import javax.crypto.BadPaddingException
import javax.crypto.IllegalBlockSizeException

// What:     `import org.junit.After` restores the release level after a legacy-message test.
// Why:      One framework jar serves every case, so the SDK_INT field is moved and put back.
//
// In TS you'd write (pseudocode):
// ```ts
// import { afterEach } from "vitest";
// ```
import org.junit.After

// What:     `import org.junit.Assert.assertSame` checks one answer object identity.
// Why:      The answer objects are singleton `data object` variants, so identity is equality.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertSame } from "node:assert";
// ```
import org.junit.Assert.assertSame

// What:     `import org.junit.Test` registers each mapping case.
// Why:      The task prints each test's name and status from this runner.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "vitest";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` and `RobolectricTestRunner` load the Android
//           framework classes the mapped exceptions belong to.
// Why:      Plain JVM tests cannot construct Android framework exceptions.
//
// In TS you'd write (pseudocode):
// ```ts
// // No runner annotation in TS.
// ```
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.util.ReflectionHelpers

// What:     `private fun unrecoverableWithCause(cause)` builds an `UnrecoverableKeyException`
//           whose cause is [cause].
// Why:      The Android provider wraps its key-store error as the cause, and the mapping reads it.
//
// In TS you'd write (pseudocode):
// ```ts
// const unrecoverableWithCause = (cause: Error): UnrecoverableKeyException => {
//   const error = new UnrecoverableKeyException("failed");
//   error.initCause(cause);
//   return error;
// };
// ```
private fun unrecoverableWithCause(cause: Throwable): UnrecoverableKeyException {
    /** Error whose cause is set before it reaches the classifier. */
    val error = UnrecoverableKeyException("failed")
    error.initCause(cause)
    return error
}

// What:     `private fun androidKeyStoreException(errorCode, message)` builds the hidden
//           framework `android.security.KeyStoreException` through reflection.
// Why:      Its constructor is hidden from the app compile surface, while the failure objects
//           wrap it as their cause, so tests must build it without naming the hidden constructor.
//
// In TS you'd write (pseudocode):
// ```ts
// const androidKeyStoreException = (errorCode: number, message: string): Error => {
//   const type = Class.forName("android.security.KeyStoreException");
//   return type.getDeclaredConstructor(Int::class.javaPrimitiveType, String::class.java).newInstance(errorCode, message);
// };
// ```
private fun androidKeyStoreException(errorCode: Int, message: String): Throwable {
    /** Framework class that carries the internal keystore error code. */
    val type: Class<*> = Class.forName("android.security.KeyStoreException")
    /** Hidden two-argument constructor of that framework class. */
    val constructor = type.getDeclaredConstructor(Int::class.javaPrimitiveType, String::class.java)
    constructor.isAccessible = true
    return constructor.newInstance(errorCode, message) as Throwable
}

// What:     `class KeystoreErrorMappingTest` pins each mapped exception class to its answer.
// Why:      An away keystore must become Unreachable and a key gone for good must become Lost.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("keystore error mapping", () => { /* cases */ });
// ```
@RunWith(RobolectricTestRunner::class)
class KeystoreErrorMappingTest {
    /** Loopback release level the Robolectric jar reports before a legacy case moves it. */
    private val loadedSdkInt: Int = Build.VERSION.SDK_INT

    /** Restores the framework jar's release level after each case. */
    @After
    fun restoreReleaseLevel() {
        ReflectionHelpers.setStaticField(Build.VERSION::class.java, "SDK_INT", loadedSdkInt)
    }

    /** A missing AndroidKeyStore provider during getInstance maps to Unreachable. */
    @Test
    fun javaSecurityKeyStoreExceptionIsUnreachable() {
        assertSame(PeakKeystoreAnswer.Unreachable, classifyKeystoreFailure(KeyStoreException("AndroidKeyStore not found")))
    }

    /** An I/O failure while loading the keystore maps to Unreachable. */
    @Test
    fun keyStoreLoadIoExceptionIsUnreachable() {
        assertSame(PeakKeystoreAnswer.Unreachable, classifyKeystoreFailure(IOException("keystore load failed")))
    }

    /** A missing load algorithm maps to Unreachable. */
    @Test
    fun keyStoreLoadNoSuchAlgorithmExceptionIsUnreachable() {
        assertSame(PeakKeystoreAnswer.Unreachable, classifyKeystoreFailure(NoSuchAlgorithmException("missing")))
    }

    /** A certificate-loading failure maps to Unreachable. */
    @Test
    fun keyStoreLoadCertificateExceptionIsUnreachable() {
        assertSame(PeakKeystoreAnswer.Unreachable, classifyKeystoreFailure(CertificateException("bad cert")))
    }

    /** A provider runtime failure maps to Unreachable. */
    @Test
    fun providerExceptionIsUnreachable() {
        assertSame(PeakKeystoreAnswer.Unreachable, classifyKeystoreFailure(ProviderException("provider failed")))
    }

    /** A busy keystore backend maps to Unreachable. */
    @Test
    fun backendBusyExceptionIsUnreachable() {
        assertSame(PeakKeystoreAnswer.Unreachable, classifyKeystoreFailure(BackendBusyException(100L)))
    }

    /** An unavailable StrongBox maps to Unreachable. */
    @Test
    fun strongBoxUnavailableExceptionIsUnreachable() {
        assertSame(PeakKeystoreAnswer.Unreachable, classifyKeystoreFailure(StrongBoxUnavailableException("none")))
    }

    /** The KeyStore2 "could not connect" state maps to Unreachable. */
    @Test
    fun illegalStateExceptionIsUnreachable() {
        assertSame(
            PeakKeystoreAnswer.Unreachable,
            classifyKeystoreFailure(IllegalStateException("Could not connect to Keystore service")),
        )
    }

    /** A permanently invalidated key maps to Lost. */
    @Test
    fun keyPermanentlyInvalidatedExceptionIsLost() {
        assertSame(PeakKeystoreAnswer.Lost, classifyKeystoreFailure(KeyPermanentlyInvalidatedException()))
    }

    /** An expired key maps to Lost. */
    @Test
    fun keyExpiredExceptionIsLost() {
        assertSame(PeakKeystoreAnswer.Lost, classifyKeystoreFailure(KeyExpiredException()))
    }

    /** A not-yet-valid key maps to Unreachable until its validity window opens. */
    @Test
    fun keyNotYetValidExceptionIsUnreachable() {
        assertSame(PeakKeystoreAnswer.Unreachable, classifyKeystoreFailure(KeyNotYetValidException()))
    }

    /** A key that needs user authentication maps to Unreachable until the device unlocks. */
    @Test
    fun userNotAuthenticatedExceptionIsUnreachable() {
        assertSame(PeakKeystoreAnswer.Unreachable, classifyKeystoreFailure(UserNotAuthenticatedException()))
    }

    /** An UnrecoverableKeyException with no cause maps to Lost. */
    @Test
    fun unrecoverableKeyExceptionWithoutCauseIsLost() {
        assertSame(PeakKeystoreAnswer.Lost, classifyKeystoreFailure(UnrecoverableKeyException("missing")))
    }

    /** An UnrecoverableKeyException wrapping a gone key maps to Lost. */
    @Test
    fun unrecoverableKeyExceptionWithKeyGoneCauseIsLost() {
        assertSame(
            PeakKeystoreAnswer.Lost,
            classifyKeystoreFailure(unrecoverableWithCause(KeyPermanentlyInvalidatedException())),
        )
        assertSame(
            PeakKeystoreAnswer.Lost,
            classifyKeystoreFailure(unrecoverableWithCause(androidKeyStoreException(8, "Key blob corrupted"))),
        )
    }

    /** An UnrecoverableKeyException wrapping a system error maps to Unreachable. */
    @Test
    fun unrecoverableKeyExceptionWithSystemCauseIsUnreachable() {
        assertSame(
            PeakKeystoreAnswer.Unreachable,
            classifyKeystoreFailure(unrecoverableWithCause(androidKeyStoreException(4, "System error"))),
        )
    }

    /** On releases before API 33, the system-error message maps to Unreachable. */
    @Test
    fun legacySystemErrorMessageIsUnreachable() {
        ReflectionHelpers.setStaticField(Build.VERSION::class.java, "SDK_INT", 26)
        assertSame(
            PeakKeystoreAnswer.Unreachable,
            classifyKeystoreFailure(unrecoverableWithCause(androidKeyStoreException(4, "System error"))),
        )
    }

    /** On releases before API 33, the corrupted-key message maps to Lost. */
    @Test
    fun legacyKeyCorruptedMessageIsLost() {
        ReflectionHelpers.setStaticField(Build.VERSION::class.java, "SDK_INT", 26)
        assertSame(
            PeakKeystoreAnswer.Lost,
            classifyKeystoreFailure(unrecoverableWithCause(androidKeyStoreException(8, "Key blob corrupted"))),
        )
    }

    /** An InvalidKeyException wrapping a system error maps to Unreachable. */
    @Test
    fun invalidKeyExceptionWithSystemCauseIsUnreachable() {
        /** InvalidKeyException whose cause is a system keystore error. */
        val error = InvalidKeyException("Keystore operation failed")
        error.initCause(androidKeyStoreException(4, "System error"))
        assertSame(PeakKeystoreAnswer.Unreachable, classifyKeystoreFailure(error))
    }

    /** An InvalidKeyException without a recognized cause maps to Lost. */
    @Test
    fun invalidKeyExceptionWithoutRecognizedCauseIsLost() {
        assertSame(PeakKeystoreAnswer.Lost, classifyKeystoreFailure(InvalidKeyException("Wrong key usage")))
    }

    /** An authentication-tag failure during decryption maps to Lost. */
    @Test
    fun aeadBadTagExceptionIsLost() {
        assertSame(PeakKeystoreAnswer.Lost, classifyKeystoreFailure(AEADBadTagException("bad tag")))
    }

    /** A padding failure during decryption maps to Lost. */
    @Test
    fun badPaddingExceptionIsLost() {
        assertSame(PeakKeystoreAnswer.Lost, classifyKeystoreFailure(BadPaddingException("bad padding")))
    }

    /** An illegal block size with no system cause maps to Lost. */
    @Test
    fun illegalBlockSizeExceptionIsLost() {
        assertSame(PeakKeystoreAnswer.Lost, classifyKeystoreFailure(IllegalBlockSizeException("bad length")))
    }

    /** An illegal block size wrapping a system error maps to Unreachable. */
    @Test
    fun illegalBlockSizeExceptionWithSystemCauseIsUnreachable() {
        /** IllegalBlockSizeException whose cause is a system keystore error. */
        val error = IllegalBlockSizeException("operation failed")
        error.initCause(androidKeyStoreException(4, "System error"))
        assertSame(PeakKeystoreAnswer.Unreachable, classifyKeystoreFailure(error))
    }

    /** An invalid GCM parameter maps to Lost. */
    @Test
    fun invalidAlgorithmParameterExceptionIsLost() {
        assertSame(PeakKeystoreAnswer.Lost, classifyKeystoreFailure(InvalidAlgorithmParameterException("bad nonce")))
    }

    /** An invalid argument while using the key maps to Lost. */
    @Test
    fun illegalArgumentExceptionIsLost() {
        assertSame(PeakKeystoreAnswer.Lost, classifyKeystoreFailure(IllegalArgumentException("bad key")))
    }

    /** An unexpected exception class maps to Unreachable rather than silently Lost. */
    @Test
    fun unexpectedExceptionIsUnreachable() {
        assertSame(PeakKeystoreAnswer.Unreachable, classifyKeystoreFailure(Exception("unknown failure")))
    }
}
