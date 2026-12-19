//! The picture work after the shutter (handover §8, §6.2), our own maths on plain RGB pictures:
//! Light (a little more contrast and colour, and a gentle sharpen), how sharp a burst picture is, Medium's burst
//! merge, Long exposure and Astro stacking, dual exposure (the lighter of each pixel wins, like film) and panorama
//! joining. Decoding and saving JPEG are the `image` crate's. Nothing here may lose a picture: every function that
//! can fail says so, and the app then saves the picture exactly as the camera made it.

use image::codecs::jpeg::JpegEncoder;
use image::{ImageReader, Limits};

use crate::plan::StackKind;

/// An RGB picture, 3 bytes a pixel, row by row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rgb {
    /// Width.
    pub w: u32,
    /// Height.
    pub h: u32,
    /// The pixels.
    pub px: Vec<u8>,
}

/// Pictures bigger than this are saved as made (they wouldn't fit in memory twice): 0.3.3's Light limit.
pub const LIGHT_MAX_PIXELS: u64 = 24_000_000;

/// Why picture work stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// The file couldn't be read as a picture.
    Unreadable,
    /// Too big to work on.
    TooBig,
    /// The pictures don't match (sizes differ, or none).
    Mismatch,
    /// Saving failed.
    Unsaved,
}

impl Rgb {
    /// A plain picture of one colour.
    pub fn filled(w: u32, h: u32, c: [u8; 3]) -> Rgb {
        let n = (w as usize) * (h as usize);
        let mut px = Vec::with_capacity(n * 3);
        for _ in 0..n {
            px.extend_from_slice(&c);
        }
        Rgb { w, h, px }
    }

    /// The pixel at (x, y), black outside.
    pub fn at(&self, x: u32, y: u32) -> [u8; 3] {
        if x >= self.w || y >= self.h {
            return [0, 0, 0];
        }
        let i = ((y as usize) * (self.w as usize) + x as usize) * 3;
        match self.px.get(i..i + 3) {
            Some([r, g, b]) => [*r, *g, *b],
            _ => [0, 0, 0],
        }
    }

    /// Sets the pixel at (x, y).
    pub fn put(&mut self, x: u32, y: u32, c: [u8; 3]) {
        if x >= self.w || y >= self.h {
            return;
        }
        let i = ((y as usize) * (self.w as usize) + x as usize) * 3;
        if let Some(p) = self.px.get_mut(i..i + 3) {
            p.copy_from_slice(&c);
        }
    }

    /// Grey (0 to 255), as the sharpness score and alignment read it.
    pub fn grey(&self) -> Vec<u8> {
        self.px
            .as_chunks::<3>()
            .0
            .iter()
            .map(|[r, g, b]| {
                ((u32::from(*r) * 299 + u32::from(*g) * 587 + u32::from(*b) * 114) / 1000) as u8
            })
            .collect()
    }

    /// A smaller copy (box average), longest side at most `side`.
    pub fn shrink(&self, side: u32) -> Rgb {
        let long = self.w.max(self.h).max(1);
        if long <= side {
            return self.clone();
        }
        let step = long.div_ceil(side);
        let (w, h) = ((self.w / step).max(1), (self.h / step).max(1));
        let mut out = Rgb::filled(w, h, [0, 0, 0]);
        for y in 0..h {
            for x in 0..w {
                let mut s = [0u32; 3];
                let mut n = 0u32;
                for dy in 0..step {
                    for dx in 0..step {
                        let c = self.at(x * step + dx, y * step + dy);
                        s[0] += u32::from(c[0]);
                        s[1] += u32::from(c[1]);
                        s[2] += u32::from(c[2]);
                        n += 1;
                    }
                }
                let n = n.max(1);
                out.put(x, y, [(s[0] / n) as u8, (s[1] / n) as u8, (s[2] / n) as u8]);
            }
        }
        out
    }
}

/// Reads a JPEG or PNG, refusing anything over `max_pixels`.
pub fn decode(bytes: &[u8], max_pixels: u64) -> Result<Rgb, Problem> {
    let mut r = ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| Problem::Unreadable)?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(max_pixels.saturating_mul(4).saturating_add(1 << 20));
    r.limits(limits);
    let (w, h) = r.into_dimensions().map_err(|_| Problem::Unreadable)?;
    if u64::from(w) * u64::from(h) > max_pixels {
        return Err(Problem::TooBig);
    }
    let img = ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| Problem::Unreadable)?
        .decode()
        .map_err(|_| Problem::Unreadable)?
        .into_rgb8();
    Ok(Rgb {
        w: img.width(),
        h: img.height(),
        px: img.into_raw(),
    })
}

/// Writes a JPEG at a quality (60 to 100).
pub fn encode_jpeg(p: &Rgb, quality: u8) -> Result<Vec<u8>, Problem> {
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, quality.clamp(60, 100))
        .encode(&p.px, p.w, p.h, image::ExtendedColorType::Rgb8)
        .map_err(|_| Problem::Unsaved)?;
    Ok(out)
}

fn clamp8(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

/// Light's colour step: saturation ×1.10, then contrast ×1.08 about the middle (0.3.3's matrix).
pub fn light_colour(c: [u8; 3]) -> [u8; 3] {
    const SAT: f32 = 1.10;
    const CON: f32 = 1.08;
    let inv = 1.0 - SAT;
    let (lr, lg, lb) = (0.213 * inv, 0.715 * inv, 0.072 * inv);
    let (r, g, b) = (f32::from(c[0]), f32::from(c[1]), f32::from(c[2]));
    let shift = (-0.5 * CON + 0.5) * 255.0;
    let sr = (lr + SAT) * r + lg * g + lb * b;
    let sg = lr * r + (lg + SAT) * g + lb * b;
    let sb = lr * r + lg * g + (lb + SAT) * b;
    [
        clamp8(sr * CON + shift),
        clamp8(sg * CON + shift),
        clamp8(sb * CON + shift),
    ]
}

/// A gentle sharpen: the picture plus a third of its difference from a 3×3 blur.
pub fn sharpen(p: &mut Rgb) {
    const AMOUNT: i32 = 3; // a third
    let src = p.clone();
    for y in 1..p.h.saturating_sub(1) {
        for x in 1..p.w.saturating_sub(1) {
            let mut s = [0i32; 3];
            for dy in 0..3 {
                for dx in 0..3 {
                    let c = src.at(x + dx - 1, y + dy - 1);
                    for k in 0..3 {
                        if let (Some(sk), Some(ck)) = (s.get_mut(k), c.get(k)) {
                            *sk += i32::from(*ck);
                        }
                    }
                }
            }
            let c = src.at(x, y);
            let mut o = [0u8; 3];
            for k in 0..3 {
                let v = i32::from(*c.get(k).unwrap_or(&0));
                let blur = *s.get(k).unwrap_or(&0) / 9;
                if let Some(ok) = o.get_mut(k) {
                    *ok = (v + (v - blur) / AMOUNT).clamp(0, 255) as u8;
                }
            }
            p.put(x, y, o);
        }
    }
}

/// Light: colour, contrast and the sharpen.
pub fn light(p: &Rgb) -> Rgb {
    let mut out = Rgb {
        w: p.w,
        h: p.h,
        px: Vec::with_capacity(p.px.len()),
    };
    for c in p.px.as_chunks::<3>().0.iter() {
        out.px.extend_from_slice(&light_colour(*c));
    }
    sharpen(&mut out);
    out
}

/// The variance of the Laplacian of a grey picture (higher is sharper).
pub fn laplacian_variance(g: &[u8], w: usize, h: usize) -> f64 {
    if w < 3 || h < 3 || g.len() < w * h {
        return 0.0;
    }
    let at = |i: usize| f64::from(*g.get(i).unwrap_or(&0));
    let (mut sum, mut sq, mut n) = (0.0, 0.0, 0.0);
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let i = y * w + x;
            let l = 4.0 * at(i) - at(i - 1) - at(i + 1) - at(i - w) - at(i + w);
            sum += l;
            sq += l * l;
            n += 1.0;
        }
    }
    let mean = sum / n;
    sq / n - mean * mean
}

/// How sharp a picture is (on a copy about 480 px wide, as 0.3.3).
pub fn sharpness(p: &Rgb) -> f64 {
    let s = p.shrink(480);
    laplacian_variance(&s.grey(), s.w as usize, s.h as usize)
}

/// The sharpest score's place (the first on a tie), or None.
pub fn best_of(scores: &[f64]) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (i, s) in scores.iter().enumerate() {
        if best.is_none_or(|(_, b)| *s > b) {
            best = Some((i, *s));
        }
    }
    best.map(|(i, _)| i)
}

/// Frames Medium merges.
pub const MERGE_FRAMES: usize = 4;
/// How different a pixel may be from the first frame's and still join in (something that moved is left out).
pub const MERGE_TOLERANCE: i32 = 28;

fn luma(c: [u8; 3]) -> i32 {
    (i32::from(c[0]) * 3 + i32::from(c[1]) * 6 + i32::from(c[2])) / 10
}

/// Medium's burst merge: each pixel averaged over the frames that agree with the first (less noise, no ghosts).
pub fn merge(frames: &[Rgb]) -> Result<Rgb, Problem> {
    let first = frames.first().ok_or(Problem::Mismatch)?;
    if frames
        .iter()
        .any(|f| f.w != first.w || f.h != first.h || f.px.len() != first.px.len())
    {
        return Err(Problem::Mismatch);
    }
    let mut out = first.clone();
    for (i, c) in out.px.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        let r = [
            *c.first().unwrap_or(&0),
            *c.get(1).unwrap_or(&0),
            *c.get(2).unwrap_or(&0),
        ];
        let lr = luma(r);
        let mut s = [u32::from(r[0]), u32::from(r[1]), u32::from(r[2])];
        let mut n = 1u32;
        for f in frames.iter().skip(1) {
            let o = f.px.get(i * 3..i * 3 + 3);
            if let Some([a, b, d]) = o {
                let oc = [*a, *b, *d];
                if (luma(oc) - lr).abs() <= MERGE_TOLERANCE {
                    s[0] += u32::from(oc[0]);
                    s[1] += u32::from(oc[1]);
                    s[2] += u32::from(oc[2]);
                    n += 1;
                }
            }
        }
        for (k, v) in c.iter_mut().enumerate() {
            *v = ((s.get(k).copied().unwrap_or(0) + n / 2) / n) as u8;
        }
    }
    Ok(out)
}

/// A stack being built a frame at a time (Long exposure, Astro), so only the totals are kept.
#[derive(Debug, Clone)]
pub struct Stack {
    kind: StackKind,
    w: u32,
    h: u32,
    sum: Vec<u32>,
    frames: u32,
}

impl Stack {
    /// An empty stack.
    pub fn new(kind: StackKind) -> Stack {
        Stack {
            kind,
            w: 0,
            h: 0,
            sum: Vec::new(),
            frames: 0,
        }
    }

    /// Adds a frame (all must be the same size).
    pub fn add(&mut self, f: &Rgb) -> Result<(), Problem> {
        if self.frames == 0 {
            self.w = f.w;
            self.h = f.h;
            self.sum = f.px.iter().map(|v| u32::from(*v)).collect();
            self.frames = 1;
            return Ok(());
        }
        if f.w != self.w || f.h != self.h || f.px.len() != self.sum.len() {
            return Err(Problem::Mismatch);
        }
        match self.kind {
            StackKind::Average => {
                for (s, v) in self.sum.iter_mut().zip(&f.px) {
                    *s += u32::from(*v);
                }
            }
            StackKind::Lighten => {
                for (s, v) in self
                    .sum
                    .as_chunks_mut::<3>()
                    .0
                    .iter_mut()
                    .zip(f.px.as_chunks::<3>().0.iter())
                {
                    let cur = [
                        s.first().copied().unwrap_or(0),
                        s.get(1).copied().unwrap_or(0),
                        s.get(2).copied().unwrap_or(0),
                    ];
                    let l_cur = cur[0] * 3 + cur[1] * 6 + cur[2];
                    let new = [
                        u32::from(*v.first().unwrap_or(&0)),
                        u32::from(*v.get(1).unwrap_or(&0)),
                        u32::from(*v.get(2).unwrap_or(&0)),
                    ];
                    if new[0] * 3 + new[1] * 6 + new[2] > l_cur {
                        s.copy_from_slice(&new);
                    }
                }
            }
        }
        self.frames += 1;
        Ok(())
    }

    /// Frames so far.
    pub fn frames(&self) -> u32 {
        self.frames
    }

    /// The finished picture, brought up by `gain` (Astro's two stops: 4).
    pub fn finish(&self, gain: f32) -> Result<Rgb, Problem> {
        if self.frames == 0 {
            return Err(Problem::Mismatch);
        }
        let n = match self.kind {
            StackKind::Average => self.frames,
            StackKind::Lighten => 1,
        };
        let px = self
            .sum
            .iter()
            .map(|s| {
                let v = (s + n / 2) / n;
                if (gain - 1.0).abs() < f32::EPSILON {
                    v.min(255) as u8
                } else {
                    clamp8(v as f32 * gain)
                }
            })
            .collect();
        Ok(Rgb {
            w: self.w,
            h: self.h,
            px,
        })
    }
}

/// The small copy frames are first lined up on (its long side).
const ALIGN_SIDE: u32 = 400;
/// How far a frame is looked for on the small copy, in its pixels (a twentieth of its long side).
const ALIGN_REACH: i32 = 20;

/// The difference between two grey pictures the same size, `b` moved by (dx, dy), over the middle of the picture,
/// every `every` pixels: an average, or the most when nothing overlaps.
fn difference(a: &[u8], b: &[u8], w: usize, h: usize, dx: i32, dy: i32, every: usize) -> u64 {
    let (x0, x1, y0, y1) = (w * 15 / 100, w * 85 / 100, h * 15 / 100, h * 85 / 100);
    let (mut sum, mut n) = (0u64, 0u64);
    for y in (y0..y1).step_by(every.max(1)) {
        let yy = y as i64 + i64::from(dy);
        if !(0..h as i64).contains(&yy) {
            continue;
        }
        for x in (x0..x1).step_by(every.max(1)) {
            let xx = x as i64 + i64::from(dx);
            if !(0..w as i64).contains(&xx) {
                continue;
            }
            if let (Some(p), Some(q)) = (a.get(y * w + x), b.get(yy as usize * w + xx as usize)) {
                sum += u64::from(p.abs_diff(*q));
                n += 1;
            }
        }
    }
    if n == 0 {
        u64::MAX
    } else {
        sum * 1000 / n
    }
}

/// Lines frames up with the first one (Astro and Camera's own Night, CAM-02): a hand-held or nudged phone moves a
/// little between frames, and joining them unlined blurs the picture.
#[derive(Debug, Clone)]
pub struct Aligner {
    w: usize,
    h: usize,
    full: Vec<u8>,
    small: Vec<u8>,
    sw: usize,
    sh: usize,
    step: usize,
}

impl Aligner {
    /// From the first frame.
    pub fn new(first: &Rgb) -> Aligner {
        let small = first.shrink(ALIGN_SIDE);
        let long = first.w.max(first.h).max(1);
        let step = if long <= ALIGN_SIDE {
            1
        } else {
            long.div_ceil(ALIGN_SIDE)
        };
        Aligner {
            w: first.w as usize,
            h: first.h as usize,
            full: first.grey(),
            small: small.grey(),
            sw: small.w as usize,
            sh: small.h as usize,
            step: step as usize,
        }
    }

    /// Where `f` sits from the first frame, in pixels: `f`'s (x + dx, y + dy) shows what the first shows at (x, y).
    /// Found on small copies first, then to the pixel. (0, 0) for a frame of another size.
    pub fn shift(&self, f: &Rgb) -> (i32, i32) {
        if f.w as usize != self.w || f.h as usize != self.h {
            return (0, 0);
        }
        let small = f.shrink(ALIGN_SIDE).grey();
        if small.len() != self.small.len() {
            return (0, 0);
        }
        let mut best = (
            0,
            0,
            difference(&self.small, &small, self.sw, self.sh, 0, 0, 2),
        );
        for dy in -ALIGN_REACH..=ALIGN_REACH {
            for dx in -ALIGN_REACH..=ALIGN_REACH {
                let d = difference(&self.small, &small, self.sw, self.sh, dx, dy, 2);
                if d < best.2 {
                    best = (dx, dy, d);
                }
            }
        }
        let st = i32::try_from(self.step).unwrap_or(1);
        let (cx, cy) = (best.0 * st, best.1 * st);
        if st <= 1 {
            return (cx, cy);
        }
        let full = f.grey();
        let reach = st / 2 + 1;
        let mut fine = (
            cx,
            cy,
            difference(&self.full, &full, self.w, self.h, cx, cy, 8),
        );
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let (x, y) = (cx + dx, cy + dy);
                let d = difference(&self.full, &full, self.w, self.h, x, y, 8);
                if d < fine.2 {
                    fine = (x, y, d);
                }
            }
        }
        (fine.0, fine.1)
    }
}

/// The frame moved so it lines up with the first ([`Aligner::shift`]'s (dx, dy)); the edge it can't fill keeps the
/// frame's nearest pixel.
pub fn shifted(f: &Rgb, dx: i32, dy: i32) -> Rgb {
    if dx == 0 && dy == 0 {
        return f.clone();
    }
    let mut out = Rgb::filled(f.w, f.h, [0, 0, 0]);
    let (w, h) = (i64::from(f.w), i64::from(f.h));
    for y in 0..f.h {
        let sy = (i64::from(y) + i64::from(dy)).clamp(0, (h - 1).max(0)) as u32;
        for x in 0..f.w {
            let sx = (i64::from(x) + i64::from(dx)).clamp(0, (w - 1).max(0)) as u32;
            out.put(x, y, f.at(sx, sy));
        }
    }
    out
}

/// Dual exposure: the lighter of each pixel wins. The second picture may be another size (the other camera): it's
/// fitted to the first.
pub fn dual(first: &Rgb, second: &Rgb) -> Rgb {
    let mut out = first.clone();
    for y in 0..first.h {
        for x in 0..first.w {
            let sx = (u64::from(x) * u64::from(second.w) / u64::from(first.w.max(1))) as u32;
            let sy = (u64::from(y) * u64::from(second.h) / u64::from(first.h.max(1))) as u32;
            let a = first.at(x, y);
            let b = second.at(sx, sy);
            out.put(x, y, [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])]);
        }
    }
    out
}

/// The first picture at half strength over the live picture, as a see-through PNG-ready RGBA copy (`side` long).
pub fn ghost(first: &Rgb, side: u32) -> (u32, u32, Vec<u8>) {
    let s = first.shrink(side);
    let mut out = Vec::with_capacity(s.px.len() / 3 * 4);
    for c in s.px.as_chunks::<3>().0.iter() {
        out.extend_from_slice(c);
        out.push(128);
    }
    (s.w, s.h, out)
}

/// Panorama: each picture bent onto a cylinder (its lens's field of view across), lined up with the one before
/// (searching around where the turn says it should be), blended where they overlap and trimmed of black edges.
pub fn panorama(frames: &[Rgb], fov_degrees: f32, step_degrees: f32) -> Result<Rgb, Problem> {
    let first = frames.first().ok_or(Problem::Mismatch)?;
    if frames.len() < 2
        || frames.iter().any(|f| f.w != first.w || f.h != first.h)
        || fov_degrees <= 1.0
    {
        return Err(Problem::Mismatch);
    }
    let (w, h) = (first.w, first.h);
    let focal = (w as f32 / 2.0) / (fov_degrees.to_radians() / 2.0).tan();
    let bent: Vec<Rgb> = frames.iter().map(|f| cylinder(f, focal)).collect();
    // where each picture starts, from the turn and a search around it
    let expected = (w as f32 * step_degrees / fov_degrees).round() as i32;
    let mut xs = vec![0i32];
    let mut ys = vec![0i32];
    for pair in bent.windows(2) {
        if let [a, b] = pair {
            let (dx, dy) = line_up(a, b, expected);
            let (lx, ly) = (*xs.last().unwrap_or(&0), *ys.last().unwrap_or(&0));
            xs.push(lx + dx);
            ys.push(ly + dy);
        }
    }
    let min_y = *ys.iter().min().unwrap_or(&0);
    let max_y = *ys.iter().max().unwrap_or(&0);
    let total_w = (*xs.last().unwrap_or(&0) + w as i32).max(w as i32) as u32;
    let total_h = (h as i32 + max_y - min_y) as u32;
    let mut sum = vec![0f32; (total_w as usize) * (total_h as usize) * 3];
    let mut weight = vec![0f32; (total_w as usize) * (total_h as usize)];
    for (i, f) in bent.iter().enumerate() {
        let ox = *xs.get(i).unwrap_or(&0);
        let oy = *ys.get(i).unwrap_or(&0) - min_y;
        for y in 0..h {
            for x in 0..w {
                let c = f.at(x, y);
                if c == [0, 0, 0] {
                    continue;
                }
                // feathered: strongest in the middle of each picture
                let edge = x.min(w - 1 - x) as f32 + 1.0;
                let tx = ox + x as i32;
                let ty = oy + y as i32;
                if tx < 0 || ty < 0 || tx as u32 >= total_w || ty as u32 >= total_h {
                    continue;
                }
                let j = (ty as usize) * (total_w as usize) + tx as usize;
                if let Some(wt) = weight.get_mut(j) {
                    *wt += edge;
                }
                for k in 0..3 {
                    if let Some(s) = sum.get_mut(j * 3 + k) {
                        *s += f32::from(*c.get(k).unwrap_or(&0)) * edge;
                    }
                }
            }
        }
    }
    let mut out = Rgb::filled(total_w, total_h, [0, 0, 0]);
    let mut col_share = vec![0f32; total_w as usize];
    let mut row_share = vec![0f32; total_h as usize];
    for y in 0..total_h {
        for x in 0..total_w {
            let j = (y as usize) * (total_w as usize) + x as usize;
            let wt = *weight.get(j).unwrap_or(&0.0);
            if wt > 0.0 {
                let c = [0, 1, 2].map(|k| clamp8(sum.get(j * 3 + k).copied().unwrap_or(0.0) / wt));
                out.put(x, y, c);
                if let Some(s) = col_share.get_mut(x as usize) {
                    *s += 1.0 / total_h as f32;
                }
                if let Some(s) = row_share.get_mut(y as usize) {
                    *s += 1.0 / total_w as f32;
                }
            }
        }
    }
    // rows first (the sweep's ends leave short columns), then the columns within the rows kept
    let (y0, y1) = crate::plan::pano::trim(&row_share, 0.9);
    for (x, s) in col_share.iter_mut().enumerate() {
        let kept = (y0..y1)
            .filter(|y| *weight.get(*y * total_w as usize + x).unwrap_or(&0.0) > 0.0)
            .count();
        *s = kept as f32 / (y1 - y0).max(1) as f32;
    }
    let (x0, x1) = crate::plan::pano::trim(&col_share, 0.97);
    if x1 <= x0 || y1 <= y0 {
        return Err(Problem::Mismatch);
    }
    Ok(crop(
        &out,
        x0 as u32,
        y0 as u32,
        (x1 - x0) as u32,
        (y1 - y0) as u32,
    ))
}

/// The part of a camera picture `w` × `h` a photo keeps for the chosen shape (0.3.3 cut the saved photo to the
/// shape, as the screen shows it): `16:9` and `1:1` are cut from the middle, keeping as much as the shape allows;
/// `full`, `4:3` and anything else keep it whole. Works on the picture as the camera stored it (sideways or not):
/// the shape's long side always lies along the picture's long side, however the phone was held. `(x, y, w, h)`, or
/// None to keep it whole.
pub fn shape_crop(w: u32, h: u32, shape: &str) -> Option<(u32, u32, u32, u32)> {
    let (long_part, short_part): (u64, u64) = match shape {
        "16:9" => (16, 9),
        "1:1" => (1, 1),
        _ => return None,
    };
    if w == 0 || h == 0 {
        return None;
    }
    let wide = w >= h;
    let (long, short) = if wide {
        (u64::from(w), u64::from(h))
    } else {
        (u64::from(h), u64::from(w))
    };
    // keep the short side whole and cut the long side, or keep the long side and cut the short one
    let (keep_long, keep_short) = if long * short_part >= short * long_part {
        ((short * long_part + short_part / 2) / short_part, short)
    } else {
        (long, (long * short_part + long_part / 2) / long_part)
    };
    let keep_long = keep_long.min(long);
    let keep_short = keep_short.min(short);
    if keep_long == long && keep_short == short {
        return None;
    }
    let (cw, ch) = if wide {
        (keep_long, keep_short)
    } else {
        (keep_short, keep_long)
    };
    let cw = u32::try_from(cw).ok()?;
    let ch = u32::try_from(ch).ok()?;
    Some(((w - cw) / 2, (h - ch) / 2, cw, ch))
}

/// A piece of a picture.
pub fn crop(p: &Rgb, x0: u32, y0: u32, w: u32, h: u32) -> Rgb {
    let mut out = Rgb::filled(w, h, [0, 0, 0]);
    for y in 0..h {
        for x in 0..w {
            out.put(x, y, p.at(x0 + x, y0 + y));
        }
    }
    out
}

/// A picture bent onto a cylinder (what's outside is black).
fn cylinder(p: &Rgb, focal: f32) -> Rgb {
    let (w, h) = (p.w as f32, p.h as f32);
    let (cx, cy) = (w / 2.0, h / 2.0);
    let mut out = Rgb::filled(p.w, p.h, [0, 0, 0]);
    for y in 0..p.h {
        for x in 0..p.w {
            let theta = (x as f32 - cx) / focal;
            let sx = focal * theta.tan() + cx;
            let sy = (y as f32 - cy) / theta.cos() + cy;
            if sx >= 0.0 && sy >= 0.0 && sx < w && sy < h {
                let c = p.at(sx as u32, sy as u32);
                // never pure black, so "nothing here" stays apart from a black sky
                out.put(x, y, [c[0].max(1), c[1], c[2]]);
            }
        }
    }
    out
}

/// How far `b` sits to the right of `a` (and down): the best match on small grey copies around `expected`.
fn line_up(a: &Rgb, b: &Rgb, expected: i32) -> (i32, i32) {
    const SIDE: u32 = 240;
    let sa = a.shrink(SIDE);
    let sb = b.shrink(SIDE);
    let scale = a.w as f32 / sa.w.max(1) as f32;
    let (ga, gb) = (sa.grey(), sb.grey());
    let (w, h) = (sa.w as i32, sa.h as i32);
    let exp = (expected as f32 / scale).round() as i32;
    let mut best = (exp, 0, f64::MAX);
    let range = (w / 6).max(4);
    for dx in (exp - range).max(1)..=(exp + range).min(w - 4) {
        for dy in -(h / 12)..=(h / 12) {
            let mut diff = 0f64;
            let mut n = 0f64;
            for y in (0..h).step_by(2) {
                let by = y - dy;
                if by < 0 || by >= h {
                    continue;
                }
                for x in (dx..w).step_by(2) {
                    let bx = x - dx;
                    let va = f64::from(*ga.get((y * w + x) as usize).unwrap_or(&0));
                    let vb = f64::from(*gb.get((by * w + bx) as usize).unwrap_or(&0));
                    if va > 0.0 && vb > 0.0 {
                        diff += (va - vb).abs();
                        n += 1.0;
                    }
                }
            }
            if n > 20.0 && diff / n < best.2 {
                best = (dx, dy, diff / n);
            }
        }
    }
    (
        (best.0 as f32 * scale).round() as i32,
        (best.1 as f32 * scale).round() as i32,
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    fn textured(w: u32, h: u32) -> Rgb {
        let mut p = Rgb::filled(w, h, [0, 0, 0]);
        for y in 0..h {
            for x in 0..w {
                let v =
                    (x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503)).wrapping_mul(97) >> 24;
                p.put(x, y, [v as u8, (v / 2) as u8, 255 - v as u8]);
            }
        }
        p
    }

    #[test]
    fn frames_line_up_with_the_first() {
        let first = textured(160, 120);
        let moved = shifted(&first, -5, 3);
        let a = Aligner::new(&first);
        assert_eq!(a.shift(&first), (0, 0));
        assert_eq!(a.shift(&moved), (5, -3));
        let back = shifted(&moved, 5, -3);
        assert_eq!(back.at(80, 60), first.at(80, 60));
        assert_eq!(a.shift(&Rgb::filled(10, 10, [0, 0, 0])), (0, 0));
        // a big frame: found on the small copy, then to the pixel
        let big = textured(1200, 900);
        let big_moved = shifted(&big, 17, -9);
        assert_eq!(Aligner::new(&big).shift(&big_moved), (-17, 9));
    }

    #[test]
    fn a_photo_is_cut_to_its_shape_from_the_middle() {
        // the camera's 4:3, stored sideways (landscape) as CameraX does on a phone held upright
        assert_eq!(shape_crop(4000, 3000, "16:9"), Some((0, 375, 4000, 2250)));
        assert_eq!(shape_crop(4000, 3000, "1:1"), Some((500, 0, 3000, 3000)));
        // stored upright
        assert_eq!(shape_crop(3000, 4000, "16:9"), Some((375, 0, 2250, 4000)));
        assert_eq!(shape_crop(3000, 4000, "1:1"), Some((0, 500, 3000, 3000)));
        // the Pixel 9a's default 12 MP photo
        assert_eq!(shape_crop(4080, 3072, "16:9"), Some((0, 388, 4080, 2295)));
        assert_eq!(shape_crop(4080, 3072, "1:1"), Some((504, 0, 3072, 3072)));
        // Full and 4:3 keep the photo whole
        assert_eq!(shape_crop(4000, 3000, "full"), None);
        assert_eq!(shape_crop(4000, 3000, "4:3"), None);
        // already the shape: nothing to cut
        assert_eq!(shape_crop(1920, 1080, "16:9"), None);
        assert_eq!(shape_crop(500, 500, "1:1"), None);
        // wider than 16:9: the long side is cut instead
        assert_eq!(shape_crop(2400, 1000, "16:9"), Some((311, 0, 1778, 1000)));
        assert_eq!(shape_crop(0, 0, "1:1"), None);
        // what's cut is a real piece of the picture
        let p = noise(40, 30, 7);
        let (x, y, w, h) = shape_crop(p.w, p.h, "1:1").unwrap();
        let c = crop(&p, x, y, w, h);
        assert_eq!((c.w, c.h), (30, 30));
        assert_eq!(c.at(0, 0), p.at(5, 0));
    }

    fn noise(w: u32, h: u32, seed: u32) -> Rgb {
        let mut s = seed;
        let mut p = Rgb::filled(w, h, [0, 0, 0]);
        for y in 0..h {
            for x in 0..w {
                s = s.wrapping_mul(1_103_515_245).wrapping_add(12345);
                let v = ((s >> 16) & 0xFF) as u8;
                p.put(x, y, [v, v / 2 + 20, 255 - v]);
            }
        }
        p
    }

    #[test]
    fn light_adds_a_little_contrast_and_colour() {
        // grey stays grey; the middle stays put; darks go darker and lights lighter
        let g = light_colour([128, 128, 128]);
        assert!(g[0] == g[1] && g[1] == g[2]);
        assert!((i32::from(g[0]) - 128).abs() <= 1);
        assert!(light_colour([40, 40, 40])[0] < 40);
        assert!(light_colour([220, 220, 220])[0] > 220);
        // a colour gets a little stronger
        let c = light_colour([180, 120, 100]);
        assert!(c[0] > 180 && c[2] < 100);
        let p = light(&noise(32, 24, 1));
        assert_eq!((p.w, p.h, p.px.len()), (32, 24, 32 * 24 * 3));
    }

    #[test]
    fn sharp_beats_blurred() {
        let sharp = noise(64, 64, 7);
        let blurred = sharp.shrink(16).shrink(64);
        let soft = {
            // a box-blurred copy
            let mut b = sharp.clone();
            for _ in 0..3 {
                let s = b.clone();
                for y in 1..63 {
                    for x in 1..63 {
                        let mut t = [0u32; 3];
                        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (2, 1), (1, 2)] {
                            let c = s.at(x + dx - 1, y + dy - 1);
                            for k in 0..3 {
                                t[k] += u32::from(c[k]);
                            }
                        }
                        b.put(x, y, [(t[0] / 5) as u8, (t[1] / 5) as u8, (t[2] / 5) as u8]);
                    }
                }
            }
            b
        };
        assert!(sharpness(&sharp) > sharpness(&soft));
        assert!(blurred.w > 0);
        assert_eq!(best_of(&[1.0, 5.0, 5.0, 2.0]), Some(1));
        assert_eq!(best_of(&[]), None);
        assert_eq!(laplacian_variance(&[1, 2], 1, 2), 0.0);
    }

    #[test]
    fn merge_averages_and_leaves_out_what_moved() {
        let a = Rgb::filled(2, 1, [100, 100, 100]);
        let mut b = Rgb::filled(2, 1, [110, 110, 110]);
        b.put(1, 0, [250, 250, 250]);
        let m = merge(&[a.clone(), b]).unwrap();
        assert_eq!(m.at(0, 0), [105, 105, 105]);
        assert_eq!(m.at(1, 0), [100, 100, 100]);
        assert_eq!(
            merge(&[a, Rgb::filled(3, 1, [0, 0, 0])]),
            Err(Problem::Mismatch)
        );
        assert_eq!(merge(&[]), Err(Problem::Mismatch));
    }

    #[test]
    fn stacking() {
        let mut s = Stack::new(StackKind::Average);
        s.add(&Rgb::filled(2, 2, [10, 20, 30])).unwrap();
        s.add(&Rgb::filled(2, 2, [30, 40, 50])).unwrap();
        assert_eq!(s.finish(1.0).unwrap().at(1, 1), [20, 30, 40]);
        assert_eq!(s.finish(4.0).unwrap().at(0, 0), [80, 120, 160]);
        assert!(s.add(&Rgb::filled(3, 2, [0, 0, 0])).is_err());
        let mut l = Stack::new(StackKind::Lighten);
        l.add(&Rgb::filled(1, 1, [10, 10, 10])).unwrap();
        l.add(&Rgb::filled(1, 1, [200, 0, 0])).unwrap();
        l.add(&Rgb::filled(1, 1, [5, 5, 5])).unwrap();
        assert_eq!(l.finish(1.0).unwrap().at(0, 0), [200, 0, 0]);
        assert_eq!(l.frames(), 3);
        assert!(Stack::new(StackKind::Average).finish(1.0).is_err());
    }

    #[test]
    fn dual_exposure_keeps_the_lighter() {
        let a = Rgb::filled(4, 4, [10, 200, 30]);
        let b = Rgb::filled(2, 2, [100, 50, 30]);
        assert_eq!(dual(&a, &b).at(3, 3), [100, 200, 30]);
        let (w, h, g) = ghost(&a, 2);
        assert_eq!((w, h, g[3]), (2, 2, 128));
    }

    #[test]
    fn jpeg_round_trip_and_limits() {
        let p = noise(40, 30, 3);
        let j = encode_jpeg(&p, 92).unwrap();
        let back = decode(&j, 10_000).unwrap();
        assert_eq!((back.w, back.h), (40, 30));
        assert_eq!(decode(&j, 100), Err(Problem::TooBig));
        assert_eq!(decode(b"nothing", 100), Err(Problem::Unreadable));
    }

    #[test]
    fn panorama_joins_two_halves() {
        // one wide scene, seen as two overlapping pictures
        let scene = noise(300, 80, 11);
        let a = crop(&scene, 0, 0, 160, 80);
        let b = crop(&scene, 100, 0, 160, 80);
        let p = panorama(&[a.clone(), b], 40.0, 25.0).unwrap();
        assert!(p.w > 180 && p.w <= 270, "width {}", p.w);
        assert!(p.h > 40);
        assert!(panorama(&[a], 40.0, 15.0).is_err());
    }
}
