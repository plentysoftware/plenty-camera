//! Camera's own words (`words/en.json`, exactly 0.3.3's strings.xml; `words/new.json`, newer ones from the
//! handover, never replacing one of 0.3.3's), then Plenty Core's shared ones.

use std::collections::HashMap;
use std::sync::OnceLock;

fn table() -> &'static HashMap<String, String> {
    static T: OnceLock<HashMap<String, String>> = OnceLock::new();
    T.get_or_init(|| {
        let read = |text: &str| -> HashMap<String, String> {
            let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
            v.get("words")
                .and_then(|w| w.as_object())
                .map(|o| {
                    o.iter()
                        .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                        .collect()
                })
                .unwrap_or_default()
        };
        let mut t = read(include_str!("../words/en.json"));
        // newer words never replace 0.3.3's
        for (k, v) in read(include_str!("../words/new.json")) {
            t.entry(k).or_insert(v);
        }
        t
    })
}

/// A word by its key: Camera's, or Plenty Core's.
pub fn w(key: &str) -> String {
    table()
        .get(key)
        .cloned()
        .unwrap_or_else(|| plenty_ui::words::word(key).to_string())
}

/// A word with its blanks filled (`%s`, `%1$s`, `%d`).
pub fn fill(key: &str, args: &[&str]) -> String {
    let mut s = w(key);
    for (i, a) in args.iter().enumerate() {
        s = s
            .replace(&format!("%{}$s", i + 1), a)
            .replace(&format!("%{}$d", i + 1), a);
    }
    for a in args {
        if let Some(p) = s.find("%s").or_else(|| s.find("%d")) {
            s.replace_range(p..p + 2, a);
        }
    }
    s
}

/// A counted word: `key#one` or `key#other`.
pub fn count(key: &str, n: usize) -> String {
    let k = if n == 1 {
        format!("{key}#one")
    } else {
        format!("{key}#other")
    };
    fill(&k, &[&n.to_string()])
}
