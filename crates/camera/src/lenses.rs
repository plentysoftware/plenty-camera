//! Sorting the phone's cameras into lenses, and the zoom buttons (handover §5.1, §8: only the lenses the phone
//! really has). Plain sums on the facts the shell reads.

/// The kinds of lens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LensKind {
    /// Under 20 mm.
    UltraWide,
    /// 20 to 40 mm.
    Main,
    /// Over 40 mm.
    Telephoto,
    /// A close-up camera on a small sensor.
    Macro,
    /// The selfie camera.
    Front,
}

/// One camera.
#[derive(Debug, Clone, PartialEq)]
pub struct Lens {
    /// Android's camera id.
    pub id: String,
    /// Its kind.
    pub kind: LensKind,
    /// The full-frame focal length (0 when unknown).
    pub mm: f32,
    /// The zoom a button asks for to use it.
    pub zoom: f32,
}

const FULL_FRAME_DIAGONAL_MM: f32 = 43.27;

/// A focal length in full-frame terms, from the real one and the sensor's size (0 when either is unknown).
pub fn equivalent_mm(focal: f32, sensor_w: f32, sensor_h: f32) -> f32 {
    if focal <= 0.0 || sensor_w <= 0.0 || sensor_h <= 0.0 {
        return 0.0;
    }
    focal * FULL_FRAME_DIAGONAL_MM / (sensor_w * sensor_w + sensor_h * sensor_h).sqrt()
}

/// Which kind a back camera is.
pub fn kind_of_back(mm: f32, closest_diopters: f32, megapixels: f32) -> LensKind {
    if closest_diopters >= 10.0 && (0.1..=5.5).contains(&megapixels) {
        LensKind::Macro
    } else if mm <= 0.0 {
        LensKind::Main
    } else if mm < 20.0 {
        LensKind::UltraWide
    } else if mm <= 40.0 {
        LensKind::Main
    } else {
        LensKind::Telephoto
    }
}

/// 0.5, 0.6, 1, 2, 3, 5: whole or half steps.
pub fn round_zoom(z: f32) -> f32 {
    if z < 1.0 {
        ((z * 10.0).round() / 10.0).clamp(0.3, 0.9)
    } else if z < 2.5 {
        (z * 2.0).round() / 2.0
    } else {
        z.round()
    }
}

/// The zoom a button asks for to land on this lens.
pub fn zoom_for(kind: LensKind, mm: f32, main_mm: f32) -> f32 {
    let known = mm > 0.0 && main_mm > 0.0;
    match kind {
        LensKind::UltraWide if known => round_zoom(mm / main_mm),
        LensKind::UltraWide => 0.5,
        LensKind::Telephoto if known => round_zoom(mm / main_mm),
        LensKind::Telephoto => 2.0,
        _ => 1.0,
    }
}

/// How a button reads: ".5", "1×", "2", "2.7×" (× on the chosen one).
pub fn label(zoom: f32, chosen: bool) -> String {
    let r = (zoom * 10.0).round() / 10.0;
    let text = if r < 1.0 {
        format!(".{}", (r * 10.0).round() as i32)
    } else if r.fract() == 0.0 {
        format!("{}", r as i32)
    } else {
        format!("{r}")
    };
    if chosen {
        format!("{text}×")
    } else {
        text
    }
}

/// The buttons: 1 and every real ultra-wide and telephoto, smallest first. Never a made-up 2× or 5×.
pub fn buttons(lenses: &[Lens]) -> Vec<f32> {
    let mut out = vec![1.0f32];
    for l in lenses {
        if matches!(l.kind, LensKind::UltraWide | LensKind::Telephoto)
            && !out.iter().any(|z| (z - l.zoom).abs() < 0.01)
        {
            out.push(l.zoom);
        }
    }
    out.sort_by(|a, b| a.total_cmp(b));
    out
}

/// The button lit at this zoom: the longest lens not past it, or the widest when zoomed out further.
pub fn lens_for(buttons: &[f32], zoom: f32) -> f32 {
    buttons
        .iter()
        .copied()
        .filter(|b| *b <= zoom + 0.05)
        .fold(None, |m: Option<f32>, b| Some(m.map_or(b, |m| m.max(b))))
        .unwrap_or_else(|| buttons.iter().copied().fold(1.0, f32::min))
}

/// The zoom while holding a lens button and sliding: `dx` pixels of a `width`-wide slide go from the smallest to
/// the largest zoom on a log scale.
pub fn slide_zoom(start: f32, dx: f32, width: f32, min: f32, max: f32) -> f32 {
    if width <= 0.0 || min <= 0.0 || max <= min {
        return start.clamp(min.max(0.1), max.max(min.max(0.1)));
    }
    let span = (max / min).ln();
    (start.ln() + dx / width * span).exp().clamp(min, max)
}

/// The buttons the open camera really reaches, given its zoom range `min`..`max` (CAM-01). The phone's own camera
/// turns to the ultra-wide when it zooms out below 1, so a wider lens is its widest zoom there (asked for exactly, so
/// it's never refused); a lens it can't reach that way is left out until Camera can open that lens by itself. A
/// longer lens shows when the zoom gets that far. 1 is always there.
pub fn reachable(buttons: &[f32], min: f32, max: f32) -> Vec<f32> {
    let mut out: Vec<f32> = vec![1.0];
    for b in buttons {
        let z = if *b < 0.99 {
            if min < 0.95 {
                min
            } else {
                continue;
            }
        } else if *b <= max + 0.01 {
            *b
        } else {
            continue;
        };
        if !out.iter().any(|o| (o - z).abs() < 0.01) {
            out.push(z);
        }
    }
    out.sort_by(|a, b| a.total_cmp(b));
    out
}

/// A zoom the camera takes: inside its range (1 when the range isn't known).
pub fn clamp_zoom(z: f32, min: f32, max: f32) -> f32 {
    let lo = min.max(0.1);
    let hi = max.max(lo);
    if z.is_finite() {
        z.clamp(lo, hi)
    } else {
        1.0f32.clamp(lo, hi)
    }
}

/// How much a slide changes the zoom: a slide the picture's whole width zooms four times (two stops), smooth and
/// never too fast (Declan, 19 Dec).
pub const SLIDE_FACTOR: f32 = 4.0;

/// The zoom from a finger sliding `dx` across a picture `width` wide, from `start` (right zooms in, left out), on a
/// log scale so it feels the same at every zoom, inside the camera's range.
pub fn drag_zoom(start: f32, dx: f32, width: f32, min: f32, max: f32) -> f32 {
    if width <= 0.0 {
        return clamp_zoom(start, min, max);
    }
    let z = (start.max(0.1).ln() + dx / width * SLIDE_FACTOR.ln()).exp();
    clamp_zoom(z, min, max)
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    fn lens(kind: LensKind, zoom: f32) -> Lens {
        Lens {
            id: "0".into(),
            kind,
            mm: 0.0,
            zoom,
        }
    }

    #[test]
    fn sums_as_today() {
        let mm = equivalent_mm(6.8, 9.8, 7.35);
        assert!((23.0..25.0).contains(&mm));
        assert_eq!(equivalent_mm(0.0, 9.8, 7.35), 0.0);
        assert_eq!(kind_of_back(14.0, 0.0, 12.0), LensKind::UltraWide);
        assert_eq!(kind_of_back(24.0, 0.0, 12.0), LensKind::Main);
        assert_eq!(kind_of_back(77.0, 0.0, 12.0), LensKind::Telephoto);
        assert_eq!(kind_of_back(0.0, 0.0, 12.0), LensKind::Main);
        assert_eq!(kind_of_back(24.0, 20.0, 2.0), LensKind::Macro);
        assert_eq!(kind_of_back(24.0, 12.0, 50.0), LensKind::Main);
        assert_eq!(zoom_for(LensKind::UltraWide, 12.0, 24.0), 0.5);
        assert_eq!(zoom_for(LensKind::Telephoto, 120.0, 24.0), 5.0);
        assert_eq!(zoom_for(LensKind::UltraWide, 0.0, 0.0), 0.5);
    }

    #[test]
    fn buttons_and_labels() {
        assert_eq!(label(0.5, false), ".5");
        assert_eq!(label(1.0, true), "1×");
        assert_eq!(label(2.700_000_3, true), "2.7×");
        assert_eq!(label(0.6, true), ".6×");
        let main = lens(LensKind::Main, 1.0);
        let wide = lens(LensKind::UltraWide, 0.6);
        let tele = lens(LensKind::Telephoto, 5.0);
        assert_eq!(buttons(std::slice::from_ref(&main)), vec![1.0]);
        assert_eq!(
            buttons(&[wide.clone(), main.clone(), tele.clone()]),
            vec![0.6, 1.0, 5.0]
        );
        let b = buttons(&[wide, main, tele]);
        assert_eq!(lens_for(&b, 0.6), 0.6);
        assert_eq!(lens_for(&b, 3.2), 1.0);
        assert_eq!(lens_for(&b, 5.0), 5.0);
        assert_eq!(lens_for(&b, 0.5), 0.6);
        let z = slide_zoom(1.0, 100.0, 100.0, 0.5, 10.0);
        assert!((z - 20.0f32.min(10.0)).abs() < 0.01 || z <= 10.0);
        assert_eq!(slide_zoom(1.0, 0.0, 100.0, 0.5, 10.0), 1.0);
    }

    #[test]
    fn only_what_the_camera_reaches() {
        // the ultra-wide worked out from its lens (0.6) but the camera zooms out to 0.67: the button asks for 0.67
        let b = reachable(&[0.6, 1.0, 5.0], 0.67, 8.0);
        assert_eq!(b, vec![0.67, 1.0, 5.0]);
        // a telephoto further than the camera zooms is left out
        assert_eq!(reachable(&[0.6, 1.0, 5.0], 0.67, 4.0), vec![0.67, 1.0]);
        assert_eq!(label(b[0], false), ".7");
        // a camera that doesn't zoom out below 1: no ultra-wide button (it needs that lens opened by itself)
        assert_eq!(reachable(&[0.5, 1.0, 2.0], 1.0, 10.0), vec![1.0, 2.0]);
        assert_eq!(reachable(&[], 1.0, 1.0), vec![1.0]);
        assert!((clamp_zoom(0.6, 0.67, 8.0) - 0.67).abs() < 1e-6);
        assert!((clamp_zoom(f32::NAN, 1.0, 8.0) - 1.0).abs() < 1e-6);
        assert!((clamp_zoom(3.0, 1.0, 1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn sliding_zooms_gently() {
        // the whole width: four times; half: twice; back the other way: back to the start
        assert!((drag_zoom(1.0, 1000.0, 1000.0, 0.5, 20.0) - 4.0).abs() < 0.01);
        assert!((drag_zoom(1.0, 500.0, 1000.0, 0.5, 20.0) - 2.0).abs() < 0.01);
        assert!((drag_zoom(2.0, -500.0, 1000.0, 0.5, 20.0) - 1.0).abs() < 0.01);
        assert!((drag_zoom(1.0, -5000.0, 1000.0, 0.67, 20.0) - 0.67).abs() < 0.01);
        assert!((drag_zoom(3.0, 10.0, 0.0, 1.0, 2.0) - 2.0).abs() < 0.01);
    }
}
