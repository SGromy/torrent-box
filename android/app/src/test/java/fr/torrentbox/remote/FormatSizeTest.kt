package fr.torrentbox.remote

import org.junit.Assert.assertEquals
import org.junit.Test

class FormatSizeTest {
    @Test fun sizesMatchThePcApplication() {
        assertEquals("1,40 Go", formatSize((1.4 * 1024 * 1024 * 1024).toLong()))
        assertEquals("12,5 Mo", formatSize((12.5 * 1024 * 1024).toLong()))
        assertEquals("2 Ko", formatSize(2048))
        assertEquals("512 o", formatSize(512))
    }
}
