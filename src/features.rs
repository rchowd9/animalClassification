/// The observable traits used to tell the six animal groups apart.
/// Each field answers one yes/no question the classifier can ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Features {
    /// Has a spine / backbone.
    pub backbone: bool,
    /// Has hair or fur, or feeds its young milk.
    pub hair_or_milk: bool,
    /// Has feathers.
    pub feathers: bool,
    /// Smooth, moist, scaleless skin and goes through metamorphosis (tadpole -> adult).
    pub moist_skin_metamorphosis: bool,
    /// Lives in water, breathes with gills its whole life and swims with fins.
    pub gills_and_fins: bool,
    /// Dry, scaly skin and breathes air with lungs.
    pub dry_scales_lungs: bool,
}

impl Features {
    /// An animal with no backbone and none of the other traits.
    pub const INVERTEBRATE: Features = Features {
        backbone: false,
        hair_or_milk: false,
        feathers: false,
        moist_skin_metamorphosis: false,
        gills_and_fins: false,
        dry_scales_lungs: false,
    };

    /// A backboned animal with none of the other traits set yet.
    /// Build on it with struct update syntax: `Features { feathers: true, ..Features::VERTEBRATE }`.
    #[allow(dead_code)] // used by the tests
    pub const VERTEBRATE: Features = Features {
        backbone: true,
        ..Features::INVERTEBRATE
    };
}
