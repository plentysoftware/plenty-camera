package org.plentysoftware.camera

import java.net.URI
import java.util.Locale

/**
 * What a scanned code turns into. Pure text work (tested in CodeKindsTest): nothing here touches the phone, so a code can
 * never make the app do anything until a person taps the button for it.
 */
object CodeKinds {
    enum class Kind { LINK, WIFI, CONTACT, EVENT, PLACE, EMAIL, PHONE, TEXT_MESSAGE, LOYALTY, TEXT }

    data class Wifi(val name: String, val password: String, val security: String, val hidden: Boolean)

    data class Event(val title: String, val start: Long?, val end: Long?, val location: String)

    data class Place(val lat: Double, val lon: Double, val label: String)

    /** Formats that mean a shop's barcode (loyalty, member, product), not a message. */
    private val SHOP = setOf("EAN_13", "EAN_8", "UPC_A", "UPC_E", "CODE_128", "CODE_39", "CODE_93", "ITF", "CODABAR", "DATA_BAR", "DATA_BAR_EXPANDED")

    fun classify(text: String, format: String): Kind {
        val t = text.trim()
        val lower = t.lowercase(Locale.ROOT)
        return when {
            lower.startsWith("http://") || lower.startsWith("https://") -> Kind.LINK
            lower.startsWith("wifi:") -> Kind.WIFI
            lower.startsWith("begin:vcard") -> Kind.CONTACT
            lower.startsWith("mecard:") -> Kind.CONTACT
            lower.startsWith("begin:vevent") || lower.startsWith("begin:vcalendar") -> Kind.EVENT
            lower.startsWith("geo:") -> Kind.PLACE
            lower.startsWith("mailto:") || lower.startsWith("matmsg:") -> Kind.EMAIL
            lower.startsWith("tel:") -> Kind.PHONE
            lower.startsWith("smsto:") || lower.startsWith("sms:") -> Kind.TEXT_MESSAGE
            format in SHOP && t.length in 4..48 && t.all { it.isLetterOrDigit() || it in "-. $/+%" } -> Kind.LOYALTY
            else -> Kind.TEXT
        }
    }

    /** WIFI:T:WPA;S:name;P:pass;H:true;; with \; and \\ escapes. */
    fun parseWifi(text: String): Wifi? {
        val body = text.trim().let { if (it.startsWith("WIFI:", true)) it.substring(5) else return null }
        val fields = HashMap<String, String>()
        val cur = StringBuilder()
        var key: String? = null
        var i = 0
        fun put() { key?.let { fields[it] = cur.toString() }; key = null; cur.clear() }
        while (i < body.length) {
            val c = body[i]
            when {
                c == '\\' && i + 1 < body.length -> { cur.append(body[i + 1]); i++ }
                key == null && c == ':' -> { key = cur.toString().uppercase(Locale.ROOT); cur.clear() }
                c == ';' -> put()
                else -> cur.append(c)
            }
            i++
        }
        if (key != null) put()
        val name = fields["S"] ?: return null
        if (name.isEmpty() || name.length > 32) return null
        return Wifi(name, fields["P"].orEmpty().take(64), (fields["T"] ?: "nopass").uppercase(Locale.ROOT), fields["H"].equals("true", true))
    }

    /** geo:-27.47,153.02?q=label  to  a place; null for something that isn't on the Earth. */
    fun parseGeo(text: String): Place? {
        val m = Regex("^geo:(-?\\d{1,3}(?:\\.\\d+)?),(-?\\d{1,3}(?:\\.\\d+)?)(?:[,;?].*)?$", RegexOption.IGNORE_CASE).find(text.trim()) ?: return null
        val lat = m.groupValues[1].toDoubleOrNull() ?: return null
        val lon = m.groupValues[2].toDoubleOrNull() ?: return null
        if (lat !in -90.0..90.0 || lon !in -180.0..180.0) return null
        val label = Regex("[?&]q=([^&]*)").find(text)?.groupValues?.get(1)?.let { java.net.URLDecoder.decode(it, "UTF-8") }.orEmpty()
        return Place(lat, lon, label.take(120))
    }

    /** SUMMARY, DTSTART, DTEND and LOCATION of the first event in a calendar code. Times are UTC milliseconds ("Z" or floating as UTC). */
    fun parseEvent(text: String): Event? {
        fun field(name: String) = Regex("(?m)^$name(?:;[^:\\r\\n]*)?:(.*)$", RegexOption.IGNORE_CASE).find(text)?.groupValues?.get(1)?.trim().orEmpty()
        val title = field("SUMMARY")
        if (title.isEmpty() && field("DTSTART").isEmpty()) return null
        return Event(title.take(200), parseIcsTime(field("DTSTART")), parseIcsTime(field("DTEND")), field("LOCATION").take(200))
    }

    fun parseIcsTime(s: String): Long? {
        val m = Regex("^(\\d{4})(\\d{2})(\\d{2})(?:T(\\d{2})(\\d{2})(\\d{2})?)?Z?$").find(s.trim()) ?: return null
        val g = m.groupValues
        return try {
            val c = java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))
            c.clear()
            c.set(g[1].toInt(), g[2].toInt() - 1, g[3].toInt(), g[4].ifEmpty { "0" }.toInt(), g[5].ifEmpty { "0" }.toInt(), g[6].ifEmpty { "0" }.toInt())
            c.timeInMillis
        } catch (_: Exception) {
            null
        }
    }

    /** What to tell someone about a link before it opens. */
    data class LinkCheck(val host: String, val secure: Boolean, val warning: Warning?)

    enum class Warning { NOT_SECURE, ADDRESS_ONLY, LOOKALIKE, SIGN_IN_IN_ADDRESS, TOO_LONG }

    /** The site a link really goes to, and anything about it to be careful of. Never fetches anything. */
    fun checkLink(text: String): LinkCheck? {
        val u = try { URI(text.trim()) } catch (_: Exception) { return null }
        val scheme = u.scheme?.lowercase(Locale.ROOT) ?: return null
        if (scheme != "http" && scheme != "https") return null
        val host = u.host?.lowercase(Locale.ROOT) ?: return null
        val secure = scheme == "https"
        val warning = when {
            text.length > 1500 -> Warning.TOO_LONG
            Regex("^\\d{1,3}(\\.\\d{1,3}){3}$").matches(host) || host.startsWith("[") -> Warning.ADDRESS_ONLY
            host.split('.').any { it.startsWith("xn--") } -> Warning.LOOKALIKE
            u.userInfo != null -> Warning.SIGN_IN_IN_ADDRESS
            !secure -> Warning.NOT_SECURE
            else -> null
        }
        return LinkCheck(host, secure, warning)
    }

    /** The name of a barcode type for the result card ("QR code", "EAN-13"). */
    fun formatName(format: String): String = when (format) {
        "QR_CODE" -> "QR code"
        "MICRO_QR_CODE" -> "Micro QR code"
        "RMQR_CODE" -> "rMQR code"
        "EAN_13" -> "EAN-13"
        "EAN_8" -> "EAN-8"
        "UPC_A" -> "UPC-A"
        "UPC_E" -> "UPC-E"
        "CODE_128" -> "Code 128"
        "CODE_39" -> "Code 39"
        "CODE_93" -> "Code 93"
        "DATA_MATRIX" -> "Data Matrix"
        "PDF_417" -> "PDF417"
        "AZTEC" -> "Aztec"
        "ITF" -> "ITF"
        "CODABAR" -> "Codabar"
        "MAXI_CODE" -> "MaxiCode"
        else -> format.replace('_', ' ').lowercase(Locale.ROOT).replaceFirstChar { it.uppercase() }
    }

    /** "9 300 601 234 567": long digit codes in groups of three, as the card shows them. */
    fun spaced(value: String): String {
        if (value.length < 8 || !value.all { it.isDigit() }) return value
        val first = value.length % 3
        val parts = ArrayList<String>()
        if (first > 0) parts.add(value.substring(0, first))
        for (i in first until value.length step 3) parts.add(value.substring(i, i + 3))
        return parts.joinToString(" ")
    }
}
