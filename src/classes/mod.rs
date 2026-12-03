mod amphibian;
mod bird;
mod fish;
mod invertebrate;
mod mammal;
mod reptile;

pub use amphibian::Amphibian;
pub use bird::Bird;
pub use fish::Fish;
pub use invertebrate::Invertebrate;
pub use mammal::Mammal;
pub use reptile::Reptile;

use crate::class::AnimalClass;

/// All six classes in the order the classifier checks them.
///
/// The order matters:
/// - Invertebrate comes first because every other class needs a backbone.
/// - Mammal comes before Fish so whales and dolphins (fins, live in water) are mammals.
/// - Bird comes before Reptile so feathers settle it (birds have scaly legs too).
/// - Amphibian comes before Fish so tadpoles (gills, tail fin) are amphibians.
pub fn all() -> [&'static dyn AnimalClass; 6] {
    [&Invertebrate, &Mammal, &Bird, &Amphibian, &Fish, &Reptile]
}
