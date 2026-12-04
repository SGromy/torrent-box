package fr.torrentbox.remote

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File
import java.util.Base64

/** Run against examples/remote_fixture only, after ARTEMIS exploration of the debug app. */
@RunWith(AndroidJUnit4::class)
class AssociationTest {
    private fun fixture(): String {
        val encoded = InstrumentationRegistry.getArguments().getString("fixture") ?: error("Start the isolated HTTPS fixture and supply its pairing via the test runner.")
        val raw = String(Base64.getDecoder().decode(encoded), Charsets.UTF_8)
        check(java.net.URI(JSONObject(raw).getString("url")).port == 42876)
        RemoteClient(Pairing.parse(raw)).use { client ->
            val state = client.state()
            check(state.readers.single().id == "fixture-tv" && state.films.size == 2 && state.films.all { it.title.endsWith("Démonstration") })
        }
        return raw
    }

    @Test fun acceptsLocalFixtureAndRejectsUnsafeAssociationAddresses() {
        val original = fixture()
        Pairing.parse(original)
        for (url in listOf("http://127.0.0.1:42876", "https://example.com:42876", "https://8.8.8.8:42876", "https://user@192.168.1.1:42876", "https://192.168.1.1:42876/path", "https://192.168.1.1:42876?token=oops", "https://192.168.1.1:42876#oops", "https://192.168.001.1:42876")) {
            assertTrue("Unsafe association address accepted", runCatching { Pairing.parse(JSONObject(original).put("url", url).toString()) }.isFailure)
        }
        assertTrue(runCatching { Pairing.parse(JSONObject(original).put("token", "incorrect").toString()) }.isFailure)
        assertTrue(runCatching { Pairing.parse(JSONObject(original).put("version", 99).toString()) }.isFailure)
    }

    @Test fun tlsAuthenticatesServerAndRejectsIncorrectToken() {
        val raw = fixture()
        RemoteClient(Pairing.parse(raw)).use { client -> assertTrue(client.state().ready) }
        val invalid = JSONObject(raw).put("token", "0".repeat(64)).toString()
        RemoteClient(Pairing.parse(invalid)).use { client ->
            val error = runCatching { client.state() }.exceptionOrNull()
            assertTrue("Invalid token must be rejected", error is RemoteFailure)
        }
    }

    @Test fun closingAnEstablishedTlsConnectionFromMainDoesNotBreakAssociation() {
        val client = RemoteClient(Pairing.parse(fixture()))
        try {
            assertTrue(client.state().ready)
            // Reproduce the ViewModel's former use/close sequence after an IO request.
            // Android's main-thread network policy must stay enabled.
            InstrumentationRegistry.getInstrumentation().runOnMainSync { client.close() }
        } finally { client.close() }
    }

    @Test fun encryptedStorageSurvivesReloadAndDetectsTampering() {
        // A dedicated folder and AAD isolate these files from the application's association.
        val base = InstrumentationRegistry.getInstrumentation().targetContext
        val isolatedFolder = File(base.noBackupFilesDir, "validation-${java.util.UUID.randomUUID()}").apply { check(mkdirs()) }
        val context = object : android.content.ContextWrapper(base) {
            override fun getNoBackupFilesDir(): File = isolatedFolder
            override fun getPackageName(): String = base.packageName + ".validation"
        }
        val store = PairingStore(context)
        val pairing = Pairing.parse(fixture())
        val file = File(context.noBackupFilesDir, "association.enc")
        try {
            store.save(pairing)
            val first = file.readBytes()
            assertFalse("Token must not be stored in clear", String(first, Charsets.ISO_8859_1).contains(pairing.token))
            assertTrue("Stored association must reload", store.load()?.token == pairing.token)
            store.save(pairing)
            val second = file.readBytes()
            assertFalse("Each encryption must use a fresh IV", first.contentEquals(second))
            second[second.lastIndex] = (second.last().toInt() xor 1).toByte()
            file.writeBytes(second)
            assertTrue("Tampered ciphertext must fail authentication", runCatching { store.load() }.isFailure)
        } finally { store.clear(); isolatedFolder.delete() }
        assertNull(store.load())
    }

    @Test fun wifiDiscoveryConnectsWithoutApprovalAndControlsOnlySyntheticReader() {
        val expected = Pairing.parse(fixture())
        val pc = Discovery.find(InstrumentationRegistry.getInstrumentation().targetContext)
        assertNotNull("Synthetic PC should be discovered on Wi-Fi", pc)
        check(pc!!.identity.certificate.encoded.contentEquals(expected.certificate.encoded))
        val id = java.util.UUID.randomUUID().toString().replace("-", "") + java.util.UUID.randomUUID().toString().replace("-", "")
        val pairing = RemoteClient(pc.identity).use { it.requestPairing(id, "Validation Android") }
        RemoteClient(pairing).use { client ->
            val library = client.state()
            check(library.readers.single().id == "fixture-tv" && library.films.all { it.title.endsWith("Démonstration") })
            try {
                client.play(library.films.first(), library.readers.single())
                assertTrue(client.state().playing?.title == library.films.first().title)
                client.control("pause")
                assertTrue(client.state().message.contains("pause"))
                client.control("resume")
                assertTrue(client.state().message.contains("reprise"))
            } finally { client.control("stop") }
            assertNull(client.state().playing)
        }
    }
}
