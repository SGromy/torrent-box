package fr.torrentbox.remote

import android.content.Context
import android.net.ConnectivityManager
import android.net.wifi.WifiManager
import org.json.JSONObject
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.Inet4Address
import java.net.InetAddress
import java.net.SocketTimeoutException
import java.util.UUID

class DiscoveredPc(val identity: Pairing)

object Discovery {
    /** UDP returns public identity only. HTTPS onboarding follows the trusted local network policy. */
    fun find(context: Context): DiscoveredPc? {
        val manager = context.getSystemService(ConnectivityManager::class.java)
        val link = manager.getLinkProperties(manager.activeNetwork)
        val ipv4 = link?.linkAddresses?.firstOrNull { it.address is Inet4Address } ?: return null
        val address = ipv4.address.address
        val value = address.fold(0L) { result, byte -> (result shl 8) or (byte.toLong() and 255) }
        val prefix = ipv4.prefixLength
        if (prefix !in 1..30) return null
        val mask = (0xffffffffL shl (32 - prefix)) and 0xffffffffL
        val broadcast = (value and mask) or (mask xor 0xffffffffL)
        val destinations = listOf(InetAddress.getByAddress(ByteArray(4) { index -> (broadcast shr (24 - 8 * index)).toByte() }), InetAddress.getByName("255.255.255.255"))
        val nonce = UUID.randomUUID().toString().replace("-", "")
        val payload = "TORRENTBOX_DISCOVER_V1:$nonce".toByteArray(Charsets.US_ASCII)
        val wifi = context.applicationContext.getSystemService(WifiManager::class.java)
        val lock = wifi?.createMulticastLock("torrentbox-discovery")?.apply { setReferenceCounted(false); acquire() }
        try {
            DatagramSocket().use { socket ->
                socket.broadcast = true; socket.soTimeout = 900
                val deadline = android.os.SystemClock.elapsedRealtime() + 3500
                while (android.os.SystemClock.elapsedRealtime() < deadline) {
                    destinations.forEach { socket.send(DatagramPacket(payload, payload.size, it, 42877)) }
                    val buffer = ByteArray(4096)
                    val response = DatagramPacket(buffer, buffer.size)
                    try { socket.receive(response) } catch (_: SocketTimeoutException) { continue }
                    val pc = runCatching {
                        val root = JSONObject(String(response.data, 0, response.length, Charsets.UTF_8))
                        require(root.getString("nonce") == nonce)
                        val descriptor = root.getJSONObject("server")
                        // Dummy token only builds the pinned TLS client; it cannot authorize control.
                        val pairing = Pairing.parse(descriptor.put("token", "0".repeat(64)).toString())
                        require(java.net.URI(pairing.url).host == response.address.hostAddress)
                        DiscoveredPc(pairing)
                    }.getOrNull()
                    if (pc != null) return pc
                }
            }
            return null
        } finally { if (lock?.isHeld == true) lock.release() }
    }
}
