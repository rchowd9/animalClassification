use crate::class::AnimalClass;
use crate::features::Features;

pub struct Amphibian;

impl AnimalClass for Amphibian {
    fn name(&self) -> &'static str {
        "Amphibian"
    }

    fn question(&self) -> &'static str {
        "Does it have smooth, moist skin with no scales, and change form as it grows (e.g. tadpole -> frog)?"
    }

    fn matches(&self, f: &Features) -> bool {
        f.backbone && f.moist_skin_metamorphosis
    }

    fn traits(&self) -> &'static [&'static str] {
        &[
            "Vertebrate (has a backbone)",
            "Cold-blooded",
            "Smooth, moist skin without scales; can breathe through it",
            "Goes through metamorphosis (gills as larvae, usually lungs as adults)",
            "Lays soft, jelly-like eggs in water or damp places",
        ]
    }

    fn examples(&self) -> &'static [&'static str] {
        &["frog", "toad", "salamander", "newt", "axolotl", "caecilian"]
    }
}
