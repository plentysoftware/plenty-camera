//! Camera's own exposure meter, read from the camera's small grey frames (UI round, 0.23.0). Android's camera meters
//! only for itself while its automatic exposure is on; once a shutter time or an ISO is set by hand it stops, so
//! Camera meters here instead: Pro's automatic half (a shutter chosen by hand with the ISO found for it, or the other
//! way round), Pro's meter reading, the histogram and focus peaking, and the frames of Long exposure, Astro and
//! Camera's own Night. Plain sums, tested on the computer.

/// Mid-grey as the camera's picture shows it (sRGB, 0 to 255): where a metered picture aims its middle.
pub const MID_GREY: f32 = 118.0;
/// Frames read this soon after the camera was set may still show the last exposure (the camera runs a few frames
/// behind what it's asked).
pub const SETTLE_MS: i64 = 450;
/// Less than this far off, in stops, is left alone, so the picture doesn't hunt.
pub const DEADBAND: f64 = 0.2;
/// The live picture's longest shutter while Camera meters (1/30 s), so it stays smooth.
pub const PREVIEW_LONGEST_NS: i64 = 33_333_333;
/// Frames stop counting as live after this long without one.
pub const LIVE_MS: i64 = 1500;

/// sRGB (0 to 255) to linear light (0 to 1).
pub fn linear(v: f32) -> f32 {
    let c = (v / 255.0).clamp(0.0, 1.0);
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// How much light a grey frame holds (linear, 0 to 1), its middle third counting three times; None for an empty
/// frame.
pub fn light(luma: &[u8], w: usize, h: usize) -> Option<f32> {
    if w == 0 || h == 0 || luma.len() < w * h {
        return None;
    }
    let (sx, sy) = ((w / 64).max(1), (h / 64).max(1));
    let (mut sum, mut n) = (0f64, 0f64);
    for y in (0..h).step_by(sy) {
        let middle_row = (h / 3..h * 2 / 3).contains(&y);
        for x in (0..w).step_by(sx) {
            let weight = if middle_row && (w / 3..w * 2 / 3).contains(&x) {
                3.0
            } else {
                1.0
            };
            if let Some(v) = luma.get(y * w + x) {
                sum += f64::from(linear(f32::from(*v))) * weight;
                n += weight;
            }
        }
    }
    if n <= 0.0 {
        None
    } else {
        Some((sum / n) as f32)
    }
}

/// How far a frame's light is from mid-grey, in stops (+1 is twice as bright): Pro's meter reading.
pub fn stops_from_grey(light: f32) -> f64 {
    (f64::from(light.max(1e-5)) / f64::from(linear(MID_GREY))).log2()
}

/// An exposure: ISO and shutter time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Exposure {
    /// ISO.
    pub iso: i32,
    /// Shutter time (ns).
    pub shutter_ns: i64,
}

impl Exposure {
    /// How much light it gathers: ISO × seconds (twice as much is one stop brighter).
    pub fn amount(&self) -> f64 {
        f64::from(self.iso) * self.shutter_ns as f64 / 1e9
    }
}

/// The camera's ISO and shutter ranges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Limits {
    /// Lowest and highest ISO.
    pub iso: (i32, i32),
    /// Shortest and longest shutter (ns).
    pub shutter: (i64, i64),
}

impl Limits {
    /// Both ranges are known (a camera with manual control).
    pub fn known(&self) -> bool {
        self.iso.0 > 0
            && self.iso.1 >= self.iso.0
            && self.shutter.0 > 0
            && self.shutter.1 >= self.shutter.0
    }

    fn iso_in(&self, v: f64) -> i32 {
        v.round()
            .clamp(f64::from(self.iso.0), f64::from(self.iso.1.max(self.iso.0))) as i32
    }

    fn shutter_in(&self, ns: f64, longest_ns: i64) -> i64 {
        let hi = self.shutter.1.min(longest_ns).max(self.shutter.0);
        ns.round().clamp(self.shutter.0 as f64, hi as f64) as i64
    }

    /// The ISO that gathers `amount` at a shutter chosen by hand.
    pub fn iso_for(&self, amount: f64, shutter_ns: i64) -> i32 {
        self.iso_in(amount * 1e9 / shutter_ns.max(1) as f64)
    }

    /// The shutter that gathers `amount` at an ISO chosen by hand, no longer than `longest_ns`.
    pub fn shutter_for(&self, amount: f64, iso: i32, longest_ns: i64) -> i64 {
        self.shutter_in(amount * 1e9 / f64::from(iso.max(1)), longest_ns)
    }

    /// Both, the cleanest way: the shutter as long as it needs at the lowest ISO, no longer than `longest_ns`, then the
    /// ISO raised for the rest, no higher than `iso_cap`.
    pub fn split(&self, amount: f64, longest_ns: i64, iso_cap: i32) -> Exposure {
        let shutter_ns = self.shutter_for(amount, self.iso.0, longest_ns);
        let iso = self
            .iso_for(amount, shutter_ns)
            .min(iso_cap.max(self.iso.0));
        Exposure { iso, shutter_ns }
    }

    /// The first exposure Camera meters from: ISO 400 at 1/30 s, or as near as the camera goes.
    pub fn start(&self) -> Exposure {
        Exposure {
            iso: self.iso_in(400.0),
            shutter_ns: self.shutter_in(33_333_333.0, i64::MAX),
        }
    }
}

/// How much light (ISO × seconds) the scene wants, from a frame taken with `used` that held `light`: its middle
/// aimed at mid-grey moved by `ev` stops. A nearly black or white frame moves it at most four stops at a time.
pub fn wanted(used: Exposure, light: f32, ev: f64) -> f64 {
    let target = f64::from(linear(MID_GREY)) * 2f64.powf(ev);
    let ratio = (target / f64::from(light.max(1e-5))).clamp(1.0 / 16.0, 16.0);
    used.amount() * ratio
}

/// The meter: how much light the scene wants, kept from frame to frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Meter {
    want: Option<f64>,
    used: Option<Exposure>,
    set_at: i64,
    read_at: i64,
}

impl Meter {
    /// The light the scene wants (ISO × seconds), once a frame has been read.
    pub fn want(&self) -> Option<f64> {
        self.want
    }

    /// The exposure Camera last set.
    pub fn used(&self) -> Option<Exposure> {
        self.used
    }

    /// The camera was set to `e` at `now_ms`.
    pub fn set(&mut self, e: Exposure, now_ms: i64) {
        self.used = Some(e);
        self.set_at = now_ms;
    }

    /// A frame's light, read at `now_ms`. Once the camera has settled on what was set, the wanted light follows the
    /// frame; true when it moved past the deadband (the camera is then set again).
    pub fn read(&mut self, light: f32, ev: f64, now_ms: i64) -> bool {
        self.read_at = now_ms;
        let Some(used) = self.used else {
            return false;
        };
        if now_ms - self.set_at < SETTLE_MS {
            return false;
        }
        let w = wanted(used, light, ev);
        let moved = self
            .want
            .is_none_or(|old| old <= 0.0 || (w / old).log2().abs() > DEADBAND);
        if moved {
            self.want = Some(w);
        }
        moved
    }

    /// Frames are coming (one read in the last [`LIVE_MS`]).
    pub fn live(&self, now_ms: i64) -> bool {
        self.read_at > 0 && now_ms - self.read_at < LIVE_MS
    }

    /// Starts again (the camera's own automatic exposure is back).
    pub fn forget(&mut self) {
        let read_at = self.read_at;
        *self = Meter::default();
        self.read_at = read_at;
    }
}

/// The frame's histogram in `bins` bins, each from 0 to 1 of the tallest (square-rooted, so a few dark or bright
/// pixels still show).
pub fn histogram(luma: &[u8], bins: usize) -> Vec<f32> {
    let bins = bins.max(1);
    let mut c = vec![0u32; bins];
    for v in luma.iter().step_by(3) {
        if let Some(b) = c.get_mut(usize::from(*v) * bins / 256) {
            *b += 1;
        }
    }
    let top = c.iter().copied().max().unwrap_or(0).max(1) as f32;
    c.iter().map(|n| (*n as f32 / top).sqrt()).collect()
}

/// Focus peaking: where an upright grey frame has sharp edges, as an RGBA picture no longer than `side` on its long
/// side, `colour` on the edges and see-through elsewhere: (width, height, pixels). None for a frame too small.
pub fn peaking(
    luma: &[u8],
    w: usize,
    h: usize,
    side: usize,
    colour: [u8; 3],
) -> Option<(u32, u32, Vec<u8>)> {
    if w < 8 || h < 8 || luma.len() < w * h {
        return None;
    }
    let step = w.max(h).div_ceil(side.max(1)).max(1);
    let (ow, oh) = (w / step, h / step);
    if ow < 3 || oh < 3 {
        return None;
    }
    let at = |x: usize, y: usize| -> i32 { luma.get(y * w + x).map_or(0, |v| i32::from(*v)) };
    let mut mag = vec![0i32; ow * oh];
    let mut top = 0;
    for y in 1..oh - 1 {
        for x in 1..ow - 1 {
            let (px, py) = (x * step, y * step);
            let gx = at(px + step, py) - at(px - step, py);
            let gy = at(px, py + step) - at(px, py - step);
            let m = gx.abs() + gy.abs();
            if let Some(v) = mag.get_mut(y * ow + x) {
                *v = m;
            }
            top = top.max(m);
        }
    }
    // the sharpest edges only: at least a clear step, and the top part of what this frame has
    let edge = (top * 2 / 5).max(48);
    let mut out = vec![0u8; ow * oh * 4];
    for (m, px) in mag.iter().zip(out.as_chunks_mut::<4>().0.iter_mut()) {
        if *m >= edge {
            *px = [colour[0], colour[1], colour[2], 255];
        }
    }
    Some((ow as u32, oh as u32, out))
}

#[cfg(test)]
#[allow(clippy::indexing_slicing, clippy::unwrap_used)]
mod tests {
    use super::*;

    const PIXEL: Limits = Limits {
        iso: (50, 6400),
        shutter: (10_000, 1_000_000_000),
    };

    #[test]
    fn light_and_stops() {
        assert!(linear(0.0).abs() < 1e-9 && (linear(255.0) - 1.0).abs() < 1e-6);
        let grey = vec![MID_GREY as u8; 64 * 48];
        let l = light(&grey, 64, 48).unwrap();
        assert!(stops_from_grey(l).abs() < 0.05);
        let bright = vec![200u8; 64 * 48];
        assert!(stops_from_grey(light(&bright, 64, 48).unwrap()) > 1.0);
        assert!(light(&[], 0, 0).is_none());
        assert!(light(&[1, 2], 4, 4).is_none());
    }

    #[test]
    fn exposures_split_as_a_camera_would() {
        assert!(PIXEL.known() && !Limits::default().known());
        let e = Exposure {
            iso: 100,
            shutter_ns: 10_000_000,
        };
        assert!((e.amount() - 1.0).abs() < 1e-9);
        // daylight: short shutter at the lowest ISO
        let day = PIXEL.split(0.5, PREVIEW_LONGEST_NS, 6400);
        assert_eq!(day.iso, 50);
        assert_eq!(day.shutter_ns, 10_000_000);
        // dim: the shutter stops at 1/30 s, the ISO fills in
        let dim = PIXEL.split(40.0, PREVIEW_LONGEST_NS, 6400);
        assert_eq!(dim.shutter_ns, PREVIEW_LONGEST_NS);
        assert_eq!(dim.iso, 1200);
        // capped
        assert_eq!(PIXEL.split(1e6, PREVIEW_LONGEST_NS, 3200).iso, 3200);
        assert_eq!(PIXEL.iso_for(4.0, 10_000_000), 400);
        assert_eq!(PIXEL.shutter_for(4.0, 400, i64::MAX), 10_000_000);
        assert_eq!(PIXEL.shutter_for(1e9, 400, 500_000_000), 500_000_000);
        assert_eq!(PIXEL.start().iso, 400);
    }

    #[test]
    fn the_meter_settles_then_follows() {
        let mut m = Meter::default();
        assert!(!m.read(0.2, 0.0, 10));
        let start = PIXEL.start();
        m.set(start, 1000);
        // too soon: the frame may still show the old exposure
        assert!(!m.read(0.05, 0.0, 1100));
        assert!(m.read(linear(MID_GREY) / 2.0, 0.0, 1500));
        let w = m.want().unwrap();
        assert!((w / start.amount() - 2.0).abs() < 0.01);
        // the same again: inside the deadband
        assert!(!m.read(linear(MID_GREY) / 2.05, 0.0, 1600));
        assert!(m.live(1700) && !m.live(4000));
        // a black frame moves at most four stops
        let mut b = Meter::default();
        b.set(start, 0);
        assert!(b.read(0.0, 0.0, 1000));
        assert!((b.want().unwrap() / start.amount() - 16.0).abs() < 0.01);
        b.forget();
        assert!(b.want().is_none() && b.used().is_none());
    }

    #[test]
    fn histogram_and_peaking() {
        let mut luma = vec![0u8; 30 * 30];
        for (i, v) in luma.iter_mut().enumerate() {
            if i % 30 >= 15 {
                *v = 255;
            }
        }
        let hist = histogram(&luma, 8);
        assert_eq!(hist.len(), 8);
        assert!(hist[0] > 0.9 && hist[7] > 0.9 && hist[3].abs() < 1e-9);
        let (w, h, px) = peaking(&luma, 30, 30, 30, [255, 0, 0]).unwrap();
        assert_eq!((w, h), (30, 30));
        // the edge down the middle shows, the flat parts don't
        assert_eq!(px[(10 * 30 + 15) * 4 + 3], 255);
        assert_eq!(px[(10 * 30 + 5) * 4 + 3], 0);
        assert!(peaking(&luma, 3, 3, 30, [0, 0, 0]).is_none());
    }
}
