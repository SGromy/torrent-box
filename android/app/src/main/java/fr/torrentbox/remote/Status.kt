package fr.torrentbox.remote

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.WifiOff
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

/** 6 dp state marker; the word next to it carries the meaning, so TalkBack skips the dot. */
@Composable
fun StatusDot(color: Color) {
    Box(Modifier.size(6.dp).clearAndSetSemantics {}.background(color, CircleShape))
}

/** Status line under the app name: marker + word, spinner while something runs, PC message when it explains a block. */
@Composable
fun ConnectionStatus(state: RemoteUiState, reader: Reader?) {
    val colors = MaterialTheme.colorScheme
    val library = state.library
    val firstLoad = state.initializing || (state.paired && library == null && state.error == null)
    val settling = library != null && (library.busy || library.scanning || !library.ready)
    val word = when {
        firstLoad -> "Connexion au PC…"
        !state.connected -> "PC injoignable"
        settling -> "Connecté"
        reader != null -> "Connecté · ${reader.name}"
        else -> "Connecté · Aucun lecteur"
    }
    // A PC error is shown as an ErrorCard by the screen, never duplicated here.
    val message = library?.message?.takeIf { it.isNotBlank() && !library.error && settling }
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        when {
            firstLoad -> StatusDot(colors.outline)
            !state.connected -> Icon(Icons.Default.WifiOff, null, Modifier.size(16.dp), tint = colors.error)
            settling -> StatusDot(colors.tertiary)
            else -> StatusDot(colors.primary)
        }
        Text(word, Modifier.semantics { liveRegion = LiveRegionMode.Polite }, style = MaterialTheme.typography.labelMedium, color = colors.onSurfaceVariant)
        if (state.working || library?.busy == true || library?.scanning == true) CircularProgressIndicator(Modifier.size(16.dp), strokeWidth = 2.dp)
        message?.let {
            Text(it, Modifier.weight(1f, fill = false), style = MaterialTheme.typography.bodySmall, color = colors.onSurfaceVariant,
                maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
    }
}

/** Persistent error state; the live region sits on the text itself so TalkBack reads the message, not a container. */
@Composable
fun ErrorCard(message: String, modifier: Modifier = Modifier) {
    Surface(color = MaterialTheme.colorScheme.errorContainer, shape = RoundedCornerShape(12.dp), modifier = modifier.fillMaxWidth()) {
        Text(message, Modifier.padding(16.dp).semantics { liveRegion = LiveRegionMode.Assertive },
            style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onErrorContainer)
    }
}

@Composable
fun EmptyState(icon: ImageVector, title: String, body: String?, action: (@Composable () -> Unit)? = null) {
    Column(Modifier.fillMaxWidth().padding(horizontal = 24.dp, vertical = 48.dp),
        horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Icon(icon, null, Modifier.size(48.dp), tint = MaterialTheme.colorScheme.outline)
        Text(title, style = MaterialTheme.typography.titleMedium, textAlign = TextAlign.Center)
        body?.let { Text(it, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant, textAlign = TextAlign.Center) }
        action?.invoke()
    }
}
