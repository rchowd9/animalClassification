use crate::features::Features;

/// A known animal with its features and the class it should be sorted into.
pub struct Sample {
    pub name: &'static str,
    pub features: Features,
    pub expected: &'static str,
}

const fn mammal() -> Features {
    Features { hair_or_milk: true, ..Features::VERTEBRATE }
}
const fn bird() -> Features {
    Features { feathers: true, ..Features::VERTEBRATE }
}
const fn amphibian() -> Features {
    Features { moist_skin_metamorphosis: true, ..Features::VERTEBRATE }
}
const fn fish() -> Features {
    Features { gills_and_fins: true, ..Features::VERTEBRATE }
}
const fn reptile() -> Features {
    Features { dry_scales_lungs: true, ..Features::VERTEBRATE }
}
const fn invertebrate() -> Features {
    Features::INVERTEBRATE
}

pub static SAMPLES: &[Sample] = &[
    // Mammals
    Sample { name: "dog", features: mammal(), expected: "Mammal" },
    Sample { name: "human", features: mammal(), expected: "Mammal" },
    Sample { name: "bat", features: mammal(), expected: "Mammal" },
    Sample { name: "elephant", features: mammal(), expected: "Mammal" },
    // Lives in water and has fins, but feeds its young milk.
    Sample { name: "whale", features: mammal(), expected: "Mammal" },
    Sample { name: "dolphin", features: mammal(), expected: "Mammal" },
    // Lays eggs, but has fur and feeds its young milk.
    Sample { name: "platypus", features: mammal(), expected: "Mammal" },
    // Reptiles
    Sample { name: "snake", features: reptile(), expected: "Reptile" },
    Sample { name: "lizard", features: reptile(), expected: "Reptile" },
    Sample { name: "crocodile", features: reptile(), expected: "Reptile" },
    // Lives in the sea, but breathes air with lungs.
    Sample { name: "sea turtle", features: reptile(), expected: "Reptile" },
    // Birds
    Sample { name: "hawk", features: bird(), expected: "Bird" },
    Sample { name: "eagle", features: bird(), expected: "Bird" },
    Sample { name: "parrot", features: bird(), expected: "Bird" },
    // Can't fly, but has feathers.
    Sample { name: "penguin", features: bird(), expected: "Bird" },
    Sample { name: "ostrich", features: bird(), expected: "Bird" },
    // Amphibians
    Sample { name: "frog", features: amphibian(), expected: "Amphibian" },
    Sample { name: "toad", features: amphibian(), expected: "Amphibian" },
    Sample { name: "salamander", features: amphibian(), expected: "Amphibian" },
    Sample { name: "newt", features: amphibian(), expected: "Amphibian" },
    // Fish
    Sample { name: "salmon", features: fish(), expected: "Fish" },
    Sample { name: "shark", features: fish(), expected: "Fish" },
    Sample { name: "goldfish", features: fish(), expected: "Fish" },
    // Looks like a snake, but has gills and fins.
    Sample { name: "eel", features: fish(), expected: "Fish" },
    Sample { name: "seahorse", features: fish(), expected: "Fish" },
    // Invertebrates
    Sample { name: "ant", features: invertebrate(), expected: "Invertebrate" },
    Sample { name: "spider", features: invertebrate(), expected: "Invertebrate" },
    Sample { name: "octopus", features: invertebrate(), expected: "Invertebrate" },
    Sample { name: "jellyfish", features: invertebrate(), expected: "Invertebrate" },
    Sample { name: "earthworm", features: invertebrate(), expected: "Invertebrate" },
    // Called a "fish", but has no backbone.
    Sample { name: "starfish", features: invertebrate(), expected: "Invertebrate" },
    Sample { name: "crab", features: invertebrate(), expected: "Invertebrate" },
];

/// Look up a known animal by name (case-insensitive).
pub fn find(name: &str) -> Option<&'static Sample> {
    let name = name.trim().to_lowercase();
    SAMPLES.iter().find(|s| s.name == name)
}
