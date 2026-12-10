//! Arachnids: spiders, scorpions and their relatives.

use crate::animal::Animal;
use crate::physical::*;
use crate::taxonomy::animalia;
use crate::history::*;
use crate::traits::*;

pub static ANIMALS: &[Animal] = &[
    Animal {
        common_name: "Goliath birdeater",
        aliases: &["tarantula", "spider"],
        taxonomy: animalia("Arthropoda", "Arachnida", "Araneae", "Theraphosidae", "Theraphosa", "Theraphosa blondi"),
        physical: Physical {
            length_cm: r(10.0, 13.0),
            length_type: LengthType::Body,
            weight_kg: Some(r(0.15, 0.175)),
            lifespan_years: Some(r(15.0, 25.0)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 8,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::BookLungs,
            eyes: eyes(8, EyeKind::Simple, "Eight eyes but very poor sight; it senses the world mainly through vibrations"),
        },
        traits: Traits {
            diet: Diet::Carnivore,
            habitat: "Rainforest floors of northern South America",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Walk, Movement::Burrow],
            notable: &[
                "The heaviest spider in the world, with a leg span of up to about 30 cm",
                "Despite the name it rarely eats birds; it mostly eats insects, worms and frogs",
                "Flicks irritating hairs off its abdomen to defend itself",
                "Females live for decades; males usually only a few years",
            ],
        },
        history: living(
            "(Latreille, 1804)",
            &[
                "Named after an engraving from 1705 by Maria Sibylla Merian showing a tarantula eating a hummingbird",
            ],
        ),
    },
    Animal {
        common_name: "Darwin's bark spider",
        aliases: &["bark spider"],
        taxonomy: animalia("Arthropoda", "Arachnida", "Araneae", "Araneidae", "Caerostris", "Caerostris darwini"),
        physical: Physical {
            length_cm: r(0.6, 2.2),
            length_type: LengthType::Body,
            weight_kg: None,
            lifespan_years: None,
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 8,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::BookLungs,
            eyes: eyes(8, EyeKind::Simple, "Eight simple eyes; like most orb weavers it relies on feeling vibrations in its web"),
        },
        traits: Traits {
            diet: Diet::Insectivore,
            habitat: "Rainforest rivers and lakes of Madagascar, off the coast of Africa",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Walk, Movement::Climb],
            notable: &[
                "Spins the largest orb webs known, hung right across rivers on bridge lines up to 25 m long",
                "Its silk is among the toughest materials known, around ten times tougher than Kevlar",
                "Females are several times bigger than males",
            ],
        },
        history: living(
            "Kuntner & Agnarsson, 2010",
            &[
                "Named after Charles Darwin, 150 years after On the Origin of Species was published",
                "Its giant river-spanning webs catch insects such as mayflies and dragonflies flying over the water",
            ],
        ),
    },
    Animal {
        common_name: "Emperor scorpion",
        aliases: &["scorpion"],
        taxonomy: animalia("Arthropoda", "Arachnida", "Scorpiones", "Scorpionidae", "Pandinus", "Pandinus imperator"),
        physical: Physical {
            length_cm: r(15.0, 20.0),
            length_type: LengthType::Body,
            weight_kg: Some(r(0.025, 0.035)),
            lifespan_years: Some(r(6.0, 8.0)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 8,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::BookLungs,
            eyes: eyes(8, EyeKind::Simple, "Poor eyesight from two eyes on top and small eyes at the sides; it feels for prey with sensitive hairs"),
        },
        traits: Traits {
            diet: Diet::Insectivore,
            habitat: "Rainforests and savannas of West Africa",
            reproduction: Reproduction::LiveBirth,
            feeds_milk: false,
            movement: &[Movement::Walk, Movement::Burrow],
            notable: &[
                "Glows blue-green under ultraviolet light, like all scorpions",
                "Its sting is mild, roughly like a bee's; it relies mostly on its big pincers",
                "Mothers give birth to live young and carry them on their backs",
            ],
        },
        history: living(
            "(C. L. Koch, 1842)",
            &["Popular in the pet trade, so international trade has been controlled under CITES since 1995"],
        ),
    },
];
