package fr.torrentbox.remote

import org.junit.Assert.assertEquals
import org.junit.Test

class DisplayTitleTest {
    @Test
    fun sceneTagsAndExtensionAreDropped() {
        assertEquals("Voyage dans les Alpes (2019)", displayTitle("Voyage dans les Alpes (2019) MULTI VFF 1080p AV1 OPUS 5.1-DEMO.mkv"))
    }

    @Test
    fun plainTitleIsUnchanged() {
        assertEquals("Big Buck Bunny — Démonstration", displayTitle("Big Buck Bunny — Démonstration"))
    }

    @Test
    fun tagWordInsideTitleIsKept() {
        assertEquals("The French Dispatch (2021)", displayTitle("The French Dispatch (2021).mkv"))
    }

    @Test
    fun numberThatIsNotAResolutionIsKept() {
        assertEquals("1080 Lives", displayTitle("1080 Lives.mp4"))
    }

    @Test
    fun tagFollowedByOrdinaryWordIsKept() {
        assertEquals("Dune (2021) HDR Edition", displayTitle("Dune (2021) HDR Edition"))
    }

    @Test
    fun emptyResultFallsBackToRawTitle() {
        assertEquals("1080p.mkv", displayTitle("1080p.mkv"))
    }
}
