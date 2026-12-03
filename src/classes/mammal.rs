use crate::class::AnimalClass;
use crate::features::Features;

pub struct Mammal;

impl AnimalClass for Mammal {
    fn name(&self) -> &'static str {
        "Mammal"
    }

    fn question(&self) -> &'static str {
        "Does it have hair or fur, or feed its babies milk?"
    }

    fn matches(&self, f: &Features) -> bool {
        f.backbone && f.hair_or_milk
    }

    fn traits(&self) -> &'static [&'static str] {
        &[
            "Vertebrate (has a backbone)",
            "Warm-blooded",
            "Has hair or fur at some stage of life",
            "Mothers feed their young milk",
            "Breathes air with lungs",
            "Most give birth to live young (platypus and echidnas lay eggs)",
        ]
    }

    fn examples(&self) -> &'static [&'static str] {
        &["dog", "human", "whale", "bat", "elephant", "platypus"]
    }
}
