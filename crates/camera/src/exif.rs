//! Photo details (EXIF) in a JPEG: copied onto a tidied picture, and the place cleared from copies that leave
//! Camera (handover §8: "Removed from every copy that leaves Camera"). Our own small reader: it only finds the
//! EXIF block and the GPS part inside it, and never moves anything, so a damaged file is left as it was.

const SOI: [u8; 2] = [0xFF, 0xD8];
const EXIF_HEAD: &[u8] = b"Exif\0\0";
const GPS_POINTER: u16 = 0x8825;
const EXIF_POINTER: u16 = 0x8769;

/// Where the EXIF block is: the whole APP1 segment (marker included) and where its TIFF part starts.
fn find_app1(jpeg: &[u8]) -> Option<(usize, usize, usize)> {
    if jpeg.get(..2)? != SOI {
        return None;
    }
    let mut i = 2;
    while i + 4 <= jpeg.len() {
        if *jpeg.get(i)? != 0xFF {
            return None;
        }
        let marker = *jpeg.get(i + 1)?;
        // start of scan or end: no more headers
        if marker == 0xDA || marker == 0xD9 {
            return None;
        }
        let len = usize::from(u16::from_be_bytes([*jpeg.get(i + 2)?, *jpeg.get(i + 3)?]));
        if len < 2 || i + 2 + len > jpeg.len() {
            return None;
        }
        if marker == 0xE1 && jpeg.get(i + 4..i + 4 + EXIF_HEAD.len())? == EXIF_HEAD {
            return Some((i, i + 2 + len, i + 4 + EXIF_HEAD.len()));
        }
        i += 2 + len;
    }
    None
}

struct Tiff<'a> {
    b: &'a [u8],
    le: bool,
}

impl Tiff<'_> {
    fn u16(&self, at: usize) -> Option<u16> {
        let s = self.b.get(at..at + 2)?;
        let a = [*s.first()?, *s.get(1)?];
        Some(if self.le {
            u16::from_le_bytes(a)
        } else {
            u16::from_be_bytes(a)
        })
    }
    fn u32(&self, at: usize) -> Option<u32> {
        let s = self.b.get(at..at + 4)?;
        let a = [*s.first()?, *s.get(1)?, *s.get(2)?, *s.get(3)?];
        Some(if self.le {
            u32::from_le_bytes(a)
        } else {
            u32::from_be_bytes(a)
        })
    }
}

fn type_size(t: u16) -> usize {
    match t {
        1 | 2 | 6 | 7 => 1,
        3 | 8 => 2,
        4 | 9 | 11 => 4,
        5 | 10 | 12 => 8,
        _ => 0,
    }
}

/// The GPS part's place inside the TIFF block: (where its entries start, how many).
fn gps_ifd(t: &Tiff<'_>) -> Option<(usize, usize)> {
    let ifd0 = t.u32(4)? as usize;
    let n = usize::from(t.u16(ifd0)?);
    for e in 0..n {
        let at = ifd0 + 2 + e * 12;
        if t.u16(at)? == GPS_POINTER {
            let gps = t.u32(at + 8)? as usize;
            let count = usize::from(t.u16(gps)?);
            if gps + 2 + count * 12 > t.b.len() {
                return None;
            }
            return Some((gps, count));
        }
    }
    None
}

fn tiff_of(seg: &[u8]) -> Option<Tiff<'_>> {
    let le = match seg.get(..2)? {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    let t = Tiff { b: seg, le };
    (t.u16(2)? == 42).then_some(t)
}

/// Whether the photo says where it was taken (a GPS part with anything in it).
pub fn has_place(jpeg: &[u8]) -> bool {
    find_app1(jpeg)
        .and_then(|(_, end, tiff)| tiff_of(jpeg.get(tiff..end)?))
        .and_then(|t| gps_ifd(&t))
        .is_some_and(|(_, n)| n > 0)
}

/// A copy with the place cleared: the GPS part emptied (its entries and values zeroed), nothing else moved. A file
/// with no place, or one this can't read, comes back as it is.
pub fn without_place(jpeg: &[u8]) -> Vec<u8> {
    let mut out = jpeg.to_vec();
    let Some((_, end, tiff)) = find_app1(jpeg) else {
        return out;
    };
    let Some(seg) = jpeg.get(tiff..end) else {
        return out;
    };
    let Some(t) = tiff_of(seg) else {
        return out;
    };
    let Some((gps, count)) = gps_ifd(&t) else {
        return out;
    };
    let mut zero = |a: usize, len: usize| {
        if let Some(s) = out.get_mut(tiff + a..tiff + a + len) {
            s.fill(0);
        }
    };
    for e in 0..count {
        let at = gps + 2 + e * 12;
        let (Some(ty), Some(n)) = (t.u16(at + 2), t.u32(at + 4)) else {
            continue;
        };
        let size = type_size(ty).saturating_mul(n as usize);
        if size > 4 {
            if let Some(off) = t.u32(at + 8) {
                zero(off as usize, size);
            }
        }
    }
    // no entries, and the next-part pointer after them is zero
    zero(gps, 2 + count * 12 + 4);
    out
}

/// The EXIF segment of a JPEG, whole (marker and length included), or None.
pub fn segment(jpeg: &[u8]) -> Option<&[u8]> {
    let (start, end, _) = find_app1(jpeg)?;
    jpeg.get(start..end)
}

/// `to` with `from`'s photo details (time, which way up, phone, settings, the place if it had one): its own EXIF
/// segment, if any, is replaced. `to` comes back as it is when `from` has none.
pub fn copy_details(from: &[u8], to: &[u8]) -> Vec<u8> {
    let Some(seg) = segment(from) else {
        return to.to_vec();
    };
    if to.get(..2) != Some(&SOI[..]) {
        return to.to_vec();
    }
    let mut out = Vec::with_capacity(to.len() + seg.len());
    out.extend_from_slice(&SOI);
    out.extend_from_slice(seg);
    let rest = to.get(2..).unwrap_or(&[]);
    match find_app1(to) {
        Some((s, e, _)) => {
            out.extend_from_slice(to.get(2..s).unwrap_or(&[]));
            out.extend_from_slice(to.get(e..).unwrap_or(&[]));
        }
        None => out.extend_from_slice(rest),
    }
    out
}

/// A copy whose details give the picture's size as `w` × `h` (a photo cut to its shape): the main part's
/// ImageWidth and ImageLength and the Exif part's PixelXDimension and PixelYDimension, where they're there, are
/// changed where they stand; nothing is moved. The small preview picture stored in the details (the whole picture,
/// before the cut) is let go: the main part's pointer to it is zeroed. A file this can't read comes back as it is.
pub fn with_size(jpeg: &[u8], w: u32, h: u32) -> Vec<u8> {
    let mut out = jpeg.to_vec();
    let Some((_, end, tiff)) = find_app1(jpeg) else {
        return out;
    };
    let Some(t) = jpeg.get(tiff..end).and_then(tiff_of) else {
        return out;
    };
    let Some(ifd0) = t.u32(4).map(|v| v as usize) else {
        return out;
    };
    let mut parts = vec![ifd0];
    let n0 = usize::from(t.u16(ifd0).unwrap_or(0));
    for e in 0..n0 {
        let at = ifd0 + 2 + e * 12;
        if t.u16(at) == Some(EXIF_POINTER) {
            if let Some(p) = t.u32(at + 8) {
                parts.push(p as usize);
            }
        }
    }
    // the preview picture (the next part after the main one) showed the whole picture
    let next = tiff + ifd0 + 2 + n0 * 12;
    if n0 > 0 && next + 4 <= end {
        if let Some(s) = out.get_mut(next..next + 4) {
            s.fill(0);
        }
    }
    for part in parts {
        for e in 0..usize::from(t.u16(part).unwrap_or(0)) {
            let at = part + 2 + e * 12;
            let want = match t.u16(at) {
                Some(0x0100 | 0xA002) => w,
                Some(0x0101 | 0xA003) => h,
                _ => continue,
            };
            if t.u32(at + 4) != Some(1) {
                continue;
            }
            let bytes: Vec<u8> = match t.u16(at + 2) {
                Some(3) => match u16::try_from(want) {
                    Ok(v) if t.le => v.to_le_bytes().to_vec(),
                    Ok(v) => v.to_be_bytes().to_vec(),
                    Err(_) => continue,
                },
                Some(4) if t.le => want.to_le_bytes().to_vec(),
                Some(4) => want.to_be_bytes().to_vec(),
                _ => continue,
            };
            let from = tiff + at + 8;
            if let Some(s) = out.get_mut(from..from + bytes.len()) {
                s.copy_from_slice(&bytes);
            }
        }
    }
    out
}

/// The picture's size as the details give it: (ImageWidth, ImageLength, PixelXDimension, PixelYDimension), 0 where
/// missing. For the tests.
#[cfg(test)]
fn sizes(jpeg: &[u8]) -> (u32, u32, u32, u32) {
    let mut r = (0, 0, 0, 0);
    let Some((_, end, tiff)) = find_app1(jpeg) else {
        return r;
    };
    let Some(t) = jpeg.get(tiff..end).and_then(tiff_of) else {
        return r;
    };
    let ifd0 = t.u32(4).unwrap_or(0) as usize;
    let mut parts = vec![ifd0];
    for e in 0..usize::from(t.u16(ifd0).unwrap_or(0)) {
        let at = ifd0 + 2 + e * 12;
        if t.u16(at) == Some(EXIF_POINTER) {
            parts.push(t.u32(at + 8).unwrap_or(0) as usize);
        }
    }
    for part in parts {
        for e in 0..usize::from(t.u16(part).unwrap_or(0)) {
            let at = part + 2 + e * 12;
            let v = match t.u16(at + 2) {
                Some(3) => u32::from(t.u16(at + 8).unwrap_or(0)),
                _ => t.u32(at + 8).unwrap_or(0),
            };
            match t.u16(at) {
                Some(0x0100) => r.0 = v,
                Some(0x0101) => r.1 = v,
                Some(0xA002) => r.2 = v,
                Some(0xA003) => r.3 = v,
                _ => {}
            }
        }
    }
    r
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
pub(crate) mod tests {
    use super::*;

    /// A tiny JPEG-shaped file with an EXIF block: IFD0 with an orientation and a GPS pointer, and a GPS part
    /// with a latitude (three rationals, out of line) and its N/S.
    pub(crate) fn with_gps(le: bool) -> Vec<u8> {
        let p16 = |v: u16| if le { v.to_le_bytes() } else { v.to_be_bytes() };
        let p32 = |v: u32| if le { v.to_le_bytes() } else { v.to_be_bytes() };
        let mut t: Vec<u8> = Vec::new();
        t.extend_from_slice(if le { b"II" } else { b"MM" });
        t.extend_from_slice(&p16(42));
        t.extend_from_slice(&p32(8));
        // IFD0 at 8: two entries
        t.extend_from_slice(&p16(2));
        t.extend_from_slice(&p16(0x0112)); // orientation
        t.extend_from_slice(&p16(3));
        t.extend_from_slice(&p32(1));
        t.extend_from_slice(&p16(6));
        t.extend_from_slice(&[0, 0]);
        t.extend_from_slice(&p16(GPS_POINTER));
        t.extend_from_slice(&p16(4));
        t.extend_from_slice(&p32(1));
        t.extend_from_slice(&p32(38)); // GPS part at 38
        t.extend_from_slice(&p32(0));
        assert_eq!(t.len(), 38);
        // GPS at 38: two entries, then latitude's rationals at 68
        t.extend_from_slice(&p16(2));
        t.extend_from_slice(&p16(1)); // GPSLatitudeRef
        t.extend_from_slice(&p16(2));
        t.extend_from_slice(&p32(2));
        t.extend_from_slice(b"S\0\0\0");
        t.extend_from_slice(&p16(2)); // GPSLatitude
        t.extend_from_slice(&p16(5));
        t.extend_from_slice(&p32(3));
        t.extend_from_slice(&p32(68));
        t.extend_from_slice(&p32(0));
        assert_eq!(t.len(), 68);
        for v in [27u32, 1, 28, 1, 0, 1] {
            t.extend_from_slice(&p32(v));
        }
        let mut j = vec![0xFF, 0xD8, 0xFF, 0xE1];
        let len = (2 + EXIF_HEAD.len() + t.len()) as u16;
        j.extend_from_slice(&len.to_be_bytes());
        j.extend_from_slice(EXIF_HEAD);
        j.extend_from_slice(&t);
        j.extend_from_slice(&[0xFF, 0xDA, 0, 2, 1, 2, 3, 0xFF, 0xD9]);
        j
    }

    /// A JPEG-shaped file whose details give its size: IFD0 with ImageWidth (LONG), ImageLength (SHORT) and a
    /// pointer to the Exif part, which has PixelXDimension (SHORT) and PixelYDimension (LONG).
    fn with_sizes(le: bool) -> Vec<u8> {
        let p16 = |v: u16| if le { v.to_le_bytes() } else { v.to_be_bytes() };
        let p32 = |v: u32| if le { v.to_le_bytes() } else { v.to_be_bytes() };
        let entry = |t: &mut Vec<u8>, tag: u16, ty: u16, v: u32| {
            t.extend_from_slice(&p16(tag));
            t.extend_from_slice(&p16(ty));
            t.extend_from_slice(&p32(1));
            if ty == 3 {
                t.extend_from_slice(&p16(v as u16));
                t.extend_from_slice(&[0, 0]);
            } else {
                t.extend_from_slice(&p32(v));
            }
        };
        let mut t: Vec<u8> = Vec::new();
        t.extend_from_slice(if le { b"II" } else { b"MM" });
        t.extend_from_slice(&p16(42));
        t.extend_from_slice(&p32(8));
        // IFD0 at 8: three entries (2 + 36 + 4 = 42 bytes), the Exif part at 50
        t.extend_from_slice(&p16(3));
        entry(&mut t, 0x0100, 4, 4080);
        entry(&mut t, 0x0101, 3, 3072);
        entry(&mut t, EXIF_POINTER, 4, 50);
        t.extend_from_slice(&p32(76)); // a preview part (not really there)
        assert_eq!(t.len(), 50);
        t.extend_from_slice(&p16(2));
        entry(&mut t, 0xA002, 3, 4080);
        entry(&mut t, 0xA003, 4, 3072);
        t.extend_from_slice(&p32(0));
        let mut j = vec![0xFF, 0xD8, 0xFF, 0xE1];
        let len = (2 + EXIF_HEAD.len() + t.len()) as u16;
        j.extend_from_slice(&len.to_be_bytes());
        j.extend_from_slice(EXIF_HEAD);
        j.extend_from_slice(&t);
        j.extend_from_slice(&[0xFF, 0xDA, 0, 2, 1, 2, 3, 0xFF, 0xD9]);
        j
    }

    #[test]
    fn a_cut_photo_says_its_new_size() {
        for le in [true, false] {
            let j = with_sizes(le);
            assert_eq!(sizes(&j), (4080, 3072, 4080, 3072));
            let cut = with_size(&j, 3072, 3072);
            assert_eq!(sizes(&cut), (3072, 3072, 3072, 3072));
            assert_eq!(cut.len(), j.len());
            // the whole picture's preview is let go
            let next = 4 + 2 + EXIF_HEAD.len() + 8 + 2 + 3 * 12;
            assert_eq!(&cut[next..next + 4], &[0, 0, 0, 0]);
            assert_ne!(&j[next..next + 4], &[0, 0, 0, 0]);
            // nothing else changed
            let diff = j.iter().zip(&cut).filter(|(a, b)| a != b).count();
            assert!(diff <= 10, "{diff}");
            // a size too big for a SHORT is left alone there
            let big = with_size(&j, 70_000, 2295);
            assert_eq!(sizes(&big), (70_000, 2295, 4080, 2295));
        }
        // no details: as it was
        let plain = vec![0xFF, 0xD8, 0xFF, 0xD9];
        assert_eq!(with_size(&plain, 1, 1), plain);
    }

    #[test]
    fn clears_the_place_and_nothing_else() {
        for le in [true, false] {
            let j = with_gps(le);
            assert!(has_place(&j));
            let c = without_place(&j);
            assert_eq!(c.len(), j.len());
            assert!(!has_place(&c));
            // no latitude left anywhere
            assert!(!c.windows(4).any(|w| w == b"S\0\0\0"));
            let lat = if le {
                27u32.to_le_bytes()
            } else {
                27u32.to_be_bytes()
            };
            assert!(!c.windows(4).any(|w| w == lat));
            // the orientation is still there, and the picture data
            assert!(c.ends_with(&[0xFF, 0xDA, 0, 2, 1, 2, 3, 0xFF, 0xD9]));
            let o = if le {
                6u16.to_le_bytes()
            } else {
                6u16.to_be_bytes()
            };
            assert!(c.windows(2).any(|w| w == o));
        }
        // not a JPEG, or no EXIF: as it was
        assert_eq!(without_place(b"hello"), b"hello".to_vec());
        let plain = vec![0xFF, 0xD8, 0xFF, 0xDA, 0, 2, 0xFF, 0xD9];
        assert_eq!(without_place(&plain), plain);
    }

    #[test]
    fn copies_details_across() {
        let from = with_gps(true);
        let to = vec![
            0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 1, 2, 0xFF, 0xDA, 0, 2, 0xFF, 0xD9,
        ];
        let out = copy_details(&from, &to);
        assert!(has_place(&out));
        assert_eq!(segment(&out), segment(&from));
        assert!(out.ends_with(&[0xFF, 0xE0, 0, 4, 1, 2, 0xFF, 0xDA, 0, 2, 0xFF, 0xD9]));
        // copying again replaces, never doubles
        let again = copy_details(&from, &out);
        assert_eq!(again.len(), out.len());
        assert_eq!(copy_details(&to, &to), to);
    }
}
