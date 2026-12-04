mod amphibians;
mod birds;
mod dinosaurs;
mod fish;
pub mod insects;
mod invertebrates;
mod mammals;
mod reptiles;

use crate::animal::Animal;

/// Every animal in the database, grouped mammals, reptiles, dinosaurs, birds, amphibians, fish, invertebrates, insects.
pub fn all() -> impl Iterator<Item = &'static Animal> {
    mammals::ANIMALS
        .iter()
        .chain(reptiles::ANIMALS)
        .chain(dinosaurs::ANIMALS)
        .chain(birds::ANIMALS)
        .chain(amphibians::ANIMALS)
        .chain(fish::ANIMALS)
        .chain(invertebrates::ANIMALS)
        .chain(insects::ANIMALS)
}

/// Find an animal by common name, scientific name or alias (case-insensitive).
pub fn find(query: &str) -> Option<&'static Animal> {
    all().find(|a| a.is_called(query))
}

/// Animals whose taxonomy contains `value` at any rank (case-insensitive),
/// paired with the name of the rank that matched.
pub fn at_rank(value: &str) -> Vec<(&'static str, &'static Animal)> {
    let v = value.trim().to_lowercase();
    all()
        .filter_map(|a| {
            crate::taxonomy::RANKS
                .iter()
                .zip(a.taxonomy.ranks())
                .find(|(_, name)| name.to_lowercase() == v)
                .map(|(rank, _)| (*rank, a))
        })
        .collect()
}
