//! Molluscs: octopuses, squids, snails and their relatives.

use crate::animal::Animal;
use crate::physical::*;
use crate::taxonomy::animalia;
use crate::history::*;
use crate::traits::*;

pub static ANIMALS: &[Animal] = &[
    Animal {
        common_name: "Common octopus",
        aliases: &["octopus"],
        taxonomy: animalia("Mollusca", "Cephalopoda", "Octopoda", "Octopodidae", "Octopus", "Octopus vulgaris"),
        physical: Physical {
            length_cm: r(30.0, 100.0),
            length_type: LengthType::Body,
            weight_kg: Some(r(3.0, 10.0)),
            lifespan_years: Some(r(1.0, 2.0)),
            covering: Covering::SoftSkin,
            skeleton: Skeleton::Hydrostatic,
            legs: 0,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Gills,
            eyes: eyes(2, EyeKind::Lens, "Large lens eyes that evolved separately from ours; sees polarised light but is likely colour-blind"),
        },
        traits: Traits {
            diet: Diet::Carnivore,
            habitat: "Rocky coasts and reefs of warm and temperate seas",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Crawl, Movement::Swim, Movement::JetPropulsion],
            notable: &[
                "Has eight arms, three hearts and blue blood",
                "Changes colour and skin texture in a fraction of a second",
                "Breathes with gills but has no backbone, so it is an invertebrate, not a fish",
            ],
        },
        history: living(
            "Cuvier, 1797",
            &[
                "Aristotle described octopuses in detail more than 2,300 years ago",
                "In 2010 the European Union gave octopuses and other cephalopods the same protection in research as vertebrates",
            ],
        ),
    },
    Animal {
        common_name: "Garden snail",
        aliases: &["snail"],
        taxonomy: animalia("Mollusca", "Gastropoda", "Stylommatophora", "Helicidae", "Cornu", "Cornu aspersum"),
        physical: Physical {
            length_cm: r(2.5, 4.5),
            length_type: LengthType::Shell,
            weight_kg: None,
            lifespan_years: Some(r(2.0, 5.0)),
            covering: Covering::SoftSkin,
            skeleton: Skeleton::Hydrostatic,
            legs: 0,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Lungs,
            eyes: eyes(2, EyeKind::Simple, "Simple eyes on the tips of its long tentacles; sees little more than light, dark and blurry shapes"),
        },
        traits: Traits {
            diet: Diet::Herbivore,
            habitat: "Gardens and woodland worldwide; native to the Mediterranean",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Crawl],
            notable: &[
                "Carries a coiled shell and breathes air through a single lung",
                "Glides on one muscular foot over a layer of slime",
                "Every snail is both male and female (a hermaphrodite)",
            ],
        },
        history: living(
            "(Müller, 1774)",
            &[
                "People have eaten snails since prehistoric times; the Romans farmed them in special enclosures",
                "Spread around the world with European settlers, sometimes on purpose as food",
            ],
        ),
    },
    Animal {
        common_name: "Giant squid",
        aliases: &["architeuthis"],
        taxonomy: animalia("Mollusca", "Cephalopoda", "Oegopsida", "Architeuthidae", "Architeuthis", "Architeuthis dux"),
        physical: Physical {
            length_cm: r(1000.0, 1300.0),
            length_type: LengthType::Body,
            weight_kg: Some(r(150.0, 275.0)),
            lifespan_years: None,
            covering: Covering::SoftSkin,
            skeleton: Skeleton::Hydrostatic,
            legs: 0,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Gills,
            eyes: eyes(2, EyeKind::Lens, "Eyes about 27 cm across, the size of a dinner plate and among the largest of any animal"),
        },
        traits: Traits {
            diet: Diet::Carnivore,
            habitat: "Deep waters of all major oceans, about 300 to 1,000 m down",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Swim, Movement::JetPropulsion],
            notable: &[
                "Eight arms plus two long feeding tentacles lined with toothed suckers",
                "Probably the source of sailors' legends of the kraken",
                "Sperm whales hunt it: their skin often carries sucker scars",
            ],
        },
        history: living(
            "Steenstrup, 1857",
            &[
                "Japanese scientists took the first photographs of a live giant squid in the deep sea in 2004",
                "Filmed alive in its deep-sea home for the first time in 2012, off Japan",
            ],
        ),
    },
    Animal {
        common_name: "Scaly-foot snail",
        aliases: &["scaly-foot gastropod", "sea pangolin"],
        taxonomy: animalia("Mollusca", "Gastropoda", "Neomphalida", "Peltospiridae", "Chrysomallon", "Chrysomallon squamiferum"),
        physical: Physical {
            length_cm: r(2.0, 4.5),
            length_type: LengthType::Shell,
            weight_kg: None,
            lifespan_years: None,
            covering: Covering::SoftSkin,
            skeleton: Skeleton::Hydrostatic,
            legs: 0,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Gills,
            eyes: eyes(0, EyeKind::NoEyes, "No eyes: it lives in total darkness at deep-sea vents"),
        },
        traits: Traits {
            diet: Diet::Symbiotic,
            habitat: "Hydrothermal vents 2,400 to 2,900 m deep in the Indian Ocean",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Crawl],
            notable: &[
                "The only animal known to build armour from iron: its shell and foot scales contain iron sulfides",
                "Lives off bacteria growing inside an enlarged gland in its throat",
                "Its foot is covered in hundreds of overlapping scales, like a pangolin",
            ],
        },
        history: living(
            "Chen, Linse, Copley & Rogers, 2015",
            &[
                "Found at deep-sea vents in 1999 and formally named in 2015",
                "In 2019 it became the first species listed as Endangered because of the threat of deep-sea mining",
            ],
        ),
    },
    Animal {
        common_name: "Chambered nautilus",
        aliases: &["nautilus"],
        taxonomy: animalia("Mollusca", "Cephalopoda", "Nautilida", "Nautilidae", "Nautilus", "Nautilus pompilius"),
        physical: Physical {
            length_cm: r(15.0, 20.0),
            length_type: LengthType::Shell,
            weight_kg: None,
            lifespan_years: Some(r(15.0, 20.0)),
            covering: Covering::SoftSkin,
            skeleton: Skeleton::Hydrostatic,
            legs: 0,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Gills,
            eyes: eyes(2, EyeKind::Simple, "Pinhole eyes with no lens, open to the sea, working like a pinhole camera"),
        },
        traits: Traits {
            diet: Diet::Carnivore,
            habitat: "Deep coral reef slopes of the western Pacific and Indian oceans, from the Philippines to Australia",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Swim, Movement::JetPropulsion],
            notable: &[
                "Has around 90 small tentacles with no suckers",
                "Floats up and down by changing the gas and liquid in the chambers of its shell",
                "A 'living fossil': shelled relatives of the nautilus go back about 500 million years",
            ],
        },
        history: living(
            "Linnaeus, 1758",
            &["Overfishing for its shell led to international trade controls under CITES in 2016"],
        ),
    },
];
