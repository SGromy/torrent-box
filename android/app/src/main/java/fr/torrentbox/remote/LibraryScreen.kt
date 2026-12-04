package fr.torrentbox.remote

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.calculateEndPadding
import androidx.compose.foundation.layout.calculateStartPadding
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.union
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.LinkOff
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.filled.Movie
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.SearchOff
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.ScaffoldDefaults
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp

private const val SEARCH_THRESHOLD = 6

/** Library screen; also covers initialization and the first load (status line "Connexion au PC…", item `loading`). */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun LibraryScreen(state: RemoteUiState, select: (String) -> Unit, command: (String, (RemoteClient) -> Unit) -> Unit, dismiss: () -> Unit, forget: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    val library = state.library
    val firstLoad = state.initializing || (state.paired && library == null && state.error == null)
    var query by rememberSaveable { mutableStateOf("") }
    var showReaders by rememberSaveable { mutableStateOf(false) }
    var menu by remember { mutableStateOf(false) }
    var confirmForget by rememberSaveable { mutableStateOf(false) }
    val host = remember { SnackbarHostState() }
    val scrollBehavior = TopAppBarDefaults.enterAlwaysScrollBehavior()
    val reader = library?.readers?.find { it.id == state.selectedReader }
    val enabled = state.connected && library?.ready == true && !state.working && !library.busy
    // Why the reader sheet's refresh row is off; the status line is hidden behind the sheet's scrim.
    val blocked = when { enabled -> null; !state.connected -> "PC injoignable"; else -> "PC occupé" }
    val films = library?.films.orEmpty()
    val filtered = films.filter { it.title.contains(query, ignoreCase = true) || it.folder.contains(query, ignoreCase = true) }
    // Keeps the last playback so the bar slides out with its content still drawn.
    val shownPlaying = remember { mutableStateOf(library?.playing) }
    library?.playing?.let { shownPlaying.value = it }
    LaunchedEffect(state.notice) {
        state.notice?.let {
            host.showSnackbar(it.text, withDismissAction = it.failed, duration = if (it.failed) SnackbarDuration.Indefinite else SnackbarDuration.Short)
            dismiss()
        }
    }
    Scaffold(
        modifier = Modifier.nestedScroll(scrollBehavior.nestedScrollConnection),
        containerColor = colors.background,
        contentWindowInsets = ScaffoldDefaults.contentWindowInsets.union(WindowInsets.ime),
        topBar = {
            TopAppBar(
                title = { Column { Text("Torrent Box", style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold); ConnectionStatus(state, reader) } },
                // The title slot is clipped to expandedHeight: two text lines need room when the font scale grows.
                expandedHeight = TopAppBarDefaults.TopAppBarExpandedHeight * LocalDensity.current.fontScale.coerceAtLeast(1f),
                actions = {
                    if (firstLoad) return@TopAppBar
                    CastButton(reader, enabled = library != null) { showReaders = true }
                    Box {
                        IconButton(onClick = { menu = true }) { Icon(Icons.Default.MoreVert, "Plus d’options") }
                        DropdownMenu(expanded = menu, onDismissRequest = { menu = false }) {
                            DropdownMenuItem(text = { Text("Changer de PC…") }, leadingIcon = { Icon(Icons.Default.LinkOff, null) }, enabled = !state.working,
                                onClick = { menu = false; confirmForget = true })
                        }
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(containerColor = colors.background, scrolledContainerColor = colors.surfaceContainer),
                scrollBehavior = scrollBehavior,
            )
        },
        bottomBar = {
            AnimatedVisibility(library?.playing != null, enter = slideInVertically { it } + fadeIn(), exit = slideOutVertically { it } + fadeOut()) {
                shownPlaying.value?.let { NowPlayingBar(it, enabled, command) }
            }
        },
        snackbarHost = { SnackbarHost(host) },
    ) { inner ->
        val direction = LocalLayoutDirection.current
        val contentPadding = PaddingValues(start = inner.calculateStartPadding(direction), end = inner.calculateEndPadding(direction),
            top = inner.calculateTopPadding(), bottom = inner.calculateBottomPadding() + 16.dp)
        LazyColumn(Modifier.fillMaxSize(), contentPadding = contentPadding) {
            if (library == null && state.error == null) {
                item("loading") {
                    Column(Modifier.animateItem()) {
                        LinearProgressIndicator(Modifier.fillMaxWidth(), trackColor = colors.outlineVariant)
                        Text("Chargement des vidéos…", Modifier.padding(16.dp), style = MaterialTheme.typography.bodyMedium, color = colors.onSurfaceVariant)
                    }
                }
                return@LazyColumn
            }
            state.error?.let { error -> item("error") { ErrorCard(error, Modifier.animateItem().padding(16.dp)) } }
            library ?: return@LazyColumn
            if (library.error && library.message.isNotBlank()) item("pc-error") { ErrorCard(library.message, Modifier.animateItem().padding(16.dp)) }
            if (library.ready && library.readers.isEmpty()) item("no-reader") { Box(Modifier.animateItem()) { NoReaderCard(enabled, library.scanning, command) } }
            item("header") {
                Row(Modifier.animateItem().fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp)) {
                    Text("Vidéos", Modifier.alignByBaseline().semantics { heading() }, style = MaterialTheme.typography.titleMedium)
                    Spacer(Modifier.weight(1f))
                    Text(counter(films.size, filtered.size, query), Modifier.alignByBaseline(), style = MaterialTheme.typography.labelMedium, color = colors.onSurfaceVariant)
                }
            }
            if (films.size > SEARCH_THRESHOLD || query.isNotEmpty()) item("search") { SearchField(query, { query = it }, Modifier.animateItem()) }
            if (library.ready && films.isEmpty() && query.isEmpty()) item("empty") {
                Box(Modifier.animateItem()) { EmptyState(Icons.Default.Movie, "Aucune vidéo pour l’instant", "Les vidéos apparaissent ici une fois leur téléchargement terminé sur le PC.") }
            }
            if (query.isNotEmpty() && filtered.isEmpty()) item("no-match") {
                Box(Modifier.animateItem()) {
                    EmptyState(Icons.Default.SearchOff, "Aucun résultat pour « $query »", null) {
                        TextButton(onClick = { query = "" }, Modifier.heightIn(min = 48.dp)) { Text("Effacer la recherche") }
                    }
                }
            }
            filmItems(filtered, reader, library.playing, enabled, command)
        }
    }
    if (showReaders && library != null) ReaderSheet(library.readers, state.selectedReader, library.scanning, blocked, select, command) { showReaders = false }
    if (confirmForget) AlertDialog(
        onDismissRequest = { confirmForget = false },
        icon = { Icon(Icons.Default.LinkOff, null, tint = colors.secondary) },
        title = { Text("Changer de PC ?") },
        text = { Text("Le téléphone oublie ce PC et recherche à nouveau Torrent Box sur le réseau. Les vidéos restent sur le PC.") },
        confirmButton = { TextButton(onClick = { confirmForget = false; forget() }, Modifier.heightIn(min = 48.dp)) { Text("Oublier et rechercher") } },
        dismissButton = { TextButton(onClick = { confirmForget = false }, Modifier.heightIn(min = 48.dp)) { Text("Annuler") } },
        containerColor = colors.surfaceContainerHigh,
    )
}

private fun counter(total: Int, shown: Int, query: String): String = when {
    query.isNotEmpty() -> "$shown sur $total"
    total == 0 -> "Aucune vidéo"
    total == 1 -> "1 vidéo"
    else -> "$total vidéos"
}

private fun LazyListScope.filmItems(films: List<Film>, reader: Reader?, playing: Playing?, enabled: Boolean, command: (String, (RemoteClient) -> Unit) -> Unit) {
    itemsIndexed(films, key = { _, film -> "${film.torrentId}:${film.fileIndex}" }) { index, film ->
        Column(Modifier.animateItem()) {
            FilmRow(film, reader, playing, enabled, command)
            if (index < films.lastIndex) HorizontalDivider(Modifier.padding(horizontal = 16.dp), color = MaterialTheme.colorScheme.outlineVariant)
        }
    }
}

@Composable
private fun NoReaderCard(enabled: Boolean, scanning: Boolean, command: (String, (RemoteClient) -> Unit) -> Unit) {
    val colors = MaterialTheme.colorScheme
    Card(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp), shape = RoundedCornerShape(12.dp),
        colors = CardDefaults.cardColors(containerColor = colors.secondaryContainer)) {
        Column(Modifier.padding(16.dp)) {
            Text(NO_READER_MESSAGE, style = MaterialTheme.typography.bodyMedium, color = colors.onSecondaryContainer)
            TextButton(onClick = { command("Recherche des lecteurs lancée") { it.scan() } }, Modifier.heightIn(min = 48.dp), enabled = enabled && !scanning) {
                Icon(Icons.Default.Refresh, null); Spacer(Modifier.width(8.dp)); Text(if (scanning) "Recherche en cours…" else "Actualiser les lecteurs")
            }
        }
    }
}

/** 48 dp pill; `OutlinedTextField` itself cannot go under its 56 dp minimum, so the decoration box is used directly. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SearchField(query: String, onChange: (String) -> Unit, modifier: Modifier) {
    val colors = MaterialTheme.colorScheme
    val focus = LocalFocusManager.current
    val interaction = remember { MutableInteractionSource() }
    val fieldColors = OutlinedTextFieldDefaults.colors(focusedContainerColor = colors.surfaceVariant, unfocusedContainerColor = colors.surfaceVariant,
        focusedBorderColor = Color.Transparent, unfocusedBorderColor = Color.Transparent)
    BasicTextField(query, onChange,
        // The placeholder vanishes once typed into: the field needs its own accessible name.
        modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, bottom = 8.dp).height(48.dp).semantics { contentDescription = "Rechercher une vidéo" },
        textStyle = MaterialTheme.typography.bodyLarge.copy(color = colors.onSurface), cursorBrush = SolidColor(colors.primary),
        singleLine = true, interactionSource = interaction,
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search), keyboardActions = KeyboardActions(onSearch = { focus.clearFocus() })) { inner ->
        OutlinedTextFieldDefaults.DecorationBox(query, inner, enabled = true, singleLine = true, VisualTransformation.None, interaction,
            placeholder = { Text("Rechercher une vidéo") }, leadingIcon = { Icon(Icons.Default.Search, null) },
            trailingIcon = { if (query.isNotEmpty()) IconButton(onClick = { onChange("") }) { Icon(Icons.Default.Close, "Effacer la recherche") } },
            colors = fieldColors, contentPadding = PaddingValues(horizontal = 16.dp, vertical = 12.dp),
            container = { OutlinedTextFieldDefaults.Container(enabled = true, isError = false, interaction, colors = fieldColors, shape = CircleShape) })
    }
}
