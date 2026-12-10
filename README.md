# animalClassification

A Rust program about animal classification, with a command-line mode and a website. It has three parts:

- **The six everyday groups**: mammal, reptile, bird, amphibian, fish, invertebrate.
- **Scientific taxonomy**: kingdom > phylum > class > order > family > genus > species,
  with a profile of physical features and traits for 71 animals, including 12 insects from 11 insect orders and 11 dinosaurs.
- **History**: who named each species and when, events in its history, when extinct animals lived,
  and a timeline of when each group first appeared, from the first animals 575 million years ago.

## Run

```sh
cargo run                      # interactive: name an animal
cargo run -- show hawk         # full profile of one animal
cargo run -- animals           # table of every animal
cargo run -- tree              # the whole database as a taxonomy tree
cargo run -- relate dog lion   # where two animals' family lines meet
cargo run -- find Squamata     # every animal at a given rank (any rank works)
cargo run -- list              # the six groups and their defining traits
cargo run -- demo              # check physical features against taxonomy
cargo run -- insects           # the types (orders) of insect, with examples
cargo run -- compare weight    # rank every animal by length, weight or lifespan
cargo run -- history           # timeline of animal life
cargo run -- quiz --level hard # guess the animal from clues (easy, medium or hard)
cargo run -- daily             # today's mystery animal
cargo run -- --help            # every command
cargo run -- serve             # the website, on http://localhost:8080
cargo test                     # run the tests
```

### On Windows with Smart App Control

If `cargo run` fails with "An Application Control policy has blocked this file (os error 4551)", Windows Smart App Control
is blocking the programs Cargo builds. Build and run in Docker instead (the build also runs the tests):

```sh
docker build -t animal-classifier .
docker run --rm -p 8080:8080 animal-classifier                                  # the website, on http://localhost:8080
docker run --rm -it animal-classifier animal_classification quiz --level hard   # any other command
```

WSL (Windows Subsystem for Linux) also works, since Smart App Control doesn't apply there.

In interactive mode, an animal from the database gets its full profile.
Any other animal is placed in a group by yes/no questions, asked one at a time.

## Website

`cargo run -- serve` starts a website (port from `$PORT`, default 8080) with:

| Path | Page |
|------|------|
| `/` | every animal by group, with search |
| `/explore` | combine world region, habitat, diet, reproduction, body covering and movement filters |
| `/places`, `/region/<slug>`, `/habitat/<slug>` | browse broad geographic regions and habitat categories |
| `/animal/<slug>` | full profile, e.g. `/animal/red-tailed-hawk` |
| `/rank/<value>` | every animal at a rank, e.g. `/rank/Carnivora` |
| `/insects` | the types of insect: features, metamorphosis, examples |
| `/history` | timeline of animal life, the dinosaurs, and when each species was named |
| `/endangered` | every living animal grouped by IUCN Red List category, threatened ones first |
| `/new-species` | species described since 2000, newest first, with how they were found |
| `/credits` | photo credits and licences |
| `/quiz` | the quiz: guess from clues or from a silhouette, with score and streaks |
| `/daily` | the daily animal challenge |
| `/me` | My animals: saved animals, study lists, recent classifications and recently viewed animals |
| `/flashcards` | revealable animal study cards, optionally filtered by group |
| `/vocabulary` | plain-language definitions of taxonomy ranks and related terms |
| `/compare?by=length` | every animal ranked by length, weight or lifespan |
| `/classify` | the yes/no questions, one per page |
| `/groups` | the six groups and their traits |
| `/tree` | the tree of life: open and close any rank, and compare two animals (`/tree?a=dog&b=lion`) |
| `/api/animals`, `/api/animals/<slug>`, `/api/insect-orders`, `/api/timeline` | the same data as JSON |
| `/healthz` | health check |

The search box searches as you type. A misspelled name ("girafe") gets "Did you mean" suggestions.
Geographic facets are broad discovery tags derived from existing habitat descriptions, not precise range maps.
Countries, coordinates and exact biome boundaries aren't recorded yet.

Animal profiles include a **Print profile** control and print-optimized styling. The
classifier has a skip link, visible keyboard focus, labelled answers and progress,
and can be completed using only the keyboard. Flashcards use native disclosure
controls, so answers can be revealed or hidden with Enter or Space.

Animal profiles can fetch the latest IUCN assessment live when `IUCN_API_TOKEN` is configured.
Each profile lookup makes a limited, sequential API request, stores no assessment data, and highlights
IUCN threatened categories (Vulnerable, Endangered and Critically Endangered). The Explore page does
not bulk-query the Red List, so conservation filtering is disabled there. Profiles link to the CITES
Checklist for international-trade listings instead of asserting an unverified appendix.
Use of the IUCN API remains subject to its [Terms of Use](https://www.iucnredlist.org/terms/terms-of-use);
the current API citation is IUCN 2026, Red List version 2026-2.

Without a token, profiles show a built-in snapshot of each species' Red List category instead, and cards
carry a CR, EN or VU badge for threatened species. The snapshot is read from each species' Wikipedia taxobox
by `tools/fetch_status.py`, which writes `src/redlist_data.rs` with the date it was checked; run it again
to refresh. Domestic animals, unassessed species and fossils have no category.

## Images

Profiles and cards show a freely licensed photo (CC0, public domain, CC BY or CC BY-SA) from Wikimedia Commons,
with its author and licence under the photo and on `/credits`. Animals without a suitable photo show their emoji
on a tinted tile. Images are built into the program, so it still runs as a single file.

```sh
curl -s http://localhost:8080/api/animals > animals.json
python tools/fetch_images.py animals.json   # downloads missing images, rewrites src/images.rs
```

To swap a photo, add the animal's slug and a `File:...` title to `OVERRIDES` in the script and run it again.

## Quiz

- **Guess from clues**: clues about the animal's body, diet, home and a fact (with its name blanked out), then pick the animal.
- **Guess the silhouette**: the animal's emoji drawn as a solid outline. Only animals whose emoji no other animal shares are used, so each outline has one right answer.
- **Difficulty**: easy has 3 choices from different groups; medium has 4 choices and fewer clues; hard has 6 lookalikes from the same group.
  Choices the clues can't tell apart from the answer are left out.
- **Scoring**: 1, 2 or 3 points by difficulty, plus a bonus point for every 5 right answers in a row. Score, streak, best streak and accuracy are kept.
- **Learning**: after each answer you see the animal, why it's in its group, facts about it, and a link to its full profile.
- **Daily animal**: one animal a day, the same for everyone, every animal once before any repeats. Six clues go from vague to specific;
  each clue you need costs a point, and a wrong guess shows the next clue. It counts how many days in a row you've solved it.

Each question is built from a random seed sent with the form, so the server checks an answer by rebuilding the question: nothing is stored on the server.
Scores and daily progress are kept in the player's browser cookies, and an answer sent twice is only scored once.

## Tree of life

`/tree` shows every animal as a branching tree, kingdom down to species.

- **Open and close**: click any group to open or close it, or use "Show down to" to open every group down to a chosen rank
  (from "Collapse all" to "Expand all"). Groups with only one branch open on their own. It uses HTML `<details>`, so no JavaScript is needed.
- **Compare two animals**: pick A and B (or use the "compare" link beside any species). The page shows how many ranks they share,
  their closest shared group, and the rank where their lines split, as a cladogram and a rank-by-rank table.
  In the tree, their shared ancestors are highlighted, the closest shared group is labelled, and both paths open automatically.
- **Honest about its limits**: the tree is built from the seven traditional ranks, not measured evolutionary distances.
  Comparisons point out where that misleads, e.g. birds are living dinosaurs and crocodiles are birds' closest living relatives.

Each profile links to the tree to compare that animal with another.

## My animals

No account or database needed: everything is kept in the visitor's own browser cookies, and nothing is stored on the server.

- **Saved animals**: "☆ Save" on any animal's page.
- **Study lists**: up to 5 named lists. Add animals from their pages or from a quiz answer, then quiz yourself on just
  those animals (any difficulty) from `/me` or `/quiz`.
- **Recent classifications**: the last 10 results from `/classify`, with how many questions it took and when.
- **Recently viewed**: the last 8 animal pages opened.

The save and study-list buttons update in place with htmx, and still work as normal forms without JavaScript.
Changes are only accepted from this site (the browser's `Origin` header must match), and redirects only go to pages on this site.

## Libraries

| Library | Used for |
|---------|----------|
| [axum](https://docs.rs/axum) + [tokio](https://tokio.rs) | web server and routing |
| [askama](https://docs.rs/askama) | HTML templates in `templates/`, checked at compile time and HTML-escaped automatically |
| [tower-http](https://docs.rs/tower-http) | gzip/brotli compression, request logging, security headers (CSP, nosniff) |
| [htmx](https://htmx.org) | live search and fast page changes without writing JavaScript (served from `static/`) |
| [clap](https://docs.rs/clap) | command-line subcommands, `--help`, and `$PORT` |
| [axum-extra](https://docs.rs/axum-extra) | cookies that keep quiz scores, streaks, daily progress, saved animals, history and study lists |
| [serde](https://serde.rs) | the JSON API and form data |
| [strsim](https://docs.rs/strsim) | "Did you mean" suggestions for misspelled names |
| [tracing](https://docs.rs/tracing) | server logs; set `RUST_LOG=debug` for more detail |

The tests also check every web page, the search, HTML escaping and the security headers.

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
| History | who named it and when, when it lived (if extinct), when its group first appeared, and key events |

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
  history.rs         naming and events for each animal, and the timeline of animal life
  quiz.rs            quiz questions, clues, scoring and the daily challenge
  personal.rs        saved animals, history and study lists, as cookie values
  phylo.rs           the taxonomy as a tree, and comparisons of two lineages
  redlist.rs         IUCN Red List categories (data in redlist_data.rs, generated)
  conservation.rs    live IUCN Red List lookup
  geography.rs       broad regions and habitats, from habitat descriptions
  images.rs          photo credits and image files (generated)
  web.rs             website and JSON API (`serve` mode)
  animal.rs          Animal type, its profile, and its yes/no answers
  features.rs        the yes/no answers the classifier uses
  classifier.rs      classify by features or by asking questions
  class.rs           AnimalClass trait for the six groups
  classes/           one file per group
  database/          the animals, one file per group
    insects.rs         types of insect (orders) and an example of each
    mammals.rs  reptiles.rs  dinosaurs.rs  birds.rs  amphibians.rs  fish.rs
    arachnids.rs  crustaceans.rs  molluscs.rs  marine_invertebrates.rs  invertebrates.rs (worms)
tools/               fetch_images.py and fetch_status.py (need internet; run by hand)
templates/           askama HTML templates for the website
static/              style.css and htmx
```
