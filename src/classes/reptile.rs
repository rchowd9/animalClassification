use crate::class::AnimalClass;
use crate::features::Features;

pub struct Reptile;

impl AnimalClass for Reptile {
    fn name(&self) -> &'static str {
        "Reptile"
    }

    fn question(&self) -> &'static str {
        "Does it have dry, scaly skin and breathe air with lungs?"
    }

    fn matches(&self, f: &Features) -> bool {
        f.backbone && f.dry_scales_lungs
    }

    fn traits(&self) -> &'static [&'static str] {
        &[
            "Vertebrate (has a backbone)",
            "Cold-blooded",
            "Dry skin covered in scales or scutes",
            "Breathes air with lungs, even if it lives in water",
            "Most lay leathery-shelled eggs on land",
        ]
    }

    fn examples(&self) -> &'static [&'static str] {
        &["snake", "lizard", "crocodile", "turtle", "tortoise", "gecko"]
    }
}
