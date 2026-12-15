//! Scan's cards (handover §5.4): what a code means, in the shared action card, with today's words and steps, and
//! what each button does. Nothing happens until a person taps a button.

use camera::codes::{self, Kind, Warning};
use plenty_ui::action_card::Card;

use crate::words::{count, fill, w};

/// What a card's button does (the app does it through the shell).
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// Open a link in the browser.
    Open(String),
    /// Copy text (`hidden`: kept out of the clipboard preview, a password).
    Copy {
        /// The text.
        text: String,
        /// Kept out of the preview.
        hidden: bool,
    },
    /// Share text.
    Share(String),
    /// Join a Wi-Fi network (Android 11 and up).
    Connect(codes::Wifi),
    /// Add a contact.
    AddContact(codes::Contact),
    /// Add to the calendar.
    AddEvent(codes::Event),
    /// Show on a map (`geo:` link).
    Map(String),
    /// Write an email.
    Email(String),
    /// Call a number.
    Call(String),
    /// Write a text message.
    Message(String, String),
    /// Add to Plenty Wallet: the number and its format.
    Wallet(String, String),
    /// Send words to Plenty Notes.
    Notes(String),
}

/// A card and its buttons' steps (in the same order).
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// The card.
    pub card: Card,
    /// Each button's step.
    pub steps: Vec<Step>,
    /// Open straight away ("Open safe links straight away"): no card.
    pub open_now: Option<String>,
}

impl Found {
    /// The step behind a button.
    pub fn step(&self, i: usize) -> Option<&Step> {
        self.steps.get(i)
    }
}

fn warning_words(wa: Warning) -> String {
    w(match wa {
        Warning::NotSecure => "cam_warn_not_secure",
        Warning::AddressOnly => "cam_warn_address_only",
        Warning::Lookalike => "cam_warn_lookalike",
        Warning::SignInInAddress => "cam_warn_sign_in",
        Warning::TooLong => "cam_warn_too_long",
    })
}

fn add(card: &mut Card, steps: &mut Vec<Step>, words: &str, step: Step) {
    card.buttons
        .push((words.to_string(), format!("{}", steps.len())));
    steps.push(step);
}

/// The card for a code. `sdk` is the Android version (Connect from 11), `wallet` whether Plenty Wallet is
/// installed, `open_safe` the "Open safe links straight away" setting.
pub fn card_for(text: &str, format: &str, sdk: i32, wallet: bool, open_safe: bool) -> Found {
    let kind = codes::classify(text, format);
    let t = text.trim();
    let mut steps = Vec::new();
    let mut open_now = None;
    let mut card = match kind {
        Kind::Link => {
            let check = codes::check_link(t);
            let host = check
                .as_ref()
                .map_or_else(|| t.to_string(), |c| c.host.clone());
            let mut c = Card::new(&w("cam_kind_link"), &host, t);
            match check.as_ref().and_then(|c| c.warning) {
                Some(wa) => {
                    c = c.warned(&warning_words(wa));
                    add(
                        &mut c,
                        &mut steps,
                        &w("cam_open_anyway"),
                        Step::Open(t.into()),
                    );
                    add(
                        &mut c,
                        &mut steps,
                        &w("cam_copy"),
                        Step::Copy {
                            text: t.into(),
                            hidden: false,
                        },
                    );
                }
                None => {
                    if open_safe && codes::safe_to_open(t) {
                        open_now = Some(t.to_string());
                    }
                    add(&mut c, &mut steps, &w("cam_open"), Step::Open(t.into()));
                    add(
                        &mut c,
                        &mut steps,
                        &w("cam_copy"),
                        Step::Copy {
                            text: t.into(),
                            hidden: false,
                        },
                    );
                    add(&mut c, &mut steps, &w("cam_share"), Step::Share(t.into()));
                }
            }
            c
        }
        Kind::Wifi => match codes::parse_wifi(t) {
            Some(wf) => {
                let small = if wf.password.is_empty() {
                    String::new()
                } else {
                    fill("cam_password_is", &[&wf.password])
                };
                let mut c = Card::new(&w("cam_kind_wifi"), &wf.name, &small);
                if wf.can_connect(sdk) {
                    add(
                        &mut c,
                        &mut steps,
                        &w("cam_connect"),
                        Step::Connect(wf.clone()),
                    );
                }
                if !wf.password.is_empty() {
                    add(
                        &mut c,
                        &mut steps,
                        &w("cam_copy_password"),
                        Step::Copy {
                            text: wf.password.clone(),
                            hidden: true,
                        },
                    );
                }
                c
            }
            None => plain(t, &mut steps),
        },
        Kind::Contact => match codes::parse_contact(t) {
            Some(ct) => {
                let lines: Vec<&str> = [ct.phone.as_str(), ct.email.as_str(), ct.org.as_str()]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect();
                let big = if ct.name.is_empty() {
                    lines.first().copied().unwrap_or("")
                } else {
                    ct.name.as_str()
                };
                let mut c = Card::new(&w("cam_kind_contact"), big, &lines.join(" · "));
                add(
                    &mut c,
                    &mut steps,
                    &w("cam_add_contact"),
                    Step::AddContact(ct.clone()),
                );
                add(
                    &mut c,
                    &mut steps,
                    &w("cam_copy"),
                    Step::Copy {
                        text: t.into(),
                        hidden: false,
                    },
                );
                c
            }
            None => plain(t, &mut steps),
        },
        Kind::Event => match codes::parse_event(t) {
            Some(ev) => {
                let mut c = Card::new(&w("cam_kind_event"), &ev.title, &ev.location);
                add(
                    &mut c,
                    &mut steps,
                    &w("cam_add_event"),
                    Step::AddEvent(ev.clone()),
                );
                add(
                    &mut c,
                    &mut steps,
                    &w("cam_copy"),
                    Step::Copy {
                        text: t.into(),
                        hidden: false,
                    },
                );
                c
            }
            None => plain(t, &mut steps),
        },
        Kind::Place => match codes::parse_geo(t) {
            Some(p) => {
                let coords = format!("{:.5}, {:.5}", p.lat, p.lon);
                let big = if p.label.is_empty() {
                    coords.clone()
                } else {
                    p.label.clone()
                };
                let small = if p.label.is_empty() {
                    String::new()
                } else {
                    coords.clone()
                };
                let mut c = Card::new(&w("cam_kind_place"), &big, &small);
                add(
                    &mut c,
                    &mut steps,
                    &w("cam_show_on_map"),
                    Step::Map(format!("geo:{},{}", p.lat, p.lon)),
                );
                add(
                    &mut c,
                    &mut steps,
                    &w("cam_copy"),
                    Step::Copy {
                        text: coords,
                        hidden: false,
                    },
                );
                c
            }
            None => plain(t, &mut steps),
        },
        Kind::Email => {
            let a = codes::email_of(t);
            let mut c = Card::new(&w("cam_kind_email"), &a, "");
            add(
                &mut c,
                &mut steps,
                &w("cam_write_email"),
                Step::Email(a.clone()),
            );
            add(
                &mut c,
                &mut steps,
                &w("cam_copy"),
                Step::Copy {
                    text: a,
                    hidden: false,
                },
            );
            c
        }
        Kind::Phone => {
            let n = codes::phone_of(t);
            let mut c = Card::new(&w("cam_kind_phone"), &n, "");
            add(&mut c, &mut steps, &w("cam_call"), Step::Call(n.clone()));
            add(
                &mut c,
                &mut steps,
                &w("cam_copy"),
                Step::Copy {
                    text: n,
                    hidden: false,
                },
            );
            c
        }
        Kind::TextMessage => {
            let (n, m) = codes::message_of(t);
            let mut c = Card::new(&w("cam_kind_sms"), &n, &m);
            add(
                &mut c,
                &mut steps,
                &w("cam_write_message"),
                Step::Message(n.clone(), m.clone()),
            );
            add(
                &mut c,
                &mut steps,
                &w("cam_copy"),
                Step::Copy {
                    text: t.into(),
                    hidden: false,
                },
            );
            c
        }
        Kind::Loyalty => {
            let mut c = Card::new(
                &w("cam_kind_loyalty"),
                &codes::spaced(t),
                &codes::format_name(format),
            );
            if wallet {
                add(
                    &mut c,
                    &mut steps,
                    &w("cam_add_to_wallet"),
                    Step::Wallet(t.into(), format.into()),
                );
            }
            add(
                &mut c,
                &mut steps,
                &w("cam_copy"),
                Step::Copy {
                    text: t.into(),
                    hidden: false,
                },
            );
            c
        }
        Kind::Text => plain(t, &mut steps),
    };
    if card.kind.is_empty() {
        card.kind = w("cam_kind_text");
    }
    Found {
        card,
        steps,
        open_now,
    }
}

fn plain(t: &str, steps: &mut Vec<Step>) -> Card {
    let mut c = Card::new(&w("cam_kind_text"), t, "");
    add(
        &mut c,
        steps,
        &w("cam_copy"),
        Step::Copy {
            text: t.into(),
            hidden: false,
        },
    );
    add(&mut c, steps, &w("cam_share"), Step::Share(t.into()));
    c
}

/// The card for words read (Text): the words, Copy, Share, and Send to Notes when Plenty Notes is installed.
pub fn text_card(text: &str, notes: bool) -> Found {
    let mut steps = Vec::new();
    let mut c = Card::new(&w("cam_nt_text_found"), text, "");
    add(
        &mut c,
        &mut steps,
        &w("cam_copy"),
        Step::Copy {
            text: text.into(),
            hidden: false,
        },
    );
    add(
        &mut c,
        &mut steps,
        &w("cam_share"),
        Step::Share(text.into()),
    );
    if notes {
        add(
            &mut c,
            &mut steps,
            &w("cam_send_to_notes"),
            Step::Notes(text.into()),
        );
    }
    Found {
        card: c,
        steps,
        open_now: None,
    }
}

/// Words read, joined where only the page's width broke them: a line that ends without a full stop (or a colon)
/// runs on into the next; a hyphen at a line's end joins the word.
pub fn join_lines(lines: &[String]) -> String {
    let mut out = String::new();
    for l in lines.iter().map(|l| l.trim()).filter(|l| !l.is_empty()) {
        if out.is_empty() {
            out.push_str(l);
            continue;
        }
        let last = out.chars().last().unwrap_or(' ');
        if last == '-' && out.chars().rev().nth(1).is_some_and(char::is_alphabetic) {
            out.pop();
            out.push_str(l);
        } else if matches!(last, '.' | '!' | '?' | ':') {
            out.push('\n');
            out.push_str(l);
        } else {
            out.push(' ');
            out.push_str(l);
        }
    }
    out
}

/// The pages card: "3 pages".
pub fn pages_title(n: usize) -> String {
    count("cam_pages", n)
}

/// The most pages one document takes.
pub const MAX_PAGES: usize = 20;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn links() {
        let f = card_for(
            "https://plentysoftware.org/apps",
            "QR_CODE",
            34,
            false,
            false,
        );
        assert_eq!(f.card.kind, "Link");
        assert_eq!(f.card.big, "plentysoftware.org");
        assert!(f.card.first_filled());
        assert_eq!(f.card.labels(), vec!["Open", "Copy", "Share"]);
        assert_eq!(
            f.step(0),
            Some(&Step::Open("https://plentysoftware.org/apps".into()))
        );
        assert_eq!(f.open_now, None);
        let safe = card_for("https://plentysoftware.org", "QR_CODE", 34, false, true);
        assert!(safe.open_now.is_some());
        let warned = card_for("http://plentysoftware.org", "QR_CODE", 34, false, true);
        assert!(!warned.card.first_filled());
        assert!(warned.open_now.is_none());
        assert_eq!(warned.card.labels(), vec!["Open anyway", "Copy"]);
        assert!(warned.card.warning.unwrap().contains("isn't secure"));
    }

    #[test]
    fn wifi_and_the_rest() {
        let f = card_for("WIFI:T:WPA;S:Home;P:secret;;", "QR_CODE", 30, false, false);
        assert_eq!(f.card.labels(), vec!["Connect", "Copy password"]);
        assert_eq!(
            f.step(1),
            Some(&Step::Copy {
                text: "secret".into(),
                hidden: true
            })
        );
        let old = card_for("WIFI:T:WEP;S:Home;P:secret;;", "QR_CODE", 34, false, false);
        assert_eq!(old.card.labels(), vec!["Copy password"]);
        let m = card_for("9300601234561", "EAN_13", 34, true, false);
        assert_eq!(m.card.big, "9 300 601 234 561");
        assert_eq!(m.card.small, "EAN-13");
        assert_eq!(m.card.labels()[0], "Add to Wallet");
        let no_wallet = card_for("9300601234561", "EAN_13", 34, false, false);
        assert_eq!(no_wallet.card.labels(), vec!["Copy"]);
        let t = card_for("hello", "QR_CODE", 34, false, false);
        assert_eq!(
            (t.card.kind.as_str(), t.card.labels()),
            ("Text", vec!["Copy".to_string(), "Share".to_string()])
        );
        let g = card_for("geo:-27.47,153.02?q=Brisbane", "QR_CODE", 34, false, false);
        assert_eq!(g.card.big, "Brisbane");
        assert_eq!(
            card_for("tel:0400", "QR_CODE", 34, false, false)
                .card
                .labels()[0],
            "Call"
        );
        assert_eq!(
            card_for("mailto:a@b.org", "QR_CODE", 34, false, false)
                .card
                .big,
            "a@b.org"
        );
    }

    #[test]
    fn words_read() {
        let lines = vec![
            "This is a long sen-".into(),
            "tence that runs".into(),
            "on. New one".into(),
            "".into(),
            "here.".into(),
        ];
        assert_eq!(
            join_lines(&lines),
            "This is a long sentence that runs on. New one here."
        );
        assert_eq!(
            join_lines(&["Title:".into(), "Body".into()]),
            "Title:\nBody"
        );
        assert_eq!(text_card("hi", true).card.labels().len(), 3);
        assert_eq!(pages_title(3), "3 pages");
        assert_eq!(pages_title(1), "1 page");
    }
}
