package app.violet.auth.crypto;

import static org.junit.Assert.assertArrayEquals;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertThrows;

import androidx.test.ext.junit.runners.AndroidJUnit4;

import java.security.GeneralSecurityException;
import java.security.SecureRandom;
import java.util.Arrays;

import org.junit.After;
import org.junit.Before;
import org.junit.Test;
import org.junit.runner.RunWith;

@RunWith(AndroidJUnit4.class)
public final class VaultKeyStoreTest {
    private static final String TEST_ALIAS = "app.violet.auth.test.wrap.v1";
    private final VaultKeyStore keyStore = new VaultKeyStore(TEST_ALIAS);

    @Before
    public void setUp() throws Exception {
        keyStore.deleteWrappingKey();
    }

    @After
    public void tearDown() throws Exception {
        keyStore.deleteWrappingKey();
    }

    @Test
    public void createsWrapsAndUnwrapsA256BitDek() throws Exception {
        keyStore.createWrappingKey();
        byte[] dek = new byte[32];
        new SecureRandom().nextBytes(dek);

        byte[] envelope = keyStore.wrapDek(dek);
        byte[] restored = keyStore.unwrapDek(envelope);

        assertEquals(66, envelope.length);
        assertArrayEquals(dek, restored);
        Arrays.fill(dek, (byte) 0);
        Arrays.fill(restored, (byte) 0);
    }

    @Test
    public void rejectsTamperedCiphertextOrTag() throws Exception {
        keyStore.createWrappingKey();
        byte[] dek = new byte[32];
        new SecureRandom().nextBytes(dek);
        byte[] envelope = keyStore.wrapDek(dek);
        envelope[envelope.length - 1] ^= 0x01;

        assertThrows(GeneralSecurityException.class, () -> keyStore.unwrapDek(envelope));
        Arrays.fill(dek, (byte) 0);
    }

    @Test
    public void rejectsMalformedAndUnsupportedEnvelopes() throws Exception {
        keyStore.createWrappingKey();

        assertThrows(GeneralSecurityException.class, () -> keyStore.unwrapDek(null));
        assertThrows(GeneralSecurityException.class, () -> keyStore.unwrapDek(new byte[12]));

        byte[] malformed = new byte[66];
        malformed[0] = 'V';
        malformed[1] = 'A';
        malformed[2] = 'K';
        malformed[3] = 'W';
        malformed[4] = 2;
        malformed[5] = 12;
        assertThrows(GeneralSecurityException.class, () -> keyStore.unwrapDek(malformed));
    }

    @Test
    public void missingKeyDoesNotSilentlyCreateReplacement() throws Exception {
        keyStore.createWrappingKey();
        byte[] dek = new byte[32];
        new SecureRandom().nextBytes(dek);
        byte[] envelope = keyStore.wrapDek(dek);
        keyStore.deleteWrappingKey();

        assertThrows(GeneralSecurityException.class, () -> keyStore.unwrapDek(envelope));
        assertThrows(GeneralSecurityException.class, () -> keyStore.wrapDek(dek));
        Arrays.fill(dek, (byte) 0);
    }

    @Test
    public void rejectsDekWithWrongLength() throws Exception {
        keyStore.createWrappingKey();
        assertThrows(GeneralSecurityException.class, () -> keyStore.wrapDek(new byte[31]));
    }
}
