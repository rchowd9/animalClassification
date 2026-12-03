# animalClassification

A Rust command-line program that sorts animals into six groups:
**mammal, reptile, bird, amphibian, fish, invertebrate**.

## Run

```sh
cargo run            # interactive: name an animal, answer yes/no questions
cargo run -- list    # show every class with its traits and examples
cargo run -- demo    # classify the built-in sample animals
cargo test           # run the tests
```

## How it decides

Questions are asked one at a time, in this order, and the first "yes" wins:

| # | Question | Class |
|---|----------|-------|
| 1 | Does it have no backbone? | Invertebrate |
| 2 | Hair or fur, or feeds its young milk? | Mammal |
| 3 | Feathers? | Bird |
| 4 | Smooth moist skin and metamorphosis? | Amphibian |
| 5 | Gills for life and fins? | Fish |
| 6 | Dry scaly skin and lungs? | Reptile |

The order handles tricky cases: whales are mammals, not fish; penguins are birds;
tadpoles are amphibians; starfish are invertebrates.

## Layout

```
src/
  main.rs          CLI modes and tests
  class.rs         AnimalClass trait
  features.rs      the yes/no traits
  classifier.rs    classify by features or by questions
  samples.rs       built-in known animals
  classes/         one file per class
    mammal.rs  reptile.rs  bird.rs  amphibian.rs  fish.rs  invertebrate.rs
```
