//! The picture work after the shutter, on its own thread so the camera is always ready (handover §8): each job is
//! tidied as its level asks and saved into the camera folder; if anything fails, the picture is saved exactly as the
//! camera made it. What's done comes back through [`Done`], which the screen's timer reads.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};

use camera::exif;
use camera::names;
use camera::pictures::{self, Rgb, Stack, LIGHT_MAX_PIXELS};
use camera::plan::StackKind;
use camera::settings::Processing;

use crate::phone::Phone;

/// A piece of work.
#[derive(Debug, Clone)]
pub enum Job {
    /// One photo.
    Photo {
        /// The camera's file.
        path: PathBuf,
        /// Its name.
        name: String,
        /// The level.
        level: Processing,
        /// JPEG quality.
        quality: u8,
        /// Keep the original too.
        keep_original: bool,
        /// The shape on screen (`16:9` and `1:1` cut the photo to it, as 0.3.3 did).
        shape: String,
        /// Save as made (Ultra HDR).
        as_is: bool,
    },
    /// A burst: the sharpest is the cover; Medium merges the sharpest frames into it.
    Burst {
        /// The camera's files.
        paths: Vec<PathBuf>,
        /// `20261214_103000`.
        stamp: String,
        /// The level.
        level: Processing,
        /// JPEG quality.
        quality: u8,
    },
    /// Long exposure, Astro or Camera's own Night.
    Stack {
        /// The frames.
        paths: Vec<PathBuf>,
        /// How they join.
        kind: StackKind,
        /// Brought up (Astro and Night: what the frames lacked).
        gain: f32,
        /// Lined up with the first frame before joining (Astro and Night).
        align: bool,
        /// Its name.
        name: String,
        /// JPEG quality.
        quality: u8,
    },
    /// Dual exposure.
    Dual {
        /// The first picture.
        first: PathBuf,
        /// The second.
        second: PathBuf,
        /// Its name.
        name: String,
        /// JPEG quality.
        quality: u8,
        /// Keep both pictures too.
        keep: bool,
    },
    /// A file saved exactly as the camera made it, then taken out of the cache (RAW's DNG beside a photo).
    File {
        /// The camera's file.
        path: PathBuf,
        /// Its name.
        name: String,
        /// Its type.
        mime: String,
    },
    /// A panorama.
    Pano {
        /// The pictures, left to right.
        paths: Vec<PathBuf>,
        /// The lens's field of view across.
        fov: f32,
        /// Degrees turned between pictures.
        step: f32,
        /// Its name.
        name: String,
        /// JPEG quality.
        quality: u8,
    },
}

/// What came of a job.
#[derive(Debug, Clone, PartialEq)]
pub enum Done {
    /// Saved: its address, name, type, size.
    Saved(String, String, String, (u32, u32)),
    /// A picture couldn't be saved.
    Failed,
    /// Pictures still being finished.
    Pending(usize),
    /// The thumbnail for the newest picture (RGBA, width, height), made off the screen's thread; None for one that
    /// has none (a video).
    Thumb(Option<(u32, u32, Vec<u8>)>),
}

/// A small upright copy of a picture for the thumbnail, cut to the shape like the photo: (width, height, RGBA).
pub fn thumb_of(bytes: &[u8], shape: &str) -> Option<(u32, u32, Vec<u8>)> {
    let read = plenty_ui::picture::Read {
        max_side: 160,
        upright: true,
    };
    let pic = plenty_ui::picture::decode(bytes, &read).ok()?;
    let rgba = pic.to_rgba();
    let (w, h) = (pic.width, pic.height);
    let Some((x0, y0, cw, ch)) = pictures::shape_crop(w, h, shape) else {
        return Some((w, h, rgba));
    };
    let mut out = Vec::with_capacity((cw * ch * 4) as usize);
    for y in y0..y0 + ch {
        let from = ((y * w + x0) * 4) as usize;
        out.extend_from_slice(rgba.get(from..from + (cw * 4) as usize)?);
    }
    Some((cw, ch, out))
}

/// The thumbnail of something already saved (read back from where it went).
fn thumb_of_saved(phone: &dyn Phone, uri: &str) -> Option<(u32, u32, Vec<u8>)> {
    let tmp = phone.cache()?.join(format!("thumb-{}", phone.now_ms()));
    let tmp_s = tmp.to_string_lossy().to_string();
    phone.copy_out(uri, &tmp_s)?;
    let bytes = std::fs::read(&tmp).ok();
    let _ = std::fs::remove_file(&tmp);
    thumb_of(&bytes?, "full")
}

/// The worker: one thread, one job at a time.
#[derive(Clone)]
pub struct Worker {
    send: Sender<Job>,
    /// What's done, for the screen to read.
    pub done: Arc<Mutex<Vec<Done>>>,
    waiting: Arc<Mutex<usize>>,
}

impl Worker {
    /// Starts the worker. `tree` gives the chosen folder at the time of saving.
    pub fn start(phone: Arc<dyn Phone>, tree: Arc<Mutex<String>>) -> Worker {
        let (send, recv) = channel::<Job>();
        let done = Arc::new(Mutex::new(Vec::new()));
        let waiting = Arc::new(Mutex::new(0usize));
        let (d, wt) = (done.clone(), waiting.clone());
        std::thread::spawn(move || {
            while let Ok(job) = recv.recv() {
                let folder = tree.lock().map(|t| t.clone()).unwrap_or_default();
                // a photo's thumbnail shows as soon as it's read, made beside the photo's own work (measured: it
                // waited for the save, then took the screen's thread 0.4 s to read the saved photo back)
                let early = if let Job::Photo { path, shape, .. } = &job {
                    let (path, shape, d2) = (path.clone(), shape.clone(), d.clone());
                    Some(std::thread::spawn(move || {
                        let t = std::fs::read(&path).ok().and_then(|b| thumb_of(&b, &shape));
                        if let Ok(mut q) = d2.lock() {
                            q.push(Done::Thumb(t));
                        }
                    }))
                } else {
                    None
                };
                let mut out = run(phone.as_ref(), &job, &folder);
                match early {
                    Some(h) => {
                        let _ = h.join();
                    }
                    None => {
                        let last = out.iter().rev().find_map(|o| match o {
                            Done::Saved(uri, ..) => Some(uri.clone()),
                            _ => None,
                        });
                        if let Some(uri) = last {
                            out.push(Done::Thumb(thumb_of_saved(phone.as_ref(), &uri)));
                        }
                    }
                }
                if let Ok(mut q) = d.lock() {
                    q.extend(out);
                    let left = wt.lock().map(|mut n| {
                        *n = n.saturating_sub(1);
                        *n
                    });
                    q.push(Done::Pending(left.unwrap_or(0)));
                }
            }
        });
        Worker {
            send,
            done,
            waiting,
        }
    }

    /// Queues a job; gives how many are waiting now.
    pub fn queue(&self, job: Job) -> usize {
        let n = self
            .waiting
            .lock()
            .map(|mut n| {
                *n += 1;
                *n
            })
            .unwrap_or(1);
        let _ = self.send.send(job);
        n
    }

    /// Takes what's done.
    pub fn take(&self) -> Vec<Done> {
        self.done
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default()
    }
}

fn size_of(bytes: &[u8]) -> (u32, u32) {
    plenty_ui::picture::size_of(bytes).unwrap_or((0, 0))
}

fn save_bytes(phone: &dyn Phone, bytes: &[u8], name: &str, tree: &str) -> Option<Done> {
    let dir = phone.cache()?;
    let tmp = dir.join(format!("save-{}", phone.now_ms()));
    std::fs::write(&tmp, bytes).ok()?;
    let done = save_file(phone, &tmp, name, tree);
    let _ = std::fs::remove_file(&tmp);
    done
}

/// HEIC chosen: the finished JPEG is made into a HEIC by the shell (as 0.3.3 did). The JPEG's name back if it
/// couldn't be, so the picture is never lost and never mislabelled.
fn as_heic(phone: &dyn Phone, path: &Path, name: &str) -> Option<(PathBuf, String)> {
    let heic = name.to_ascii_lowercase().ends_with(".heic");
    if !heic {
        return None;
    }
    let out = path.with_extension("heic");
    if phone.heic(&path.to_string_lossy(), &out.to_string_lossy(), 90) {
        Some((out, name.to_string()))
    } else {
        let _ = std::fs::remove_file(&out);
        let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
        Some((path.to_path_buf(), format!("{stem}.jpg")))
    }
}

fn save_file(phone: &dyn Phone, path: &Path, name: &str, tree: &str) -> Option<Done> {
    let bytes = std::fs::read(path).ok()?;
    let size = size_of(&bytes);
    let (path, name, made) = match as_heic(phone, path, name) {
        Some((p, n)) => {
            let made = p != path;
            (p, n, made)
        }
        None => (path.to_path_buf(), name.to_string(), false),
    };
    let mime = names::mime_for(name.rsplit('.').next().unwrap_or("jpg"));
    let saved = phone
        .save(&path.to_string_lossy(), &name, mime, tree)
        .map(|u| Done::Saved(u, name.clone(), mime.to_string(), size));
    if made {
        let _ = std::fs::remove_file(&path);
    }
    saved
}

/// The photo cut to the shape on screen (`16:9`, `1:1`), Light on it too unless processing is None, with the
/// camera's details and its new size; None when the shape keeps it whole or it can't be read (then it's saved as
/// the camera made it, so a picture is never lost).
pub fn shaped(bytes: &[u8], shape: &str, level: Processing, quality: u8) -> Option<Vec<u8>> {
    // only 16:9 and 1:1 cut anything: don't read the picture for the others
    pictures::shape_crop(4, 3, shape)?;
    let p = pictures::decode(bytes, LIGHT_MAX_PIXELS).ok()?;
    let (x, y, w, h) = pictures::shape_crop(p.w, p.h, shape)?;
    let cut = pictures::crop(&p, x, y, w, h);
    let cut = if level == Processing::None {
        cut
    } else {
        pictures::light(&cut)
    };
    let out = pictures::encode_jpeg(&cut, quality).ok()?;
    Some(exif::with_size(&exif::copy_details(bytes, &out), w, h))
}

/// Light on a JPEG: the tidied JPEG with the camera's details, or None to keep it as it is.
pub fn tidy(bytes: &[u8], quality: u8) -> Option<Vec<u8>> {
    let p = pictures::decode(bytes, LIGHT_MAX_PIXELS).ok()?;
    let out = pictures::encode_jpeg(&pictures::light(&p), quality).ok()?;
    Some(exif::copy_details(bytes, &out))
}

#[allow(clippy::too_many_arguments)]
fn photo(
    phone: &dyn Phone,
    path: &Path,
    name: &str,
    level: Processing,
    quality: u8,
    keep: bool,
    as_is: bool,
    shape: &str,
    tree: &str,
) -> Vec<Done> {
    let Ok(bytes) = std::fs::read(path) else {
        return vec![Done::Failed];
    };
    // Ultra HDR is kept as the camera made it (cutting it would lose its brightness layer)
    let cut = if as_is {
        None
    } else {
        shaped(&bytes, shape, level, quality)
    };
    let tidied = if cut.is_some() {
        cut
    } else if as_is || level == Processing::None {
        None
    } else {
        tidy(&bytes, quality)
    };
    let mut out = Vec::new();
    match tidied {
        Some(t) => {
            if keep {
                out.extend(save_bytes(phone, &bytes, &names::original_name(name), tree));
            }
            // a picture is never lost: if the tidied one can't be saved, the camera's is
            match save_bytes(phone, &t, name, tree) {
                Some(d) => out.push(d),
                None => out.push(save_file(phone, path, name, tree).unwrap_or(Done::Failed)),
            }
        }
        None => out.push(save_file(phone, path, name, tree).unwrap_or(Done::Failed)),
    }
    out
}

fn decode_all(paths: &[PathBuf]) -> Vec<Rgb> {
    paths
        .iter()
        .filter_map(|p| std::fs::read(p).ok())
        .filter_map(|b| pictures::decode(&b, LIGHT_MAX_PIXELS).ok())
        .collect()
}

/// Does one job.
pub fn run(phone: &dyn Phone, job: &Job, tree: &str) -> Vec<Done> {
    let out = match job {
        Job::File { path, name, mime } => {
            let saved = phone.save(&path.to_string_lossy(), name, mime, tree);
            let _ = std::fs::remove_file(path);
            vec![saved.map_or(Done::Failed, |u| {
                Done::Saved(u, name.clone(), mime.clone(), (0, 0))
            })]
        }
        Job::Photo {
            path,
            name,
            level,
            quality,
            keep_original,
            as_is,
            shape,
        } => photo(
            phone,
            path,
            name,
            *level,
            *quality,
            *keep_original,
            *as_is,
            shape,
            tree,
        ),
        Job::Burst {
            paths,
            stamp,
            level,
            quality,
        } => {
            let scores: Vec<f64> = paths
                .iter()
                .map(|p| {
                    std::fs::read(p)
                        .ok()
                        .and_then(|b| pictures::decode(&b, LIGHT_MAX_PIXELS).ok())
                        .map_or(0.0, |r| pictures::sharpness(&r))
                })
                .collect();
            let best = pictures::best_of(&scores);
            let mut out = Vec::new();
            for (i, p) in paths.iter().enumerate() {
                let cover = Some(i) == best;
                let name = names::burst_name(stamp, i, cover);
                // Medium: the cover is the sharpest frames merged (less noise), then Light
                if cover && *level >= Processing::Medium {
                    let mut order: Vec<usize> = (0..paths.len()).collect();
                    order.sort_by(|a, b| {
                        scores
                            .get(*b)
                            .unwrap_or(&0.0)
                            .total_cmp(scores.get(*a).unwrap_or(&0.0))
                    });
                    let chosen: Vec<PathBuf> = order
                        .iter()
                        .take(pictures::MERGE_FRAMES)
                        .filter_map(|j| paths.get(*j).cloned())
                        .collect();
                    let merged = pictures::merge(&decode_all(&chosen))
                        .ok()
                        .and_then(|m| pictures::encode_jpeg(&pictures::light(&m), *quality).ok())
                        .and_then(|j| {
                            std::fs::read(p)
                                .ok()
                                .map(|orig| exif::copy_details(&orig, &j))
                        });
                    if let Some(j) = merged.and_then(|j| save_bytes(phone, &j, &name, tree)) {
                        out.push(j);
                        continue;
                    }
                }
                out.extend(photo(
                    phone,
                    p,
                    &name,
                    (*level).min(Processing::Light),
                    *quality,
                    false,
                    false,
                    // a burst keeps the whole picture (decision 16 Dec)
                    "full",
                    tree,
                ));
            }
            out
        }
        Job::Stack {
            paths,
            kind,
            gain,
            align,
            name,
            quality,
        } => {
            let mut s = Stack::new(*kind);
            let mut first_frame: Option<pictures::Aligner> = None;
            for p in paths {
                if let Some(r) = std::fs::read(p)
                    .ok()
                    .and_then(|b| pictures::decode(&b, LIGHT_MAX_PIXELS).ok())
                {
                    if !*align {
                        let _ = s.add(&r);
                        continue;
                    }
                    // lined up with the first frame (the first is where the others go)
                    let (dx, dy) = first_frame.as_ref().map_or((0, 0), |a| a.shift(&r));
                    if first_frame.is_none() {
                        first_frame = Some(pictures::Aligner::new(&r));
                    }
                    let _ = s.add(&pictures::shifted(&r, dx, dy));
                }
            }
            let first = paths.first().and_then(|p| std::fs::read(p).ok());
            match (
                s.finish(*gain)
                    .ok()
                    .and_then(|r| pictures::encode_jpeg(&r, *quality).ok()),
                first,
            ) {
                (Some(j), Some(orig)) => {
                    let j = exif::copy_details(&orig, &j);
                    vec![save_bytes(phone, &j, name, tree).unwrap_or(Done::Failed)]
                }
                // nothing joined: every frame is kept as taken
                _ => paths
                    .iter()
                    .enumerate()
                    .filter_map(|(i, p)| {
                        save_file(
                            phone,
                            p,
                            &format!("{}_{}.jpg", names::stem(name), i + 1),
                            tree,
                        )
                    })
                    .collect(),
            }
        }
        Job::Dual {
            first,
            second,
            name,
            quality,
            keep,
        } => {
            let a = std::fs::read(first).ok();
            let b = std::fs::read(second).ok();
            let joined = match (&a, &b) {
                (Some(a), Some(b)) => pictures::decode(a, LIGHT_MAX_PIXELS)
                    .ok()
                    .zip(pictures::decode(b, LIGHT_MAX_PIXELS).ok())
                    .and_then(|(x, y)| {
                        pictures::encode_jpeg(&pictures::dual(&x, &y), *quality).ok()
                    })
                    .map(|j| exif::copy_details(a, &j)),
                _ => None,
            };
            let mut out = Vec::new();
            match joined.and_then(|j| save_bytes(phone, &j, name, tree)) {
                Some(d) => {
                    out.push(d);
                    if *keep {
                        out.extend(save_file(
                            phone,
                            first,
                            &format!("{}_1.jpg", names::stem(name)),
                            tree,
                        ));
                        out.extend(save_file(
                            phone,
                            second,
                            &format!("{}_2.jpg", names::stem(name)),
                            tree,
                        ));
                    }
                }
                None => {
                    out.extend(save_file(
                        phone,
                        first,
                        &format!("{}_1.jpg", names::stem(name)),
                        tree,
                    ));
                    out.extend(save_file(
                        phone,
                        second,
                        &format!("{}_2.jpg", names::stem(name)),
                        tree,
                    ));
                }
            }
            out
        }
        Job::Pano {
            paths,
            fov,
            step,
            name,
            quality,
        } => {
            let frames = decode_all(paths);
            match pictures::panorama(&frames, *fov, *step)
                .ok()
                .and_then(|p| pictures::encode_jpeg(&p, *quality).ok())
            {
                Some(j) => {
                    let j = paths
                        .first()
                        .and_then(|p| std::fs::read(p).ok())
                        .map_or(j.clone(), |o| exif::copy_details(&o, &j));
                    vec![save_bytes(phone, &j, name, tree).unwrap_or(Done::Failed)]
                }
                // if joining fails, every picture is kept as taken
                None => paths
                    .iter()
                    .enumerate()
                    .filter_map(|(i, p)| {
                        save_file(
                            phone,
                            p,
                            &format!("{}_{}.jpg", names::stem(name), i + 1),
                            tree,
                        )
                    })
                    .collect(),
            }
        }
    };
    // the camera's files in the cache are let go
    let paths: Vec<&PathBuf> = match job {
        Job::Photo { path, .. } | Job::File { path, .. } => vec![path],
        Job::Burst { paths, .. } | Job::Stack { paths, .. } | Job::Pano { paths, .. } => {
            paths.iter().collect()
        }
        Job::Dual { first, second, .. } => vec![first, second],
    };
    for p in paths {
        let _ = std::fs::remove_file(p);
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn light_keeps_the_details_and_bad_files_are_left_alone() {
        let p = Rgb::filled(16, 12, [120, 90, 60]);
        let j = pictures::encode_jpeg(&p, 90).unwrap();
        let t = tidy(&j, 90).unwrap();
        assert!(t.starts_with(&[0xFF, 0xD8]));
        assert_eq!(tidy(b"not a picture", 90), None);
    }
}
