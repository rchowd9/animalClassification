# animalClassification

A Rust command-line program about animal classification. It has two parts:

- **The six everyday groups**: mammal, reptile, bird, amphibian, fish, invertebrate.
- **Scientific taxonomy**: kingdom > phylum > class > order > family > genus > species,
  with a profile of physical features and traits for 65 animals, including 12 insects from 11 insect orders and 5 dinosaurs.

## Run

```sh
cargo run                      # interactive: name an animal
cargo run -- show hawk         # full profile of one animal
cargo run -- animals           # table of every animal
cargo run -- tree              # the whole database as a taxonomy tree
cargo run -- find Squamata     # every animal at a given rank (any rank works)
cargo run -- list              # the six groups and their defining traits
cargo run -- demo              # check physical features against taxonomy
cargo run -- insects           # the types (orders) of insect, with examples
cargo run -- compare length    # rank every animal by length, weight or lifespan
cargo run -- serve             # the website, on http://localhost:8080
cargo test                     # run the tests
```

In interactive mode, an animal from the database gets its full profile.
Any other animal is placed in a group by yes/no questions, asked one at a time.

## Website

`cargo run -- serve` starts a website (port from `$PORT`, default 8080) with:

| Path | Page |
|------|------|
| `/` | every animal by group, with search |
| `/animal/<slug>` | full profile, e.g. `/animal/red-tailed-hawk` |
| `/rank/<value>` | every animal at a rank, e.g. `/rank/Carnivora` |
| `/insects` | the types of insect: features, metamorphosis, examples |
| `/compare?by=length` | every animal ranked by length, weight or lifespan |
| `/classify` | the yes/no questions, one per page |
| `/groups` | the six groups and their traits |
| `/tree` | the taxonomy tree |
| `/api/animals`, `/api/animals/<slug>` | the same data as JSON |
| `/healthz` | health check |

## Deploy to Fly.io

The `Dockerfile` builds the program, runs the tests, and packages a small Debian image.
The build fails if any test fails, so a broken database can't be deployed.

```sh
fly auth login
fly apps create <app-name>     # then put the same name in fly.toml
fly deploy
```

`fly.toml` stops the machine when it's idle and starts it on the next request.

## What each profile includes

| Section | Fields |
|---------|--------|
| Taxonomy | kingdom, phylum, class, order, family, genus, species |
| Physical features | length (and what it measures: body, height, wingspan, shell or diameter), weight, lifespan, body covering, skeleton, legs, body heat, breathing |
| Eyes | how many, what kind (lens, compound, simple, eye spots...), and how it sees |
| Traits | diet, region/habitat, reproduction, feeds milk, how it moves, notable facts |

Sizes, weights and lifespans are approximate ranges for typical adults.
Where weight isn't well measured (jellyfish, earthworm) it says so instead of guessing.

## Groups vs. taxonomic classes

The six everyday groups don't line up exactly with scientific classes:

- **Fish** covers several classes, e.g. sharks are *Chondrichthyes* (cartilage) and
  salmon are *Actinopterygii* (ray-finned, bony).
- **Invertebrate** covers whole phyla: *Arthropoda*, *Mollusca*, *Cnidaria*, *Annelida*...

`Taxonomy::group()` works out the everyday group from the phylum and class.
Separately, each animal's yes/no answers are worked out from its **physical features**.
A test checks that both give the same group for every animal.

## How the questions decide

The first "yes" wins:

| # | Question | Group |
|---|----------|-------|
| 1 | Does it have no backbone? | Invertebrate |
| 2 | Hair or fur, or feeds its young milk? | Mammal |
| 3 | Feathers? | Bird |
| 4 | Smooth moist skin and metamorphosis? | Amphibian |
| 5 | Gills for life and fins? | Fish |
| 6 | Dry scaly skin and lungs? | Reptile |

The order handles tricky cases: whales are mammals, penguins are birds, axolotls are
amphibians even though they keep gills, and octopuses and earthworms are invertebrates.

## Layout

```
src/
  main.rs            CLI modes and tests
  taxonomy.rs        the seven ranks, and mapping to the six groups
  physical.rs        size, covering, skeleton, breathing...
  traits.rs          diet, habitat, reproduction, movement
  compare.rs         rank animals by length, weight or lifespan
  web.rs             website and JSON API (`serve` mode)
  animal.rs          Animal type, its profile, and its yes/no answers
  features.rs        the yes/no answers the classifier uses
  classifier.rs      classify by features or by asking questions
  class.rs           AnimalClass trait for the six groups
  classes/           one file per group
  database/          the animals, one file per group
    insects.rs         types of insect (orders) and an example of each
    mammals.rs  reptiles.rs  dinosaurs.rs  birds.rs  amphibians.rs  fish.rs  invertebrates.rs
```
