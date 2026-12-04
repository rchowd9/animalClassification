/// A range of typical adult values (approximate).
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq)]
pub struct Range {
    pub min: f32,
    pub max: f32,
}

/// Short constructor for `Range`, handy in the data tables.
pub const fn r(min: f32, max: f32) -> Range {
    Range { min, max }
}

impl Range {
    /// Format a length given in centimetres, switching to metres for big animals.
    pub fn as_length(&self) -> String {
        if self.max >= 100.0 {
            span(self.min / 100.0, self.max / 100.0, "m")
        } else {
            span(self.min, self.max, "cm")
        }
    }

    /// Format a weight given in kilograms, switching to grams or tonnes.
    pub fn as_weight(&self) -> String {
        if self.min >= 1000.0 {
            span(self.min / 1000.0, self.max / 1000.0, "tonnes")
        } else if self.max < 1.0 {
            span(self.min * 1000.0, self.max * 1000.0, "g")
        } else {
            span(self.min, self.max, "kg")
        }
    }

    /// Format a lifespan given in years, switching to months for short lives.
    pub fn as_lifespan(&self) -> String {
        if self.max < 1.0 {
            span(self.min * 12.0, self.max * 12.0, "months")
        } else {
            span(self.min, self.max, "years")
        }
    }
}

fn span(min: f32, max: f32, unit: &str) -> String {
    if min == max {
        format!("{} {unit}", num(min))
    } else {
        format!("{} to {} {unit}", num(min), num(max))
    }
}

/// Print a number without trailing zeros: 1.50 -> "1.5", 6.00 -> "6".
fn num(x: f32) -> String {
    let s = if x >= 100.0 {
        format!("{x:.0}")
    } else if x >= 10.0 {
        format!("{x:.1}")
    } else {
        format!("{x:.2}")
    };
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Covering {
    Fur,
    Hair,
    SmoothSkin,
    Feathers,
    Scales,
    Scutes,
    Denticles,
    MoistSkin,
    Exoskeleton,
    SoftSkin,
    SpinySkin,
    Gelatinous,
}

impl Covering {
    pub fn label(&self) -> &'static str {
        match self {
            Covering::Fur => "Fur",
            Covering::Hair => "Hair (sparse)",
            Covering::SmoothSkin => "Smooth, almost hairless skin",
            Covering::Feathers => "Feathers",
            Covering::Scales => "Scales",
            Covering::Scutes => "Bony plates (scutes)",
            Covering::Denticles => "Tooth-like scales (denticles)",
            Covering::MoistSkin => "Moist skin without scales",
            Covering::Exoskeleton => "Hard outer shell (exoskeleton)",
            Covering::SoftSkin => "Soft skin",
            Covering::SpinySkin => "Tough skin studded with spines",
            Covering::Gelatinous => "Jelly-like body",
        }
    }
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skeleton {
    Bony,
    Cartilage,
    Exoskeleton,
    Hydrostatic,
    Ossicles,
    NoSkeleton,
}

impl Skeleton {
    /// Bone or cartilage skeletons include a backbone; the others don't.
    pub fn has_backbone(&self) -> bool {
        matches!(self, Skeleton::Bony | Skeleton::Cartilage)
    }

    pub fn label(&self) -> &'static str {
        match self {
            Skeleton::Bony => "Internal skeleton of bone, with a backbone",
            Skeleton::Cartilage => "Internal skeleton of cartilage, with a backbone",
            Skeleton::Exoskeleton => "No bones; hard outer exoskeleton",
            Skeleton::Hydrostatic => "No bones; fluid-filled body holds its shape",
            Skeleton::Ossicles => "No bones; small chalky plates under the skin",
            Skeleton::NoSkeleton => "No skeleton at all",
        }
    }
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyTemp {
    WarmBlooded,
    ColdBlooded,
    /// Cold-blooded overall, but keeps some muscles warmer than the water.
    PartlyWarm,
}

impl BodyTemp {
    pub fn label(&self) -> &'static str {
        match self {
            BodyTemp::WarmBlooded => "Warm-blooded (makes its own heat)",
            BodyTemp::ColdBlooded => "Cold-blooded (takes heat from its surroundings)",
            BodyTemp::PartlyWarm => "Mostly cold-blooded, but keeps its core muscles warm",
        }
    }
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Breathing {
    Lungs,
    Gills,
    /// Gills as larvae; lungs and skin as adults.
    GillsThenLungsAndSkin,
    /// Gills, lungs and skin all at once, as adults.
    GillsLungsAndSkin,
    Skin,
    Tracheae,
    BookLungs,
    Diffusion,
}

impl Breathing {
    pub fn label(&self) -> &'static str {
        match self {
            Breathing::Lungs => "Lungs",
            Breathing::Gills => "Gills",
            Breathing::GillsThenLungsAndSkin => "Gills as a larva, then lungs and skin",
            Breathing::GillsLungsAndSkin => "Gills, lungs and skin",
            Breathing::Skin => "Through its skin",
            Breathing::Tracheae => "Air tubes (tracheae) opening along its body",
            Breathing::BookLungs => "Book lungs (stacked air-filled plates)",
            Breathing::Diffusion => "Oxygen soaks straight in from the water",
        }
    }
}

/// What an animal's body is like.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq)]
pub struct Physical {
    pub length_cm: Range,
    /// `None` where weight isn't well measured.
    pub weight_kg: Option<Range>,
    pub lifespan_years: Range,
    pub covering: Covering,
    pub skeleton: Skeleton,
    /// Limbs used for walking or standing (flippers count; wings and arms don't).
    pub legs: u8,
    pub body_temp: BodyTemp,
    pub breathing: Breathing,
}
