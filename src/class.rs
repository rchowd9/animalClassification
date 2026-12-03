use crate::features::Features;

/// One of the six animal groups. Each group lives in its own file under `src/classes/`.
pub trait AnimalClass {
    /// Display name, e.g. "Mammal".
    fn name(&self) -> &'static str;
    /// The yes/no question asked in interactive mode. "Yes" means this class.
    fn question(&self) -> &'static str;
    /// Whether a known set of features belongs to this class.
    fn matches(&self, f: &Features) -> bool;
    /// The defining characteristics of the class.
    fn traits(&self) -> &'static [&'static str];
    /// Some well-known members.
    fn examples(&self) -> &'static [&'static str];
}
