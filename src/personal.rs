//! Favourites, history and study lists. Everything is kept in the visitor's
//! own browser cookies: there are no accounts and nothing is stored on the
//! server. This module only reads and writes the cookie values; the web
//! module decides which cookies to send.

use std::time::{SystemTime, UNIX_EPOCH};

/// How many classifications and viewed animals to remember.
pub const MAX_RECENT: usize = 10;
pub const MAX_SEEN: usize = 8;
/// Study lists are numbered 1 to `MAX_LISTS`, one cookie each.
pub const MAX_LISTS: usize = 5;
pub const MAX_LIST_NAME: usize = 40;

// ---------- lists of animals ----------

/// Animal slugs from a cookie ("dog.lion.barn-owl"), keeping only known
/// animals and dropping repeats.
pub fn parse_slugs(s: &str, known: impl Fn(&str) -> bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for slug in s.split('.') {
        if !slug.is_empty() && known(slug) && !out.iter().any(|x| x == slug) {
            out.push(slug.to_string());
        }
    }
    out
}

pub fn encode_slugs(slugs: &[String]) -> String {
    slugs.join(".")
}

/// Add `slug` if absent (newest first), or remove it if present.
/// Returns whether it's now in the list.
pub fn toggle(list: &mut Vec<String>, slug: &str) -> bool {
    if let Some(i) = list.iter().position(|x| x == slug) {
        list.remove(i);
        false
    } else {
        list.insert(0, slug.to_string());
        true
    }
}

/// Move `slug` to the front, keeping at most `cap` entries.
pub fn remember(list: &mut Vec<String>, slug: &str, cap: usize) {
    list.retain(|x| x != slug);
    list.insert(0, slug.to_string());
    list.truncate(cap);
}

// ---------- recent classifications ----------

/// One run through the yes/no questions: the answers ("nny") and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recent {
    pub answers: String,
    /// Minutes since 1970.
    pub minute: u64,
}

fn valid_answers(a: &str) -> bool {
    (1..=6).contains(&a.len()) && a.chars().all(|c| c == 'y' || c == 'n')
}

/// "nny-29400000.y-29400100", newest first.
pub fn parse_recent(s: &str) -> Vec<Recent> {
    s.split('.')
        .filter_map(|entry| {
            let (answers, minute) = entry.split_once('-')?;
            let minute = minute.parse().ok()?;
            valid_answers(answers).then(|| Recent { answers: answers.to_string(), minute })
        })
        .take(MAX_RECENT)
        .collect()
}

pub fn encode_recent(list: &[Recent]) -> String {
    list.iter().map(|r| format!("{}-{}", r.answers, r.minute)).collect::<Vec<_>>().join(".")
}

/// Record a finished classification. Reloading the same result doesn't add it twice.
pub fn add_recent(list: &mut Vec<Recent>, answers: &str, minute: u64) {
    if !valid_answers(answers) || list.first().is_some_and(|r| r.answers == answers) {
        return;
    }
    list.insert(0, Recent { answers: answers.to_string(), minute });
    list.truncate(MAX_RECENT);
}

pub fn now_minute() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() / 60)
}

/// "just now", "5 minutes ago", "3 hours ago", "2 days ago".
pub fn ago(minute: u64, now: u64) -> String {
    let m = now.saturating_sub(minute);
    let (n, unit) = match m {
        0 => return "just now".to_string(),
        1..=59 => (m, "minute"),
        60..=1439 => (m / 60, "hour"),
        _ => (m / 1440, "day"),
    };
    format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" })
}

// ---------- study lists ----------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudyList {
    pub name: String,
    pub slugs: Vec<String>,
}

/// A tidy list name: trimmed, single-spaced, at most `MAX_LIST_NAME` characters.
pub fn clean_name(name: &str) -> String {
    let name: String = name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(MAX_LIST_NAME).collect();
    if name.is_empty() { "My study list".to_string() } else { name }
}

impl StudyList {
    /// "Big%20cats~lion.tiger"
    pub fn parse(s: &str, known: impl Fn(&str) -> bool) -> Option<StudyList> {
        let (name, slugs) = s.split_once('~')?;
        Some(StudyList { name: clean_name(&pct_decode(name)), slugs: parse_slugs(slugs, known) })
    }

    pub fn encode(&self) -> String {
        format!("{}~{}", pct_encode(&self.name), encode_slugs(&self.slugs))
    }
}

/// Percent-encode everything except letters, digits, '-' and '_', so the
/// value is safe in a cookie and can't clash with the '~' and '.' separators.
pub fn pct_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn pct_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok());
        match (bytes[i], hex.and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(b)) => {
                out.push(b);
                i += 3;
            }
            (b, _) => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known(s: &str) -> bool {
        ["dog", "lion", "barn-owl"].contains(&s)
    }

    #[test]
    fn slugs_drop_unknown_and_repeats() {
        assert_eq!(parse_slugs("dog.unicorn.lion.dog..", known), vec!["dog", "lion"]);
        let list = vec!["dog".to_string(), "barn-owl".to_string()];
        assert_eq!(parse_slugs(&encode_slugs(&list), known), list);
    }

    #[test]
    fn favourites_toggle_and_history_moves_to_front() {
        let mut fav = Vec::new();
        assert!(toggle(&mut fav, "dog"));
        assert!(toggle(&mut fav, "lion"));
        assert_eq!(fav, vec!["lion", "dog"]);
        assert!(!toggle(&mut fav, "dog"));
        assert_eq!(fav, vec!["lion"]);

        let mut seen = Vec::new();
        for s in ["a", "b", "c", "a"] {
            remember(&mut seen, s, 3);
        }
        assert_eq!(seen, vec!["a", "c", "b"]);
        remember(&mut seen, "d", 3);
        assert_eq!(seen, vec!["d", "a", "c"]);
    }

    #[test]
    fn recent_classifications() {
        let mut r = Vec::new();
        add_recent(&mut r, "nny", 100);
        add_recent(&mut r, "nny", 105);
        add_recent(&mut r, "bad", 106);
        add_recent(&mut r, "y", 110);
        assert_eq!(r.len(), 2, "reloads and invalid answers aren't recorded");
        assert_eq!(parse_recent(&encode_recent(&r)), r);
        for i in 0..20 {
            add_recent(&mut r, if i % 2 == 0 { "ny" } else { "nny" }, 200 + i);
        }
        assert_eq!(r.len(), MAX_RECENT);
        assert!(parse_recent("nny-x.zz-5.y-7").len() == 1);
    }

    #[test]
    fn time_ago() {
        assert_eq!(ago(100, 100), "just now");
        assert_eq!(ago(100, 101), "1 minute ago");
        assert_eq!(ago(0, 150), "2 hours ago");
        assert_eq!(ago(0, 1440 * 3), "3 days ago");
        assert_eq!(ago(500, 100), "just now", "a clock skew doesn't panic");
    }

    #[test]
    fn study_lists_round_trip_any_name() {
        let list = StudyList { name: "Big cats & co. ~ 100% 🦁".to_string(), slugs: vec!["lion".to_string()] };
        let encoded = list.encode();
        assert!(encoded.chars().all(|c| c.is_ascii_alphanumeric() || "-_%~.".contains(c)), "{encoded}");
        assert_eq!(StudyList::parse(&encoded, known), Some(list));
        assert_eq!(StudyList::parse("no-separator", known), None);
        assert_eq!(clean_name("   "), "My study list");
        assert_eq!(clean_name("  Sea   life  "), "Sea life");
        assert_eq!(clean_name(&"x".repeat(100)).len(), MAX_LIST_NAME);
        assert_eq!(pct_decode("50%"), "50%", "a stray % is kept");
    }
}
