use crate::class::AnimalClass;
use crate::features::Features;

pub struct Fish;

impl AnimalClass for Fish {
    fn name(&self) -> &'static str {
        "Fish"
    }

    fn question(&self) -> &'static str {
        "Does it live in water, breathe with gills its whole life, and swim with fins?"
    }

    fn matches(&self, f: &Features) -> bool {
        f.backbone && f.gills_and_fins
    }

    fn traits(&self) -> &'static [&'static str] {
        &[
            "Vertebrate (has a backbone)",
            "Cold-blooded (with a few exceptions such as tuna)",
            "Breathes with gills for its whole life",
            "Swims with fins",
            "Most are covered in scales and lay eggs in water",
        ]
    }

    fn examples(&self) -> &'static [&'static str] {
        &["salmon", "shark", "goldfish", "tuna", "eel", "seahorse"]
    }
}
