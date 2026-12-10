use std::fmt::Write;

use crate::features::Features;
use crate::physical::{Breathing, Covering, Physical};
use crate::taxonomy::{Taxonomy, RANKS};
use crate::traits::Traits;

/// One species with its full taxonomy, body and way of life.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq)]
pub struct Animal {
    pub common_name: &'static str,
    /// Other lowercase names it can be looked up by, e.g. "hawk".
    pub aliases: &'static [&'static str],
    pub taxonomy: Taxonomy,
    pub physical: Physical,
    pub traits: Traits,
    pub history: crate::history::History,
}

impl Animal {
    /// The geographic region or areas where this animal is found.
    pub fn region(&self) -> &'static str {
        self.traits.habitat
    }

    /// The answers to the classifier's yes/no questions, worked out from the
    /// physical data rather than typed in by hand.
    pub fn features(&self) -> Features {
        let p = &self.physical;
        Features {
            backbone: p.skeleton.has_backbone(),
            hair_or_milk: matches!(p.covering, Covering::Fur | Covering::Hair) || self.traits.feeds_milk,
            feathers: p.covering == Covering::Feathers,
            moist_skin_metamorphosis: p.covering == Covering::MoistSkin,
            gills_and_fins: p.breathing == Breathing::Gills,
            dry_scales_lungs: matches!(p.covering, Covering::Scales | Covering::Scutes)
                && p.breathing == Breathing::Lungs,
        }
    }

    /// "2 eyes", "1 eye" or "No eyes".
    pub fn eyes_summary(&self) -> String {
        match self.physical.eyes.count {
            0 => "No eyes".to_string(),
            1 => "1 eye".to_string(),
            n => format!("{n} eyes"),
        }
    }

    /// Whether `query` names this animal (common name, scientific name or alias).
    pub fn is_called(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        self.common_name.to_lowercase() == q
            || self.taxonomy.species.to_lowercase() == q
            || self.aliases.iter().any(|a| *a == q)
    }

    /// A full multi-line description: taxonomy, physical features and traits.
    pub fn profile(&self) -> String {
        let p = &self.physical;
        let t = &self.traits;
        let mut s = String::new();

        let _ = writeln!(s, "== {} ({}) ==", self.common_name, self.taxonomy.species);
        let _ = writeln!(s, "Group: {}", self.taxonomy.group());
        if let Some(o) = crate::database::insects::order_of(self) {
            let _ = writeln!(s, "Insect type: {} ({})", o.name, o.metamorphosis.label());
        }

        let _ = writeln!(s, "\nTaxonomy");
        for (rank, value) in RANKS.iter().zip(self.taxonomy.ranks()) {
            let _ = writeln!(s, "  {rank:<9} {value}");
        }

        let weight = p.weight_kg.map_or("Not well measured".to_string(), |w| w.as_weight());
        let _ = writeln!(s, "\nPhysical features");
        let _ = writeln!(s, "  {:<14} {}", p.length_type.label(), p.length_cm.as_length());
        let _ = writeln!(s, "  {:<14} {}", "Weight", weight);
        let _ = writeln!(s, "  {:<14} {}", "Lifespan", p.lifespan_years.map_or("Not known yet".to_string(), |l| l.as_lifespan()));
        let _ = writeln!(s, "  {:<14} {}", "Body covering", p.covering.label());
        let _ = writeln!(s, "  {:<14} {}", "Skeleton", p.skeleton.label());
        let _ = writeln!(s, "  {:<14} {}", "Legs", p.legs);
        let _ = writeln!(s, "  {:<14} {}", "Body heat", p.body_temp.label());
        let _ = writeln!(s, "  {:<14} {}", "Breathing", p.breathing.label());
        let _ = writeln!(s, "  {:<14} {} ({})", "Eyes", self.eyes_summary(), p.eyes.kind.label());
        let _ = writeln!(s, "  {:<14} {}", "Vision", p.eyes.vision);

        let moves: Vec<&str> = t.movement.iter().map(|m| m.label()).collect();
        let _ = writeln!(s, "\nTraits");
        let _ = writeln!(s, "  {:<14} {}", "Diet", t.diet.label());
        let _ = writeln!(s, "  {:<14} {}", "Region", self.region());
        let _ = writeln!(s, "  {:<14} {}", "Reproduction", t.reproduction.label());
        let _ = writeln!(s, "  {:<14} {}", "Feeds milk", if t.feeds_milk { "Yes" } else { "No" });
        let _ = writeln!(s, "  {:<14} {}", "Moves by", moves.join(", "));

        let h = &self.history;
        let _ = writeln!(s, "\nHistory");
        let _ = writeln!(s, "  {:<14} {}", "Named by", h.named);
        match h.lived {
            Some(when) => {
                let _ = writeln!(s, "  {:<14} Extinct; lived {}", "Status", when);
            }
            None => {
                let _ = writeln!(s, "  {:<14} Alive today", "Status");
            }
        }
        if let Some(era) = crate::history::group_origin(self.taxonomy.group()) {
            let _ = writeln!(
                s,
                "  {:<14} {}s first appeared {}",
                "Group origin",
                self.taxonomy.group(),
                crate::history::format_mya(era.mya)
            );
        }
        for e in h.events {
            let _ = writeln!(s, "  - {e}");
        }

        let _ = writeln!(s, "\nDid you know?");
        for fact in t.notable {
            let _ = writeln!(s, "  - {fact}");
        }
        s
    }
}
