package fr.torrentbox.remote

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import java.io.IOException
import javax.net.ssl.SSLException

data class RemoteUiState(val initializing: Boolean = true, val paired: Boolean = false, val working: Boolean = false,
                         val discoveryMessage: String = "Recherche de Torrent Box sur le réseau…",
                         val connected: Boolean = false, val library: Library? = null, val selectedReader: String? = null, val error: String? = null,
                         val notice: Notice? = null)

/** Result of the last command: kept until dismissed or replaced, unlike connection errors. */
data class Notice(val text: String, val failed: Boolean)

class RemoteViewModel(app: Application) : AndroidViewModel(app) {
    private val store = PairingStore(app)
    private var client: RemoteClient? = null
    private val mutex = Mutex()
    private var discoveryJob: Job? = null
    private var foreground = false
    private var connectionFailures = 0
    private val mutableState = MutableStateFlow(RemoteUiState())
    val state = mutableState.asStateFlow()
    init {
        viewModelScope.launch {
            mutex.withLock {
                try {
                    client = withContext(Dispatchers.IO) { store.load()?.let(::RemoteClient) }
                    mutableState.update { it.copy(initializing = false, paired = client != null) }
                } catch (_: Exception) {
                    mutableState.update { it.copy(initializing = false, error = "Nouvelle recherche du PC en cours…") }
                }
            }
            refresh()
            if (client == null) discover()
        }
    }
    private fun explain(error: Exception): String = when (error) {
        is RemoteFailure -> error.userMessage
        is SSLException -> "La connexion au PC a changé. Reconnexion automatique en cours…"
        is IOException -> "PC injoignable. Gardez Torrent Box ouvert et connectez les deux appareils au même Wi-Fi."
        is org.json.JSONException -> "Réponse inattendue du PC. Mettez à jour Torrent Box sur le PC et sur le téléphone."
        else -> "Connexion impossible. Réessayez dans un instant."
    }
    /** Network failures are explained as such; anything else comes from the code or its content. */
    private fun explainPairing(error: Exception): String =
        if (error is IOException || error is RemoteFailure) explain(error)
        else "Association impossible : code invalide ou versions incompatibles. Copiez à nouveau le code depuis le PC."
    private fun accept(library: Library) {
        connectionFailures = 0
        mutableState.update { old -> old.copy(library = library, connected = true, error = null,
            selectedReader = old.selectedReader?.takeIf { id -> library.readers.any { it.id == id } } ?: library.readers.firstOrNull()?.id) }
    }
    suspend fun refresh() {
        if (!mutex.tryLock()) return
        try {
            val current = client ?: return
            try { accept(withContext(Dispatchers.IO) { current.state() }) }
            catch (e: Exception) {
                if (e is kotlinx.coroutines.CancellationException) throw e
                // Only network failures mean the PC moved or changed; other errors keep the pairing.
                if (e is IOException) connectionFailures++
                if (connectionFailures >= 3 || (e is RemoteFailure && e.reassociate)) {
                    current.close(); client = null
                    mutableState.value = RemoteUiState(initializing = false)
                    discover()
                } else mutableState.update { it.copy(connected = false, error = explain(e)) }
            }
        } finally { mutex.unlock() }
    }
    fun pair(raw: String) {
        if (state.value.working) return
        discoveryJob?.cancel(); discoveryJob = null
        mutableState.update { it.copy(working = true, error = null) }
        viewModelScope.launch {
            mutex.withLock {
                var candidate: RemoteClient? = null
                try {
                    val library = withContext(Dispatchers.IO) {
                        val pairing = Pairing.parse(raw.trim())
                        val next = RemoteClient(pairing).also { candidate = it }
                        val library = next.state()
                        store.save(pairing)
                        library
                    }
                    client?.close(); client = candidate; candidate = null
                    mutableState.update { it.copy(initializing = false, paired = true) }
                    accept(library)
                } catch (e: Exception) {
                    if (e is kotlinx.coroutines.CancellationException) throw e
                    mutableState.update { it.copy(error = explainPairing(e), discoveryMessage = "Nouvelle recherche du PC dans quelques secondes…") }
                } finally { candidate?.close(); mutableState.update { it.copy(working = false) } }
                // A failed attempt must not leave automatic discovery stopped.
                if (!state.value.paired) discover(after = 5000)
            }
        }
    }
    fun selectReader(id: String) { mutableState.update { it.copy(selectedReader = id) } }
    fun foreground(active: Boolean) {
        foreground = active
        if (active) discover() else { discoveryJob?.cancel(); discoveryJob = null }
    }
    private fun discover(after: Long = 0) {
        if (!foreground || state.value.initializing || state.value.working || discoveryJob?.isActive == true || state.value.paired) return
        discoveryJob = viewModelScope.launch {
            delay(after)
            while (!state.value.paired) {
                try {
                    mutableState.update { it.copy(discoveryMessage = "Recherche de Torrent Box sur le réseau…") }
                    val pc = withContext(Dispatchers.IO) { Discovery.find(getApplication()) }
                    if (pc == null) {
                        mutableState.update { it.copy(discoveryMessage = "En attente du PC. Ouvrez Torrent Box sur le même réseau Wi-Fi.") }
                        delay(6000); continue
                    }
                    val id = java.util.UUID.randomUUID().toString().replace("-", "") + java.util.UUID.randomUUID().toString().replace("-", "")
                    val accepted = withContext(Dispatchers.IO) {
                        RemoteClient(pc.identity).use { local ->
                            local.requestPairing(id, (android.os.Build.MANUFACTURER + " " + android.os.Build.MODEL).take(60))
                        }
                    }
                    mutableState.update { it.copy(discoveryMessage = "PC trouvé. Chargement des vidéos…", error = null) }
                    discoveryJob = null
                    pair(accepted.encoded)
                    return@launch
                } catch (e: Exception) {
                    if (e is kotlinx.coroutines.CancellationException) throw e
                    // Only exception types and code locations: never credentials or response bodies.
                    android.util.Log.w("TorrentBoxDiscovery", e.javaClass.simpleName + " at " +
                        e.stackTrace.take(8).joinToString(" <- ") { "${it.className}.${it.methodName}:${it.lineNumber}" })
                    mutableState.update { it.copy(discoveryMessage = "Connexion automatique indisponible pour le moment. Nouvelle recherche dans quelques secondes.") }
                }
                delay(10000)
            }
        }
    }
    /** `done` confirms the command once the PC has accepted it. */
    fun command(done: String, action: (RemoteClient) -> Unit) {
        if (state.value.working || !state.value.connected) return
        mutableState.update { it.copy(working = true, notice = null) }
        viewModelScope.launch {
            mutex.withLock {
                try {
                    val current = client ?: return@withLock
                    withContext(Dispatchers.IO) { action(current) }
                    mutableState.update { it.copy(notice = Notice(done, failed = false)) }
                    // The command went through: a failed refresh here is left to the next poll.
                    runCatching { accept(withContext(Dispatchers.IO) { current.state() }) }
                        .exceptionOrNull()?.let { if (it is kotlinx.coroutines.CancellationException) throw it }
                } catch (e: Exception) {
                    if (e is kotlinx.coroutines.CancellationException) throw e
                    mutableState.update { it.copy(notice = Notice(explain(e), failed = true), connected = e is RemoteFailure) }
                } finally { mutableState.update { it.copy(working = false) } }
            }
        }
    }
    fun dismissNotice() { mutableState.update { it.copy(notice = null) } }
    fun forget() {
        if (state.value.working) return
        viewModelScope.launch { mutex.withLock {
            withContext(Dispatchers.IO) { store.clear() }
            client?.close(); client = null; mutableState.value = RemoteUiState(initializing = false)
            discover()
        } }
    }
    override fun onCleared() { client?.close(); super.onCleared() }
}
