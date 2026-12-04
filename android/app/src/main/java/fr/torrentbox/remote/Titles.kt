package fr.torrentbox.remote

// Scene tags, case-insensitive. Order matters inside the alternation: TRUEFRENCH before FRENCH.
private val TAGS = listOf(
    "MULTI", "VFF", "VFQ", "VOSTFR", "TRUEFRENCH", "FRENCH",
    "2160p", "1080p", "720p", "480p",
    "x264", "x265", "H264", "H265", "AV1", "HEVC",
    "OPUS", "AAC", "AC3", "DTS",
    "WEB-?DL", "WEB-?RIP", "BluRay", "BDRip", "HDR", "10bit",
).joinToString("|")

private val EXTENSION = Regex("(?i)\\.(mkv|mp4|avi|mov|m4v|webm|ts|wmv|mpg|mpeg)$")

// A tag counts only after a separator (start, space, closing parenthesis, dash) and before
// another tag, a final -GROUP segment or the end: "The French Dispatch" and "HDR Edition" survive.
private val FIRST_TAG = Regex("(?i)(?:^|(?<=[\\s)-]))(?:$TAGS)(?=\\s+(?:$TAGS)\\b|-\\S+$|$)")

/**
 * Display-only cleanup of scene file names ("Film (2019) MULTI VFF 1080p-GROUP.mkv" -> "Film (2019)").
 * The model, the search filter and the `play` command keep the raw title.
 */
fun displayTitle(raw: String): String {
    val name = raw.replace(EXTENSION, "")
        .replace('.', ' ')
        .replace('_', ' ')
        .replace(Regex("\\s+"), " ")
    val cut = FIRST_TAG.find(name)?.let { name.substring(0, it.range.first) } ?: name
    return cut.trim().ifEmpty { raw }
}
