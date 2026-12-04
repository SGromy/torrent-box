package fr.torrentbox.remote

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.union
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ContentPaste
import androidx.compose.material.icons.filled.ExpandLess
import androidx.compose.material.icons.filled.ExpandMore
import androidx.compose.material.icons.filled.QrCodeScanner
import androidx.compose.material.icons.filled.WifiOff
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedCard
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.ScaffoldDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import com.journeyapps.barcodescanner.ScanContract
import com.journeyapps.barcodescanner.ScanOptions

private const val CODE_LIMIT = 16_384
private const val DISABLED_ALPHA = 0.38f

/** Pairing screen: UDP discovery runs in the ViewModel; QR scan and pasted code are the manual fallbacks. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PairingScreen(state: RemoteUiState, pair: (String) -> Unit) {
    val colors = MaterialTheme.colorScheme
    val context = LocalContext.current
    val onLocalNetwork = rememberIsOnLocalNetwork()
    var alternative by rememberSaveable { mutableStateOf(false) }
    var manual by rememberSaveable { mutableStateOf(false) }
    var cameraDenied by remember { mutableStateOf(false) }
    // Lives at screen level so collapsing "Associer autrement" keeps the pasted code; never a Bundle (credential).
    var code by remember { mutableStateOf("") }
    val scanner = rememberLauncherForActivityResult(ScanContract()) { result -> result.contents?.let(pair) }
    val cameraPermission = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { ok ->
        if (ok) scanner.launch(ScanOptions().setDesiredBarcodeFormats(ScanOptions.QR_CODE)
            .setPrompt("Scannez le code affiché dans Torrent Box sur le PC").setBeepEnabled(false).setOrientationLocked(false))
        else cameraDenied = true
    }
    val idle = !state.working
    Scaffold(containerColor = colors.background, contentWindowInsets = ScaffoldDefaults.contentWindowInsets.union(WindowInsets.ime), topBar = {
        TopAppBar(title = { Text("Torrent Box", style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold) },
            colors = TopAppBarDefaults.topAppBarColors(containerColor = colors.background))
    }) { inner ->
        Column(Modifier.padding(inner).verticalScroll(rememberScrollState()).padding(24.dp), verticalArrangement = Arrangement.spacedBy(16.dp)) {
            Text("Connexion au PC", Modifier.semantics { heading() }, style = MaterialTheme.typography.titleLarge)
            Text("Ouvrez Torrent Box sur le PC, sur le même Wi-Fi que ce téléphone.", style = MaterialTheme.typography.bodyMedium, color = colors.onSurface)
            if (idle && onLocalNetwork) Searching(state.discoveryMessage)
            else if (idle) OffLocalNetwork { context.startActivity(it) }
            state.error?.let { ErrorCard(it) }
            TextButton(onClick = { alternative = !alternative }, enabled = idle,
                modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp).semantics { stateDescription = if (alternative) "Déplié" else "Replié" }) {
                Text("Associer autrement")
                Spacer(Modifier.width(8.dp))
                Icon(if (alternative) Icons.Default.ExpandLess else Icons.Default.ExpandMore, null)
            }
            if (alternative) {
                val hasCamera = remember { context.packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY) }
                AlternativeCard(hasCamera, idle, scanQr = { cameraPermission.launch(Manifest.permission.CAMERA) }, paste = { manual = true })
                if (cameraDenied) {
                    ErrorCard("Autorisez l’appareil photo pour scanner le QR code, ou collez le code d’association.")
                    TextButton(onClick = { runCatching { context.startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", context.packageName, null))) } },
                        enabled = idle, modifier = Modifier.heightIn(min = 48.dp)) { Text("Ouvrir les réglages de l’application") }
                }
                if (manual) CodeForm(code, { code = it }, idle, pair)
            }
            if (state.working) Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                CircularProgressIndicator(Modifier.size(20.dp), strokeWidth = 2.dp)
                Text("Connexion sécurisée au PC…", style = MaterialTheme.typography.bodyMedium)
            }
            Text("Le PC doit rester allumé avec Torrent Box actif, même en arrière-plan.", style = MaterialTheme.typography.bodySmall, color = colors.onSurfaceVariant)
        }
    }
}

@Composable
private fun Searching(message: String) {
    val colors = MaterialTheme.colorScheme
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        CircularProgressIndicator(Modifier.size(20.dp), strokeWidth = 2.dp)
        Text(message, Modifier.semantics { liveRegion = LiveRegionMode.Polite }, style = MaterialTheme.typography.bodyMedium, color = colors.onSurfaceVariant)
    }
    LinearProgressIndicator(Modifier.fillMaxWidth(), trackColor = colors.outlineVariant)
}

@Composable
private fun OffLocalNetwork(open: (Intent) -> Unit) {
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        Icon(Icons.Default.WifiOff, null, Modifier.size(24.dp), tint = MaterialTheme.colorScheme.error)
        Text("Le téléphone n’est pas en Wi-Fi. Connectez-le au réseau du PC.", Modifier.semantics { liveRegion = LiveRegionMode.Polite }, style = MaterialTheme.typography.bodyMedium)
    }
    TextButton(onClick = { runCatching { open(if (Build.VERSION.SDK_INT >= 29) Intent(Settings.Panel.ACTION_WIFI) else Intent(Settings.ACTION_WIFI_SETTINGS)) } },
        modifier = Modifier.heightIn(min = 48.dp)) { Text("Ouvrir les réglages Wi-Fi") }
}

@Composable
private fun AlternativeCard(hasCamera: Boolean, enabled: Boolean, scanQr: () -> Unit, paste: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    // ListItem has no `enabled`: the M3 disabled alpha is applied through the regular colors, as in FilmRow.
    val alpha = if (enabled) 1f else DISABLED_ALPHA
    val rowColors = ListItemDefaults.colors(containerColor = Color.Transparent,
        headlineColor = colors.onSurface.copy(alpha = alpha), leadingIconColor = colors.primary.copy(alpha = alpha))
    OutlinedCard(border = BorderStroke(1.dp, colors.outlineVariant), shape = RoundedCornerShape(12.dp)) {
        if (hasCamera) ListItem(headlineContent = { Text("Scanner le QR code du PC") },
            leadingContent = { Icon(Icons.Default.QrCodeScanner, null, Modifier.size(24.dp), tint = colors.primary) },
            colors = rowColors, modifier = Modifier.heightIn(min = 56.dp).clickable(enabled = enabled, role = Role.Button, onClick = scanQr))
        ListItem(headlineContent = { Text("Coller un code") },
            leadingContent = { Icon(Icons.Default.ContentPaste, null, Modifier.size(24.dp), tint = colors.primary) },
            colors = rowColors, modifier = Modifier.heightIn(min = 56.dp).clickable(enabled = enabled, role = Role.Button, onClick = paste))
    }
}

@Composable
private fun CodeForm(code: String, onCodeChange: (String) -> Unit, enabled: Boolean, pair: (String) -> Unit) {
    val clipboard = LocalClipboardManager.current
    var clipboardEmpty by remember { mutableStateOf(false) }
    val submit = { if (code.isNotBlank()) pair(code) }
    val hint = when {
        clipboardEmpty -> "Presse-papiers vide"
        code.isEmpty() -> "Sur le PC : Télécommande › Copier le code"
        else -> "Code collé (${code.length} caractères)"
    }
    OutlinedTextField(value = code, onValueChange = { if (it.length <= CODE_LIMIT) { clipboardEmpty = false; onCodeChange(it) } },
        label = { Text("Code copié depuis le PC") },
        visualTransformation = PasswordVisualTransformation(),
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions(onDone = { submit() }),
        trailingIcon = { IconButton(onClick = {
            val pasted = clipboard.getText()?.text?.take(CODE_LIMIT)
            clipboardEmpty = pasted.isNullOrBlank()
            pasted?.let(onCodeChange)
        }, Modifier.size(48.dp), enabled = enabled) { Icon(Icons.Default.ContentPaste, "Coller le code") } },
        // The field is masked: this line is the only feedback TalkBack gets after a paste.
        supportingText = { Text(hint, Modifier.semantics { liveRegion = LiveRegionMode.Polite }) },
        modifier = Modifier.fillMaxWidth(), maxLines = 3, enabled = enabled)
    // The field keeps its code: the ViewModel switches screens on success.
    Button(onClick = submit, enabled = code.isNotBlank() && enabled, modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)) { Text("Associer le PC") }
}

private fun NetworkCapabilities?.isLocal(): Boolean =
    this != null && (hasTransport(NetworkCapabilities.TRANSPORT_WIFI) || hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET))

/** Whether the default network is Wi-Fi or Ethernet; discovery keeps running regardless, this only drives the hint. */
@Composable
fun rememberIsOnLocalNetwork(): Boolean {
    val manager = LocalContext.current.getSystemService(ConnectivityManager::class.java)
    var local by remember { mutableStateOf(manager?.let { it.getNetworkCapabilities(it.activeNetwork) }.isLocal()) }
    DisposableEffect(manager) {
        val callback = object : ConnectivityManager.NetworkCallback() {
            override fun onCapabilitiesChanged(network: Network, capabilities: NetworkCapabilities) { local = capabilities.isLocal() }
            override fun onLost(network: Network) { local = false }
        }
        manager?.registerDefaultNetworkCallback(callback)
        onDispose { manager?.unregisterNetworkCallback(callback) }
    }
    return local
}
