//! Invertebrates that don't fit the other invertebrate files: worms.
//! See also arachnids.rs, crustaceans.rs, molluscs.rs, marine_invertebrates.rs and insects.rs.

use crate::animal::Animal;
use crate::physical::*;
use crate::taxonomy::animalia;
use crate::history::*;
use crate::traits::*;

pub static ANIMALS: &[Animal] = &[
    Animal {
        common_name: "Common earthworm",
        aliases: &["earthworm", "worm"],
        taxonomy: animalia("Annelida", "Clitellata", "Crassiclitellata", "Lumbricidae", "Lumbricus", "Lumbricus terrestris"),
        physical: Physical {
            length_cm: r(15.0, 30.0),
            length_type: LengthType::Body,
            weight_kg: None,
            lifespan_years: Some(r(2.0, 6.0)),
            covering: Covering::MoistSkin,
            skeleton: Skeleton::Hydrostatic,
            legs: 0,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Skin,
            eyes: eyes(0, EyeKind::NoEyes, "No eyes, but light-sensitive cells in its skin tell it to stay out of the light"),
        },
        traits: Traits {
            diet: Diet::Detritivore,
            habitat: "Moist soils of Europe; spread worldwide by people",
            reproduction: Reproduction::Cocoons,
            feeds_milk: false,
            movement: &[Movement::Burrow, Movement::Crawl],
            notable: &[
                "Breathes through its moist skin; it has no lungs",
                "Every worm is both male and female (a hermaphrodite)",
                "Has moist skin like a frog, but no backbone, so it is an invertebrate",
            ],
        },
        history: living(
            "Linnaeus, 1758",
            &[
                "Charles Darwin's last book, published in 1881, was about earthworms and how they build soil",
                "Spread to North America with European settlers, in soil and plant roots",
            ],
        ),
    },
];
