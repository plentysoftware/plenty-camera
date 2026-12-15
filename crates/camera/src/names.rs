//! File names (handover §8): `IMG_YYYYMMDD_HHMMSS.jpg` (`_2`, `_3` when two land in the same second), `VID_…`,
//! `SCAN_….pdf`, bursts `…_BURST001.jpg` with the cover `…_BURST001_COVER.jpg`, `…_DUAL.jpg`, the original kept as
//! `…_original.jpg`, RAW beside its photo as `.dng`.

/// A moment as the name shows it (local time).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    /// Year.
    pub year: i32,
    /// Month, 1 to 12.
    pub month: u32,
    /// Day.
    pub day: u32,
    /// Hour, 0 to 23.
    pub hour: u32,
    /// Minute.
    pub minute: u32,
    /// Second.
    pub second: u32,
}

impl Stamp {
    /// From a local time in milliseconds since 1970 (UTC plus the phone's offset).
    pub fn from_ms(local_ms: i64) -> Stamp {
        let secs = local_ms.div_euclid(1000);
        let days = secs.div_euclid(86_400);
        let rest = secs.rem_euclid(86_400);
        // Howard Hinnant's civil-from-days
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i64::from(month <= 2);
        Stamp {
            year: year as i32,
            month: month as u32,
            day: day as u32,
            hour: (rest / 3600) as u32,
            minute: (rest / 60 % 60) as u32,
            second: (rest % 60) as u32,
        }
    }

    /// `20261214_103000`.
    pub fn text(&self) -> String {
        format!(
            "{:04}{:02}{:02}_{:02}{:02}{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

/// `IMG_20261214_103000.jpg`, and `IMG_20261214_103000_2.jpg` for the second one in that second (`n` counts from 0).
pub fn file_name(prefix: &str, ext: &str, at: &Stamp, n: u32) -> String {
    let extra = if n > 0 {
        format!("_{}", n + 1)
    } else {
        String::new()
    };
    format!("{prefix}_{}{extra}.{ext}", at.text())
}

/// A burst picture's name (`index` from 0); the sharpest is the cover.
pub fn burst_name(stamp: &str, index: usize, cover: bool) -> String {
    format!(
        "IMG_{stamp}_BURST{:03}{}.jpg",
        index + 1,
        if cover { "_COVER" } else { "" }
    )
}

/// Dual exposure's name.
pub fn dual_name(at: &Stamp, ext: &str) -> String {
    format!("IMG_{}_DUAL.{ext}", at.text())
}

/// The original kept beside a tidied photo.
pub fn original_name(name: &str) -> String {
    format!("{}_original.jpg", stem(name))
}

/// The RAW file beside its photo.
pub fn raw_name(name: &str) -> String {
    format!("{}.dng", stem(name))
}

/// The name without its ending.
pub fn stem(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(s, _)| s)
}

/// The photo's ending for a format setting (HEIC from Android 9; AVIF isn't made yet, so it's JPEG).
pub fn photo_ext(format: &str, sdk: i32) -> &'static str {
    match format {
        "heic" if sdk >= 28 => "heic",
        _ => "jpg",
    }
}

/// The type for an ending.
pub fn mime_for(ext: &str) -> &'static str {
    match ext.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "heic" => "image/heic",
        "avif" => "image/avif",
        "dng" => "image/x-adobe-dng",
        "mp4" => "video/mp4",
        "png" => "image/png",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_as_today() {
        let at = Stamp {
            year: 2026,
            month: 12,
            day: 6,
            hour: 23,
            minute: 15,
            second: 0,
        };
        assert_eq!(file_name("IMG", "jpg", &at, 0), "IMG_20261206_231500.jpg");
        assert_eq!(file_name("IMG", "jpg", &at, 1), "IMG_20261206_231500_2.jpg");
        assert_eq!(file_name("VID", "mp4", &at, 0), "VID_20261206_231500.mp4");
        assert_eq!(
            burst_name(&at.text(), 2, false),
            "IMG_20261206_231500_BURST003.jpg"
        );
        assert_eq!(
            burst_name(&at.text(), 0, true),
            "IMG_20261206_231500_BURST001_COVER.jpg"
        );
        assert_eq!(dual_name(&at, "jpg"), "IMG_20261206_231500_DUAL.jpg");
        assert_eq!(raw_name("IMG_1.jpg"), "IMG_1.dng");
        assert_eq!(original_name("IMG_1.heic"), "IMG_1_original.jpg");
        assert_eq!(photo_ext("heic", 27), "jpg");
        assert_eq!(photo_ext("heic", 33), "heic");
        assert_eq!(mime_for("DNG"), "image/x-adobe-dng");
        assert_eq!(Stamp::from_ms(0).text(), "19700101_000000");
        assert_eq!(Stamp::from_ms(1_765_710_000_000).text(), "20251214_110000");
        assert_eq!(
            Stamp::from_ms(951_868_800_000 - 1000).text(),
            "20000229_235959"
        );
    }
}
