/// The seven main Linnaean ranks, from broadest to most specific.
pub const RANKS: [&str; 7] = ["Kingdom", "Phylum", "Class", "Order", "Family", "Genus", "Species"];

/// Where an animal sits in the tree of life.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Taxonomy {
    pub kingdom: &'static str,
    pub phylum: &'static str,
    pub class: &'static str,
    pub order: &'static str,
    pub family: &'static str,
    pub genus: &'static str,
    /// The full two-part scientific name, e.g. "Buteo jamaicensis".
    pub species: &'static str,
}

/// Build a taxonomy in kingdom Animalia (every entry in this project is an animal).
pub const fn animalia(
    phylum: &'static str,
    class: &'static str,
    order: &'static str,
    family: &'static str,
    genus: &'static str,
    species: &'static str,
) -> Taxonomy {
    Taxonomy { kingdom: "Animalia", phylum, class, order, family, genus, species }
}

impl Taxonomy {
    /// The seven rank values in order, kingdom first.
    pub fn ranks(&self) -> [&'static str; 7] {
        [self.kingdom, self.phylum, self.class, self.order, self.family, self.genus, self.species]
    }

    /// The everyday group this taxonomy falls into.
    ///
    /// "Invertebrate" is any phylum other than Chordata. "Fish" spans several
    /// taxonomic classes (sharks and bony fish are different classes).
    pub fn group(&self) -> &'static str {
        if self.phylum != "Chordata" {
            return "Invertebrate";
        }
        match self.class {
            "Mammalia" => "Mammal",
            "Aves" => "Bird",
            "Reptilia" => "Reptile",
            "Amphibia" => "Amphibian",
            "Actinopterygii" | "Chondrichthyes" | "Sarcopterygii" | "Myxini" | "Petromyzontida" => "Fish",
            _ => "Unknown",
        }
    }
}
