package org.plentysoftware.camera

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Test

class CodeKindsTest {
    private fun kind(t: String, f: String = "QR_CODE") = CodeKinds.classify(t, f)

    @Test fun classifiesTheCommonKinds() {
        assertEquals(CodeKinds.Kind.LINK, kind("https://plentysoftware.org"))
        assertEquals(CodeKinds.Kind.WIFI, kind("WIFI:T:WPA;S:Home;P:secret;;"))
        assertEquals(CodeKinds.Kind.CONTACT, kind("BEGIN:VCARD\nFN:Sam\nEND:VCARD"))
        assertEquals(CodeKinds.Kind.EVENT, kind("BEGIN:VEVENT\nSUMMARY:Lunch\nEND:VEVENT"))
        assertEquals(CodeKinds.Kind.PLACE, kind("geo:-27.47,153.02"))
        assertEquals(CodeKinds.Kind.EMAIL, kind("mailto:a@b.org"))
        assertEquals(CodeKinds.Kind.PHONE, kind("tel:+61400000000"))
        assertEquals(CodeKinds.Kind.TEXT_MESSAGE, kind("SMSTO:0400000000:hi"))
        assertEquals(CodeKinds.Kind.TEXT, kind("just some words"))
    }

    @Test fun shopBarcodesAreLoyaltyNotText() {
        assertEquals(CodeKinds.Kind.LOYALTY, kind("9300601234567", "EAN_13"))
        assertEquals(CodeKinds.Kind.LOYALTY, kind("1234567890", "CODE_128"))
        // a QR code of plain digits is still text
        assertEquals(CodeKinds.Kind.TEXT, kind("9300601234567", "QR_CODE"))
    }

    @Test fun wifiParsing() {
        val w = CodeKinds.parseWifi("WIFI:T:WPA;S:My\\;Home;P:pass\\\\word;H:true;;")!!
        assertEquals("My;Home", w.name)
        assertEquals("pass\\word", w.password)
        assertEquals("WPA", w.security)
        assertEquals(true, w.hidden)
        assertNull(CodeKinds.parseWifi("WIFI:T:WPA;P:nothing;;"))
    }

    @Test fun geo() {
        val p = CodeKinds.parseGeo("geo:-27.47,153.02?q=Brisbane")!!
        assertEquals(-27.47, p.lat, 0.0001)
        assertEquals("Brisbane", p.label)
        assertNull(CodeKinds.parseGeo("geo:95,10"))
        assertNull(CodeKinds.parseGeo("geo:1,200"))
    }

    @Test fun events() {
        val e = CodeKinds.parseEvent("BEGIN:VEVENT\nSUMMARY:Lunch\nDTSTART:20261206T120000Z\nDTEND:20261206T130000Z\nLOCATION:Cafe\nEND:VEVENT")!!
        assertEquals("Lunch", e.title)
        assertEquals("Cafe", e.location)
        assertEquals(3_600_000L, e.end!! - e.start!!)
        assertNull(CodeKinds.parseEvent("BEGIN:VEVENT\nEND:VEVENT"))
    }

    @Test fun linksAreCheckedBeforeTheyOpen() {
        assertNull(CodeKinds.checkLink("https://plentysoftware.org")!!.warning)
        assertEquals(CodeKinds.Warning.NOT_SECURE, CodeKinds.checkLink("http://plentysoftware.org")!!.warning)
        assertEquals(CodeKinds.Warning.ADDRESS_ONLY, CodeKinds.checkLink("https://192.168.1.5/login")!!.warning)
        assertEquals(CodeKinds.Warning.LOOKALIKE, CodeKinds.checkLink("https://xn--pple-43d.com")!!.warning)
        assertEquals(CodeKinds.Warning.SIGN_IN_IN_ADDRESS, CodeKinds.checkLink("https://bank.com@evil.example")!!.warning)
        assertEquals(CodeKinds.Warning.TOO_LONG, CodeKinds.checkLink("https://a.example/" + "x".repeat(1600))!!.warning)
        assertNull(CodeKinds.checkLink("javascript:alert(1)"))
        assertNotNull(CodeKinds.checkLink("https://a.example"))
    }

    @Test fun spacedDigits() {
        assertEquals("9 300 601 234 567", CodeKinds.spaced("9300601234567"))
        assertEquals("abc", CodeKinds.spaced("abc"))
        assertEquals("1234", CodeKinds.spaced("1234"))
    }
}
