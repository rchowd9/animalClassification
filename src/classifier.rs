use crate::class::AnimalClass;
use crate::classes;
use crate::features::Features;

/// Classify an animal whose features are already known.
/// Returns `None` if no class matches (e.g. a backboned animal with none of the traits).
pub fn classify(f: &Features) -> Option<&'static dyn AnimalClass> {
    classes::all().into_iter().find(|c| c.matches(f))
}

/// Classify by asking one yes/no question at a time.
/// `ask` receives each class's question and returns the answer; questioning
/// stops at the first "yes".
pub fn classify_by_questions<F>(mut ask: F) -> Option<&'static dyn AnimalClass>
where
    F: FnMut(&str) -> bool,
{
    classes::all().into_iter().find(|c| ask(c.question()))
}
