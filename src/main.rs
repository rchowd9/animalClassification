mod animal;
mod class;
mod classes;
mod classifier;
mod compare;
mod conservation;
mod database;
mod features;
mod geography;
mod history;
mod images;
mod personal;
mod phylo;
mod physical;
mod quiz;
mod redlist;
mod taxonomy;
mod traits;
mod web;

use std::io::{self, Write};

use clap::{Parser, Subcommand, ValueEnum};

use animal::Animal;
use class::AnimalClass;
use taxonomy::RANKS;

/// Classify animals as mammals, reptiles, birds, amphibians, fish or invertebrates,
/// and explore their taxonomy, bodies, eyes and history.
#[derive(Parser)]
#[command(name = "animal_classification", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Name animals one at a time; unknown ones are classified by yes/no questions (the default)
    Play,
    /// Full profile of one animal: taxonomy, physical features, traits and history
    Show {
        /// Common name, scientific name or nickname, e.g. "hawk" or "Panthera leo"
        #[arg(required = true, num_args = 1..)]
        name: Vec<String>,
    },
    /// Table of every animal in the database
    Animals,
    /// All animals arranged as a kingdom > ... > species tree
    Tree,
    /// Every animal at a given rank, e.g. `find Squamata` or `find Mammalia`
    Find {
        #[arg(required = true, num_args = 1..)]
        value: Vec<String>,
    },
    /// The six groups with their defining traits
    List,
    /// Check every animal's physical features against its taxonomy
    Demo,
    /// The different types (orders) of insect, with examples
    Insects,
    /// Rank every animal by a measurement
    Compare {
        #[arg(value_enum, default_value_t = By::Length)]
        by: By,
    },
    /// The history of animal life, from the first animals to today
    History,
    /// Guess the animal from clues; keeps score and counts your streak
    Quiz {
        #[arg(long, value_enum, default_value_t = quiz::Level::Easy)]
        level: quiz::Level,
    },
    /// Today's mystery animal: one clue at a time, fewer clues = more points
    Daily,
    /// Where two animals' family lines meet, e.g. `relate dog lion`
    Relate {
        /// First animal (quote names with spaces: "blue whale")
        a: String,
        /// Second animal
        b: String,
    },
    /// Run the website
    Serve {
        /// Port to listen on
        #[arg(long, env = "PORT", default_value_t = 8080)]
        port: u16,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum By {
    Length,
    Weight,
    Lifespan,
}

impl From<By> for compare::Measure {
    fn from(b: By) -> Self {
        match b {
            By::Length => compare::Measure::Length,
            By::Weight => compare::Measure::Weight,
            By::Lifespan => compare::Measure::Lifespan,
        }
    }
}

fn main() {
    match Cli::parse().command.unwrap_or(Command::Play) {
        Command::Play => interactive(),
        Command::Show { name } => show(&name.join(" ")),
        Command::Animals => list_animals(),
        Command::Tree => tree(),
        Command::Find { value } => find_rank(&value.join(" ")),
        Command::List => list_classes(),
        Command::Demo => demo(),
        Command::Insects => list_insects(),
        Command::Compare { by } => compare_by(by.into()),
        Command::History => print_timeline(),
        Command::Quiz { level } => play_quiz(level),
        Command::Daily => play_daily(),
        Command::Relate { a, b } => relate(&a, &b),
        Command::Serve { port } => serve(port),
    }
}

fn print_timeline() {
    println!("The history of animal life (dates are approximate)\n");
    for e in history::TIMELINE {
        let marks = e.group.map_or(String::new(), |g| format!("  [first {}s]", g.to_lowercase()));
        println!("{:>24}  {}{marks}", history::format_mya(e.mya), e.title);
        println!("{:>24}  {}\n", "", e.detail);
    }
}

fn list_insects() {
    use database::insects::{ORDERS, ANIMALS};
    println!("Insects: phylum Arthropoda, class Insecta.");
    println!("Every adult has six legs, a three-part body and one pair of antennae.\n");
    for o in ORDERS {
        println!("== {} (order {}) ==", o.name, o.order);
        println!("  Species:       {}", o.species);
        println!("  Metamorphosis: {}", o.metamorphosis.label());
        for f in o.features {
            println!("  - {f}");
        }
        let examples: Vec<String> = ANIMALS
            .iter()
            .filter(|a| a.taxonomy.order == o.order)
            .map(|a| format!("{} ({})", a.common_name, a.taxonomy.species))
            .collect();
        println!("  Examples:      {}\n", examples.join(", "));
    }
}

/// Print every animal ranked by a measurement, with a log-scale bar.
fn compare_by(m: compare::Measure) {
    let rows = compare::ranked(m);
    let min = rows.iter().map(|(_, r)| r.mid()).fold(f32::MAX, f32::min);
    let max = rows.iter().map(|(_, r)| r.mid()).fold(0.0, f32::max);
    println!("{} of {} animals, largest first (bars use a log scale)\n", m.title(), rows.len());
    for (i, (a, r)) in rows.iter().enumerate() {
        let bar = "#".repeat((compare::log_fraction(r.mid(), min, max) * 30.0).round() as usize);
        println!("{:>3}. {:<26} {:<30} {}", i + 1, a.common_name, bar, m.format(r));
    }
}

/// Run the web server until stopped. The port comes from $PORT (default 8080).
fn serve(port: u16) {
    // Log requests; set RUST_LOG (e.g. RUST_LOG=debug) to change how much is logged.
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=info".into()),
        )
        .init();
    let runtime = tokio::runtime::Runtime::new().expect("failed to start the async runtime");
    if let Err(e) = runtime.block_on(web::run(port)) {
        eprintln!("Server error: {e}");
        std::process::exit(1);
    }
}

/// Print one of the six groups: its name, traits and examples.
fn print_class(c: &dyn AnimalClass) {
    println!("== {} ==", c.name());
    for t in c.traits() {
        println!("  - {t}");
    }
    println!("  Examples: {}", c.examples().join(", "));
}

/// Print an animal's full profile, plus which question puts it in its group.
fn print_animal(a: &Animal) {
    print!("{}", a.profile());
    if let Some(c) = classifier::classify(&a.features()) {
        println!("\nWhy it's in this group: \"{}\" Yes.", c.question());
    }
}

fn list_classes() {
    for c in classes::all() {
        print_class(c);
        println!();
    }
}

fn show(query: &str) {
    match database::find(query) {
        Some(a) => print_animal(a),
        None => {
            eprintln!("No animal called \"{query}\".");
            let guesses: Vec<&str> = database::suggest(query).iter().map(|a| a.common_name).collect();
            if !guesses.is_empty() {
                eprintln!("Did you mean: {}?", guesses.join(", "));
            } else {
                eprintln!("Try `animals` to see the list.");
            }
            std::process::exit(1);
        }
    }
}

fn list_animals() {
    println!("{:<26} {:<26} {:<16} {:<18} {:<42} {}", "Animal", "Scientific name", "Class", "Weight", "Region", "Group");
    println!("{}", "-".repeat(143));
    for a in database::all() {
        let weight = a.physical.weight_kg.map_or("Not well measured".to_string(), |w| w.as_weight());
        println!(
            "{:<26} {:<26} {:<16} {:<18} {:<42} {}",
            a.common_name,
            a.taxonomy.species,
            a.taxonomy.class,
            weight,
            a.region(),
            a.taxonomy.group()
        );
    }
}

/// Print the taxonomy as an indented tree, only showing a rank when it changes.
fn tree() {
    let mut animals: Vec<&Animal> = database::all().collect();
    animals.sort_by_key(|a| a.taxonomy.ranks());

    let mut prev: Option<[&str; 7]> = None;
    for a in animals {
        let cur = a.taxonomy.ranks();
        // First rank where this animal differs from the previous one.
        let start = match prev {
            None => 0,
            Some(p) => (0..7).find(|&i| p[i] != cur[i]).unwrap_or(7),
        };
        for (i, value) in cur.iter().enumerate().skip(start) {
            let indent = "  ".repeat(i);
            if i == 6 {
                println!("{indent}{}: {value} ({})", RANKS[i], a.common_name);
            } else {
                println!("{indent}{}: {value}", RANKS[i]);
            }
        }
        prev = Some(cur);
    }
}

fn find_rank(value: &str) {
    let matches = database::at_rank(value);
    if matches.is_empty() {
        println!("No animals found at any rank called \"{value}\".");
        return;
    }
    let (rank, _) = matches[0];
    println!("{rank} {value}: {} animal(s)", matches.len());
    for (_, a) in matches {
        println!("  {:<26} {}", a.common_name, a.taxonomy.species);
    }
}

fn demo() {
    println!("{:<26} {:<14} {:<14}", "Animal", "By features", "By taxonomy");
    println!("{}", "-".repeat(60));
    for a in database::all() {
        let by_features = classifier::classify(&a.features()).map_or("Unknown", |c| c.name());
        let by_taxonomy = a.taxonomy.group();
        let check = if by_features == by_taxonomy { "ok" } else { "MISMATCH" };
        println!("{:<26} {:<14} {:<14} [{check}]", a.common_name, by_features, by_taxonomy);
    }
}

fn interactive() {
    println!("Animal Classifier: mammal, reptile, bird, amphibian, fish or invertebrate.");
    println!("Press Enter on an empty line to quit.\n");

    loop {
        let Some(name) = prompt("Name an animal:") else { break };
        if name.is_empty() {
            break;
        }

        // Animals in the database get their full profile straight away.
        if let Some(a) = database::find(&name) {
            println!();
            print_animal(a);
            println!();
            continue;
        }

        // Otherwise ask one question at a time.
        println!("I don't have a profile for \"{name}\", so I'll ask some questions.");
        match classifier::classify_by_questions(ask_yes_no) {
            Some(c) => {
                println!("\nThe {name} is a {}.", c.name().to_lowercase());
                print_class(c);
            }
            None => println!(
                "\nI couldn't place the {name}: it has a backbone but none of the traits I check for."
            ),
        }
        println!();
    }

    println!("Goodbye!");
}

/// Print two animals' ranks side by side, marking the ones they share.
fn relate(a: &str, b: &str) {
    let find = |name: &str| {
        let found = database::find(name);
        if found.is_none() {
            let names: Vec<&str> = database::suggest(name).iter().map(|x| x.common_name).collect();
            let hint = if names.is_empty() { String::new() } else { format!(" Did you mean: {}?", names.join(", ")) };
            println!("\"{name}\" isn't in the database.{hint}");
        }
        found
    };
    let (Some(a), Some(b)) = (find(a), find(b)) else { return };
    let c = phylo::Comparison::new(a, b);
    let (ra, rb) = (a.taxonomy.ranks(), b.taxonomy.ranks());
    println!("{:<9} {:<24} {}", "", a.common_name, b.common_name);
    for (i, rank) in RANKS.iter().enumerate() {
        if i < c.shared {
            println!("{rank:<9} {:<24} (shared)", ra[i]);
        } else {
            let mark = if i == c.shared { "  <- split" } else { "" };
            println!("{rank:<9} {:<24} {}{mark}", ra[i], rb[i]);
        }
    }
    if let Some((rank, name)) = c.common_ancestor() {
        println!("\nThey share {} of 7 ranks; closest shared group: {} {name}.", c.shared, rank.to_lowercase());
    }
    if let Some(note) = c.note() {
        println!("Note: {note}");
    }
}

/// Multiple-choice questions from clues, until the player types "q".
fn play_quiz(level: quiz::Level) {
    println!("Animal quiz ({}: {}). Type a number or name to answer, \"q\" to stop.", level.label(), level.describe(quiz::Kind::Traits));
    let mut stats = quiz::Stats::default();
    loop {
        let q = quiz::question(quiz::random_seed(), level, quiz::Kind::Traits, |_| "", &[]);
        println!("\nWhich animal is this?");
        for c in &q.clues {
            println!("  {:<9} {}", c.label, c.text);
        }
        for (i, o) in q.options.iter().enumerate() {
            println!("  {}) {}", i + 1, o.common_name);
        }
        let Some(input) = prompt(">") else { break };
        if input.eq_ignore_ascii_case("q") {
            break;
        }
        let picked = input
            .parse::<usize>()
            .ok()
            .and_then(|n| q.options.get(n.wrapping_sub(1)).copied())
            .or_else(|| q.options.iter().copied().find(|o| o.is_called(&input)));
        let correct = picked.is_some_and(|p| p.common_name == q.answer.common_name);
        let points = stats.record(q.seed, correct, level).unwrap_or(0);
        if correct {
            println!("Correct! +{points}  (score {}, streak {})", stats.score, stats.streak);
        } else {
            println!("Not quite: it was the {} ({}).", q.answer.common_name, q.answer.taxonomy.species);
        }
        if let Some(fact) = q.answer.traits.notable.first() {
            println!("Did you know? {fact}");
        }
    }
    println!(
        "\nFinal score {} · {} of {} right · best streak {}",
        stats.score, stats.correct, stats.answered, stats.best
    );
}

/// Today's mystery animal, one clue at a time.
fn play_daily() {
    let day = quiz::today();
    let answer = quiz::daily_animal(day);
    let clues = quiz::daily_clues(answer);
    let mut game = quiz::Daily::new(day);
    println!("Daily animal for {}. Type a guess, Enter for another clue, \"q\" to give up.", quiz::date_label(day));
    let mut printed = 0;
    loop {
        for c in &clues[printed..game.shown] {
            println!("  Clue {}: {:<9} {}", printed + 1, c.label, c.text);
            printed += 1;
        }
        let Some(input) = prompt(&format!("Guess (worth {} points):", game.points())) else { break };
        if input.eq_ignore_ascii_case("q") {
            break;
        }
        if input.is_empty() {
            if game.shown == quiz::DAILY_CLUES {
                println!("That's every clue.");
            }
            game.reveal();
            continue;
        }
        let Some(guessed) = database::find(&input) else {
            let names: Vec<&str> = database::suggest(&input).iter().map(|a| a.common_name).collect();
            if names.is_empty() {
                println!("\"{input}\" isn't in the database, so it doesn't count.");
            } else {
                println!("\"{input}\" isn't in the database. Did you mean: {}?", names.join(", "));
            }
            continue;
        };
        match game.guess(guessed, guessed.common_name) {
            quiz::GuessResult::Correct { points } => {
                println!("Correct! It's the {}. +{points} points.", answer.common_name);
                return;
            }
            quiz::GuessResult::Wrong => println!("Not the {}.", guessed.common_name),
            quiz::GuessResult::Lost | quiz::GuessResult::Finished => break,
        }
    }
    println!("It was the {} ({}).", answer.common_name, answer.taxonomy.species);
}

/// Print a message and read one trimmed line. Returns `None` at end of input.
fn prompt(msg: &str) -> Option<String> {
    print!("{msg} ");
    io::stdout().flush().ok();
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim().to_string()),
    }
}

/// Ask a yes/no question until a valid answer is given. End of input counts as "no".
fn ask_yes_no(question: &str) -> bool {
    loop {
        let Some(answer) = prompt(&format!("{question} [y/n]")) else {
            return false;
        };
        match answer.to_lowercase().as_str() {
            "y" | "yes" => return true,
            "n" | "no" => return false,
            _ => println!("Please answer y or n."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::Features;
    use std::collections::HashSet;

    #[test]
    fn physical_features_agree_with_taxonomy_for_every_animal() {
        for a in database::all() {
            let by_features = classifier::classify(&a.features()).map(|c| c.name());
            assert_eq!(by_features, Some(a.taxonomy.group()), "{} classified wrongly", a.common_name);
        }
    }

    #[test]
    fn every_group_has_at_least_five_animals() {
        for c in classes::all() {
            let count = database::all().filter(|a| a.taxonomy.group() == c.name()).count();
            assert!(count >= 5, "only {count} animals in {}", c.name());
        }
    }

    #[test]
    fn taxonomy_is_well_formed() {
        for a in database::all() {
            let t = &a.taxonomy;
            assert_eq!(t.kingdom, "Animalia", "{}", a.common_name);
            assert!(
                t.species.starts_with(&format!("{} ", t.genus)),
                "{}: species {} should start with genus {}",
                a.common_name,
                t.species,
                t.genus
            );
            assert_ne!(t.group(), "Unknown", "{}: unrecognised class {}", a.common_name, t.class);
        }
    }

    #[test]
    fn names_and_aliases_are_unique() {
        // A name may repeat within one animal ("Ostrich" / "ostrich"), never across two.
        let mut seen = HashSet::new();
        for a in database::all() {
            let mut own: HashSet<String> = a.aliases.iter().map(|s| s.to_string()).collect();
            own.insert(a.common_name.to_lowercase());
            own.insert(a.taxonomy.species.to_lowercase());
            for n in own {
                assert!(seen.insert(n.clone()), "{n} is used by two animals");
            }
        }
    }

    #[test]
    fn aliases_are_lowercase() {
        for a in database::all() {
            for alias in a.aliases {
                assert_eq!(*alias, alias.to_lowercase(), "{}", a.common_name);
            }
        }
    }

    #[test]
    fn scientific_names_and_regions_are_present() {
        for a in database::all() {
            assert!(a.taxonomy.species.contains(' '), "{}: missing scientific name", a.common_name);
            assert!(!a.region().trim().is_empty(), "{}: missing region", a.common_name);
        }
    }

    #[test]
    fn history_is_complete_and_in_order() {
        for a in database::all() {
            let year = a.history.year_named();
            assert!(
                matches!(year, Some(1700..=2026)),
                "{} needs a 'named' with a year, got {:?}",
                a.common_name,
                a.history.named
            );
            assert!(!a.history.events.is_empty(), "{} has no history events", a.common_name);
        }
        let dinosaurs: Vec<_> = database::dinosaurs::ANIMALS.iter().collect();
        assert!(dinosaurs.len() >= 10);
        for d in dinosaurs {
            assert!(d.history.lived.is_some(), "{} should say when it lived", d.common_name);
        }
        for pair in history::TIMELINE.windows(2) {
            assert!(pair[0].mya > pair[1].mya, "timeline out of order at {}", pair[1].title);
        }
        assert_eq!(history::format_mya(538.0), "538 million years ago");
        assert_eq!(history::format_mya(0.015), "15,000 years ago");
    }

    #[test]
    fn ranges_are_sensible() {
        for a in database::all() {
            let p = &a.physical;
            let mut ranges = vec![p.length_cm];
            ranges.extend(p.lifespan_years);
            ranges.extend(p.weight_kg);
            for r in ranges {
                assert!(r.min > 0.0 && r.min <= r.max, "{}: bad range {r:?}", a.common_name);
            }
        }
    }

    #[test]
    fn find_by_common_scientific_or_alias() {
        assert_eq!(database::find("HAWK").map(|a| a.common_name), Some("Red-tailed hawk"));
        assert_eq!(database::find("buteo jamaicensis").map(|a| a.common_name), Some("Red-tailed hawk"));
        assert_eq!(database::find(" Blue whale ").map(|a| a.common_name), Some("Blue whale"));
        assert!(database::find("unicorn").is_none());
    }

    #[test]
    fn find_at_rank() {
        let squamata = database::at_rank("squamata");
        assert_eq!(squamata.len(), 8);
        assert!(squamata.iter().all(|(rank, _)| *rank == "Order"));
        assert_eq!(database::at_rank("Arthropoda").len(), 20);
        assert_eq!(database::at_rank("Insecta").len(), 12);
    }

    #[test]
    fn every_insect_order_has_an_example_and_every_insect_has_an_order() {
        use database::insects::{order_of, ANIMALS, ORDERS};
        for o in ORDERS {
            assert!(ANIMALS.iter().any(|a| a.taxonomy.order == o.order), "no example of {}", o.name);
        }
        for a in database::all().filter(|a| a.taxonomy.class == "Insecta") {
            assert!(order_of(a).is_some(), "{} has no insect order", a.common_name);
            assert_eq!(a.taxonomy.group(), "Invertebrate");
        }
    }

    #[test]
    fn eyes_are_consistent() {
        use crate::physical::EyeKind;
        for a in database::all() {
            let e = a.physical.eyes;
            assert_eq!(e.count == 0, e.kind == EyeKind::NoEyes, "{}", a.common_name);
            assert!(!e.vision.trim().is_empty(), "{}: no vision note", a.common_name);
            if a.taxonomy.phylum == "Chordata" {
                assert_eq!(e.count, 2, "{}: vertebrates have two eyes", a.common_name);
            }
        }
    }

    #[test]
    fn compare_ranks_largest_first() {
        use compare::Measure;
        let by_length = compare::ranked(Measure::Length);
        assert_eq!(by_length.first().map(|(a, _)| a.common_name), Some("Blue whale"));
        assert_eq!(by_length.last().map(|(a, _)| a.common_name), Some("Cat flea"));
        let by_life = compare::ranked(Measure::Lifespan);
        assert_eq!(by_life.first().map(|(a, _)| a.common_name), Some("Galápagos giant tortoise"));
        // Animals without a recorded weight are left out, not ranked as zero.
        assert!(compare::ranked(Measure::Weight).len() < database::all().count());
        let f = compare::log_fraction(1.0, 1.0, 100.0);
        assert!((0.0..0.05).contains(&f));
    }

    #[test]
    fn formatting_switches_units() {
        use crate::physical::r;
        assert_eq!(r(45.0, 65.0).as_length(), "45 to 65 cm");
        assert_eq!(r(2400.0, 3000.0).as_length(), "24 to 30 m");
        assert_eq!(r(100_000.0, 150_000.0).as_weight(), "100 to 150 tonnes");
        assert_eq!(r(0.005, 0.014).as_weight(), "5 to 14 g");
        assert_eq!(r(0.7, 1.5).as_weight(), "0.7 to 1.5 kg");
        assert_eq!(r(0.1, 0.5).as_lifespan(), "1.2 to 6 months");
        assert_eq!(r(10.0, 10.0).as_lifespan(), "10 years");
        assert_eq!(r(0.5, 1.0).as_lifespan(), "6 to 12 months");
        assert_eq!(r(15.0 / 365.0, 30.0 / 365.0).as_lifespan(), "15 to 30 days");
    }

    #[test]
    fn no_backbone_means_invertebrate_whatever_else_is_set() {
        let f = Features { backbone: false, gills_and_fins: true, ..Features::INVERTEBRATE };
        assert_eq!(classifier::classify(&f).map(|c| c.name()), Some("Invertebrate"));
    }

    #[test]
    fn milk_beats_fins_so_whales_are_mammals() {
        let f = Features { hair_or_milk: true, gills_and_fins: true, ..Features::VERTEBRATE };
        assert_eq!(classifier::classify(&f).map(|c| c.name()), Some("Mammal"));
    }

    #[test]
    fn vertebrate_with_no_traits_is_unknown() {
        assert!(classifier::classify(&Features::VERTEBRATE).is_none());
    }

    #[test]
    fn questions_stop_at_first_yes() {
        let mut asked = Vec::new();
        let result = classifier::classify_by_questions(|q| {
            asked.push(q.to_string());
            q == classes::Bird.question()
        });
        assert_eq!(result.map(|c| c.name()), Some("Bird"));
        // Invertebrate, Mammal, then Bird: three questions, no more.
        assert_eq!(asked.len(), 3);
    }
}
