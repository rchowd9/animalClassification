use crate::class::AnimalClass;
use crate::features::Features;

pub struct Invertebrate;

impl AnimalClass for Invertebrate {
    fn name(&self) -> &'static str {
        "Invertebrate"
    }

    fn question(&self) -> &'static str {
        "Does it have NO backbone? (e.g. insects, spiders, worms, snails, crabs, jellyfish)"
    }

    fn matches(&self, f: &Features) -> bool {
        !f.backbone
    }

    fn traits(&self) -> &'static [&'static str] {
        &[
            "No backbone or internal skeleton of bone",
            "Many have a hard exoskeleton (insects, crabs) or a shell (snails)",
            "Others are soft-bodied (worms, jellyfish, octopuses)",
            "About 97% of all animal species",
        ]
    }

    fn examples(&self) -> &'static [&'static str] {
        &["ant", "spider", "octopus", "jellyfish", "earthworm", "crab"]
    }
}
