package fr.torrentbox.remote

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Stop
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

/** Bottom bar shown while a video plays: title, state word, Pause / Resume (56 dp, haptic) and Stop (48 dp). */
@Composable
fun NowPlayingBar(playing: Playing, enabled: Boolean, command: (String, (RemoteClient) -> Unit) -> Unit) {
    val colors = MaterialTheme.colorScheme
    val haptic = LocalHapticFeedback.current
    val dot = when (playing.paused) { false -> colors.primary; true -> colors.tertiary; null -> colors.outline }
    val word = (if (playing.paused == true) "En pause" else "Lecture") + " · " + playing.reader
    Surface(color = colors.surfaceContainer, tonalElevation = 3.dp) {
        Column(Modifier.fillMaxWidth()) {
            HorizontalDivider(thickness = 1.dp, color = colors.outlineVariant)
            Row(Modifier.navigationBarsPadding().padding(horizontal = 16.dp, vertical = 8.dp).heightIn(min = 72.dp),
                verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Column(Modifier.weight(1f)) {
                    // Two lines: at 200 % font scale a single line next to three 56/48 dp buttons keeps 6-8 characters.
                    Text(displayTitle(playing.title), style = MaterialTheme.typography.titleMedium, color = colors.onSurface, maxLines = 2, overflow = TextOverflow.Ellipsis)
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        StatusDot(dot)
                        Text(word, Modifier.semantics { liveRegion = LiveRegionMode.Polite }, style = MaterialTheme.typography.labelMedium, color = colors.onSurfaceVariant)
                    }
                }
                // Both commands stay available while the TV has not reported its state (paused == null).
                if (playing.paused != true) TransportButton(Icons.Default.Pause, "Pause", enabled) {
                    haptic.performHapticFeedback(HapticFeedbackType.LongPress); command("Pause envoyée") { it.control("pause") }
                }
                if (playing.paused != false) TransportButton(Icons.Default.PlayArrow, "Reprendre", enabled) {
                    haptic.performHapticFeedback(HapticFeedbackType.LongPress); command("Reprise envoyée") { it.control("resume") }
                }
                IconButton(onClick = { command("Arrêt envoyé") { it.control("stop") } }, enabled = enabled, modifier = Modifier.size(48.dp)) {
                    // Default tint = onSurface here, and IconButton dims it when disabled.
                    Icon(Icons.Default.Stop, "Arrêter")
                }
            }
        }
    }
}

@Composable
private fun TransportButton(icon: ImageVector, label: String, enabled: Boolean, onClick: () -> Unit) {
    FilledTonalIconButton(onClick = onClick, enabled = enabled, modifier = Modifier.size(56.dp)) { Icon(icon, label, Modifier.size(28.dp)) }
}
