use crate::animal::Animal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facet {
    pub slug: &'static str,
    pub label: &'static str,
}

pub const REGIONS: &[Facet] = &[
    Facet {
        slug: "africa",
        label: "Africa",
    },
    Facet {
        slug: "asia",
        label: "Asia",
    },
    Facet {
        slug: "europe",
        label: "Europe",
    },
    Facet {
        slug: "north-america",
        label: "North America",
    },
    Facet {
        slug: "central-america",
        label: "Central America",
    },
    Facet {
        slug: "south-america",
        label: "South America",
    },
    Facet {
        slug: "oceania",
        label: "Oceania",
    },
    Facet {
        slug: "polar-regions",
        label: "Polar regions",
    },
    Facet {
        slug: "worldwide",
        label: "Worldwide / multiple regions",
    },
];

pub const HABITATS: &[Facet] = &[
    Facet {
        slug: "forest",
        label: "Forests and woodlands",
    },
    Facet {
        slug: "grassland",
        label: "Grasslands and savannas",
    },
    Facet {
        slug: "desert",
        label: "Deserts and drylands",
    },
    Facet {
        slug: "freshwater",
        label: "Freshwater",
    },
    Facet {
        slug: "marine",
        label: "Marine and ocean",
    },
    Facet {
        slug: "coastal",
        label: "Coastal",
    },
    Facet {
        slug: "wetland",
        label: "Wetlands",
    },
    Facet {
        slug: "islands",
        label: "Islands",
    },
    Facet {
        slug: "caves",
        label: "Caves",
    },
    Facet {
        slug: "human-associated",
        label: "Human-associated",
    },
];

pub fn animal_matches_region(animal: &Animal, slug: &str) -> bool {
    let text = animal.traits.habitat.to_lowercase();
    let has = |phrases: &[&str]| phrases.iter().any(|phrase| text.contains(phrase));

    match slug {
        "africa" => has(&["africa", "african", "sahara"]),
        "asia" => has(&[
            "asia",
            "asian",
            "india",
            "china",
            "mongolia",
            "japan",
            "indonesia",
        ]),
        "europe" => has(&["europe", "european", "mediterranean", "slovenia", "bosnia"]),
        "north-america" => has(&[
            "north america",
            "north american",
            "united states",
            "canada",
            "alaska",
            "mexico",
        ]),
        "central-america" => has(&[
            "central america",
            "central and south america",
            "mexico",
            "panama",
            "costa rica",
        ]),
        "south-america" => has(&[
            "south america",
            "south american",
            "amazon",
            "orinoco",
            "colombia",
            "ecuador",
            "brazil",
            "peru",
        ]),
        "oceania" => has(&["australia", "tasmania", "new zealand", "pacific islands"]),
        "polar-regions" => has(&["antarctica", "antarctic", "arctic"]),
        "worldwide" => has(&[
            "worldwide",
            "all major oceans",
            "every continent",
            "all continents",
            "oceans worldwide",
        ]),
        _ => false,
    }
}

pub fn animal_matches_habitat(animal: &Animal, slug: &str) -> bool {
    let text = animal.traits.habitat.to_lowercase();
    let has = |phrases: &[&str]| phrases.iter().any(|phrase| text.contains(phrase));

    match slug {
        "forest" => has(&["forest", "woodland", "rainforest", "jungle", "woodland"]),
        "grassland" => has(&[
            "grassland",
            "grasslands",
            "savanna",
            "meadow",
            "plains",
            "steppe",
        ]),
        "desert" => has(&["desert", "dryland", "dry lands", "arid"]),
        "freshwater" => has(&[
            "river",
            "rivers",
            "lake",
            "lakes",
            "pond",
            "ponds",
            "stream",
            "streams",
            "freshwater",
        ]),
        "marine" => has(&[
            "ocean",
            "oceans",
            "marine",
            "sea",
            "seas",
            "reef",
            "coastal waters",
            "coral",
        ]),
        "coastal" => has(&[
            "coast",
            "coastal",
            "shore",
            "shores",
            "estuary",
            "estuaries",
            "mangrove",
        ]),
        "wetland" => has(&[
            "marsh", "marshes", "swamp", "swamps", "wetland", "wetlands", "flooded",
        ]),
        "islands" => has(&["island", "islands", "galápagos", "galapagos"]),
        "caves" => has(&["cave", "caves"]),
        "human-associated" => has(&[
            "people",
            "human",
            "buildings",
            "sewers",
            "gardens",
            "farmland",
            "aquariums",
            "introduced",
        ]),
        _ => false,
    }
}

pub fn facet(slugs: &'static [Facet], slug: &str) -> Option<&'static Facet> {
    slugs.iter().find(|f| f.slug == slug)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_location_descriptions_map_to_broad_facets() {
        let axolotl = crate::database::find("axolotl").unwrap();
        assert!(animal_matches_region(axolotl, "north-america"));
        assert!(animal_matches_habitat(axolotl, "freshwater"));

        let monarch = crate::database::find("monarch butterfly").unwrap();
        assert!(animal_matches_region(monarch, "north-america"));
    }

    #[test]
    fn unsupported_or_unknown_facets_do_not_match() {
        let dog = crate::database::find("dog").unwrap();
        assert!(!animal_matches_region(dog, "unknown-region"));
        assert!(!animal_matches_habitat(dog, "unknown-habitat"));
    }
}
