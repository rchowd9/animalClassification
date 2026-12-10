//! Crustaceans: crabs, shrimps, krill and their relatives.

use crate::animal::Animal;
use crate::physical::*;
use crate::taxonomy::animalia;
use crate::history::*;
use crate::traits::*;

pub static ANIMALS: &[Animal] = &[
    Animal {
        common_name: "Coconut crab",
        aliases: &["crab", "robber crab"],
        taxonomy: animalia("Arthropoda", "Malacostraca", "Decapoda", "Coenobitidae", "Birgus", "Birgus latro"),
        physical: Physical {
            length_cm: r(25.0, 40.0),
            length_type: LengthType::Body,
            weight_kg: Some(r(1.0, 4.0)),
            lifespan_years: Some(r(40.0, 60.0)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 8,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Lungs,
            eyes: eyes(2, EyeKind::Compound, "Compound eyes on movable stalks"),
        },
        traits: Traits {
            diet: Diet::Omnivore,
            habitat: "Tropical islands of the Indian and Pacific Oceans",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Walk, Movement::Climb],
            notable: &[
                "The largest arthropod that lives on land",
                "Can crack open coconuts with its powerful claws",
                "Breathes air with lung-like organs and would drown if kept underwater",
            ],
        },
        history: living(
            "(Linnaeus, 1767)",
            &[
                "Charles Darwin doubted reports that it could open coconuts",
                "Hunted for food, it has disappeared from many inhabited islands",
            ],
        ),
    },
    Animal {
        common_name: "Yeti crab",
        aliases: &["kiwa"],
        taxonomy: animalia("Arthropoda", "Malacostraca", "Decapoda", "Kiwaidae", "Kiwa", "Kiwa hirsuta"),
        physical: Physical {
            length_cm: r(13.0, 15.0),
            length_type: LengthType::Body,
            weight_kg: None,
            lifespan_years: None,
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 10,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Gills,
            eyes: eyes(2, EyeKind::Vestigial, "Blind: its eyes are reduced to membranes in the dark of the deep sea"),
        },
        traits: Traits {
            diet: Diet::Symbiotic,
            habitat: "Hydrothermal vents about 2,200 m deep in the South Pacific Ocean, south of Easter Island",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Walk],
            notable: &[
                "Its arms are covered in silky, hair-like bristles that grow bacteria",
                "It may feed on the bacteria it grows, and waves its arms over vent fluids that feed them",
                "So unusual that scientists made a new family, Kiwaidae, for it",
            ],
        },
        history: living(
            "Macpherson, Jones & Segonzac, 2005",
            &["Discovered in 2005 by an expedition using the deep-sea submersible Alvin"],
        ),
    },
    Animal {
        common_name: "Peacock mantis shrimp",
        aliases: &["mantis shrimp"],
        taxonomy: animalia("Arthropoda", "Malacostraca", "Stomatopoda", "Odontodactylidae", "Odontodactylus", "Odontodactylus scyllarus"),
        physical: Physical {
            length_cm: r(3.0, 18.0),
            length_type: LengthType::Body,
            weight_kg: None,
            lifespan_years: Some(r(4.0, 6.0)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 6,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Gills,
            eyes: eyes(2, EyeKind::Compound, "Eyes on stalks with about 16 kinds of light receptor (we have 3); it also sees polarised light"),
        },
        traits: Traits {
            diet: Diet::Carnivore,
            habitat: "Coral reefs and sandy sea floors of the tropical Indian and Pacific oceans",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Walk, Movement::Swim, Movement::Burrow],
            notable: &[
                "Smashes snails and crabs with club-like arms that strike at about 23 m/s",
                "The strike is so fast it makes collapsing bubbles that hit the prey a second time",
                "Not a true shrimp: mantis shrimps are their own order of crustaceans",
            ],
        },
        history: living(
            "(Linnaeus, 1758)",
            &["Its impact-resistant club has inspired research into tough, crack-resistant materials"],
        ),
    },
    Animal {
        common_name: "Antarctic krill",
        aliases: &["krill"],
        taxonomy: animalia("Arthropoda", "Malacostraca", "Euphausiacea", "Euphausiidae", "Euphausia", "Euphausia superba"),
        physical: Physical {
            length_cm: r(5.0, 6.0),
            length_type: LengthType::Body,
            weight_kg: Some(r(0.001, 0.002)),
            lifespan_years: Some(r(5.0, 6.0)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 10,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Gills,
            eyes: eyes(2, EyeKind::Compound, "Large black compound eyes"),
        },
        traits: Traits {
            diet: Diet::FilterFeeder,
            habitat: "The Southern Ocean around Antarctica",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Swim],
            notable: &[
                "Possibly the most abundant wild animal on Earth by total weight, hundreds of millions of tonnes",
                "Swarms can be so dense that they colour the sea",
                "Food for whales, seals, penguins and fish: much of Antarctic life depends on it",
            ],
        },
        history: living(
            "Dana, 1850",
            &["Fishing for krill is managed by CCAMLR, an international body set up under the Antarctic Treaty system in 1982"],
        ),
    },
];
