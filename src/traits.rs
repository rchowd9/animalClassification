#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Diet {
    Carnivore,
    Herbivore,
    Omnivore,
    Insectivore,
    FilterFeeder,
    Detritivore,
    Fungivore,
    Bloodsucker,
}

impl Diet {
    pub fn label(&self) -> &'static str {
        match self {
            Diet::Carnivore => "Carnivore (eats other animals)",
            Diet::Herbivore => "Herbivore (eats plants)",
            Diet::Omnivore => "Omnivore (eats plants and animals)",
            Diet::Insectivore => "Insectivore (eats insects)",
            Diet::FilterFeeder => "Filter feeder (strains tiny food from water)",
            Diet::Detritivore => "Detritivore (eats dead plant matter)",
            Diet::Fungivore => "Fungivore (eats fungi)",
            Diet::Bloodsucker => "Parasite (drinks the blood of a host animal)",
        }
    }
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reproduction {
    LiveBirth,
    HardShelledEggs,
    LeatheryEggs,
    SoftEggsInWater,
    Eggs,
    Cocoons,
}

impl Reproduction {
    pub fn label(&self) -> &'static str {
        match self {
            Reproduction::LiveBirth => "Gives birth to live young",
            Reproduction::HardShelledEggs => "Lays hard-shelled eggs",
            Reproduction::LeatheryEggs => "Lays leathery-shelled eggs",
            Reproduction::SoftEggsInWater => "Lays soft, shell-less eggs in water",
            Reproduction::Eggs => "Lays eggs",
            Reproduction::Cocoons => "Lays eggs inside cocoons",
        }
    }
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Movement {
    Walk,
    Run,
    Climb,
    Swim,
    Fly,
    Hop,
    Slither,
    Burrow,
    JetPropulsion,
    Drift,
    Crawl,
}

impl Movement {
    pub fn label(&self) -> &'static str {
        match self {
            Movement::Walk => "walking",
            Movement::Run => "running",
            Movement::Climb => "climbing",
            Movement::Swim => "swimming",
            Movement::Fly => "flying",
            Movement::Hop => "hopping",
            Movement::Slither => "slithering",
            Movement::Burrow => "burrowing",
            Movement::JetPropulsion => "jet propulsion",
            Movement::Drift => "drifting with currents",
            Movement::Crawl => "crawling",
        }
    }
}

/// How an animal lives.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq)]
pub struct Traits {
    pub diet: Diet,
    pub habitat: &'static str,
    pub reproduction: Reproduction,
    pub feeds_milk: bool,
    pub movement: &'static [Movement],
    pub notable: &'static [&'static str],
}
