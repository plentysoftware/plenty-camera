//! What was taken in this visit (handover §5.6, §5.7): Just taken swipes through it, and the lock-screen camera sees
//! only it, forgetting it when the phone is unlocked, when Camera closes, or five minutes after the last picture.

/// One picture or video taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taken {
    /// Where the shell saved it (a content address).
    pub uri: String,
    /// Its file name.
    pub name: String,
    /// Its type.
    pub mime: String,
    /// When (ms since 1970).
    pub at: i64,
    /// Width × height, for "12 MP".
    pub size: (u32, u32),
}

/// The lock-screen visit forgets after this long without a picture.
pub const LOCKED_FORGET_MS: i64 = 5 * 60 * 1000;

/// The visit's pictures, newest last.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Visit {
    /// The pictures.
    pub list: Vec<Taken>,
    /// Over the lock screen.
    pub locked: bool,
}

impl Visit {
    /// A new visit.
    pub fn new(locked: bool) -> Visit {
        Visit {
            list: Vec::new(),
            locked,
        }
    }

    /// Adds one.
    pub fn add(&mut self, t: Taken) {
        self.list.retain(|x| x.uri != t.uri);
        self.list.push(t);
    }

    /// Takes one out (deleted to the bin), giving it back for Undo.
    pub fn remove(&mut self, uri: &str) -> Option<(usize, Taken)> {
        let i = self.list.iter().position(|t| t.uri == uri)?;
        Some((i, self.list.remove(i)))
    }

    /// Puts one back where it was (Undo).
    pub fn put_back(&mut self, at: usize, t: Taken) {
        let at = at.min(self.list.len());
        self.list.insert(at, t);
    }

    /// The newest, for the thumbnail.
    pub fn last(&self) -> Option<&Taken> {
        self.list.last()
    }

    /// The lock-screen visit forgets after five minutes without a picture.
    pub fn expire(&mut self, now: i64) {
        if self.locked && self.last().is_some_and(|t| now - t.at > LOCKED_FORGET_MS) {
            self.list.clear();
        }
    }

    /// "2 of 3".
    pub fn place(&self, index: usize) -> (usize, usize) {
        (
            index.min(self.list.len().saturating_sub(1)) + 1,
            self.list.len(),
        )
    }
}

/// Megapixels for the line under the picture ("12 MP").
pub fn megapixels(size: (u32, u32)) -> String {
    let mp = f64::from(size.0) * f64::from(size.1) / 1_000_000.0;
    if mp < 1.0 {
        format!("{mp:.1} MP")
    } else {
        format!("{} MP", mp.round() as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(uri: &str, at: i64) -> Taken {
        Taken {
            uri: uri.into(),
            name: format!("{uri}.jpg"),
            mime: "image/jpeg".into(),
            at,
            size: (4000, 3000),
        }
    }

    #[test]
    fn visits() {
        let mut v = Visit::new(true);
        v.add(t("a", 0));
        v.add(t("b", 1000));
        assert_eq!(v.place(5), (2, 2));
        let (i, b) = v.remove("b").unwrap_or((0, t("x", 0)));
        assert_eq!(v.list.len(), 1);
        v.put_back(i, b);
        assert_eq!(v.last().map(|x| x.uri.as_str()), Some("b"));
        v.expire(1000 + LOCKED_FORGET_MS);
        assert_eq!(v.list.len(), 2);
        v.expire(1001 + LOCKED_FORGET_MS);
        assert!(v.list.is_empty());
        let mut open = Visit::new(false);
        open.add(t("a", 0));
        open.expire(i64::MAX);
        assert_eq!(open.list.len(), 1);
        assert_eq!(megapixels((4000, 3000)), "12 MP");
    }
}
