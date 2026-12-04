package fr.torrentbox.remote

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Cast
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Tv
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch

private const val DISABLED_ALPHA = 0.38f
const val NO_READER_MESSAGE = "Aucun lecteur trouvé. Allumez votre box ou votre TV, puis actualisez."

/** Top bar action opening the reader sheet; TalkBack hears the current reader without opening it. */
@Composable
fun CastButton(reader: Reader?, enabled: Boolean, onClick: () -> Unit) {
    IconButton(onClick = onClick, enabled = enabled,
        modifier = Modifier.size(48.dp).semantics { role = Role.DropdownList; contentDescription = "Lecteur : ${reader?.name ?: "aucun"}" }) {
        Icon(Icons.Default.Cast, null)
    }
}

/**
 * Reader choice and refresh, reachable even when no reader was found.
 * `blocked` is the reason refresh is unavailable (null when it is allowed): the status line is behind the scrim.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ReaderSheet(readers: List<Reader>, selected: String?, scanning: Boolean, blocked: String?,
                select: (String) -> Unit, command: (String, (RemoteClient) -> Unit) -> Unit, onDismiss: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    val scope = rememberCoroutineScope()
    val sheetState = rememberModalBottomSheetState()
    // Animates the sheet down before removing it; swipe and scrim already do this through onDismissRequest.
    val close = { scope.launch { sheetState.hide() }.invokeOnCompletion { if (!sheetState.isVisible) onDismiss() }; Unit }
    // The sheet's own container shows through each row.
    val rowColors = ListItemDefaults.colors(containerColor = Color.Transparent)
    val refreshAlpha = if (blocked == null) 1f else DISABLED_ALPHA
    val refreshColors = ListItemDefaults.colors(containerColor = Color.Transparent,
        headlineColor = colors.onSurface.copy(alpha = refreshAlpha), leadingIconColor = colors.onSurfaceVariant.copy(alpha = refreshAlpha))
    ModalBottomSheet(onDismissRequest = onDismiss, sheetState = sheetState, containerColor = colors.surfaceContainerHigh) {
        Text("Lecteur", Modifier.padding(16.dp).semantics { heading() }, style = MaterialTheme.typography.titleMedium)
        readers.forEach { device ->
            ListItem(
                headlineContent = { Text(device.name) },
                leadingContent = { Icon(Icons.Default.Tv, null) },
                trailingContent = if (device.id == selected) { { Icon(Icons.Default.Check, "Sélectionné") } } else null,
                colors = rowColors,
                modifier = Modifier.clickable(role = Role.Button) { select(device.id); close() },
            )
        }
        if (readers.isEmpty()) Text(NO_READER_MESSAGE, Modifier.padding(16.dp), style = MaterialTheme.typography.bodyMedium, color = colors.onSurfaceVariant)
        HorizontalDivider()
        ListItem(
            headlineContent = { Text("Actualiser les lecteurs") },
            supportingContent = when {
                scanning -> { { Text("Recherche en cours…") } }
                blocked != null -> { { Text("Indisponible : $blocked") } }
                else -> null
            },
            leadingContent = {
                if (scanning) CircularProgressIndicator(Modifier.size(20.dp), strokeWidth = 2.dp)
                else Icon(Icons.Default.Refresh, null)
            },
            colors = refreshColors,
            modifier = Modifier.clickable(enabled = blocked == null && !scanning, role = Role.Button) { command("Recherche des lecteurs lancée") { it.scan() }; close() },
        )
        Spacer(Modifier.navigationBarsPadding())
    }
}
