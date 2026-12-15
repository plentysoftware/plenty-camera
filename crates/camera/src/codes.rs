//! What a scanned code turns into (handover §5.4), and the checks on a link before it opens. Plain text work: a code
//! can never make Camera do anything until a person taps the step for it, and nothing here fetches anything.

/// The kind of code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A web link.
    Link,
    /// A Wi-Fi network.
    Wifi,
    /// A contact card.
    Contact,
    /// A calendar event.
    Event,
    /// A place on the map.
    Place,
    /// An email address.
    Email,
    /// A phone number.
    Phone,
    /// A text message.
    TextMessage,
    /// Could be a member card (a shop's barcode).
    Loyalty,
    /// Anything else.
    Text,
}

/// Formats that mean a shop's barcode, not a message.
const SHOP: [&str; 11] = [
    "EAN_13",
    "EAN_8",
    "UPC_A",
    "UPC_E",
    "CODE_128",
    "CODE_39",
    "CODE_93",
    "ITF",
    "CODABAR",
    "DATA_BAR",
    "DATA_BAR_EXPANDED",
];

fn starts(lower: &str, p: &str) -> bool {
    lower.starts_with(p)
}

/// The kind of code, from its text and ZXing's format name.
pub fn classify(text: &str, format: &str) -> Kind {
    let t = text.trim();
    let l = t.to_lowercase();
    if starts(&l, "http://") || starts(&l, "https://") {
        Kind::Link
    } else if starts(&l, "wifi:") {
        Kind::Wifi
    } else if starts(&l, "begin:vcard") || starts(&l, "mecard:") {
        Kind::Contact
    } else if starts(&l, "begin:vevent") || starts(&l, "begin:vcalendar") {
        Kind::Event
    } else if starts(&l, "geo:") {
        Kind::Place
    } else if starts(&l, "mailto:") || starts(&l, "matmsg:") {
        Kind::Email
    } else if starts(&l, "tel:") {
        Kind::Phone
    } else if starts(&l, "smsto:") || starts(&l, "sms:") {
        Kind::TextMessage
    } else if SHOP.contains(&format)
        && (4..=48).contains(&t.chars().count())
        && t.chars()
            .all(|c| c.is_alphanumeric() || "-. $/+%".contains(c))
    {
        Kind::Loyalty
    } else {
        Kind::Text
    }
}

/// A Wi-Fi network from a code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wifi {
    /// The network's name.
    pub name: String,
    /// Its password ("" for none).
    pub password: String,
    /// WPA, WEP, nopass...
    pub security: String,
    /// A hidden network.
    pub hidden: bool,
}

impl Wifi {
    /// Whether Connect can be offered (Android 11 and up, not WEP, which Android no longer joins).
    pub fn can_connect(&self, sdk: i32) -> bool {
        sdk >= 30 && self.security != "WEP"
    }
}

/// Fields of a `KEY:value;KEY:value` code (Wi-Fi, MECARD, MATMSG) with `\;` and `\\` escapes, keys upper case.
fn fields(body: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut key: Option<String> = None;
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(n) = chars.next() {
                    cur.push(n);
                }
            }
            ':' if key.is_none() => {
                key = Some(cur.to_uppercase());
                cur.clear();
            }
            ';' => {
                if let Some(k) = key.take() {
                    out.push((k, std::mem::take(&mut cur)));
                }
                cur.clear();
            }
            c => cur.push(c),
        }
    }
    if let Some(k) = key {
        out.push((k, cur));
    }
    out
}

fn field<'a>(f: &'a [(String, String)], k: &str) -> Option<&'a str> {
    f.iter().find(|(kk, _)| kk == k).map(|(_, v)| v.as_str())
}

fn after_prefix<'a>(t: &'a str, p: &str) -> Option<&'a str> {
    let n = p.len();
    (t.len() >= n && t.get(..n)?.eq_ignore_ascii_case(p)).then(|| t.get(n..).unwrap_or(""))
}

/// `WIFI:T:WPA;S:name;P:pass;H:true;;`
pub fn parse_wifi(text: &str) -> Option<Wifi> {
    let body = after_prefix(text.trim(), "WIFI:")?;
    let f = fields(body);
    let name = field(&f, "S")?.to_string();
    if name.is_empty() || name.chars().count() > 32 {
        return None;
    }
    Some(Wifi {
        name,
        password: field(&f, "P").unwrap_or("").chars().take(64).collect(),
        security: field(&f, "T").unwrap_or("nopass").to_uppercase(),
        hidden: field(&f, "H").is_some_and(|h| h.eq_ignore_ascii_case("true")),
    })
}

/// A place.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
    /// Its label ("" for none).
    pub label: String,
}

fn number(s: &str) -> Option<f64> {
    // -?\d{1,3}(\.\d+)?
    let digits = s.strip_prefix('-').unwrap_or(s);
    let (whole, frac) = match digits.split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (digits, None),
    };
    let ok = (1..=3).contains(&whole.len())
        && whole.bytes().all(|b| b.is_ascii_digit())
        && frac.is_none_or(|f| !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()));
    if ok {
        s.parse().ok()
    } else {
        None
    }
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b.get(i) {
            Some(b'+') => out.push(b' '),
            Some(b'%') => {
                let hex = b
                    .get(i + 1..i + 3)
                    .and_then(|h| std::str::from_utf8(h).ok())
                    .and_then(|h| u8::from_str_radix(h, 16).ok());
                match hex {
                    Some(v) => {
                        out.push(v);
                        i += 2;
                    }
                    None => out.push(b'%'),
                }
            }
            Some(c) => out.push(*c),
            None => {}
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `geo:-27.47,153.02?q=label`; None for somewhere not on the Earth.
pub fn parse_geo(text: &str) -> Option<Place> {
    let t = text.trim();
    let body = after_prefix(t, "geo:")?;
    let end = body.find([',', ';', '?']).unwrap_or(body.len());
    let lat_s = body.get(..end)?;
    let rest = body.get(end..)?.strip_prefix(',')?;
    let end2 = rest.find([',', ';', '?']).unwrap_or(rest.len());
    let lon_s = rest.get(..end2)?;
    let (lat, lon) = (number(lat_s)?, number(lon_s)?);
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return None;
    }
    let label = t
        .find("?q=")
        .or_else(|| t.find("&q="))
        .map(|i| {
            let v = t.get(i + 3..).unwrap_or("");
            percent_decode(v.split('&').next().unwrap_or(""))
        })
        .unwrap_or_default();
    Some(Place {
        lat,
        lon,
        label: label.chars().take(120).collect(),
    })
}

/// A calendar event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Its title.
    pub title: String,
    /// Start, in UTC milliseconds.
    pub start: Option<i64>,
    /// End, in UTC milliseconds.
    pub end: Option<i64>,
    /// Where.
    pub location: String,
}

fn ics_field(text: &str, name: &str) -> String {
    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        let Some((head, value)) = line.split_once(':') else {
            continue;
        };
        let key = head.split(';').next().unwrap_or("");
        if key.eq_ignore_ascii_case(name) {
            return value.trim().to_string();
        }
    }
    String::new()
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `20261206T120000Z` (or a date alone, or floating time read as UTC) in UTC milliseconds.
pub fn parse_ics_time(s: &str) -> Option<i64> {
    let s = s.trim().trim_end_matches('Z');
    let (date, time) = s.split_once('T').unwrap_or((s, ""));
    if date.len() != 8 || !date.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if !(time.is_empty()
        || ((time.len() == 4 || time.len() == 6) && time.bytes().all(|b| b.is_ascii_digit())))
    {
        return None;
    }
    let n = |s: &str, a: usize, b: usize| s.get(a..b).and_then(|x| x.parse::<i64>().ok());
    let (y, mo, d) = (n(date, 0, 4)?, n(date, 4, 6)?, n(date, 6, 8)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) {
        return None;
    }
    let h = n(time, 0, 2).unwrap_or(0);
    let mi = n(time, 2, 4).unwrap_or(0);
    let se = n(time, 4, 6).unwrap_or(0);
    Some(((days_from_civil(y, mo, d) * 24 + h) * 60 + mi) * 60_000 + se * 1000)
}

/// The first event in a calendar code.
pub fn parse_event(text: &str) -> Option<Event> {
    let title = ics_field(text, "SUMMARY");
    let start = ics_field(text, "DTSTART");
    if title.is_empty() && start.is_empty() {
        return None;
    }
    Some(Event {
        title: title.chars().take(200).collect(),
        start: parse_ics_time(&start),
        end: parse_ics_time(&ics_field(text, "DTEND")),
        location: ics_field(text, "LOCATION").chars().take(200).collect(),
    })
}

/// A contact from a vCard or MECARD.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Contact {
    /// Name.
    pub name: String,
    /// Phone.
    pub phone: String,
    /// Email.
    pub email: String,
    /// Organisation.
    pub org: String,
}

/// The contact in a code.
pub fn parse_contact(text: &str) -> Option<Contact> {
    let t = text.trim();
    let c = if let Some(body) = after_prefix(t, "MECARD:") {
        let f = fields(body);
        let name = field(&f, "N")
            .map(|n| match n.split_once(',') {
                Some((last, first)) => format!("{} {}", first.trim(), last.trim()),
                None => n.to_string(),
            })
            .unwrap_or_default();
        Contact {
            name,
            phone: field(&f, "TEL").unwrap_or("").into(),
            email: field(&f, "EMAIL").unwrap_or("").into(),
            org: field(&f, "ORG").unwrap_or("").into(),
        }
    } else {
        let mut name = ics_field(t, "FN");
        if name.is_empty() {
            name = ics_field(t, "N")
                .split(';')
                .filter(|s| !s.is_empty())
                .rev()
                .collect::<Vec<_>>()
                .join(" ");
        }
        Contact {
            name,
            phone: ics_field(t, "TEL"),
            email: ics_field(t, "EMAIL"),
            org: ics_field(t, "ORG").replace(';', " ").trim().to_string(),
        }
    };
    (!(c.name.is_empty() && c.phone.is_empty() && c.email.is_empty())).then_some(c)
}

/// The address of an email code (`mailto:` or `MATMSG:TO:…;`).
pub fn email_of(text: &str) -> String {
    let t = text.trim();
    if let Some(b) = after_prefix(t, "MATMSG:") {
        return field(&fields(b), "TO").unwrap_or("").to_string();
    }
    let a = after_prefix(t, "mailto:").unwrap_or(t);
    percent_decode(a.split('?').next().unwrap_or(""))
}

/// The number of a phone code.
pub fn phone_of(text: &str) -> String {
    let t = text.trim();
    after_prefix(t, "tel:").unwrap_or(t).to_string()
}

/// A text message's number and words (`SMSTO:0400:hi` or `sms:0400?body=hi`).
pub fn message_of(text: &str) -> (String, String) {
    let t = text.trim();
    if let Some(b) = after_prefix(t, "SMSTO:") {
        let (n, m) = b.split_once(':').unwrap_or((b, ""));
        return (n.to_string(), m.to_string());
    }
    let b = after_prefix(t, "sms:").unwrap_or(t);
    let (n, q) = b.split_once('?').unwrap_or((b, ""));
    let body = q
        .split('&')
        .find_map(|p| p.strip_prefix("body="))
        .map(percent_decode)
        .unwrap_or_default();
    (n.to_string(), body)
}

/// Something to be careful of in a link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Warning {
    /// Not https.
    NotSecure,
    /// A number, not a name.
    AddressOnly,
    /// Look-alike letters (punycode).
    Lookalike,
    /// A sign-in in the address (`bank.com@evil.example`).
    SignInInAddress,
    /// Very long.
    TooLong,
}

/// What to say about a link before it opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkCheck {
    /// The site it really goes to.
    pub host: String,
    /// https.
    pub secure: bool,
    /// Anything to be careful of.
    pub warning: Option<Warning>,
}

fn ipv4(h: &str) -> bool {
    let parts: Vec<&str> = h.split('.').collect();
    parts.len() == 4
        && parts
            .iter()
            .all(|p| (1..=3).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit()))
}

/// The site a link really goes to, and anything about it to be careful of. Never fetches anything.
pub fn check_link(text: &str) -> Option<LinkCheck> {
    let t = text.trim();
    if t.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let (scheme, rest) = t.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let (user, hostport) = match authority.rsplit_once('@') {
        Some((u, h)) => (Some(u), h),
        None => (None, authority),
    };
    let host = if hostport.starts_with('[') {
        hostport.split(']').next().map(|h| format!("{h}]"))?
    } else {
        hostport.split(':').next().unwrap_or("").to_string()
    }
    .to_lowercase();
    if host.is_empty() {
        return None;
    }
    let secure = scheme == "https";
    let warning = if text.chars().count() > 1500 {
        Some(Warning::TooLong)
    } else if ipv4(&host) || host.starts_with('[') {
        Some(Warning::AddressOnly)
    } else if host.split('.').any(|p| p.starts_with("xn--")) {
        Some(Warning::Lookalike)
    } else if user.is_some() {
        Some(Warning::SignInInAddress)
    } else if !secure {
        Some(Warning::NotSecure)
    } else {
        None
    };
    Some(LinkCheck {
        host,
        secure,
        warning,
    })
}

/// Whether "Open safe links straight away" may skip the card: https with nothing odd about it.
pub fn safe_to_open(text: &str) -> bool {
    check_link(text).is_some_and(|c| c.secure && c.warning.is_none())
}

/// A barcode type's name for the card ("QR code", "EAN-13").
pub fn format_name(format: &str) -> String {
    match format {
        "QR_CODE" => "QR code".into(),
        "MICRO_QR_CODE" => "Micro QR code".into(),
        "RMQR_CODE" => "rMQR code".into(),
        "EAN_13" => "EAN-13".into(),
        "EAN_8" => "EAN-8".into(),
        "UPC_A" => "UPC-A".into(),
        "UPC_E" => "UPC-E".into(),
        "CODE_128" => "Code 128".into(),
        "CODE_39" => "Code 39".into(),
        "CODE_93" => "Code 93".into(),
        "DATA_MATRIX" => "Data Matrix".into(),
        "PDF_417" => "PDF417".into(),
        "AZTEC" => "Aztec".into(),
        "ITF" => "ITF".into(),
        "CODABAR" => "Codabar".into(),
        "MAXI_CODE" | "MAXICODE" => "MaxiCode".into(),
        other => {
            let l = other.replace('_', " ").to_lowercase();
            let mut c = l.chars();
            c.next()
                .map(|f| f.to_uppercase().chain(c).collect())
                .unwrap_or_default()
        }
    }
}

/// Long digit codes in groups of three: "9 300 601 234 567".
pub fn spaced(value: &str) -> String {
    if value.len() < 8 || !value.bytes().all(|b| b.is_ascii_digit()) {
        return value.to_string();
    }
    let first = value.len() % 3;
    let mut parts: Vec<&str> = Vec::new();
    if first > 0 {
        parts.push(value.get(..first).unwrap_or(""));
    }
    let mut i = first;
    while i < value.len() {
        parts.push(value.get(i..i + 3).unwrap_or(""));
        i += 3;
    }
    parts.join(" ")
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn kind(t: &str) -> Kind {
        classify(t, "QR_CODE")
    }

    #[test]
    fn kinds() {
        assert_eq!(kind("https://plentysoftware.org"), Kind::Link);
        assert_eq!(kind("WIFI:T:WPA;S:Home;P:secret;;"), Kind::Wifi);
        assert_eq!(kind("BEGIN:VCARD\nFN:Sam\nEND:VCARD"), Kind::Contact);
        assert_eq!(kind("BEGIN:VEVENT\nSUMMARY:Lunch\nEND:VEVENT"), Kind::Event);
        assert_eq!(kind("geo:-27.47,153.02"), Kind::Place);
        assert_eq!(kind("mailto:a@b.org"), Kind::Email);
        assert_eq!(kind("tel:+61400000000"), Kind::Phone);
        assert_eq!(kind("SMSTO:0400000000:hi"), Kind::TextMessage);
        assert_eq!(kind("just some words"), Kind::Text);
        assert_eq!(classify("9300601234567", "EAN_13"), Kind::Loyalty);
        assert_eq!(classify("1234567890", "CODE_128"), Kind::Loyalty);
        assert_eq!(classify("9300601234567", "QR_CODE"), Kind::Text);
    }

    #[test]
    fn wifi() {
        let w = parse_wifi("WIFI:T:WPA;S:My\\;Home;P:pass\\\\word;H:true;;").unwrap();
        assert_eq!(w.name, "My;Home");
        assert_eq!(w.password, "pass\\word");
        assert_eq!(w.security, "WPA");
        assert!(w.hidden);
        assert!(w.can_connect(30) && !w.can_connect(29));
        assert_eq!(parse_wifi("WIFI:T:WPA;P:nothing;;"), None);
    }

    #[test]
    fn geo() {
        let p = parse_geo("geo:-27.47,153.02?q=Brisbane%20City").unwrap();
        assert!((p.lat + 27.47).abs() < 1e-4);
        assert_eq!(p.label, "Brisbane City");
        assert_eq!(parse_geo("geo:95,10"), None);
        assert_eq!(parse_geo("geo:1,200"), None);
        assert_eq!(parse_geo("geo:1.5,2").unwrap().lon, 2.0);
    }

    #[test]
    fn events() {
        let e = parse_event("BEGIN:VEVENT\nSUMMARY:Lunch\nDTSTART:20261206T120000Z\nDTEND:20261206T130000Z\nLOCATION:Cafe\nEND:VEVENT").unwrap();
        assert_eq!(e.title, "Lunch");
        assert_eq!(e.location, "Cafe");
        assert_eq!(e.end.unwrap() - e.start.unwrap(), 3_600_000);
        assert_eq!(parse_ics_time("19700101T000001Z"), Some(1000));
        assert_eq!(parse_ics_time("20000301"), Some(951_868_800_000));
        assert_eq!(parse_event("BEGIN:VEVENT\nEND:VEVENT"), None);
    }

    #[test]
    fn contacts_mail_phone_messages() {
        let c = parse_contact(
            "BEGIN:VCARD\nFN:Sam Lee\nTEL;TYPE=CELL:0400\nEMAIL:s@x.org\nORG:Plenty\nEND:VCARD",
        )
        .unwrap();
        assert_eq!(
            (c.name.as_str(), c.phone.as_str(), c.org.as_str()),
            ("Sam Lee", "0400", "Plenty")
        );
        let m = parse_contact("MECARD:N:Lee,Sam;TEL:0400;EMAIL:s@x.org;;").unwrap();
        assert_eq!(m.name, "Sam Lee");
        assert_eq!(email_of("mailto:a@b.org?subject=x"), "a@b.org");
        assert_eq!(email_of("MATMSG:TO:a@b.org;SUB:x;;"), "a@b.org");
        assert_eq!(phone_of("TEL:+61400"), "+61400");
        assert_eq!(
            message_of("SMSTO:0400:hi there"),
            ("0400".into(), "hi there".into())
        );
        assert_eq!(
            message_of("sms:0400?body=hi%21"),
            ("0400".into(), "hi!".into())
        );
    }

    #[test]
    fn links_are_checked_before_they_open() {
        assert_eq!(
            check_link("https://plentysoftware.org").unwrap().warning,
            None
        );
        assert_eq!(
            check_link("https://Plentysoftware.org/x").unwrap().host,
            "plentysoftware.org"
        );
        let w = |t: &str| check_link(t).unwrap().warning;
        assert_eq!(w("http://plentysoftware.org"), Some(Warning::NotSecure));
        assert_eq!(w("https://192.168.1.5/login"), Some(Warning::AddressOnly));
        assert_eq!(w("https://[::1]/x"), Some(Warning::AddressOnly));
        assert_eq!(w("https://xn--pple-43d.com"), Some(Warning::Lookalike));
        assert_eq!(
            w("https://bank.com@evil.example"),
            Some(Warning::SignInInAddress)
        );
        assert_eq!(
            check_link("https://bank.com@evil.example").unwrap().host,
            "evil.example"
        );
        let long = format!("https://a.example/{}", "x".repeat(1600));
        assert_eq!(w(&long), Some(Warning::TooLong));
        assert_eq!(check_link("javascript:alert(1)"), None);
        assert_eq!(check_link("https://a b.example"), None);
        assert!(safe_to_open("https://a.example") && !safe_to_open("http://a.example"));
    }

    #[test]
    fn names_and_spacing() {
        assert_eq!(format_name("EAN_13"), "EAN-13");
        assert_eq!(format_name("DATA_BAR"), "Data bar");
        assert_eq!(spaced("9300601234567"), "9 300 601 234 567");
        assert_eq!(spaced("abc"), "abc");
        assert_eq!(spaced("1234"), "1234");
    }
}
