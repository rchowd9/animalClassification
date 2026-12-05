//! History: how each species was named, what has happened to it, and the
//! deep-time story of when each group of animals first appeared.

use serde::Serialize;

/// The history of one species.
#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
pub struct History {
    /// Who first scientifically described the species, and when, in the
    /// standard "author, year" form. Parentheses mean the species was later
    /// moved to a different genus from the one it was first given.
    pub named: &'static str,
    /// When it lived, for extinct animals. `None` means it is alive today.
    pub lived: Option<&'static str>,
    /// Key moments in its history, oldest first.
    pub events: &'static [&'static str],
}

/// History of a living species.
pub const fn living(named: &'static str, events: &'static [&'static str]) -> History {
    History { named, lived: None, events }
}

/// History of an extinct species.
pub const fn extinct(named: &'static str, lived: &'static str, events: &'static [&'static str]) -> History {
    History { named, lived: Some(lived), events }
}

impl History {
    /// The year the species was named, taken from the end of `named`.
    pub fn year_named(&self) -> Option<u16> {
        let digits: String = self.named.chars().filter(|c| c.is_ascii_digit()).collect();
        digits.get(digits.len().saturating_sub(4)..)?.parse().ok()
    }
}

/// One moment in the history of animal life.
#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
pub struct Era {
    /// Millions of years ago.
    pub mya: f32,
    pub title: &'static str,
    pub detail: &'static str,
    /// The group this moment marks the start of, if any.
    pub group: Option<&'static str>,
}

/// The story of animal life, oldest first. Dates are approximate.
pub static TIMELINE: &[Era] = &[
    Era {
        mya: 575.0,
        title: "The first animals",
        detail: "Soft-bodied creatures of the Ediacaran seas leave the oldest widely accepted animal fossils.",
        group: None,
    },
    Era {
        mya: 538.0,
        title: "The Cambrian explosion",
        detail: "Most major animal groups appear in a geologically short time, including arthropods, molluscs and worms.",
        group: Some("Invertebrate"),
    },
    Era {
        mya: 518.0,
        title: "The first vertebrates",
        detail: "Small, jawless, fish-like animals such as Haikouichthys have the first backbones.",
        group: Some("Fish"),
    },
    Era {
        mya: 450.0,
        title: "The first sharks",
        detail: "Shark-like scales appear in the fossil record, before the first trees.",
        group: None,
    },
    Era {
        mya: 400.0,
        title: "The first insects",
        detail: "Rhyniognatha, a tiny insect from Scotland, is one of the oldest known.",
        group: None,
    },
    Era {
        mya: 375.0,
        title: "Fish with limb-like fins",
        detail: "Tiktaalik, part fish and part four-legged animal, can prop itself up in shallow water.",
        group: None,
    },
    Era {
        mya: 365.0,
        title: "Four legs and the first amphibians",
        detail: "Acanthostega and Ichthyostega have true limbs; their relatives give rise to amphibians.",
        group: Some("Amphibian"),
    },
    Era {
        mya: 312.0,
        title: "The first reptiles",
        detail: "Hylonomus, a small lizard-like animal, lays eggs on land, freeing animals from the water.",
        group: Some("Reptile"),
    },
    Era {
        mya: 300.0,
        title: "Giant insects",
        detail: "Oxygen-rich air lets Meganeura, a dragonfly relative, grow a wingspan of about 70 cm.",
        group: None,
    },
    Era {
        mya: 252.0,
        title: "The Great Dying",
        detail: "The worst mass extinction ever kills most species in the sea and many on land.",
        group: None,
    },
    Era {
        mya: 233.0,
        title: "The first dinosaurs",
        detail: "Small, two-legged dinosaurs such as Eoraptor appear in the Triassic.",
        group: None,
    },
    Era {
        mya: 225.0,
        title: "The first mammal relatives",
        detail: "Small, furry mammaliaforms appear alongside early dinosaurs.",
        group: Some("Mammal"),
    },
    Era {
        mya: 150.0,
        title: "Archaeopteryx",
        detail: "A feathered dinosaur with wings links dinosaurs to birds.",
        group: Some("Bird"),
    },
    Era {
        mya: 66.0,
        title: "The asteroid",
        detail: "An asteroid strike ends the age of dinosaurs; only the birds survive. Mammals spread into the empty niches.",
        group: None,
    },
    Era {
        mya: 50.0,
        title: "Whales return to the sea",
        detail: "Pakicetus, a wolf-sized land mammal, is an early ancestor of whales.",
        group: None,
    },
    Era {
        mya: 0.3,
        title: "Homo sapiens",
        detail: "Our species appears in Africa.",
        group: None,
    },
    Era {
        mya: 0.015,
        title: "The first domestic animal",
        detail: "People tame wolves, which become dogs, before farming begins.",
        group: None,
    },
];

/// When a group first appeared in the fossil record.
pub fn group_origin(group: &str) -> Option<&'static Era> {
    TIMELINE.iter().find(|e| e.group == Some(group))
}

/// "538 million years ago", "300,000 years ago".
pub fn format_mya(mya: f32) -> String {
    if mya >= 1.0 {
        format!("{} million years ago", mya.round() as u32)
    } else {
        let years = (mya * 1_000_000.0).round() as u64;
        // Group thousands with commas: 15000 -> "15,000".
        let s = years.to_string();
        let mut out = String::new();
        for (i, c) in s.chars().enumerate() {
            if i > 0 && (s.len() - i) % 3 == 0 {
                out.push(',');
            }
            out.push(c);
        }
        format!("{out} years ago")
    }
}
