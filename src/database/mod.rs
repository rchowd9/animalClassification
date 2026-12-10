mod amphibians;
mod arachnids;
mod birds;
mod crustaceans;
pub mod dinosaurs;
mod fish;
pub mod insects;
mod invertebrates;
mod mammals;
mod marine_invertebrates;
mod molluscs;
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
        .chain(arachnids::ANIMALS)
        .chain(crustaceans::ANIMALS)
        .chain(molluscs::ANIMALS)
        .chain(marine_invertebrates::ANIMALS)
        .chain(insects::ANIMALS)
}

/// Animals whose names are close to `query`, best match first: for typos
/// such as "girafe" or "pengiun". Uses Jaro-Winkler similarity from `strsim`.
pub fn suggest(query: &str) -> Vec<&'static Animal> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let mut scored: Vec<(f64, &'static Animal)> = all()
        .map(|a| {
            let names = [a.common_name.to_lowercase(), a.taxonomy.species.to_lowercase()];
            let best = names
                .iter()
                .map(String::as_str)
                .chain(a.aliases.iter().copied())
                .map(|n| strsim::jaro_winkler(&q, n))
                .fold(0.0, f64::max);
            (best, a)
        })
        .filter(|(score, _)| *score >= 0.85)
        .collect();
    scored.sort_by(|x, y| y.0.total_cmp(&x.0));
    scored.into_iter().take(3).map(|(_, a)| a).collect()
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
