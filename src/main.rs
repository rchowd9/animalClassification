mod class;
mod classes;
mod classifier;
mod features;
mod samples;

use std::env;
use std::io::{self, Write};

use class::AnimalClass;

fn main() {
    let mode = env::args().nth(1).unwrap_or_default();
    match mode.as_str() {
        "list" => list_classes(),
        "demo" => demo(),
        "" | "play" => interactive(),
        _ => {
            eprintln!("Usage: animal_classification [play | list | demo]");
            eprintln!("  play  (default) answer yes/no questions to classify an animal");
            eprintln!("  list  show all six classes with their traits and examples");
            eprintln!("  demo  classify every built-in sample animal");
            std::process::exit(2);
        }
    }
}

/// Print one class: its name, traits and examples.
fn print_class(c: &dyn AnimalClass) {
    println!("== {} ==", c.name());
    for t in c.traits() {
        println!("  - {t}");
    }
    println!("  Examples: {}", c.examples().join(", "));
}

fn list_classes() {
    for c in classes::all() {
        print_class(c);
        println!();
    }
}

fn demo() {
    for s in samples::SAMPLES {
        let result = classifier::classify(&s.features).map_or("Unknown", |c| c.name());
        let check = if result == s.expected { "ok" } else { "MISMATCH" };
        println!("{:<12} -> {:<13} [{check}]", s.name, result);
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

        // A built-in animal is answered straight away.
        if let Some(sample) = samples::find(&name) {
            if let Some(c) = classifier::classify(&sample.features) {
                println!("\nA {} is a {}.", sample.name, c.name().to_lowercase());
                print_class(c);
                println!();
                continue;
            }
        }

        // Otherwise ask one question at a time.
        println!("I don't know the {name} yet, so I'll ask some questions.");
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

    #[test]
    fn every_sample_lands_in_its_expected_class() {
        for s in samples::SAMPLES {
            let got = classifier::classify(&s.features).map(|c| c.name());
            assert_eq!(got, Some(s.expected), "wrong class for {}", s.name);
        }
    }

    #[test]
    fn every_class_has_at_least_one_sample() {
        for c in classes::all() {
            assert!(
                samples::SAMPLES.iter().any(|s| s.expected == c.name()),
                "no sample for {}",
                c.name()
            );
        }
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

    #[test]
    fn lookup_is_case_insensitive() {
        assert_eq!(samples::find("  HaWk ").map(|s| s.name), Some("hawk"));
        assert!(samples::find("dragon").is_none());
    }
}
