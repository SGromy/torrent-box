package fr.torrentbox.remote

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

// Same families as the desktop application: ACCENT, INK, MUTED, TINT, WARNING, ERROR, LINE.
val LightScheme = lightColorScheme(
    primary = Color(0xFF126B5E), onPrimary = Color(0xFFFFFFFF),
    primaryContainer = Color(0xFFE5F2ED), onPrimaryContainer = Color(0xFF1B2F30),
    secondary = Color(0xFF536768), onSecondary = Color(0xFFFFFFFF),
    secondaryContainer = Color(0xFFE5F2ED), onSecondaryContainer = Color(0xFF1B2F30),
    tertiary = Color(0xFF7D5119), onTertiary = Color(0xFFFFFFFF),
    tertiaryContainer = Color(0xFFF7E9D6), onTertiaryContainer = Color(0xFF4A2F0C),
    background = Color(0xFFF3F6F5), onBackground = Color(0xFF1B2F30),
    surface = Color(0xFFFFFFFF), onSurface = Color(0xFF1B2F30),
    surfaceVariant = Color(0xFFE5F2ED), onSurfaceVariant = Color(0xFF536768),
    surfaceContainerLowest = Color(0xFFFFFFFF),
    surfaceContainerLow = Color(0xFFF3F6F5),
    surfaceContainer = Color(0xFFEEF3F1),
    surfaceContainerHigh = Color(0xFFFFFFFF),
    surfaceContainerHighest = Color(0xFFE7EEEF),
    outline = Color(0xFF788E87), outlineVariant = Color(0xFFD6E1DC),
    error = Color(0xFF9E302D), onError = Color(0xFFFFFFFF),
    errorContainer = Color(0xFFF9ECEB), onErrorContainer = Color(0xFF6E1F1C),
    inverseSurface = Color(0xFF1B2F30), inverseOnSurface = Color(0xFFF3F6F5),
    inversePrimary = Color(0xFF8FD3C4),
    scrim = Color(0xFF000000),
)

val DarkScheme = darkColorScheme(
    primary = Color(0xFF8FD3C4), onPrimary = Color(0xFF0B3A34),
    primaryContainer = Color(0xFF1F4A43), onPrimaryContainer = Color(0xFFC9EBE3),
    secondary = Color(0xFFA9BAB6), onSecondary = Color(0xFF1B2626),
    secondaryContainer = Color(0xFF243231), onSecondaryContainer = Color(0xFFD7E3E0),
    tertiary = Color(0xFFE0B079), onTertiary = Color(0xFF3E2708),
    tertiaryContainer = Color(0xFF5A3A14), onTertiaryContainer = Color(0xFFFFDFB3),
    background = Color(0xFF111A1A), onBackground = Color(0xFFE3ECEA),
    surface = Color(0xFF111A1A), onSurface = Color(0xFFE3ECEA),
    surfaceVariant = Color(0xFF243231), onSurfaceVariant = Color(0xFFA9BAB6),
    surfaceContainerLowest = Color(0xFF0C1313),
    surfaceContainerLow = Color(0xFF171F1F),
    surfaceContainer = Color(0xFF1B2626),
    surfaceContainerHigh = Color(0xFF243030),
    surfaceContainerHighest = Color(0xFF2C3A3A),
    outline = Color(0xFF5E716E), outlineVariant = Color(0xFF324140),
    error = Color(0xFFE89590), onError = Color(0xFF4A1210),
    errorContainer = Color(0xFF5A2420), onErrorContainer = Color(0xFFF6D4D1),
    inverseSurface = Color(0xFFE3ECEA), inverseOnSurface = Color(0xFF1B2F30),
    inversePrimary = Color(0xFF126B5E),
    scrim = Color(0xFF000000),
)

/** System dark mode, default Material 3 typography (system Roboto, everything in sp). */
@Composable
fun TorrentBoxTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = if (isSystemInDarkTheme()) DarkScheme else LightScheme, typography = Typography(), content = content)
}
