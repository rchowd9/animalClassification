use crate::class::AnimalClass;
use crate::features::Features;

pub struct Bird;

impl AnimalClass for Bird {
    fn name(&self) -> &'static str {
        "Bird"
    }

    fn question(&self) -> &'static str {
        "Does it have feathers?"
    }

    fn matches(&self, f: &Features) -> bool {
        f.backbone && f.feathers
    }

    fn traits(&self) -> &'static [&'static str] {
        &[
            "Vertebrate (has a backbone)",
            "Warm-blooded",
            "Covered in feathers (no other living animal has them)",
            "Has a beak and no teeth",
            "Has wings, though not all birds can fly",
            "Lays hard-shelled eggs",
        ]
    }

    fn examples(&self) -> &'static [&'static str] {
        &["hawk", "eagle", "penguin", "ostrich", "parrot", "chicken"]
    }
}
