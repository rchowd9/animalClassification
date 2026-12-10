//! Insects: the different types (orders) of insect, and an example species of each.
//!
//! Insects are invertebrates in phylum Arthropoda, class Insecta. Every adult
//! insect has six legs, a body in three parts (head, thorax, abdomen), one pair
//! of antennae and an exoskeleton. Most also have wings.

use crate::animal::Animal;
use crate::physical::*;
use crate::taxonomy::animalia;
use crate::history::*;
use crate::traits::*;

/// How an insect grows from egg to adult.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metamorphosis {
    /// Egg, larva, pupa, adult: the young look nothing like the adult.
    Complete,
    /// Egg, nymph, adult: the young look like small wingless adults.
    Incomplete,
}

impl Metamorphosis {
    pub fn label(&self) -> &'static str {
        match self {
            Metamorphosis::Complete => "Complete: egg → larva → pupa → adult",
            Metamorphosis::Incomplete => "Incomplete: egg → nymph → adult",
        }
    }
}

/// One type (order) of insect.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq)]
pub struct InsectOrder {
    /// The scientific order name, matching `Taxonomy::order`.
    pub order: &'static str,
    /// Everyday name, e.g. "Beetles".
    pub name: &'static str,
    pub metamorphosis: Metamorphosis,
    /// Roughly how many species have been described.
    pub species: &'static str,
    /// What sets this type of insect apart.
    pub features: &'static [&'static str],
}

pub static ORDERS: &[InsectOrder] = &[
    InsectOrder {
        order: "Coleoptera",
        name: "Beetles",
        metamorphosis: Metamorphosis::Complete,
        species: "about 400,000",
        features: &[
            "Hard front wings (elytra) close over the flying wings like a shell",
            "Chewing mouthparts",
            "The biggest order of animals: roughly one in four known animal species is a beetle",
        ],
    },
    InsectOrder {
        order: "Lepidoptera",
        name: "Butterflies and moths",
        metamorphosis: Metamorphosis::Complete,
        species: "about 180,000",
        features: &[
            "Wings covered in tiny overlapping scales",
            "Adults sip nectar through a coiled, straw-like tongue (proboscis)",
            "Larvae are caterpillars that chew leaves",
        ],
    },
    InsectOrder {
        order: "Diptera",
        name: "Flies, mosquitoes and gnats",
        metamorphosis: Metamorphosis::Complete,
        species: "about 160,000",
        features: &[
            "Only one pair of flying wings",
            "The back wings are reduced to tiny balancing knobs (halteres)",
            "Larvae are legless maggots or wrigglers",
        ],
    },
    InsectOrder {
        order: "Hymenoptera",
        name: "Bees, wasps and ants",
        metamorphosis: Metamorphosis::Complete,
        species: "about 150,000",
        features: &[
            "Two pairs of wings hooked together in flight (worker ants are wingless)",
            "A narrow 'waist' between thorax and abdomen",
            "Many live in colonies; the sting is a modified egg-laying tube",
        ],
    },
    InsectOrder {
        order: "Hemiptera",
        name: "True bugs (cicadas, aphids, shield bugs)",
        metamorphosis: Metamorphosis::Incomplete,
        species: "about 80,000",
        features: &[
            "Piercing, sucking mouthparts used like a straw",
            "Most drink plant sap; a few drink blood",
            "Strictly, only this order are 'bugs'",
        ],
    },
    InsectOrder {
        order: "Orthoptera",
        name: "Grasshoppers, crickets and locusts",
        metamorphosis: Metamorphosis::Incomplete,
        species: "about 29,000",
        features: &[
            "Big, powerful back legs for jumping",
            "Many 'sing' by rubbing legs or wings together",
            "Chewing mouthparts; most eat plants",
        ],
    },
    InsectOrder {
        order: "Blattodea",
        name: "Cockroaches and termites",
        metamorphosis: Metamorphosis::Incomplete,
        species: "about 7,500",
        features: &[
            "Flat bodies and long antennae",
            "Termites are social cockroaches that live in huge colonies",
            "Can digest tough material such as wood with help from gut microbes",
        ],
    },
    InsectOrder {
        order: "Odonata",
        name: "Dragonflies and damselflies",
        metamorphosis: Metamorphosis::Incomplete,
        species: "about 6,000",
        features: &[
            "Huge eyes and four wings that move independently",
            "Expert hunters that catch insects in mid-air",
            "Young (nymphs) live underwater and breathe with gills",
        ],
    },
    InsectOrder {
        order: "Phasmatodea",
        name: "Stick and leaf insects",
        metamorphosis: Metamorphosis::Incomplete,
        species: "about 3,000",
        features: &[
            "Camouflaged to look like twigs or leaves",
            "Plant-eaters that are mostly active at night",
            "Many species can reproduce without males",
        ],
    },
    InsectOrder {
        order: "Siphonaptera",
        name: "Fleas",
        metamorphosis: Metamorphosis::Complete,
        species: "about 2,500",
        features: &[
            "Wingless, with bodies flattened from side to side",
            "Huge back legs for jumping onto hosts",
            "Adults drink the blood of mammals and birds",
        ],
    },
    InsectOrder {
        order: "Mantodea",
        name: "Mantises",
        metamorphosis: Metamorphosis::Incomplete,
        species: "about 2,400",
        features: &[
            "Spiky front legs that fold up to grab prey",
            "A triangular head that can turn to look over its shoulder",
            "Ambush hunters that wait perfectly still",
        ],
    },
];

/// The insect type (order) an animal belongs to, if it is an insect.
pub fn order_of(a: &Animal) -> Option<&'static InsectOrder> {
    ORDERS.iter().find(|o| o.order == a.taxonomy.order && a.taxonomy.class == "Insecta")
}

pub static ANIMALS: &[Animal] = &[
    Animal {
        common_name: "Seven-spot ladybird",
        aliases: &["ladybird", "ladybug", "seven-spot ladybug"],
        taxonomy: animalia("Arthropoda", "Insecta", "Coleoptera", "Coccinellidae", "Coccinella", "Coccinella septempunctata"),
        physical: Physical {
            length_cm: r(0.7, 1.0),
            length_type: LengthType::Body,
            weight_kg: None,
            lifespan_years: Some(r(0.5, 1.0)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 6,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Tracheae,
            eyes: eyes(2, EyeKind::Compound, "Two compound eyes; it finds aphids partly by sight and partly by smell"),
        },
        traits: Traits {
            diet: Diet::Insectivore,
            habitat: "Gardens, fields and hedgerows across Europe and Asia; introduced to North America",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Walk, Movement::Fly],
            notable: &[
                "A single ladybird can eat thousands of aphids in its life, which makes it a gardener's friend",
                "Its bright red and black colours warn birds that it tastes foul",
                "When threatened it oozes bitter yellow fluid from its leg joints ('reflex bleeding')",
            ],
        },
        history: living(
            "Linnaeus, 1758",
            &[
                "The 'lady' is the Virgin Mary: medieval farmers credited the beetles with saving their crops from pests",
                "Deliberately released in North America from the 1950s onward to control aphids",
            ],
        ),
    },
    Animal {
        common_name: "Monarch butterfly",
        aliases: &["monarch", "butterfly"],
        taxonomy: animalia("Arthropoda", "Insecta", "Lepidoptera", "Nymphalidae", "Danaus", "Danaus plexippus"),
        physical: Physical {
            length_cm: r(8.9, 10.2),
            length_type: LengthType::Wingspan,
            weight_kg: Some(r(0.00027, 0.00075)),
            lifespan_years: Some(r(0.05, 0.75)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 4,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Tracheae,
            eyes: eyes(2, EyeKind::Compound, "Compound eyes that see ultraviolet, helping it find flowers"),
        },
        traits: Traits {
            diet: Diet::Herbivore,
            habitat: "North America; eastern monarchs spend the winter in the mountains of central Mexico",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Fly, Movement::Walk],
            notable: &[
                "Migrates up to about 4,000 km to winter in Mexico, a trip no single butterfly makes twice",
                "Caterpillars eat milkweed and store its toxins, making the adults poisonous to birds",
                "Walks on four legs; its front pair are tiny and held folded against its body",
                "Summer adults live a few weeks; the migrating generation lives up to about nine months",
            ],
        },
        history: living(
            "(Linnaeus, 1758)",
            &[
                "Scientists only found its winter forests in Mexico in 1975, after decades of searching by Fred Urquhart's team",
                "Its numbers have fallen sharply since the 1990s",
            ],
        ),
    },
    Animal {
        common_name: "House fly",
        aliases: &["housefly", "fly"],
        taxonomy: animalia("Arthropoda", "Insecta", "Diptera", "Muscidae", "Musca", "Musca domestica"),
        physical: Physical {
            length_cm: r(0.6, 0.7),
            length_type: LengthType::Body,
            weight_kg: None,
            lifespan_years: Some(r(15.0 / 365.0, 30.0 / 365.0)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 6,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Tracheae,
            eyes: eyes(5, EyeKind::CompoundAndSimple, "Thousands of lenses in each compound eye give almost all-round vision and very fast reactions"),
        },
        traits: Traits {
            diet: Diet::Omnivore,
            habitat: "Worldwide, wherever people live",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Fly, Movement::Walk],
            notable: &[
                "Tastes food with its feet",
                "Can't chew: it spits saliva onto food and sponges up the liquid",
                "In warm weather it can grow from egg to adult in about a week",
            ],
        },
        history: living(
            "Linnaeus, 1758",
            &[
                "Has lived alongside people since the first farming villages, spreading around the world with them",
            ],
        ),
    },
    Animal {
        common_name: "Western honey bee",
        aliases: &["bee", "honey bee", "honeybee"],
        taxonomy: animalia("Arthropoda", "Insecta", "Hymenoptera", "Apidae", "Apis", "Apis mellifera"),
        physical: Physical {
            length_cm: r(1.2, 1.5),
            length_type: LengthType::Body,
            weight_kg: Some(r(0.00008, 0.00012)),
            lifespan_years: Some(r(0.1, 0.5)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 6,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Tracheae,
            eyes: eyes(5, EyeKind::CompoundAndSimple, "Two compound eyes and three simple ones; it sees ultraviolet but not red"),
        },
        traits: Traits {
            diet: Diet::Herbivore,
            habitat: "Meadows, gardens and farmland worldwide; kept in hives",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Fly, Movement::Walk],
            notable: &[
                "Lives in colonies of tens of thousands with a single egg-laying queen",
                "Workers tell each other where flowers are with a 'waggle dance'",
                "Workers live a few weeks to a few months; a queen can live several years",
            ],
        },
        history: living(
            "Linnaeus, 1758",
            &[
                "Cave paintings in Spain show people collecting wild honey about 8,000 years ago",
                "Ancient Egyptians kept bees in clay hives more than 4,000 years ago",
            ],
        ),
    },
    Animal {
        common_name: "Leafcutter ant",
        aliases: &["ant", "leafcutter", "leaf-cutter ant"],
        taxonomy: animalia("Arthropoda", "Insecta", "Hymenoptera", "Formicidae", "Atta", "Atta cephalotes"),
        physical: Physical {
            length_cm: r(0.2, 1.6),
            length_type: LengthType::Body,
            weight_kg: None,
            lifespan_years: Some(r(0.1, 0.5)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 6,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Tracheae,
            eyes: eyes(2, EyeKind::Compound, "Small compound eyes; it relies mostly on smell and touch"),
        },
        traits: Traits {
            diet: Diet::Fungivore,
            habitat: "Rainforests of Central and South America",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Walk, Movement::Climb],
            notable: &[
                "Doesn't eat the leaves it cuts: it grows a fungus on them and eats the fungus",
                "A colony can hold millions of ants, all daughters of one queen",
                "Workers come in several sizes, each suited to its own job",
                "Workers live for months, but a queen can live for over ten years",
            ],
        },
        history: living(
            "(Linnaeus, 1758)",
            &[
                "Ants began farming fungus around 50 to 60 million years ago, long before humans farmed",
            ],
        ),
    },
    Animal {
        common_name: "Periodical cicada",
        aliases: &["cicada", "17-year cicada"],
        taxonomy: animalia("Arthropoda", "Insecta", "Hemiptera", "Cicadidae", "Magicicada", "Magicicada septendecim"),
        physical: Physical {
            length_cm: r(2.4, 3.3),
            length_type: LengthType::Body,
            weight_kg: None,
            lifespan_years: Some(r(17.0, 17.0)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 6,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Tracheae,
            eyes: eyes(5, EyeKind::CompoundAndSimple, "Bright red compound eyes plus three small simple eyes"),
        },
        traits: Traits {
            diet: Diet::Herbivore,
            habitat: "Deciduous forests of the eastern United States",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Fly, Movement::Walk, Movement::Burrow],
            notable: &[
                "Spends 17 years underground as a nymph, drinking sap from tree roots",
                "Millions emerge in the same few weeks, too many for predators to eat",
                "Males sing using drum-like organs (tymbals) on their abdomen",
            ],
        },
        history: living(
            "(Linnaeus, 1758)",
            &[
                "Early European settlers in America mistook mass emergences for biblical locust plagues, which is why cicadas are often called 'locusts'",
                "Each brood is numbered; Brood X, which includes this species, last emerged in 2021",
            ],
        ),
    },
    Animal {
        common_name: "Desert locust",
        aliases: &["locust", "grasshopper"],
        taxonomy: animalia("Arthropoda", "Insecta", "Orthoptera", "Acrididae", "Schistocerca", "Schistocerca gregaria"),
        physical: Physical {
            length_cm: r(6.0, 9.0),
            length_type: LengthType::Body,
            weight_kg: Some(r(0.0015, 0.003)),
            lifespan_years: Some(r(0.25, 0.5)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 6,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Tracheae,
            eyes: eyes(5, EyeKind::CompoundAndSimple, "Two compound eyes and three simple eyes, good at detecting motion"),
        },
        traits: Traits {
            diet: Diet::Herbivore,
            habitat: "Dry lands from West Africa across the Middle East to India",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Hop, Movement::Fly, Movement::Walk],
            notable: &[
                "When crowded, it changes colour and behaviour and starts to swarm",
                "A swarm can hold billions of locusts and travel over 100 km in a day",
                "Each one eats about its own weight in plants every day",
            ],
        },
        history: living(
            "(Forsskål, 1775)",
            &[
                "Locust plagues are recorded in ancient Egyptian writings and in the Bible",
                "An outbreak from 2019 to 2021 was the worst in Kenya for 70 years",
            ],
        ),
    },
    Animal {
        common_name: "American cockroach",
        aliases: &["cockroach", "roach"],
        taxonomy: animalia("Arthropoda", "Insecta", "Blattodea", "Blattidae", "Periplaneta", "Periplaneta americana"),
        physical: Physical {
            length_cm: r(3.0, 5.0),
            length_type: LengthType::Body,
            weight_kg: None,
            lifespan_years: Some(r(1.0, 2.0)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 6,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Tracheae,
            eyes: eyes(4, EyeKind::CompoundAndSimple, "Two compound eyes and two simple light-sensing spots; it prefers the dark"),
        },
        traits: Traits {
            diet: Diet::Omnivore,
            habitat: "Warm buildings and sewers worldwide; originally from Africa",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Run, Movement::Climb, Movement::Fly],
            notable: &[
                "Can run at about 1.5 m per second",
                "Can survive for about a week without its head",
                "Termites are in the same order: they are social cockroaches",
            ],
        },
        history: living(
            "(Linnaeus, 1758)",
            &[
                "Cockroach-like insects lived in the coal forests more than 300 million years ago",
                "Despite its name it came from Africa, probably reaching the Americas on ships in the 1600s",
            ],
        ),
    },
    Animal {
        common_name: "Emperor dragonfly",
        aliases: &["dragonfly"],
        taxonomy: animalia("Arthropoda", "Insecta", "Odonata", "Aeshnidae", "Anax", "Anax imperator"),
        physical: Physical {
            length_cm: r(7.0, 8.0),
            length_type: LengthType::Body,
            weight_kg: None,
            lifespan_years: Some(r(1.0, 2.0)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 6,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Tracheae,
            eyes: eyes(5, EyeKind::CompoundAndSimple, "Huge compound eyes, with tens of thousands of lenses each, see almost all the way around"),
        },
        traits: Traits {
            diet: Diet::Insectivore,
            habitat: "Ponds and lakes across Europe, Africa and western Asia",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Fly],
            notable: &[
                "Catches insects in mid-air and succeeds on most of its attacks",
                "Can hover and fly backwards, moving each of its four wings independently",
                "Spends one to two years underwater as a nymph, then lives only weeks as a flying adult",
            ],
        },
        history: living(
            "Leach, 1815",
            &[
                "Dragonfly relatives 300 million years ago, such as Meganeura, had wingspans of about 70 cm",
            ],
        ),
    },
    Animal {
        common_name: "Indian stick insect",
        aliases: &["stick insect", "walking stick"],
        taxonomy: animalia("Arthropoda", "Insecta", "Phasmatodea", "Lonchodidae", "Carausius", "Carausius morosus"),
        physical: Physical {
            length_cm: r(7.0, 10.0),
            length_type: LengthType::Body,
            weight_kg: None,
            lifespan_years: Some(r(0.5, 1.0)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 6,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Tracheae,
            eyes: eyes(2, EyeKind::Compound, "Small compound eyes; it is most active at night"),
        },
        traits: Traits {
            diet: Diet::Herbivore,
            habitat: "Native to southern India; a popular pet worldwide",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Walk, Movement::Climb],
            notable: &[
                "Looks like a twig and sways like one in the breeze to fool predators",
                "Almost all are female; their eggs hatch without mating (parthenogenesis)",
                "Young can regrow a lost leg the next time they moult",
            ],
        },
        history: living(
            "(Sinéty, 1901)",
            &[
                "Has been kept in schools and as a pet for more than a century, because it is easy to look after",
            ],
        ),
    },
    Animal {
        common_name: "Cat flea",
        aliases: &["flea"],
        taxonomy: animalia("Arthropoda", "Insecta", "Siphonaptera", "Pulicidae", "Ctenocephalides", "Ctenocephalides felis"),
        physical: Physical {
            length_cm: r(0.1, 0.3),
            length_type: LengthType::Body,
            weight_kg: None,
            lifespan_years: Some(r(0.15, 0.3)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 6,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Tracheae,
            eyes: eyes(2, EyeKind::Simple, "Two simple eyes that sense light; it finds hosts by warmth, vibration and breath"),
        },
        traits: Traits {
            diet: Diet::Bloodsucker,
            habitat: "Worldwide, on cats, dogs and other mammals",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Hop, Movement::Crawl],
            notable: &[
                "The most common flea on both cats and dogs",
                "Can jump about 100 times its own body length",
                "Its flat body and backward-pointing spines let it slip between hairs and grip on",
            ],
        },
        history: living(
            "(Bouché, 1835)",
            &[
                "A different flea, carried by rats, spread the plague bacteria behind the Black Death in the 1300s",
            ],
        ),
    },
    Animal {
        common_name: "European mantis",
        aliases: &["mantis", "praying mantis"],
        taxonomy: animalia("Arthropoda", "Insecta", "Mantodea", "Mantidae", "Mantis", "Mantis religiosa"),
        physical: Physical {
            length_cm: r(5.0, 7.5),
            length_type: LengthType::Body,
            weight_kg: None,
            lifespan_years: Some(r(0.5, 1.0)),
            covering: Covering::Exoskeleton,
            skeleton: Skeleton::Exoskeleton,
            legs: 4,
            body_temp: BodyTemp::ColdBlooded,
            breathing: Breathing::Tracheae,
            eyes: eyes(5, EyeKind::CompoundAndSimple, "The only insect known to see in 3D, judging distance before it strikes"),
        },
        traits: Traits {
            diet: Diet::Insectivore,
            habitat: "Meadows and grassland of Europe, Asia and Africa; introduced to North America",
            reproduction: Reproduction::Eggs,
            feeds_milk: false,
            movement: &[Movement::Walk, Movement::Climb, Movement::Fly],
            notable: &[
                "Walks on four legs and holds its spiked front pair folded, ready to strike",
                "Can turn its head about 180° to look over its shoulder",
                "Females sometimes eat the male during or after mating",
            ],
        },
        history: living(
            "(Linnaeus, 1758)",
            &[
                "'Mantis' is Greek for 'prophet', and 'religiosa' refers to its prayer-like pose",
                "It inspired the Praying Mantis style of Chinese kung fu",
            ],
        ),
    },
];
