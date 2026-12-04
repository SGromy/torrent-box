package fr.torrentbox.remote

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Movie
import androidx.compose.material.icons.filled.PauseCircle
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.PlayCircle
import androidx.compose.material3.Icon
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

private const val DISABLED_ALPHA = 0.38f

/**
 * One video of the library: a 72 dp two-line row. Tapping it plays the video on the selected reader.
 * `playing` is the library's current playback; the row of that video shows its state instead of size/folder.
 */
@Composable
fun FilmRow(film: Film, reader: Reader?, playing: Playing?, enabled: Boolean, command: (String, (RemoteClient) -> Unit) -> Unit) {
    val colors = MaterialTheme.colorScheme
    // Playing.title is the only key shared with Film.
    val current = playing?.takeIf { it.title == film.title }
    val isPlaying = current != null
    val canPlay = enabled && reader != null
    // ListItem has no `enabled`: the M3 disabled alpha is applied through the regular colors.
    val alpha = if (canPlay) 1f else DISABLED_ALPHA
    val supporting = if (current != null) {
        (if (current.paused == true) "En pause" else "Lecture") + " · " + current.reader
    } else {
        listOfNotNull(formatSize(film.size), film.folder.takeIf { it.isNotBlank() && it != film.title }).joinToString(" · ")
    }
    ListItem(
        headlineContent = { Text(displayTitle(film.title), style = MaterialTheme.typography.titleMedium, maxLines = 2, overflow = TextOverflow.Ellipsis) },
        supportingContent = { Text(supporting, style = MaterialTheme.typography.bodySmall, maxLines = 1, overflow = TextOverflow.Ellipsis) },
        leadingContent = {
            val icon = when {
                current == null -> Icons.Default.Movie
                current.paused == true -> Icons.Default.PauseCircle
                else -> Icons.Default.PlayCircle
            }
            Icon(icon, null, Modifier.size(24.dp))
        },
        trailingContent = if (isPlaying) null else { { Icon(Icons.Default.PlayArrow, null) } },
        colors = ListItemDefaults.colors(containerColor = Color.Transparent,
            headlineColor = colors.onSurface.copy(alpha = alpha), supportingColor = colors.onSurfaceVariant.copy(alpha = alpha),
            leadingIconColor = colors.primary.copy(alpha = alpha), trailingIconColor = colors.onSurfaceVariant.copy(alpha = alpha)),
        modifier = Modifier.clickable(enabled = canPlay && !isPlaying, onClickLabel = "Lire sur la TV", role = Role.Button) {
            // A new video replaces the current one: the PC stops it first.
            reader?.let { device ->
                command("Lecture envoyée à ${device.name}" + if (playing != null) " (remplace la vidéo en cours)" else "") { it.play(film, device) }
            }
        },
    )
}
