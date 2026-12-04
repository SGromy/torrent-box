package fr.torrentbox.remote

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.AtomicFile
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import org.json.JSONObject
import java.net.Proxy
import java.net.URI
import java.security.KeyStore
import java.security.cert.CertificateFactory
import java.security.cert.X509Certificate
import java.util.Base64
import java.util.concurrent.TimeUnit
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import javax.net.ssl.SSLContext
import javax.net.ssl.TrustManagerFactory
import javax.net.ssl.X509TrustManager

// Deliberately not a data class: credentials must never appear in generated toString output.
class Pairing private constructor(val url: String, val certificate: X509Certificate, val token: String, val encoded: String) {
    companion object {
        fun parse(raw: String): Pairing {
            require(raw.length in 1..16384) { "Code d’association invalide." }
            val json = JSONObject(raw)
            require(json.getInt("version") == 1)
            val url = json.getString("url")
            val uri = URI(url)
            require(uri.scheme == "https" && uri.userInfo == null && uri.rawQuery == null && uri.rawFragment == null)
            require(uri.path.isNullOrEmpty() && uri.port in 1..65535)
            val parts = (uri.host ?: "").split('.')
            require(parts.size == 4 && parts.all { it.matches(Regex("0|[1-9][0-9]{0,2}")) && it.toInt() <= 255 })
            val ip = parts.map(String::toInt)
            require(ip[0] == 10 || (ip[0] == 172 && ip[1] in 16..31) || (ip[0] == 192 && ip[1] == 168) || (BuildConfig.DEBUG && ip[0] == 127))
            val token = json.getString("token")
            require(token.matches(Regex("[a-f0-9]{64}")))
            val cert = CertificateFactory.getInstance("X.509").generateCertificate(Base64.getDecoder().decode(json.getString("certificate")).inputStream()) as X509Certificate
            cert.checkValidity()
            return Pairing(url, cert, token, raw)
        }
    }
}

/** Private, non-backed-up storage. Platform-generated GCM IV; fixed versioned AAD. */
class PairingStore(context: Context) {
    private val file = AtomicFile(java.io.File(context.noBackupFilesDir, "association.enc"))
    private val alias = "torrentbox-association-v1"
    private val aad = "${context.packageName}/association/v1".toByteArray()
    private fun key(): SecretKey {
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (store.getKey(alias, null) as? SecretKey)?.let { return it }
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").apply {
            init(KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setKeySize(256).setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build())
        }.generateKey()
    }
    fun load(): Pairing? {
        if (!file.baseFile.exists()) return null
        require(file.baseFile.length() <= 32768)
        val bytes = file.readFully()
        require(bytes.size > 29 && bytes[0] == 1.toByte())
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, bytes.copyOfRange(1, 13)))
        cipher.updateAAD(aad)
        return Pairing.parse(String(cipher.doFinal(bytes.copyOfRange(13, bytes.size)), Charsets.UTF_8))
    }
    fun save(pairing: Pairing) {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, key())
        cipher.updateAAD(aad)
        val bytes = byteArrayOf(1) + cipher.iv + cipher.doFinal(pairing.encoded.toByteArray(Charsets.UTF_8))
        val stream = file.startWrite()
        try { stream.write(bytes); file.finishWrite(stream) } catch (e: Exception) { file.failWrite(stream); throw e }
    }
    fun clear() { file.delete() }
}

/** `folder` is the relative parent folder, empty for a file at the top level. */
data class Film(val torrentId: Long, val fileIndex: Long, val title: String, val size: Long, val folder: String = "")
data class Reader(val id: String, val name: String)
/** `paused` stays null until the TV reports its state, or with an older PC version. */
data class Playing(val title: String, val reader: String, val paused: Boolean? = null)

/** Same base-1024 units as Windows Explorer and the PC application. */
fun formatSize(bytes: Long): String {
    val units = listOf("o" to 1.0, "Ko" to 1024.0, "Mo" to 1024.0 * 1024, "Go" to 1024.0 * 1024 * 1024)
    val (unit, factor) = units.last { bytes >= it.second || it.first == "o" }
    val digits = when (unit) { "Go" -> 2; "Mo" -> 1; else -> 0 }
    return String.format(java.util.Locale.FRANCE, "%.${digits}f %s", bytes / factor, unit)
}
data class Library(val ready: Boolean, val busy: Boolean, val scanning: Boolean, val message: String, val error: Boolean,
                   val films: List<Film>, val readers: List<Reader>, val playing: Playing?)
class RemoteFailure(val userMessage: String, val reassociate: Boolean = false) : Exception(userMessage)

class RemoteClient(private val pairing: Pairing) : java.io.Closeable {
    private val client: OkHttpClient
    init {
        val anchors = KeyStore.getInstance(KeyStore.getDefaultType()).apply { load(null); setCertificateEntry("paired-pc", pairing.certificate) }
        val manager = TrustManagerFactory.getInstance(TrustManagerFactory.getDefaultAlgorithm()).apply { init(anchors) }.trustManagers.single() as X509TrustManager
        val tls = SSLContext.getInstance("TLS").apply { init(null, arrayOf(manager), null) }
        client = OkHttpClient.Builder().sslSocketFactory(tls.socketFactory, manager)
            // OkHttp's default hostname verification remains enabled, including IP SAN verification.
            .proxy(Proxy.NO_PROXY).followRedirects(false).followSslRedirects(false)
            .connectTimeout(5, TimeUnit.SECONDS).readTimeout(8, TimeUnit.SECONDS).callTimeout(10, TimeUnit.SECONDS).build()
    }
    private fun request(path: String, body: String? = null): String {
        val request = Request.Builder().url(pairing.url + path).header("Authorization", "Bearer ${pairing.token}")
        if (body != null) request.post(body.toRequestBody("application/json".toMediaType()))
        client.newCall(request.build()).execute().use { response ->
            if (response.code == 401) throw RemoteFailure("Reconnexion automatique au PC…", reassociate = true)
            val source = response.body?.source() ?: throw RemoteFailure("Réponse du PC vide.")
            val limit = 2L * 1024 * 1024
            source.request(limit + 1)
            if (source.buffer.size > limit) throw RemoteFailure("La liste reçue est trop volumineuse.")
            val text = source.readUtf8()
            if (!response.isSuccessful) {
                val message = runCatching { JSONObject(text).optString("message") }.getOrNull()?.takeIf { it.isNotBlank() && it.length < 400 }
                throw RemoteFailure(message ?: when (response.code) {
                    429 -> "Trop de commandes à la fois. Réessayez dans un instant."
                    503 -> "Le PC ne répond pas. Vérifiez que Torrent Box est ouvert."
                    else -> "Le PC ne peut pas exécuter cette commande pour le moment."
                })
            }
            return text
        }
    }
    fun state(): Library {
        val root = JSONObject(request("/v1/state"))
        val films = root.getJSONArray("films")
        val readers = root.getJSONArray("readers")
        val playing = root.optJSONObject("playing")?.let {
            Playing(it.getString("title"), it.getString("reader"), if (it.isNull("paused")) null else it.getBoolean("paused"))
        }
        return Library(root.getBoolean("ready"), root.getBoolean("busy"), root.getBoolean("scanning"), root.getString("message"), root.getBoolean("error"),
            List(films.length()) { films.getJSONObject(it).let { f -> Film(f.getLong("torrent_id"), f.getLong("file_index"), f.getString("title"), f.getLong("size"), f.optString("folder")) } },
            List(readers.length()) { readers.getJSONObject(it).let { r -> Reader(r.getString("id"), r.getString("name")) } }, playing)
    }
    fun play(film: Film, reader: Reader) { request("/v1/play", JSONObject().put("torrent_id", film.torrentId).put("file_index", film.fileIndex).put("reader_id", reader.id).toString()) }
    fun control(action: String) { require(action in listOf("pause", "resume", "stop")); request("/v1/control", JSONObject.quote(action)) }
    fun scan() { request("/v1/scan", "{}") }
    fun requestPairing(id: String, name: String): Pairing {
        val body = JSONObject().put("id", id)
        body.put("name", name)
        val response = request("/v1/pair/request", body.toString())
        val accepted = Pairing.parse(response)
        require(accepted.url == pairing.url && accepted.certificate.encoded.contentEquals(pairing.certificate.encoded))
        return accepted
    }
    override fun close() {
        // TLS socket shutdown can write a close_notify packet. ViewModel lifecycle
        // callbacks run on Main, where Android forbids even this network operation.
        val cleanup = Runnable {
            client.dispatcher.cancelAll()
            client.connectionPool.evictAll()
        }
        if (android.os.Looper.myLooper() == android.os.Looper.getMainLooper()) {
            client.dispatcher.executorService.execute(cleanup)
        } else {
            cleanup.run()
        }
    }
}
