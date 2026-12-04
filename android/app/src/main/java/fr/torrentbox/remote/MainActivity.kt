package fr.torrentbox.remote

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.lifecycleScope
import androidx.lifecycle.repeatOnLifecycle
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

class MainActivity : ComponentActivity() {
    private val model: RemoteViewModel by viewModels()
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // Test-only entry point. The release application never imports credentials from intents.
        if (BuildConfig.DEBUG && savedInstanceState == null) {
            intent.getStringExtra("fixture_pairing_base64")?.let { encoded ->
                runCatching { String(java.util.Base64.getDecoder().decode(encoded), Charsets.UTF_8) }.getOrNull()?.let(model::pair)
                intent.removeExtra("fixture_pairing_base64")
            }
        }
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) {
            model.foreground(true)
            try { while (true) { model.refresh(); delay(2500) } } finally { model.foreground(false) }
        } }
        enableEdgeToEdge()
        setContent {
            TorrentBoxTheme {
                val state by model.state.collectAsStateWithLifecycle()
                RemoteScreen(state, model::pair, model::selectReader, model::command, model::dismissNotice, model::forget)
            }
        }
    }
}

/** Routes to pairing or to the library; the library screen also covers initialization and the first load. */
@Composable
fun RemoteScreen(state: RemoteUiState, pair: (String) -> Unit, select: (String) -> Unit,
                 command: (String, (RemoteClient) -> Unit) -> Unit, dismiss: () -> Unit, forget: () -> Unit) {
    if (!state.paired && !state.initializing) PairingScreen(state, pair)
    else LibraryScreen(state, select, command, dismiss, forget)
}
