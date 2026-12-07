//! The taxonomy as a branching tree, and comparisons of two animals' lineages.
//!
//! The tree is built from the seven Linnaean ranks in the database, so it
//! shows how animals are grouped by rank rather than measured evolutionary
//! distances. `Comparison::note` points out where the two differ.

use crate::animal::Animal;
use crate::database;
use crate::taxonomy::RANKS;

/// One group in the tree: a kingdom, phylum, class... down to a species.
pub struct Node {
    /// 0 = kingdom ... 6 = species.
    pub depth: usize,
    pub name: &'static str,
    /// How many species in the database belong to this group.
    pub count: usize,
    /// Set on species (the leaves).
    pub animal: Option<&'static Animal>,
    pub children: Vec<Node>,
}

impl Node {
    pub fn rank(&self) -> &'static str {
        RANKS[self.depth]
    }
}

/// Every animal in the database as a tree, alphabetical at each rank.
pub fn tree() -> Vec<Node> {
    build(database::all().collect(), 0)
}

fn build(animals: Vec<&'static Animal>, depth: usize) -> Vec<Node> {
    let mut names: Vec<&'static str> = animals.iter().map(|a| a.taxonomy.ranks()[depth]).collect();
    names.sort_unstable();
    names.dedup();
    names
        .into_iter()
        .map(|name| {
            let members: Vec<&'static Animal> =
                animals.iter().copied().filter(|a| a.taxonomy.ranks()[depth] == name).collect();
            let count = members.len();
            if depth == RANKS.len() - 1 {
                Node { depth, name, count, animal: members.first().copied(), children: Vec::new() }
            } else {
                Node { depth, name, count, animal: None, children: build(members, depth + 1) }
            }
        })
        .collect()
}

/// Two animals' lineages side by side.
pub struct Comparison {
    pub a: &'static Animal,
    pub b: &'static Animal,
    /// How many ranks they share, counting from kingdom (7 = the same species).
    pub shared: usize,
}

impl Comparison {
    pub fn new(a: &'static Animal, b: &'static Animal) -> Comparison {
        let (ra, rb) = (a.taxonomy.ranks(), b.taxonomy.ranks());
        let shared = (0..RANKS.len()).take_while(|&i| ra[i] == rb[i]).count();
        Comparison { a, b, shared }
    }

    pub fn same(&self) -> bool {
        self.shared == RANKS.len()
    }

    /// The most specific group both belong to: (rank, name).
    pub fn common_ancestor(&self) -> Option<(&'static str, &'static str)> {
        self.shared.checked_sub(1).map(|i| (RANKS[i], self.a.taxonomy.ranks()[i]))
    }

    /// The rank where the lineages part, with each animal's group there.
    pub fn split(&self) -> Option<(&'static str, &'static str, &'static str)> {
        (!self.same()).then(|| {
            let i = self.shared;
            (RANKS[i], self.a.taxonomy.ranks()[i], self.b.taxonomy.ranks()[i])
        })
    }

    /// How many animals in the database share the common ancestor's group.
    pub fn relatives(&self) -> usize {
        let Some(i) = self.shared.checked_sub(1) else { return 0 };
        let group = self.a.taxonomy.ranks()[i];
        database::all().filter(|x| x.taxonomy.ranks()[i] == group).count()
    }

    /// Where the Linnaean ranks give a misleading picture of evolution.
    pub fn note(&self) -> Option<&'static str> {
        let is_dinosaur = |x: &Animal| {
            x.taxonomy.class == "Reptilia" && matches!(x.taxonomy.order, "Saurischia" | "Ornithischia")
        };
        let is_croc = |x: &Animal| x.taxonomy.order == "Crocodylia";
        let is_bird = |x: &Animal| x.taxonomy.class == "Aves";
        let pair = |f: &dyn Fn(&Animal) -> bool, g: &dyn Fn(&Animal) -> bool| {
            (f(self.a) && g(self.b)) || (g(self.a) && f(self.b))
        };
        if pair(&is_bird, &is_dinosaur) {
            Some(
                "Birds are living dinosaurs: they evolved from small, feathered meat-eating dinosaurs \
                 (theropods). Traditional ranks put birds (Aves) and dinosaurs (Reptilia) in different \
                 classes, so this tree shows them splitting at class. In an evolutionary family tree, \
                 birds sit inside the dinosaurs.",
            )
        } else if pair(&is_bird, &is_croc) {
            Some(
                "Crocodiles are birds' closest living relatives. Both are archosaurs, a group that also \
                 includes the dinosaurs. Traditional ranks put them in different classes, so this tree \
                 can't show how close they are.",
            )
        } else if pair(&is_dinosaur, &|x: &Animal| x.taxonomy.class == "Reptilia" && !is_dinosaur(x)) {
            Some(
                "\"Reptilia\" in traditional ranks lumps dinosaurs together with lizards, snakes, turtles \
                 and crocodiles. In evolutionary terms, dinosaurs are closer to crocodiles and birds than \
                 to lizards and snakes.",
            )
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count_leaves(nodes: &[Node]) -> usize {
        nodes.iter().map(|n| if n.children.is_empty() { 1 } else { count_leaves(&n.children) }).sum()
    }

    fn check_counts(nodes: &[Node]) {
        for n in nodes {
            if n.children.is_empty() {
                assert_eq!(n.depth, 6, "{} stops before species", n.name);
                assert!(n.animal.is_some());
            } else {
                assert_eq!(n.count, n.children.iter().map(|c| c.count).sum::<usize>(), "{}", n.name);
                check_counts(&n.children);
            }
        }
    }

    #[test]
    fn tree_holds_every_animal_once() {
        let t = tree();
        assert_eq!(t.len(), 1, "everything is in kingdom Animalia");
        assert_eq!(t[0].count, database::all().count());
        assert_eq!(count_leaves(&t), database::all().count(), "two animals share a scientific name");
        check_counts(&t);
    }

    fn compare(a: &str, b: &str) -> Comparison {
        Comparison::new(database::find(a).unwrap(), database::find(b).unwrap())
    }

    #[test]
    fn shared_ancestors_and_splits() {
        let c = compare("dog", "lion");
        assert_eq!(c.shared, 4);
        assert_eq!(c.common_ancestor(), Some(("Order", "Carnivora")));
        assert_eq!(c.split(), Some(("Family", "Canidae", "Felidae")));
        assert!(c.relatives() >= 2);

        let c = compare("Nile crocodile", "Saltwater crocodile");
        assert_eq!(c.common_ancestor(), Some(("Genus", "Crocodylus")));

        let c = compare("Blue whale", "Whale shark");
        assert_eq!(c.common_ancestor(), Some(("Phylum", "Chordata")));

        let c = compare("Human", "Common octopus");
        assert_eq!(c.common_ancestor(), Some(("Kingdom", "Animalia")));
        assert_eq!(c.split().map(|s| s.0), Some("Phylum"));

        let c = compare("lion", "lion");
        assert!(c.same());
        assert_eq!(c.split(), None);
    }

    #[test]
    fn notes_flag_where_ranks_mislead() {
        assert!(compare("Tyrannosaurus rex", "Bald eagle").note().unwrap().contains("living dinosaurs"));
        assert!(compare("Ostrich", "Nile crocodile").note().unwrap().contains("closest living relatives"));
        assert!(compare("Triceratops", "King cobra").note().is_some());
        assert!(compare("dog", "lion").note().is_none());
    }
}
