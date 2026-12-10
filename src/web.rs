//! The website. Handlers build small view-model structs; askama renders them
//! through the HTML templates in `templates/`, escaping every value.
//! tower-http adds compression, request logging and security headers, and
//! htmx (served from `static/`) adds live search and smooth page changes.

use askama::Template;
use axum::extract::{Path, Query};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Form, Json, Router};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use tower_http::compression::CompressionLayer;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::TraceLayer;

use crate::animal::Animal;
use crate::compare::{self, Measure};
use crate::conservation::{self, Assessment};
use crate::redlist::{self, Category};
use crate::database::insects::{self, InsectOrder};
use crate::geography::{self, Facet};
use crate::physical::LengthType;
use crate::taxonomy::RANKS;
use crate::personal::{self, StudyList, MAX_LISTS};
use crate::quiz::{self, Daily, DailyStatus, DailyStreak, GuessResult, Kind, Level, Stats};
use crate::{classes, classifier, database, history, images};

// ---------- server ----------

pub async fn run(port: u16) -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    tracing::info!("listening on http://0.0.0.0:{port}");
    axum::serve(listener, app()).with_graceful_shutdown(shutdown_signal()).await
}

/// The whole site as a router, also used directly by the tests.
pub fn app() -> Router {
    Router::new()
        .route("/", get(home))
        .route("/animal/{slug}", get(animal_page))
        .route("/rank/{value}", get(rank_page))
        .route("/search", get(search))
        .route("/search/live", get(live_search))
        .route("/explore", get(explore_page))
        .route("/places", get(places_page))
        .route("/region/{slug}", get(region_page))
        .route("/habitat/{slug}", get(habitat_page))
        .route("/classify", get(classify_page))
        .route("/flashcards", get(flashcards_page))
        .route("/vocabulary", get(vocabulary_page))
        .route("/groups", get(groups_page))
        .route("/insects", get(insects_page))
        .route("/compare", get(compare_page))
        .route("/history", get(history_page))
        .route("/endangered", get(endangered_page))
        .route("/new-species", get(new_species_page))
        .route("/tree", get(tree_page))
        .route("/quiz", get(quiz_home))
        .route("/quiz/play", get(quiz_play))
        .route("/quiz/answer", post(quiz_answer))
        .route("/quiz/reset", post(quiz_reset))
        .route("/daily", get(daily_page).post(daily_post))
        .route("/me", get(me_page).post(me_post))
        .route("/static/style.css", get(style_css))
        .route("/static/app.js", get(app_js))
        .route("/static/htmx.min.js", get(htmx_js))
        .route("/img/{file}", get(image_file))
        .route("/credits", get(credits_page))
        .route("/api/animals", get(api_list))
        .route("/api/animals/{slug}", get(api_one))
        .route("/api/insect-orders", get(api_insect_orders))
        .route("/api/timeline", get(api_timeline))
        .route("/healthz", get(|| async { "ok" }))
        .fallback(|| async { not_found("That page doesn't exist.", Vec::new()) })
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(SetResponseHeaderLayer::if_not_present(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::REFERRER_POLICY,
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(
                "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:",
            ),
        ))
}

/// Stop cleanly on Ctrl+C or SIGTERM (which Fly.io sends before stopping a machine).
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {},
        _ = term => {},
    }
}

/// Render a template, logging and returning a 500 if it fails.
fn render<T: Template>(t: &T) -> Response {
    match t.render() {
        Ok(html) => Html(html).into_response(),
        Err(e) => {
            tracing::error!("template error: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "Something went wrong rendering this page.").into_response()
        }
    }
}

const ONE_HOUR: &str = "public, max-age=3600";
const ONE_WEEK: &str = "public, max-age=604800";

/// An animal image built into the program (see `images`).
async fn image_file(Path(name): Path<String>) -> Response {
    match images::file(&name) {
        Some((bytes, mime)) => ([(header::CONTENT_TYPE, mime), (header::CACHE_CONTROL, ONE_WEEK)], bytes).into_response(),
        None => (StatusCode::NOT_FOUND, "No such image.").into_response(),
    }
}

async fn style_css() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8"), (header::CACHE_CONTROL, ONE_HOUR)],
        include_str!("../static/style.css"),
    )
}

async fn app_js() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8"), (header::CACHE_CONTROL, ONE_HOUR)],
        include_str!("../static/app.js"),
    )
}

async fn htmx_js() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8"), (header::CACHE_CONTROL, ONE_HOUR)],
        include_str!("../static/htmx.min.js"),
    )
}

// ---------- helpers ----------

/// URL-friendly name: "Red-tailed hawk" -> "red-tailed-hawk".
pub fn slug(a: &Animal) -> String {
    let mut out = String::new();
    for c in a.common_name.to_lowercase().replace('á', "a").chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

fn by_slug(s: &str) -> Option<&'static Animal> {
    database::all()
        .find(|a| slug(a) == s.to_lowercase())
        .or_else(|| database::find(&s.replace('-', " ")))
}

/// Percent-encode a value for use in a URL path or query.
fn url(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{b:02X}"));
        }
    }
    o
}

fn group_of(a: &Animal) -> &'static str {
    a.taxonomy.group()
}

fn is_extinct(a: &Animal) -> bool {
    a.history.lived.is_some()
}

/// The six groups in display order. Dinosaurs are class Reptilia, so they
/// appear with the reptiles.
const GROUPS: [&str; 6] = ["Mammal", "Reptile", "Bird", "Amphibian", "Fish", "Invertebrate"];

/// CSS class carrying a group's colour.
fn group_class(group: &str) -> &'static str {
    match group {
        "Mammal" => "g-mammal",
        "Reptile" => "g-reptile",
        "Bird" => "g-bird",
        "Amphibian" => "g-amphibian",
        "Fish" => "g-fish",
        "Invertebrate" => "g-invertebrate",
        _ => "g-unknown",
    }
}

fn group_icon(group: &str) -> &'static str {
    match group {
        "Mammal" => "🐘",
        "Reptile" => "🦎",
        "Bird" => "🦅",
        "Amphibian" => "🐸",
        "Fish" => "🐟",
        "Invertebrate" => "🐙",
        _ => "❓",
    }
}

fn order_icon(order: &str) -> &'static str {
    match order {
        "Coleoptera" => "🐞",
        "Lepidoptera" => "🦋",
        "Diptera" => "🪰",
        "Hymenoptera" => "🐝",
        "Orthoptera" => "🦗",
        "Blattodea" => "🪳",
        _ => "🐛",
    }
}

/// An emoji for one animal: a specific one where it exists, else its group's.
pub(crate) fn icon(a: &Animal) -> &'static str {
    const BY_NAME: &[(&str, &str)] = &[
        ("dog", "🐕"), ("human", "🧑"), ("whale shark", "🦈"), ("whale", "🐋"), ("elephant", "🐘"),
        ("bat", "🦇"), ("platypus", "🦫"), ("lion", "🦁"), ("giraffe", "🦒"), ("kangaroo", "🦘"),
        ("cobra", "🐍"), ("anaconda", "🐍"), ("turtle", "🐢"), ("tortoise", "🐢"), ("crocodile", "🐊"),
        ("komodo", "🦎"), ("iguana", "🦎"), ("tyrannosaurus", "🦖"), ("velociraptor", "🦖"),
        ("spinosaurus", "🦖"), ("allosaurus", "🦖"),
        ("hawk", "🦅"), ("eagle", "🦅"), ("falcon", "🦅"), ("penguin", "🐧"), ("ostrich", "🐦"),
        ("macaw", "🦜"), ("owl", "🦉"), ("hummingbird", "🐦"),
        ("frog", "🐸"), ("toad", "🐸"), ("shark", "🦈"), ("goldfish", "🐠"), ("seahorse", "🐠"),
        ("piranha", "🐟"), ("octopus", "🐙"), ("birdeater", "🕷️"), ("jellyfish", "🪼"),
        ("earthworm", "🪱"), ("crab", "🦀"), ("snail", "🐌"), ("sea star", "⭐"),
        ("ant", "🐜"), ("bee", "🐝"), ("butterfly", "🦋"), ("fly", "🪰"), ("ladybird", "🐞"),
        ("locust", "🦗"), ("cockroach", "🪳"), ("cicada", "🦗"),
    ];
    let name = a.common_name.to_lowercase();
    // Match whole words so "ant" doesn't match "giant".
    let words: Vec<&str> = name.split(|c: char| !c.is_alphanumeric()).collect();
    for (key, emoji) in BY_NAME {
        let hit = if key.contains(' ') { name.contains(key) } else { words.contains(key) };
        if hit {
            return emoji;
        }
    }
    if is_extinct(a) && a.taxonomy.class == "Reptilia" {
        return "🦕";
    }
    if a.taxonomy.class == "Insecta" {
        return order_icon(a.taxonomy.order);
    }
    group_icon(group_of(a))
}

/// "a mammal", "an invertebrate".
fn with_article(name: &str) -> String {
    let n = name.to_lowercase();
    let article = if n.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
    format!("{article} {n}")
}

/// Length with what it measures, when that isn't body length.
fn length_with_kind(a: &Animal) -> String {
    let p = &a.physical;
    match p.length_type {
        LengthType::Body => p.length_cm.as_length(),
        t => format!("{} ({})", p.length_cm.as_length(), t.label().to_lowercase()),
    }
}

fn origin_text(group: &str) -> Option<String> {
    history::group_origin(group)
        .map(|e| format!("{}s first appeared {}", group, history::format_mya(e.mya)))
}

// ---------- view models ----------

/// One animal card, as shown in every grid.
struct Card {
    slug: String,
    gc: &'static str,
    icon: &'static str,
    name: &'static str,
    sci: &'static str,
    length: String,
    lifespan: String,
    eyes: String,
    extinct: bool,
    /// Small image URL; cards without one show the emoji on a tinted tile.
    thumb: Option<String>,
    /// Red List badge, shown only for threatened species.
    status: Option<StatusBadge>,
}

struct StatusBadge {
    code: &'static str,
    label: &'static str,
}

fn status_badge(a: &Animal) -> Option<StatusBadge> {
    redlist::of(a)
        .filter(|c| c.threatened() || *c == Category::ExtinctInTheWild)
        .map(|c| StatusBadge { code: c.code(), label: c.label() })
}

fn image_of(a: &Animal) -> Option<&'static images::Image> {
    images::for_slug(&slug(a))
}

fn card(a: &Animal) -> Card {
    Card {
        thumb: image_of(a).map(|i| format!("/img/{}", i.small)),
        slug: url(&slug(a)),
        gc: group_class(group_of(a)),
        icon: icon(a),
        name: a.common_name,
        sci: a.taxonomy.species,
        length: length_with_kind(a),
        lifespan: a.physical.lifespan_years.map_or("Lifespan not known".to_string(), |l| l.as_lifespan()),
        eyes: a.eyes_summary(),
        extinct: is_extinct(a),
        status: status_badge(a),
    }
}

fn cards<'a>(animals: impl IntoIterator<Item = &'a Animal>) -> Vec<Card> {
    animals.into_iter().map(card).collect()
}

// ---------- home ----------

struct Section {
    id: String,
    icon: &'static str,
    title: String,
    count: usize,
    cards: Vec<Card>,
    subsections: Vec<Subsection>,
}

struct Subsection {
    title: &'static str,
    cards: Vec<Card>,
    link: Option<(&'static str, &'static str)>,
}

#[derive(Template)]
#[template(path = "home.html")]
struct HomeTpl {
    active: &'static str,
    total: usize,
    phyla: usize,
    insect_count: usize,
    order_count: usize,
    dinosaur_count: usize,
    threatened_count: usize,
    new_count: usize,
    longest: &'static str,
    oldest: &'static str,
    sections: Vec<Section>,
}

async fn home() -> Response {
    let all: Vec<&Animal> = database::all().collect();
    let mut phyla: Vec<&str> = all.iter().map(|a| a.taxonomy.phylum).collect();
    phyla.sort();
    phyla.dedup();

    let sections = GROUPS
        .iter()
        .map(|&g| {
            let members: Vec<&Animal> = all.iter().copied().filter(|a| group_of(a) == g).collect();
            let insects_here: Vec<&Animal> =
                members.iter().copied().filter(|a| a.taxonomy.class == "Insecta").collect();
            let dinos: Vec<&Animal> = members.iter().copied().filter(|a| is_extinct(a)).collect();
            let main = members
                .iter()
                .copied()
                .filter(|a| a.taxonomy.class != "Insecta" && !is_extinct(a));

            let mut subsections = Vec::new();
            if !dinos.is_empty() {
                subsections.push(Subsection {
                    title: "🦕 Dinosaurs (extinct)",
                    cards: cards(dinos),
                    link: Some(("/history", "their place in history")),
                });
            }
            if !insects_here.is_empty() {
                subsections.push(Subsection {
                    title: "🐞 Insects",
                    cards: cards(insects_here),
                    link: Some(("/insects", "by type")),
                });
            }
            Section {
                id: g.to_lowercase(),
                icon: group_icon(g),
                title: format!("{g}s"),
                count: members.len(),
                cards: cards(main),
                subsections,
            }
        })
        .collect();

    render(&HomeTpl {
        active: "home",
        total: all.len(),
        phyla: phyla.len(),
        insect_count: all.iter().filter(|a| a.taxonomy.class == "Insecta").count(),
        order_count: insects::ORDERS.len(),
        dinosaur_count: all.iter().filter(|a| is_extinct(a)).count(),
        threatened_count: all.iter().filter(|a| redlist::of(a).is_some_and(Category::threatened)).count(),
        new_count: all.iter().filter(|a| is_new_species(a)).count(),
        longest: compare::ranked(Measure::Length)[0].0.common_name,
        oldest: compare::ranked(Measure::Lifespan)[0].0.common_name,
        sections,
    })
}

// ---------- animal profile ----------

struct OrderChip {
    order: String,
    icon: &'static str,
    name: &'static str,
}

struct Stat {
    label: &'static str,
    value: String,
    rank: Option<(String, String)>,
    note: String,
}

struct RankRow {
    rank: &'static str,
    value: &'static str,
    href: String,
    italic: bool,
}

struct Relatives {
    rank: String,
    value: &'static str,
    cards: Vec<Card>,
}

struct AnimalView {
    image: Option<ImageView>,
    slug: String,
    name: &'static str,
    sci: &'static str,
    icon: &'static str,
    gc: &'static str,
    group: &'static str,
    group_with_article: String,
    insect_order: Option<OrderChip>,
    lived: Option<&'static str>,
    why: Option<&'static str>,
    stats: Vec<Stat>,
    taxonomy: Vec<RankRow>,
    physical: Vec<(&'static str, String)>,
    traits: Vec<(&'static str, String)>,
    named: &'static str,
    group_origin: Option<String>,
    events: &'static [&'static str],
    notable: &'static [&'static str],
    relatives: Option<Relatives>,
    conservation: Option<ConservationView>,
    conservation_notice: Option<String>,
    /// Built-in Red List category, shown when there is no live assessment.
    redlist: Option<RedListView>,
    redlist_checked: &'static str,
    cites_url: String,
    threatened: bool,
    places: Vec<PlaceChip>,
}

struct PlaceChip {
    href: String,
    label: &'static str,
}

struct RedListView {
    code: &'static str,
    label: &'static str,
    meaning: &'static str,
    threatened: bool,
}

struct ConservationView {
    category: String,
    category_code: String,
    population_trend: String,
    assessment_date: String,
    threats: Vec<String>,
    source_url: String,
    threatened: bool,
}

#[derive(Template)]
#[template(path = "animal.html")]
struct AnimalTpl {
    active: &'static str,
    a: AnimalView,
    me: MeActions,
}

fn stat(a: &Animal, m: Measure, label: &'static str) -> Stat {
    let value = m.value(a).map_or("Not well measured".to_string(), |r| m.format(&r));
    let rank = compare::position(m, a).map(|(i, n)| {
        let what = match m {
            Measure::Length => "longest",
            Measure::Weight => "heaviest",
            Measure::Lifespan => "longest-lived",
        };
        (format!("/compare?by={}#{}", m.key(), url(&slug(a))), format!("#{i} of {n} {what}"))
    });
    Stat { label, value, rank, note: "Not ranked".to_string() }
}

fn animal_view(
    a: &'static Animal,
    conservation: Option<Assessment>,
    conservation_notice: Option<String>,
) -> AnimalView {
    let p = &a.physical;
    let t = &a.traits;
    let g = group_of(a);
    let order = insects::order_of(a);

    let mut stats = vec![
        stat(a, Measure::Length, p.length_type.label()),
        stat(a, Measure::Weight, "Weight"),
        stat(a, Measure::Lifespan, if is_extinct(a) { "Lifespan (estimated)" } else { "Lifespan" }),
    ];
    stats.push(Stat { label: "Eyes", value: a.eyes_summary(), rank: None, note: p.eyes.kind.label().to_string() });

    let taxonomy = RANKS
        .iter()
        .zip(a.taxonomy.ranks())
        .enumerate()
        .map(|(i, (rank, value))| RankRow { rank, value, href: url(value), italic: i >= 5 })
        .collect();

    let physical = vec![
        (p.length_type.label(), p.length_cm.as_length()),
        ("Body covering", p.covering.label().to_string()),
        ("Skeleton", p.skeleton.label().to_string()),
        ("Legs", p.legs.to_string()),
        ("Body heat", p.body_temp.label().to_string()),
        ("Breathing", p.breathing.label().to_string()),
        ("Eyes", format!("{} · {}", a.eyes_summary(), p.eyes.kind.label())),
        ("Vision", p.eyes.vision.to_string()),
    ];

    let moves: Vec<&str> = t.movement.iter().map(|m| m.label()).collect();
    let mut traits = vec![
        ("Diet", t.diet.label().to_string()),
        ("Region", a.region().to_string()),
        ("Reproduction", t.reproduction.label().to_string()),
    ];
    if let Some(o) = order {
        traits.push(("Grows by", o.metamorphosis.label().to_string()));
    }
    traits.push(("Feeds milk", if t.feeds_milk { "Yes" } else { "No" }.to_string()));
    traits.push(("Moves by", moves.join(", ")));

    // Relatives: others sharing the deepest rank possible, below kingdom.
    let ranks = a.taxonomy.ranks();
    let relatives = (1..6).rev().find_map(|i| {
        let rel: Vec<&Animal> = database::all()
            .filter(|o| o.common_name != a.common_name && o.taxonomy.ranks()[i] == ranks[i])
            .collect();
        (!rel.is_empty()).then(|| Relatives { rank: RANKS[i].to_lowercase(), value: ranks[i], cards: cards(rel) })
    });
    let places = geography::REGIONS
        .iter()
        .filter(|facet| geography::animal_matches_region(a, facet.slug))
        .map(|facet| PlaceChip {
            href: format!("/region/{}", facet.slug),
            label: facet.label,
        })
        .chain(
            geography::HABITATS
                .iter()
                .filter(|facet| geography::animal_matches_habitat(a, facet.slug))
                .map(|facet| PlaceChip {
                    href: format!("/habitat/{}", facet.slug),
                    label: facet.label,
                }),
        )
        .collect();

    AnimalView {
        image: image_of(a).map(|i| image_view(i, a, true)),
        slug: url(&slug(a)),
        name: a.common_name,
        sci: a.taxonomy.species,
        icon: icon(a),
        gc: group_class(g),
        group: g,
        group_with_article: with_article(g),
        insect_order: order.map(|o| OrderChip { order: url(o.order), icon: order_icon(o.order), name: o.name }),
        lived: a.history.lived,
        why: classifier::classify(&a.features()).map(|c| c.question()),
        stats,
        taxonomy,
        physical,
        traits,
        named: a.history.named,
        group_origin: origin_text(g),
        events: a.history.events,
        notable: t.notable,
        relatives,
        threatened: match &conservation {
            Some(c) => c.is_threatened(),
            None => redlist::of(a).is_some_and(Category::threatened),
        },
        redlist: redlist::of(a).map(|c| RedListView {
            code: c.code(),
            label: c.label(),
            meaning: c.meaning(),
            threatened: c.threatened(),
        }),
        redlist_checked: redlist::CHECKED,
        conservation: conservation.map(|c| {
            let source_url = c.source_url();
            let threatened = c.is_threatened();
            ConservationView {
                category: c.category,
                category_code: c.category_code,
                population_trend: c.population_trend.unwrap_or_else(|| "Not reported".to_string()),
                assessment_date: c.assessment_date.unwrap_or_else(|| "Not reported".to_string()),
                threats: c.threats,
                source_url,
                threatened,
            }
        }),
        conservation_notice,
        cites_url: format!(
            "https://checklist.cites.org/#/en/search/output_layout=alphabetical&level_of_listing=0&show_synonyms=1&show_author=1&scientific_name={}",
            url(a.taxonomy.species)
        ),
        places,
    }
}

async fn animal_page(jar: CookieJar, Path(s): Path<String>) -> Response {
    match by_slug(&s) {
        Some(a) => {
            let (assessment, notice) = match conservation::lookup(a).await {
                Ok(Some(assessment)) => (Some(assessment), None),
                Ok(None) => (
                    None,
                    Some("No IUCN assessment was found for this scientific name.".to_string()),
                ),
                Err(error) => {
                    if !error.starts_with("Live IUCN lookup is not configured") {
                        tracing::warn!(species = a.taxonomy.species, %error, "IUCN lookup failed");
                    }
                    (None, Some(error))
                }
            };
            let me = personal_from(&jar);
            let mut seen = me.seen.clone();
            personal::remember(&mut seen, &slug(a), personal::MAX_SEEN);
            let page = render(&AnimalTpl {
                active: "",
                me: me_actions(&me, a, format!("/animal/{}", url(&slug(a)))),
                a: animal_view(a, assessment, notice),
            });
            (jar.add(keep(SEEN_COOKIE, personal::encode_slugs(&seen))), page).into_response()
        }
        None => not_found(
            &format!("No animal called \"{s}\"."),
            cards(database::suggest(&s.replace('-', " "))),
        ),
    }
}

// ---------- not found, rank, search ----------

#[derive(Template)]
#[template(path = "not_found.html")]
struct NotFoundTpl {
    active: &'static str,
    message: String,
    suggestions: Vec<Card>,
}

fn not_found(message: &str, suggestions: Vec<Card>) -> Response {
    let mut r = render(&NotFoundTpl { active: "", message: message.to_string(), suggestions });
    *r.status_mut() = StatusCode::NOT_FOUND;
    r
}

#[derive(Template)]
#[template(path = "rank.html")]
struct RankTpl {
    active: &'static str,
    rank: &'static str,
    value: String,
    cards: Vec<Card>,
}

async fn rank_page(Path(value): Path<String>) -> Response {
    let matches = database::at_rank(&value);
    match matches.first() {
        None => not_found(&format!("No animals at a rank called \"{value}\"."), Vec::new()),
        Some(&(rank, _)) => render(&RankTpl {
            active: "",
            rank,
            value,
            cards: cards(matches.iter().map(|(_, a)| *a)),
        }),
    }
}

#[derive(Deserialize)]
struct SearchParams {
    q: Option<String>,
}

/// Animals matching `q` by name, scientific name, nickname, any rank or insect type.
fn matching(q: &str) -> Vec<&'static Animal> {
    let needle = q.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let order_hits: Vec<&InsectOrder> =
        insects::ORDERS.iter().filter(|o| o.name.to_lowercase().contains(&needle)).collect();
    database::all()
        .filter(|a| {
            a.common_name.to_lowercase().contains(&needle)
                || a.taxonomy.species.to_lowercase().contains(&needle)
                || a.aliases.iter().any(|al| al.contains(&needle))
                || a.taxonomy.ranks().iter().any(|r| r.to_lowercase().contains(&needle))
                || order_hits.iter().any(|o| o.order == a.taxonomy.order && a.taxonomy.class == "Insecta")
        })
        .collect()
}

#[derive(Template)]
#[template(path = "search.html")]
struct SearchTpl {
    active: &'static str,
    query: String,
    cards: Vec<Card>,
    suggestions: Vec<Card>,
}

async fn search(Query(p): Query<SearchParams>) -> Response {
    let q = p.q.unwrap_or_default().trim().to_string();
    if q.is_empty() {
        return Redirect::to("/").into_response();
    }
    if let Some(a) = database::find(&q) {
        return Redirect::to(&format!("/animal/{}", url(&slug(a)))).into_response();
    }
    if !database::at_rank(&q).is_empty() {
        return Redirect::to(&format!("/rank/{}", url(&q))).into_response();
    }
    let hits = matching(&q);
    let suggestions = if hits.is_empty() { cards(database::suggest(&q)) } else { Vec::new() };
    render(&SearchTpl { active: "", query: q, cards: cards(hits), suggestions })
}

/// The live results under the home page search box, fetched by htmx as you type.
#[derive(Template)]
#[template(path = "live.html")]
struct LiveTpl {
    query: String,
    cards: Vec<Card>,
    suggestions: Vec<Card>,
    more: bool,
}

const LIVE_LIMIT: usize = 12;

async fn live_search(Query(p): Query<SearchParams>) -> Response {
    let q = p.q.unwrap_or_default().trim().to_string();
    let hits = matching(&q);
    let suggestions = if hits.is_empty() { cards(database::suggest(&q)) } else { Vec::new() };
    render(&LiveTpl {
        more: hits.len() > LIVE_LIMIT,
        cards: cards(hits.into_iter().take(LIVE_LIMIT)),
        suggestions,
        query: q,
    })
}

// ---------- explore ----------

struct FilterOption {
    slug: String,
    value: String,
    selected: bool,
}

#[derive(Template)]
#[template(path = "explore.html")]
struct ExploreTpl {
    active: &'static str,
    diets: Vec<FilterOption>,
    habitat_text: String,
    habitats: Vec<FilterOption>,
    regions: Vec<FilterOption>,
    reproductions: Vec<FilterOption>,
    coverings: Vec<FilterOption>,
    movements: Vec<FilterOption>,
    cards: Vec<Card>,
}

#[derive(Deserialize, Default)]
struct ExploreParams {
    diet: Option<String>,
    habitat: Option<String>,
    habitat_text: Option<String>,
    region: Option<String>,
    reproduction: Option<String>,
    covering: Option<String>,
    movement: Option<String>,
}

fn filter_options<'a>(
    values: impl Iterator<Item = &'a str>,
    selected: &str,
) -> Vec<FilterOption> {
    values
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|value| FilterOption {
            slug: value.to_string(),
            value: value.to_string(),
            selected: value.eq_ignore_ascii_case(selected),
        })
        .collect()
}

fn facet_options(facets: &[Facet], selected: &str) -> Vec<FilterOption> {
    facets
        .iter()
        .map(|facet| FilterOption {
            slug: facet.slug.to_string(),
            value: facet.label.to_string(),
            selected: facet.slug == selected,
        })
        .collect()
}

async fn explore_page(Query(p): Query<ExploreParams>) -> Response {
    let diet = p.diet.unwrap_or_default();
    let habitat = p.habitat.unwrap_or_default();
    let habitat_text = p.habitat_text.unwrap_or_default();
    let region = p.region.unwrap_or_default();
    let reproduction = p.reproduction.unwrap_or_default();
    let covering = p.covering.unwrap_or_default();
    let movement = p.movement.unwrap_or_default();
    let habitat_query = habitat_text.to_lowercase();

    let animals: Vec<&Animal> = database::all()
        .filter(|a| {
            (diet.is_empty() || a.traits.diet.label().eq_ignore_ascii_case(&diet))
                && (habitat.is_empty() || geography::animal_matches_habitat(a, &habitat))
                && (habitat_query.is_empty()
                    || a.traits.habitat.to_lowercase().contains(&habitat_query))
                && (region.is_empty() || geography::animal_matches_region(a, &region))
                && (reproduction.is_empty()
                    || a.traits.reproduction.label().eq_ignore_ascii_case(&reproduction))
                && (covering.is_empty()
                    || a.physical.covering.label().eq_ignore_ascii_case(&covering))
                && (movement.is_empty()
                    || a.traits
                        .movement
                        .iter()
                        .any(|m| m.label().eq_ignore_ascii_case(&movement)))
        })
        .collect();

    let all: Vec<&Animal> = database::all().collect();
    render(&ExploreTpl {
        active: "explore",
        diets: filter_options(all.iter().map(|a| a.traits.diet.label()), &diet),
        habitats: facet_options(geography::HABITATS, &habitat),
        regions: facet_options(geography::REGIONS, &region),
        reproductions: filter_options(
            all.iter().map(|a| a.traits.reproduction.label()),
            &reproduction,
        ),
        coverings: filter_options(all.iter().map(|a| a.physical.covering.label()), &covering),
        movements: filter_options(
            all.iter()
                .flat_map(|a| a.traits.movement.iter().map(|m| m.label())),
            &movement,
        ),
        habitat_text,
        cards: cards(animals),
    })
}

struct PlaceLink {
    href: String,
    name: &'static str,
    count: usize,
    description: &'static str,
}

#[derive(Template)]
#[template(path = "places.html")]
struct PlacesTpl {
    active: &'static str,
    regions: Vec<PlaceLink>,
    habitats: Vec<PlaceLink>,
}

#[derive(Template)]
#[template(path = "place.html")]
struct PlaceTpl {
    active: &'static str,
    title: &'static str,
    kind: &'static str,
    description: &'static str,
    cards: Vec<Card>,
}

fn place_links(facets: &[Facet], region: bool) -> Vec<PlaceLink> {
    facets
        .iter()
        .filter_map(|facet| {
            let animals: Vec<&Animal> = database::all()
                .filter(|animal| {
                    if region {
                        geography::animal_matches_region(animal, facet.slug)
                    } else {
                        geography::animal_matches_habitat(animal, facet.slug)
                    }
                })
                .collect();
            (!animals.is_empty()).then_some(PlaceLink {
                href: format!("/{}/{slug}", if region { "region" } else { "habitat" }, slug = facet.slug),
                name: facet.label,
                count: animals.len(),
                description: if region {
                    "Animals whose habitat description mentions this broad region."
                } else {
                    "Animals whose habitat description mentions this habitat type."
                },
            })
        })
        .collect()
}

async fn places_page() -> Response {
    render(&PlacesTpl {
        active: "places",
        regions: place_links(geography::REGIONS, true),
        habitats: place_links(geography::HABITATS, false),
    })
}

fn place_page(slug: &str, region: bool) -> Response {
    let facets = if region { geography::REGIONS } else { geography::HABITATS };
    let Some(facet) = geography::facet(facets, slug) else {
        return not_found("That place page doesn't exist.", Vec::new());
    };
    let animals: Vec<&Animal> = database::all()
        .filter(|animal| {
            if region {
                geography::animal_matches_region(animal, slug)
            } else {
                geography::animal_matches_habitat(animal, slug)
            }
        })
        .collect();
    if animals.is_empty() {
        return not_found("No animals are tagged with that broad place category.", Vec::new());
    }

    render(&PlaceTpl {
        active: "places",
        title: facet.label,
        kind: if region { "World region" } else { "Habitat" },
        description: if region {
            "These animals' existing habitat descriptions mention this broad region. This is a discovery aid, not a precise range map."
        } else {
            "These animals' existing habitat descriptions mention this habitat type. Categories are inferred from the descriptions."
        },
        cards: cards(animals),
    })
}

async fn region_page(Path(slug): Path<String>) -> Response {
    place_page(&slug, true)
}

async fn habitat_page(Path(slug): Path<String>) -> Response {
    place_page(&slug, false)
}

// ---------- endangered and new species ----------

struct StatusGroup {
    code: &'static str,
    label: &'static str,
    meaning: &'static str,
    threatened: bool,
    cards: Vec<Card>,
}

#[derive(Template)]
#[template(path = "endangered.html")]
struct EndangeredTpl {
    active: &'static str,
    threatened: Vec<StatusGroup>,
    others: Vec<StatusGroup>,
    unlisted: Vec<Card>,
    checked: &'static str,
}

async fn endangered_page() -> Response {
    let living: Vec<&Animal> = database::all().filter(|a| !is_extinct(a)).collect();
    let groups: Vec<StatusGroup> = Category::ALL
        .into_iter()
        .filter_map(|c| {
            let mut animals: Vec<&Animal> =
                living.iter().copied().filter(|a| redlist::of(a) == Some(c)).collect();
            animals.sort_by_key(|a| a.common_name);
            (!animals.is_empty()).then(|| StatusGroup {
                code: c.code(),
                label: c.label(),
                meaning: c.meaning(),
                threatened: c.threatened(),
                cards: cards(animals),
            })
        })
        .collect();
    let (threatened, others): (Vec<_>, Vec<_>) =
        groups.into_iter().partition(|g| g.threatened || g.code == "EW" || g.code == "EX");
    render(&EndangeredTpl {
        active: "",
        threatened,
        others,
        unlisted: cards(living.iter().copied().filter(|a| redlist::of(a).is_none())),
        checked: redlist::CHECKED,
    })
}

/// Species described in this year or later count as "new to science".
const NEW_SINCE: u16 = 2000;

fn is_new_species(a: &Animal) -> bool {
    !is_extinct(a) && a.history.year_named().is_some_and(|y| y >= NEW_SINCE)
}

struct Discovery {
    year: u16,
    by: &'static str,
    story: Option<&'static str>,
    card: Card,
}

#[derive(Template)]
#[template(path = "new_species.html")]
struct NewSpeciesTpl {
    active: &'static str,
    since: u16,
    found: Vec<Discovery>,
}

async fn new_species_page() -> Response {
    let mut found: Vec<Discovery> = database::all()
        .filter(|a| is_new_species(a))
        .map(|a| Discovery {
            year: a.history.year_named().unwrap_or(NEW_SINCE),
            by: a.history.named,
            story: a.history.events.first().copied(),
            card: card(a),
        })
        .collect();
    found.sort_by(|x, y| y.year.cmp(&x.year).then(x.card.name.cmp(y.card.name)));
    render(&NewSpeciesTpl { active: "", since: NEW_SINCE, found })
}

// ---------- classify ----------

struct ClassResult {
    icon: &'static str,
    name: &'static str,
    with_article: String,
    gc: &'static str,
    traits: &'static [&'static str],
    examples: String,
}

struct NextQuestion {
    number: usize,
    total: usize,
    percent: usize,
    question: &'static str,
}

#[derive(Template)]
#[template(path = "classify.html")]
struct ClassifyTpl {
    active: &'static str,
    answers: String,
    result: Option<ClassResult>,
    next: Option<NextQuestion>,
    recap: Vec<(&'static str, bool)>,
}

#[derive(Deserialize)]
struct ClassifyParams {
    /// Answers so far, one letter per question: "nny" = no, no, yes.
    a: Option<String>,
}

async fn classify_page(jar: CookieJar, Query(p): Query<ClassifyParams>) -> Response {
    let answers: String = p.a.unwrap_or_default().chars().filter(|c| *c == 'y' || *c == 'n').take(6).collect();
    let all = classes::all();
    let recap = all.iter().zip(answers.chars()).map(|(c, ans)| (c.question(), ans == 'y')).collect();

    let result = answers.find('y').map(|i| {
        let c = all[i];
        ClassResult {
            icon: group_icon(c.name()),
            name: c.name(),
            with_article: with_article(c.name()),
            gc: group_class(c.name()),
            traits: c.traits(),
            examples: c.examples().join(", "),
        }
    });
    let next = (result.is_none() && answers.len() < all.len()).then(|| NextQuestion {
        number: answers.len() + 1,
        total: all.len(),
        percent: answers.len() * 100 / all.len(),
        question: all[answers.len()].question(),
    });
    let finished = result.is_some() || answers.len() == all.len();
    let jar = if finished {
        let mut recent = personal_from(&jar).recent;
        personal::add_recent(&mut recent, &answers, personal::now_minute());
        jar.add(keep(RECENT_COOKIE, personal::encode_recent(&recent)))
    } else {
        jar
    };
    (jar, render(&ClassifyTpl { active: "classify", answers, result, next, recap })).into_response()
}

// ---------- flashcards ----------

struct Flashcard {
    number: usize,
    slug: String,
    name: &'static str,
    sci: &'static str,
    group: &'static str,
    gc: &'static str,
    taxonomy: Vec<RankRow>,
    habitat: &'static str,
    diet: String,
    reproduction: String,
    movement: String,
}

#[derive(Template)]
#[template(path = "flashcards.html")]
struct FlashcardsTpl {
    active: &'static str,
    filters: Vec<Filter>,
    cards: Vec<Flashcard>,
}

#[derive(Deserialize, Default)]
struct FlashcardParams {
    group: Option<String>,
}

async fn flashcards_page(Query(params): Query<FlashcardParams>) -> Response {
    let group = params
        .group
        .as_deref()
        .and_then(|value| GROUPS.iter().copied().find(|candidate| candidate.eq_ignore_ascii_case(value)));
    let filters = std::iter::once(Filter {
        href: "/flashcards".to_string(),
        label: "All groups",
        gc: "",
        on: group.is_none(),
    })
    .chain(GROUPS.iter().map(|&name| Filter {
        href: format!("/flashcards?group={}", url(name)),
        label: name,
        gc: group_class(name),
        on: group == Some(name),
    }))
    .collect();

    let cards = database::all()
        .filter(|animal| group.is_none_or(|selected| group_of(animal) == selected))
        .enumerate()
        .map(|(index, animal)| Flashcard {
            number: index + 1,
            slug: url(&slug(animal)),
            name: animal.common_name,
            sci: animal.taxonomy.species,
            group: group_of(animal),
            gc: group_class(group_of(animal)),
            taxonomy: RANKS
                .iter()
                .zip(animal.taxonomy.ranks())
                .enumerate()
                .map(|(i, (rank, value))| RankRow {
                    rank,
                    value,
                    href: url(value),
                    italic: i >= 5,
                })
                .collect(),
            habitat: animal.traits.habitat,
            diet: animal.traits.diet.label().to_string(),
            reproduction: animal.traits.reproduction.label().to_string(),
            movement: animal.traits.movement.iter().map(|m| m.label()).collect::<Vec<_>>().join(", "),
        })
        .collect();

    render(&FlashcardsTpl { active: "flashcards", filters, cards })
}

// ---------- taxonomy vocabulary ----------

struct VocabularyTerm {
    value: String,
    href: String,
}

struct VocabularyRank {
    rank: &'static str,
    description: &'static str,
    count: usize,
    examples: Vec<VocabularyTerm>,
    browse_href: String,
}

#[derive(Clone, Copy)]
struct VocabularyConcept {
    term: &'static str,
    definition: &'static str,
}

#[derive(Template)]
#[template(path = "vocabulary.html")]
struct VocabularyTpl {
    active: &'static str,
    ranks: Vec<VocabularyRank>,
    concepts: Vec<VocabularyConcept>,
}

const RANK_DESCRIPTIONS: [&str; 7] = [
    "The broadest rank used here. All animals in this project belong to Animalia.",
    "A major body-plan group. Chordata includes animals with a backbone; Arthropoda includes insects and other joint-legged animals.",
    "A major group within a phylum. Mammalia, Aves and Insecta are examples of classes.",
    "A group of related families, such as Carnivora among mammals or Lepidoptera among insects.",
    "A group of related genera. For example, Felidae is the cat family.",
    "A group of closely related species. A genus name is the first word of a scientific name.",
    "The basic named unit in this dataset. Its scientific name is usually a two-word genus-and-species binomial.",
];

const VOCABULARY_CONCEPTS: &[VocabularyConcept] = &[
    VocabularyConcept {
        term: "Taxonomy",
        definition: "The system scientists use to name and group living things by shared relationships.",
    },
    VocabularyConcept {
        term: "Taxon",
        definition: "A named group at any taxonomic rank. Mammalia and Canis are both taxa.",
    },
    VocabularyConcept {
        term: "Scientific name",
        definition: "A standardized species name. In a binomial, the genus comes first and the species epithet second; both are usually italicized.",
    },
    VocabularyConcept {
        term: "Everyday group",
        definition: "Mammal, reptile, bird, amphibian, fish or invertebrate. These familiar groups do not always match one scientific class.",
    },
];

async fn vocabulary_page() -> Response {
    let animals: Vec<&Animal> = database::all().collect();
    let ranks = RANKS
        .iter()
        .enumerate()
        .map(|(index, &rank)| {
            let values: BTreeSet<&str> = animals.iter().map(|animal| animal.taxonomy.ranks()[index]).collect();
            let browse_href = values
                .iter()
                .next()
                .map(|value| format!("/rank/{}", url(value)))
                .unwrap_or_else(|| "/".to_string());
            VocabularyRank {
                rank,
                description: RANK_DESCRIPTIONS[index],
                count: values.len(),
                examples: values
                    .into_iter()
                    .take(4)
                    .map(|value| VocabularyTerm {
                        value: value.to_string(),
                        href: format!("/rank/{}", url(value)),
                    })
                    .collect(),
                browse_href,
            }
        })
        .collect();
    render(&VocabularyTpl { active: "vocabulary", ranks, concepts: VOCABULARY_CONCEPTS.to_vec() })
}

// ---------- groups ----------

struct GroupView {
    icon: &'static str,
    name: &'static str,
    gc: &'static str,
    anchor: String,
    count: usize,
    question: &'static str,
    origin: Option<String>,
    traits: &'static [&'static str],
    examples: String,
}

#[derive(Template)]
#[template(path = "groups.html")]
struct GroupsTpl {
    active: &'static str,
    groups: Vec<GroupView>,
}

async fn groups_page() -> Response {
    let groups = classes::all()
        .iter()
        .map(|c| GroupView {
            icon: group_icon(c.name()),
            name: c.name(),
            gc: group_class(c.name()),
            anchor: c.name().to_lowercase(),
            count: database::all().filter(|a| group_of(a) == c.name()).count(),
            question: c.question(),
            origin: origin_text(c.name()),
            traits: c.traits(),
            examples: c.examples().join(", "),
        })
        .collect();
    render(&GroupsTpl { active: "groups", groups })
}

// ---------- insects ----------

struct OrderView {
    order: &'static str,
    name: &'static str,
    icon: &'static str,
    species: &'static str,
    metamorphosis: &'static str,
    features: &'static [&'static str],
    examples: Vec<Card>,
}

#[derive(Template)]
#[template(path = "insects.html")]
struct InsectsTpl {
    active: &'static str,
    orders: Vec<OrderView>,
}

async fn insects_page() -> Response {
    let orders = insects::ORDERS
        .iter()
        .map(|o| OrderView {
            order: o.order,
            name: o.name,
            icon: order_icon(o.order),
            species: o.species,
            metamorphosis: o.metamorphosis.label(),
            features: o.features,
            examples: cards(insects::ANIMALS.iter().filter(|a| a.taxonomy.order == o.order)),
        })
        .collect();
    render(&InsectsTpl { active: "insects", orders })
}

// ---------- compare ----------

struct Tab {
    href: String,
    label: &'static str,
    on: bool,
}

struct Filter {
    href: String,
    label: &'static str,
    gc: &'static str,
    on: bool,
}

struct BarRow {
    slug: String,
    gc: &'static str,
    name: &'static str,
    group: &'static str,
    width: String,
    value: String,
}

#[derive(Template)]
#[template(path = "compare.html")]
struct CompareTpl {
    active: &'static str,
    title: &'static str,
    tabs: Vec<Tab>,
    filters: Vec<Filter>,
    rows: Vec<BarRow>,
    left_out: usize,
}

#[derive(Deserialize)]
struct CompareParams {
    by: Option<String>,
    group: Option<String>,
}

async fn compare_page(Query(p): Query<CompareParams>) -> Response {
    let m = p.by.as_deref().and_then(Measure::parse).unwrap_or(Measure::Length);
    let group = p.group.as_deref().and_then(|g| GROUPS.iter().copied().find(|x| *x == g));

    let all_rows = compare::ranked(m);
    let left_out = database::all().count() - all_rows.len();
    let rows: Vec<_> = all_rows.into_iter().filter(|(a, _)| group.is_none_or(|g| group_of(a) == g)).collect();

    let group_q = group.map_or(String::new(), |g| format!("&group={g}"));
    let tabs = Measure::ALL
        .iter()
        .map(|mm| Tab { href: format!("/compare?by={}{group_q}", mm.key()), label: mm.title(), on: *mm == m })
        .collect();
    let mut filters = vec![Filter {
        href: format!("/compare?by={}", m.key()),
        label: "All groups",
        gc: "",
        on: group.is_none(),
    }];
    filters.extend(GROUPS.iter().map(|&g| Filter {
        href: format!("/compare?by={}&group={g}", m.key()),
        label: g,
        gc: group_class(g),
        on: group == Some(g),
    }));

    let min = rows.iter().map(|(_, r)| r.mid()).fold(f32::MAX, f32::min);
    let max = rows.iter().map(|(_, r)| r.mid()).fold(0.0, f32::max);
    let rows = rows
        .iter()
        .map(|(a, r)| {
            let kind = match (m, a.physical.length_type) {
                (Measure::Length, LengthType::Body) | (Measure::Weight, _) | (Measure::Lifespan, _) => String::new(),
                (Measure::Length, t) => format!(" ({})", t.label().to_lowercase()),
            };
            BarRow {
                slug: url(&slug(a)),
                gc: group_class(group_of(a)),
                name: a.common_name,
                group: group_of(a),
                width: format!("{:.1}", compare::log_fraction(r.mid(), min, max) * 100.0),
                value: format!("{}{kind}", m.format(r)),
            }
        })
        .collect();

    render(&CompareTpl { active: "compare", title: m.title(), tabs, filters, rows, left_out })
}

// ---------- history ----------

struct GroupLink {
    gc: &'static str,
    anchor: String,
    plural: String,
}

struct EraView {
    when: String,
    title: &'static str,
    detail: &'static str,
    group: Option<GroupLink>,
}

struct NamedRow {
    year: u16,
    slug: String,
    name: &'static str,
    sci: &'static str,
    by: &'static str,
}

#[derive(Template)]
#[template(path = "history.html")]
struct HistoryTpl {
    active: &'static str,
    eras: Vec<EraView>,
    dinosaurs: Vec<Card>,
    named: Vec<NamedRow>,
}

async fn history_page() -> Response {
    let eras = history::TIMELINE
        .iter()
        .map(|e| EraView {
            when: history::format_mya(e.mya),
            title: e.title,
            detail: e.detail,
            group: e.group.map(|g| GroupLink {
                gc: group_class(g),
                anchor: g.to_lowercase(),
                plural: if g == "Fish" { "fish".to_string() } else { format!("{}s", g.to_lowercase()) },
            }),
        })
        .collect();

    let mut named: Vec<NamedRow> = database::all()
        .filter_map(|a| {
            a.history.year_named().map(|year| NamedRow {
                year,
                slug: url(&slug(a)),
                name: a.common_name,
                sci: a.taxonomy.species,
                by: a.history.named,
            })
        })
        .collect();
    named.sort_by(|x, y| x.year.cmp(&y.year).then(x.name.cmp(y.name)));

    render(&HistoryTpl {
        active: "history",
        eras,
        dinosaurs: cards(database::all().filter(|a| is_extinct(a))),
        named,
    })
}

// ---------- tree ----------

/// One line of the tree page: the start of a group, a species, or the end of a group.
/// The template turns these into nested `<details>` elements, which open and
/// close without JavaScript.
struct TreeItem {
    kind: &'static str,
    rank: &'static str,
    name: &'static str,
    count: usize,
    href: String,
    open: bool,
    /// "shared", "path-a" or "path-b" when comparing, else empty.
    class: &'static str,
    badge: &'static str,
    icon: &'static str,
    common: &'static str,
    compare_href: String,
}

/// "Show down to" choices: how many ranks start open.
struct DepthLink {
    label: &'static str,
    href: String,
    on: bool,
}

struct AnimalChoice {
    slug: String,
    name: &'static str,
    sel_a: bool,
    sel_b: bool,
}

struct LadderRow {
    rank: &'static str,
    a: &'static str,
    b: &'static str,
    href_a: String,
    href_b: String,
    shared: bool,
    split: bool,
    italic: bool,
}

struct CladeLine {
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    class: &'static str,
}

struct CladeNode {
    x: i32,
    y: i32,
    class: &'static str,
    label: &'static str,
    lx: i32,
    ly: i32,
    anchor: &'static str,
    italic: bool,
}

struct Side {
    slug: String,
    name: &'static str,
    sci: &'static str,
    icon: &'static str,
    gc: &'static str,
}

struct CompareView {
    a: Side,
    b: Side,
    shared: usize,
    same: bool,
    ancestor: Option<(&'static str, &'static str, String)>,
    split: Option<(&'static str, &'static str, &'static str)>,
    relatives: usize,
    note: Option<&'static str>,
    rows: Vec<LadderRow>,
    axis: Vec<(i32, &'static str)>,
    lines: Vec<CladeLine>,
    nodes: Vec<CladeNode>,
    leaf_a: (i32, i32),
    leaf_b: (i32, i32),
    swap_href: String,
}

struct ExamplePair {
    href: String,
    label: String,
}

#[derive(Template)]
#[template(path = "tree.html")]
struct TreeTpl {
    active: &'static str,
    items: Vec<TreeItem>,
    depths: Vec<DepthLink>,
    choices: Vec<AnimalChoice>,
    open_key: &'static str,
    compare: Option<CompareView>,
    picking_b: Option<&'static str>,
    missing: Vec<String>,
    examples: Vec<ExamplePair>,
    clear_href: String,
}

#[derive(Deserialize)]
struct TreeParams {
    a: Option<String>,
    b: Option<String>,
    open: Option<String>,
}

/// A link to the tree page with these settings.
fn tree_href(a: Option<&Animal>, b: Option<&Animal>, open: &str) -> String {
    let mut q = vec![];
    if let Some(a) = a {
        q.push(format!("a={}", url(&slug(a))));
    }
    if let Some(b) = b {
        q.push(format!("b={}", url(&slug(b))));
    }
    if open != DEFAULT_OPEN {
        q.push(format!("open={open}"));
    }
    if q.is_empty() { "/tree".to_string() } else { format!("/tree?{}", q.join("&")) }
}

const DEFAULT_OPEN: &str = "class";

/// Flatten the tree into start/species/end items, marking each animal's path.
fn tree_items(
    nodes: &[crate::phylo::Node],
    path: &mut Vec<&'static str>,
    depth_open: usize,
    a: Option<&'static Animal>,
    b: Option<&'static Animal>,
    open_key: &str,
    out: &mut Vec<TreeItem>,
) {
    let compare = a.zip(b).map(|(a, b)| crate::phylo::Comparison::new(a, b));
    for n in nodes {
        path.push(n.name);
        let on = |x: Option<&Animal>| x.is_some_and(|x| x.taxonomy.ranks()[..path.len()] == path[..]);
        let (on_a, on_b) = (on(a), on(b));
        let class = match (on_a, on_b && a.is_some()) {
            (true, true) => "shared",
            (true, false) => "path-a",
            (false, true) => "path-b",
            _ => "",
        };
        match n.animal {
            Some(animal) => {
                let badge = match (on_a, on_b) {
                    (true, true) => "A and B",
                    (true, false) => "A",
                    (false, true) => "B",
                    _ => "",
                };
                // Picking from the tree: the first pick sets A, the next sets B.
                let compare_href = match (a, b) {
                    (Some(x), _) if x.common_name == animal.common_name => String::new(),
                    (Some(x), _) => tree_href(Some(x), Some(animal), open_key),
                    (None, _) => tree_href(Some(animal), None, open_key),
                };
                out.push(TreeItem {
                    kind: "leaf",
                    rank: n.rank(),
                    name: n.name,
                    count: 1,
                    href: url(&slug(animal)),
                    open: false,
                    class,
                    badge,
                    icon: icon(animal),
                    common: animal.common_name,
                    compare_href,
                });
            }
            None => {
                let is_ancestor = compare.as_ref().is_some_and(|c| on_a && on_b && path.len() == c.shared);
                out.push(TreeItem {
                    kind: "open",
                    rank: n.rank(),
                    name: n.name,
                    count: n.count,
                    href: url(n.name),
                    // Open down to the chosen rank, along the compared animals'
                    // paths, and wherever there's only one branch to show.
                    open: n.depth < depth_open || on_a || on_b || n.children.len() == 1,
                    class,
                    badge: if is_ancestor { "Common ancestor" } else { "" },
                    icon: "",
                    common: "",
                    compare_href: String::new(),
                });
                tree_items(&n.children, path, depth_open, a, b, open_key, out);
                out.push(TreeItem {
                    kind: "close",
                    rank: "",
                    name: "",
                    count: 0,
                    href: String::new(),
                    open: false,
                    class: "",
                    badge: "",
                    icon: "",
                    common: "",
                    compare_href: String::new(),
                });
            }
        }
        path.pop();
    }
}

fn side(a: &Animal) -> Side {
    Side { slug: url(&slug(a)), name: a.common_name, sci: a.taxonomy.species, icon: icon(a), gc: group_class(group_of(a)) }
}

/// The comparison panel: a rank-by-rank table and a two-branch cladogram.
fn compare_view(a: &'static Animal, b: &'static Animal, open_key: &str) -> CompareView {
    let c = crate::phylo::Comparison::new(a, b);
    let (ra, rb) = (a.taxonomy.ranks(), b.taxonomy.ranks());
    let rows = (0..RANKS.len())
        .map(|i| LadderRow {
            rank: RANKS[i],
            a: ra[i],
            b: rb[i],
            href_a: url(ra[i]),
            href_b: url(rb[i]),
            shared: i < c.shared,
            split: i == c.shared,
            italic: i >= 5,
        })
        .collect();

    // Cladogram geometry, in SVG units: one column per rank.
    let x = |i: usize| 60 + 112 * i as i32;
    let (y_trunk, y_a, y_b) = (130, 72, 188);
    let last = RANKS.len() - 1;
    let mut lines = Vec::new();
    let mut nodes = Vec::new();
    let shared_end = c.shared.clamp(1, RANKS.len()) - 1;
    lines.push(CladeLine { x1: x(0), y1: y_trunk, x2: x(shared_end), y2: y_trunk, class: "shared" });
    for i in 0..c.shared {
        let tip = i == last;
        // The closest shared group's label sits left of its node, clear of the fork.
        let mrca = i == shared_end && !tip;
        nodes.push(CladeNode {
            x: x(i),
            y: y_trunk,
            class: if mrca { "mrca" } else { "shared" },
            label: ra[i],
            lx: if tip { x(i) + 14 } else if mrca { x(i) - 14 } else { x(i) },
            ly: if tip { y_trunk + 5 } else if mrca { y_trunk - 12 } else { y_trunk - 14 },
            anchor: if tip { "start" } else if mrca { "end" } else { "middle" },
            italic: i >= 5,
        });
    }
    if !c.same() {
        let fork = x(shared_end);
        lines.push(CladeLine { x1: fork, y1: y_a, x2: fork, y2: y_b, class: "fork" });
        for (y, ranks, class) in [(y_a, ra, "a"), (y_b, rb, "b")] {
            lines.push(CladeLine { x1: fork, y1: y, x2: x(last), y2: y, class });
            for i in c.shared..RANKS.len() {
                let tip = i == last;
                let above = class == "a";
                nodes.push(CladeNode {
                    x: x(i),
                    y,
                    class,
                    label: ranks[i],
                    lx: if tip { x(i) + 14 } else { x(i) },
                    ly: if tip { y + 5 } else if above { y - 14 } else { y + 24 },
                    anchor: if tip { "start" } else { "middle" },
                    italic: i >= 5,
                });
            }
        }
    }
    let (leaf_a, leaf_b) = if c.same() {
        ((x(last) + 14, y_trunk + 24), (0, 0))
    } else {
        ((x(last) + 14, y_a - 12), (x(last) + 14, y_b + 22))
    };

    CompareView {
        a: side(a),
        b: side(b),
        shared: c.shared,
        same: c.same(),
        ancestor: c.common_ancestor().map(|(rank, name)| (rank, name, url(name))),
        split: c.split(),
        relatives: c.relatives(),
        note: c.note(),
        rows,
        axis: RANKS.iter().enumerate().map(|(i, r)| (x(i), *r)).collect(),
        lines,
        nodes,
        leaf_a,
        leaf_b,
        swap_href: tree_href(Some(b), Some(a), open_key),
    }
}

async fn tree_page(Query(p): Query<TreeParams>) -> Response {
    let open_key = p
        .open
        .as_deref()
        .map(str::to_lowercase)
        .and_then(|o| RANKS.iter().find(|r| r.to_lowercase() == o).map(|r| r.to_lowercase()))
        .unwrap_or_else(|| DEFAULT_OPEN.to_string());
    let open_key: &'static str = match open_key.as_str() {
        "kingdom" => "kingdom",
        "phylum" => "phylum",
        "order" => "order",
        "family" => "family",
        "genus" => "genus",
        "species" => "species",
        _ => "class",
    };
    let depth_open = RANKS.iter().position(|r| r.to_lowercase() == open_key).unwrap_or(2);

    let mut missing = Vec::new();
    let mut lookup = |s: &Option<String>| {
        let s = s.as_deref().map(str::trim).filter(|s| !s.is_empty())?;
        let found = by_slug(s);
        if found.is_none() {
            missing.push(s.to_string());
        }
        found
    };
    let (mut a, mut b) = (lookup(&p.a), lookup(&p.b));
    if a.is_none() {
        (a, b) = (b, None);
    }

    let mut items = Vec::new();
    tree_items(&crate::phylo::tree(), &mut Vec::new(), depth_open, a, b, open_key, &mut items);

    let depths = RANKS
        .iter()
        .map(|r| {
            let key = r.to_lowercase();
            let label = match *r {
                "Kingdom" => "Collapse all",
                "Phylum" => "Phyla",
                "Class" => "Classes",
                "Order" => "Orders",
                "Family" => "Families",
                "Genus" => "Genera",
                _ => "Expand all",
            };
            DepthLink { label, href: tree_href(a, b, &key), on: key == open_key }
        })
        .collect();

    let mut sorted: Vec<&Animal> = database::all().collect();
    sorted.sort_by_key(|x| x.common_name);
    let is = |x: &Animal, y: Option<&Animal>| y.is_some_and(|y| y.common_name == x.common_name);
    let choices = sorted
        .into_iter()
        .map(|x| AnimalChoice { slug: slug(x), name: x.common_name, sel_a: is(x, a), sel_b: is(x, b) })
        .collect();

    let examples = [
        ("dog", "lion"),
        ("blue-whale", "whale-shark"),
        ("tyrannosaurus-rex", "bald-eagle"),
        ("nile-crocodile", "saltwater-crocodile"),
        ("western-honey-bee", "leafcutter-ant"),
        ("human", "common-octopus"),
    ]
    .into_iter()
    .filter_map(|(x, y)| {
        let (x, y) = (by_slug(x)?, by_slug(y)?);
        Some(ExamplePair { href: tree_href(Some(x), Some(y), open_key), label: format!("{} vs {}", x.common_name, y.common_name) })
    })
    .collect();

    render(&TreeTpl {
        active: "tree",
        items,
        depths,
        choices,
        open_key,
        compare: a.zip(b).map(|(a, b)| compare_view(a, b, open_key)),
        picking_b: a.filter(|_| b.is_none()).map(|a| a.common_name),
        missing,
        examples,
        clear_href: tree_href(None, None, open_key),
    })
}

// ---------- images ----------

/// An image ready to show, with the credit its licence asks for.
struct ImageView {
    src: String,
    alt: String,
    /// The file's name on Wikimedia Commons, without "File:" or underscores.
    title: String,
    author: &'static str,
    license: &'static str,
    license_url: &'static str,
    source_url: &'static str,
}

fn image_view(i: &'static images::Image, a: &Animal, large: bool) -> ImageView {
    let title = i.title.trim_start_matches("File:").replace('_', " ");
    ImageView {
        src: format!("/img/{}", if large { i.large } else { i.small }),
        alt: format!("{} ({})", a.common_name, a.taxonomy.species),
        title,
        author: i.author,
        license: i.license,
        license_url: i.license_url,
        source_url: i.source_url,
    }
}

struct CreditRow {
    slug: String,
    name: &'static str,
    image: ImageView,
}

#[derive(Template)]
#[template(path = "credits.html")]
struct CreditsTpl {
    active: &'static str,
    rows: Vec<CreditRow>,
    missing: Vec<Card>,
}

async fn credits_page() -> Response {
    let mut animals: Vec<&'static Animal> = database::all().collect();
    animals.sort_by_key(|a| a.common_name);
    let (with, without): (Vec<_>, Vec<_>) = animals.into_iter().partition(|a| image_of(a).is_some());
    let rows = with
        .into_iter()
        .filter_map(|a| image_of(a).map(|i| CreditRow { slug: url(&slug(a)), name: a.common_name, image: image_view(i, a, false) }))
        .collect();
    render(&CreditsTpl { active: "", rows, missing: cards(without) })
}

// ---------- JSON API ----------

#[derive(Serialize)]
struct ApiAnimal {
    slug: String,
    group: &'static str,
    insect_order: Option<&'static str>,
    /// The image and its credits; files are served at /img/<small or large>.
    image: Option<&'static images::Image>,
    #[serde(flatten)]
    animal: &'static Animal,
}

fn api_animal(a: &'static Animal) -> ApiAnimal {
    ApiAnimal {
        slug: slug(a),
        group: group_of(a),
        insect_order: insects::order_of(a).map(|o| o.name),
        image: image_of(a),
        animal: a,
    }
}

async fn api_list() -> Json<Vec<ApiAnimal>> {
    Json(database::all().map(api_animal).collect())
}

#[derive(Serialize)]
struct ApiError {
    error: String,
}

async fn api_one(Path(s): Path<String>) -> Response {
    match by_slug(&s) {
        Some(a) => Json(api_animal(a)).into_response(),
        None => (StatusCode::NOT_FOUND, Json(ApiError { error: format!("no animal called \"{s}\"") })).into_response(),
    }
}

async fn api_insect_orders() -> Json<&'static [InsectOrder]> {
    Json(insects::ORDERS)
}

async fn api_timeline() -> Json<&'static [history::Era]> {
    Json(history::TIMELINE)
}

// ---------- quiz ----------

const QUIZ_COOKIE: &str = "quiz";
const DAILY_COOKIE: &str = "daily";
const DAILY_STREAK_COOKIE: &str = "daily_streak";

/// A long-lived cookie, sent only to this site and hidden from scripts.
fn keep(name: impl Into<String>, value: String) -> Cookie<'static> {
    Cookie::build((name.into(), value)).path("/").same_site(SameSite::Lax).http_only(true).permanent().build()
}

fn stats_from(jar: &CookieJar) -> Stats {
    jar.get(QUIZ_COOKIE).map_or_else(Stats::default, |c| Stats::parse(c.value()))
}

fn daily_from(jar: &CookieJar, today: u64) -> (Daily, DailyStreak) {
    let daily = jar.get(DAILY_COOKIE).map_or_else(|| Daily::new(today), |c| Daily::parse(c.value(), today));
    let streak = jar.get(DAILY_STREAK_COOKIE).map_or_else(DailyStreak::default, |c| DailyStreak::parse(c.value()));
    (daily, streak)
}

struct LevelLink {
    href: String,
    label: &'static str,
    detail: &'static str,
}

struct ModeView {
    title: &'static str,
    icon: &'static str,
    blurb: &'static str,
    levels: Vec<LevelLink>,
}

#[derive(Template)]
#[template(path = "quiz.html")]
struct QuizHomeTpl {
    active: &'static str,
    stats: Stats,
    modes: Vec<ModeView>,
    daily_status: DailyStatus,
    daily_streak: u32,
    study: Vec<StudyLink>,
}

/// A study list on the quiz page, with a link per difficulty.
struct StudyLink {
    name: String,
    count: usize,
    links: Vec<(&'static str, String)>,
}

fn study_links(me: &Personal) -> Vec<StudyLink> {
    me.lists
        .iter()
        .filter(|(_, l)| !l.slugs.is_empty())
        .map(|(id, l)| StudyLink {
            name: l.name.clone(),
            count: l.slugs.len(),
            links: Level::ALL.into_iter().map(|lv| (lv.label(), quiz_href(Kind::Traits, lv, Some(*id)))).collect(),
        })
        .collect()
}

fn quiz_href(kind: Kind, level: Level, list: Option<usize>) -> String {
    let list = list.map(|id| format!("&list={id}")).unwrap_or_default();
    format!("/quiz/play?mode={}&level={}{list}", kind.key(), level.key())
}

async fn quiz_home(jar: CookieJar) -> Response {
    let today = quiz::today();
    let (daily, streak) = daily_from(&jar, today);
    let modes = Kind::ALL
        .into_iter()
        .map(|k| ModeView {
            title: k.label(),
            icon: if k == Kind::Traits { "🔍" } else { "👤" },
            blurb: match k {
                Kind::Traits => "Read clues about an animal's body, diet and home, then pick which animal it is.",
                Kind::Silhouette => "See only an animal's outline and pick which one it is.",
            },
            levels: Level::ALL
                .into_iter()
                .map(|l| LevelLink {
                    href: format!("/quiz/play?mode={}&level={}", k.key(), l.key()),
                    label: l.label(),
                    detail: l.describe(k),
                })
                .collect(),
        })
        .collect();
    render(&QuizHomeTpl {
        active: "quiz",
        stats: stats_from(&jar),
        modes,
        daily_status: daily.status,
        daily_streak: streak.current(today),
        study: study_links(&personal_from(&jar)),
    })
}

#[derive(Deserialize)]
struct PlayParams {
    mode: Option<String>,
    level: Option<String>,
    /// A study list's number: ask only about its animals.
    list: Option<String>,
}

fn settings(mode: Option<&str>, level: Option<&str>) -> (Kind, Level) {
    (mode.and_then(Kind::parse).unwrap_or(Kind::Traits), level.and_then(Level::parse).unwrap_or(Level::Easy))
}

struct Choice {
    slug: String,
    name: &'static str,
}

#[derive(Template)]
#[template(path = "quiz_play.html")]
struct QuizPlayTpl {
    active: &'static str,
    stats: Stats,
    kind: Kind,
    level: Level,
    seed: u64,
    silhouette: Option<&'static str>,
    clues: Vec<quiz::Clue>,
    choices: Vec<Choice>,
    list_id: Option<usize>,
    list_name: Option<String>,
    /// The study list's animals, sent back with the answer so the question can be rebuilt.
    pool: String,
    again_href: String,
}

/// The animals of a study list, by slug.
fn animals_of(slugs: &[String]) -> Vec<&'static Animal> {
    slugs.iter().filter_map(|s| exact_slug(s)).collect()
}

async fn quiz_play(jar: CookieJar, Query(p): Query<PlayParams>) -> Response {
    let (kind, level) = settings(p.mode.as_deref(), p.level.as_deref());
    let me = personal_from(&jar);
    let list = p
        .list
        .as_deref()
        .and_then(|l| l.parse::<usize>().ok())
        .and_then(|id| me.lists.iter().find(|(i, l)| *i == id && !l.slugs.is_empty()));
    // Study lists use clue questions: few listed animals have a unique silhouette.
    let kind = if list.is_some() { Kind::Traits } else { kind };
    let only = list.map(|(_, l)| animals_of(&l.slugs)).unwrap_or_default();
    let q = quiz::question(quiz::random_seed(), level, kind, icon, &only);
    render(&QuizPlayTpl {
        active: "quiz",
        stats: stats_from(&jar),
        kind,
        level,
        list_id: list.map(|(id, _)| *id),
        list_name: list.map(|(_, l)| l.name.clone()),
        pool: list.map(|(_, l)| personal::encode_slugs(&l.slugs)).unwrap_or_default(),
        again_href: quiz_href(kind, level, list.map(|(id, _)| *id)),
        seed: q.seed,
        silhouette: (kind == Kind::Silhouette).then(|| icon(q.answer)),
        clues: q.clues,
        choices: q.options.iter().map(|a| Choice { slug: slug(a), name: a.common_name }).collect(),
    })
}

/// The answer, explained: shown after a quiz question or the daily challenge.
struct Reveal {
    image: Option<ImageView>,
    slug: String,
    icon: &'static str,
    name: &'static str,
    sci: &'static str,
    gc: &'static str,
    group: &'static str,
    group_with_article: String,
    why: Option<&'static str>,
    lived: Option<&'static str>,
    named: &'static str,
    facts: &'static [&'static str],
}

fn reveal(a: &'static Animal) -> Reveal {
    let g = group_of(a);
    Reveal {
        image: image_of(a).map(|i| image_view(i, a, false)),
        slug: url(&slug(a)),
        icon: icon(a),
        name: a.common_name,
        sci: a.taxonomy.species,
        gc: group_class(g),
        group: g,
        group_with_article: with_article(g),
        why: classifier::classify(&a.features()).map(|c| c.question()),
        lived: a.history.lived,
        named: a.history.named,
        facts: a.traits.notable,
    }
}

#[derive(Deserialize)]
struct AnswerForm {
    seed: String,
    mode: String,
    level: String,
    pick: String,
    pool: Option<String>,
    list: Option<String>,
}

#[derive(Template)]
#[template(path = "quiz_result.html")]
struct QuizResultTpl {
    active: &'static str,
    stats: Stats,
    correct: bool,
    earned_text: Option<String>,
    replay: bool,
    answer: Reveal,
    picked: Option<Card>,
    picked_group: String,
    clues: Vec<quiz::Clue>,
    next_href: String,
    list_name: Option<String>,
    me: MeActions,
}

async fn quiz_answer(jar: CookieJar, Form(f): Form<AnswerForm>) -> Response {
    let Ok(seed) = f.seed.parse::<u64>() else {
        return Redirect::to("/quiz").into_response();
    };
    let (kind, level) = settings(Some(&f.mode), Some(&f.level));
    let only = animals_of(&personal::parse_slugs(f.pool.as_deref().unwrap_or(""), known_slug));
    let q = quiz::question(seed, level, kind, icon, &only);
    let me = personal_from(&jar);
    let list = f.list.as_deref().and_then(|l| l.parse::<usize>().ok()).and_then(|id| me.lists.iter().find(|(i, _)| *i == id));
    let picked = by_slug(&f.pick).filter(|a| q.options.iter().any(|o| o.common_name == a.common_name));
    let correct = picked.is_some_and(|a| a.common_name == q.answer.common_name);

    let mut stats = stats_from(&jar);
    let earned = stats.record(seed, correct, level);
    let earned_text = earned.filter(|p| *p > 0).map(|p| {
        let bonus = if p > level.points() { " (with streak bonus)" } else { "" };
        format!("+{p} point{}{bonus}", if p == 1 { "" } else { "s" })
    });
    let wrong_pick = picked.filter(|_| !correct);
    let jar = jar.add(keep(QUIZ_COOKIE, stats.encode()));
    let page = render(&QuizResultTpl {
        active: "quiz",
        stats,
        correct,
        earned_text,
        replay: earned.is_none(),
        answer: reveal(q.answer),
        picked: wrong_pick.map(card),
        picked_group: wrong_pick.map(|a| with_article(group_of(a))).unwrap_or_default(),
        clues: q.clues,
        next_href: quiz_href(kind, level, list.map(|(id, _)| *id)),
        list_name: list.map(|(_, l)| l.name.clone()),
        me: me_actions(&me, q.answer, format!("/animal/{}", url(&slug(q.answer)))),
    });
    (jar, page).into_response()
}

async fn quiz_reset(jar: CookieJar) -> impl IntoResponse {
    (jar.add(keep(QUIZ_COOKIE, Stats::default().encode())), Redirect::to("/quiz"))
}

// ---------- my animals: favourites, history, study lists ----------
//
// Kept in the visitor's cookies (see `personal`): no accounts, nothing on the server.

const FAV_COOKIE: &str = "fav";
const SEEN_COOKIE: &str = "seen";
const RECENT_COOKIE: &str = "recent";

fn list_cookie(id: usize) -> String {
    format!("list{id}")
}

/// The animal with exactly this slug (no fuzzy matching, unlike `by_slug`).
fn exact_slug(s: &str) -> Option<&'static Animal> {
    database::all().find(|a| slug(a) == s)
}

fn known_slug(s: &str) -> bool {
    exact_slug(s).is_some()
}

struct Personal {
    fav: Vec<String>,
    seen: Vec<String>,
    recent: Vec<personal::Recent>,
    /// (list number, list), in number order.
    lists: Vec<(usize, StudyList)>,
}

fn personal_from(jar: &CookieJar) -> Personal {
    let get = |name: &str| jar.get(name).map(|c| c.value().to_string()).unwrap_or_default();
    Personal {
        fav: personal::parse_slugs(&get(FAV_COOKIE), known_slug),
        seen: personal::parse_slugs(&get(SEEN_COOKIE), known_slug),
        recent: personal::parse_recent(&get(RECENT_COOKIE)),
        lists: (1..=MAX_LISTS)
            .filter_map(|id| StudyList::parse(&get(&list_cookie(id)), known_slug).map(|l| (id, l)))
            .collect(),
    }
}

struct ListChoice {
    id: usize,
    name: String,
}

/// The save and study-list buttons for one animal.
struct MeActions {
    slug: String,
    name: &'static str,
    /// Where to go after a change when JavaScript is off.
    back: String,
    saved: bool,
    addable: Vec<ListChoice>,
    member_of: Vec<ListChoice>,
    can_create: bool,
}

fn me_actions(me: &Personal, a: &Animal, back: String) -> MeActions {
    let s = slug(a);
    let (member_of, addable): (Vec<_>, Vec<_>) = me.lists.iter().partition(|(_, l)| l.slugs.contains(&s));
    let choice = |(id, l): &&(usize, StudyList)| ListChoice { id: *id, name: l.name.clone() };
    MeActions {
        saved: me.fav.contains(&s),
        slug: s,
        name: a.common_name,
        back,
        addable: addable.iter().map(choice).collect(),
        member_of: member_of.iter().map(choice).collect(),
        can_create: me.lists.len() < MAX_LISTS,
    }
}

#[derive(Template)]
#[template(path = "save_actions_fragment.html")]
struct SaveActionsTpl {
    me: MeActions,
}

struct RecentView {
    icon: &'static str,
    gc: &'static str,
    title: String,
    steps: usize,
    ago: String,
    href: String,
}

struct StudyView {
    id: usize,
    name: String,
    cards: Vec<Card>,
    quiz: Vec<(&'static str, String)>,
}

#[derive(Template)]
#[template(path = "me.html")]
struct MeTpl {
    active: &'static str,
    favourites: Vec<Card>,
    lists: Vec<StudyView>,
    recent: Vec<RecentView>,
    seen: Vec<Card>,
    can_create: bool,
    max_lists: usize,
}

async fn me_page(jar: CookieJar) -> Response {
    let me = personal_from(&jar);
    let now = personal::now_minute();
    let all = classes::all();
    let recent = me
        .recent
        .iter()
        .map(|r| {
            let class = r.answers.find('y').map(|i| all[i]);
            RecentView {
                icon: class.map_or("❓", |c| group_icon(c.name())),
                gc: class.map_or("g-unknown", |c| group_class(c.name())),
                title: class.map_or("Couldn't place it".to_string(), |c| format!("It was {}", with_article(c.name()))),
                steps: r.answers.len(),
                ago: personal::ago(r.minute, now),
                href: format!("/classify?a={}", r.answers),
            }
        })
        .collect();
    let lists = me
        .lists
        .iter()
        .map(|(id, l)| StudyView {
            id: *id,
            name: l.name.clone(),
            cards: cards(animals_of(&l.slugs)),
            quiz: Level::ALL.into_iter().map(|lv| (lv.label(), quiz_href(Kind::Traits, lv, Some(*id)))).collect(),
        })
        .collect();
    render(&MeTpl {
        active: "me",
        favourites: cards(animals_of(&me.fav)),
        lists,
        recent,
        seen: cards(animals_of(&me.seen)),
        can_create: me.lists.len() < MAX_LISTS,
        max_lists: MAX_LISTS,
    })
}

#[derive(Deserialize)]
struct MeForm {
    action: String,
    slug: Option<String>,
    list: Option<String>,
    name: Option<String>,
    what: Option<String>,
    back: Option<String>,
    /// Set by the in-page buttons: reply with just the updated buttons.
    fragment: Option<String>,
}

/// Refuse changes posted from another website. Browsers send `Origin` with
/// form posts; it must match the host this page was served from.
fn same_origin(headers: &HeaderMap) -> bool {
    match headers.get(header::ORIGIN) {
        None => true,
        Some(origin) => {
            let origin_host = origin.to_str().ok().and_then(|o| o.split_once("://")).map(|(_, h)| h);
            let host = headers.get(header::HOST).and_then(|h| h.to_str().ok());
            origin_host.is_some() && origin_host == host
        }
    }
}

/// Only redirect to a page on this site.
fn safe_back(back: Option<&str>) -> String {
    match back {
        Some(b) if b.starts_with('/') && !b.starts_with("//") && !b.contains('\\') => b.to_string(),
        _ => "/me".to_string(),
    }
}

async fn me_post(headers: HeaderMap, jar: CookieJar, Form(f): Form<MeForm>) -> Response {
    if !same_origin(&headers) {
        return (StatusCode::FORBIDDEN, "Changes must come from this site.").into_response();
    }
    let mut me = personal_from(&jar);
    let mut jar = jar;
    let animal = f.slug.as_deref().and_then(exact_slug);
    let s = animal.map(slug);
    let id = f.list.as_deref().and_then(|l| l.parse::<usize>().ok()).filter(|id| (1..=MAX_LISTS).contains(id));
    let save_list = |jar: CookieJar, id: usize, l: &StudyList| jar.add(keep(list_cookie(id), l.encode()));

    match f.action.as_str() {
        "favorite" => {
            if let Some(s) = &s {
                personal::toggle(&mut me.fav, s);
                jar = jar.add(keep(FAV_COOKIE, personal::encode_slugs(&me.fav)));
            }
        }
        "add" | "remove" => {
            if let (Some(s), Some((id, l))) = (&s, me.lists.iter_mut().find(|(i, _)| Some(*i) == id)) {
                l.slugs.retain(|x| x != s);
                if f.action == "add" {
                    l.slugs.push(s.clone());
                }
                jar = save_list(jar, *id, l);
            }
        }
        "create" => {
            let free = (1..=MAX_LISTS).find(|i| !me.lists.iter().any(|(id, _)| id == i));
            if let Some(id) = free {
                let list = StudyList { name: personal::clean_name(f.name.as_deref().unwrap_or("")), slugs: s.iter().cloned().collect() };
                jar = save_list(jar, id, &list);
                me.lists.push((id, list));
                me.lists.sort_by_key(|(id, _)| *id);
            }
        }
        "delete" => {
            if let Some(id) = id {
                jar = jar.remove(Cookie::build(list_cookie(id)).path("/"));
            }
        }
        "clear" => {
            let name = match f.what.as_deref() {
                Some("recent") => RECENT_COOKIE,
                Some("seen") => SEEN_COOKIE,
                _ => "",
            };
            if !name.is_empty() {
                jar = jar.remove(Cookie::build(name).path("/"));
            }
        }
        _ => {}
    }

    // The buttons on a profile or quiz answer update in place (htmx).
    if let (Some("1"), Some(a)) = (f.fragment.as_deref(), animal) {
        let back = safe_back(f.back.as_deref());
        return (jar, render(&SaveActionsTpl { me: me_actions(&me, a, back) })).into_response();
    }
    (jar, Redirect::to(&safe_back(f.back.as_deref()))).into_response()
}

// ---------- daily challenge ----------

#[derive(Template)]
#[template(path = "daily.html")]
struct DailyTpl {
    active: &'static str,
    date: String,
    number: u64,
    clues: Vec<quiz::Clue>,
    hidden: usize,
    status: DailyStatus,
    points: u32,
    guesses: Vec<&'static str>,
    message: Option<String>,
    suggestions: Vec<&'static str>,
    names: Vec<&'static str>,
    answer: Option<Reveal>,
    streak: DailyStreak,
    current_streak: u32,
}

/// Day 1 of the challenge, for numbering ("Daily animal #12").
const FIRST_DAY: u64 = 20_793; // 6 December 2026

fn daily_view(
    daily: &Daily,
    streak: DailyStreak,
    today: u64,
    message: Option<String>,
    suggestions: Vec<&'static str>,
) -> DailyTpl {
    let animal = quiz::daily_animal(daily.day);
    let clues = quiz::daily_clues(animal);
    let shown = if daily.status == DailyStatus::Playing { daily.shown } else { clues.len() };
    DailyTpl {
        active: "quiz",
        date: quiz::date_label(daily.day),
        number: daily.day.saturating_sub(FIRST_DAY) + 1,
        hidden: clues.len() - shown,
        clues: clues.into_iter().take(shown).collect(),
        status: daily.status,
        points: daily.points(),
        guesses: daily.guesses.iter().filter_map(|g| by_slug(g)).map(|a| a.common_name).collect(),
        message,
        suggestions,
        names: database::all().map(|a| a.common_name).collect(),
        answer: (daily.status != DailyStatus::Playing).then(|| reveal(animal)),
        streak,
        current_streak: streak.current(today),
    }
}

async fn daily_page(jar: CookieJar) -> Response {
    let today = quiz::today();
    let (daily, streak) = daily_from(&jar, today);
    render(&daily_view(&daily, streak, today, None, Vec::new()))
}

#[derive(Deserialize)]
struct DailyForm {
    action: Option<String>,
    guess: Option<String>,
}

async fn daily_post(jar: CookieJar, Form(f): Form<DailyForm>) -> Response {
    let today = quiz::today();
    let (mut daily, mut streak) = daily_from(&jar, today);
    let mut message = None;
    let mut suggestions = Vec::new();

    if f.action.as_deref() == Some("reveal") {
        daily.reveal();
    } else {
        let guess = f.guess.unwrap_or_default();
        let guess = guess.trim();
        match database::find(guess) {
            _ if guess.is_empty() => message = Some("Type an animal's name to guess.".to_string()),
            // An unknown name costs nothing: suggest close matches instead.
            None => {
                message = Some(format!("“{guess}” isn't in the database, so it didn't count."));
                suggestions = database::suggest(guess).into_iter().map(|a| a.common_name).collect();
            }
            Some(a) => match daily.guess(a, &slug(a)) {
                GuessResult::Correct { points } => {
                    streak.win(today);
                    message = Some(format!("Correct! +{points} points."));
                }
                GuessResult::Wrong => message = Some(format!("Not the {}. Here's another clue.", a.common_name)),
                GuessResult::Lost => message = Some("Out of clues!".to_string()),
                GuessResult::Finished => {}
            },
        }
    }

    let jar = jar
        .add(keep(DAILY_COOKIE, daily.encode()))
        .add(keep(DAILY_STREAK_COOKIE, streak.encode()));
    (jar, render(&daily_view(&daily, streak, today, message, suggestions))).into_response()
}

// ---------- tests ----------

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    /// Send one GET request through the whole app, middleware included.
    async fn get(path: &str) -> (StatusCode, axum::http::HeaderMap, String) {
        let response = app()
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, headers, String::from_utf8(bytes.to_vec()).unwrap())
    }

    #[test]
    fn slugs_are_unique_and_url_safe() {
        let mut seen = std::collections::HashSet::new();
        for a in database::all() {
            let s = slug(a);
            assert!(s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'), "{s}");
            assert!(seen.insert(s.clone()), "duplicate slug {s}");
            assert_eq!(by_slug(&s).map(|x| x.common_name), Some(a.common_name));
        }
    }

    #[test]
    fn url_encodes() {
        assert_eq!(url("Canis familiaris"), "Canis%20familiaris");
    }

    #[tokio::test]
    async fn every_page_renders() {
        let mut paths: Vec<String> = [
            "/", "/explore", "/places", "/region/north-america", "/habitat/freshwater", "/insects", "/history", "/compare", "/compare?by=weight&group=Bird", "/compare?by=lifespan",
            "/flashcards", "/flashcards?group=Bird", "/vocabulary",
            "/classify", "/classify?a=nny", "/classify?a=nnnnnn", "/groups", "/tree", "/rank/Carnivora",
            "/tree?open=species", "/tree?open=kingdom", "/tree?a=dog", "/tree?a=dog&b=lion", "/tree?a=lion&b=lion",
            "/tree?a=nope&b=dog&open=nonsense",
            "/search?q=beetle", "/search/live?q=owl", "/static/style.css", "/static/app.js", "/static/htmx.min.js",
            "/api/animals", "/api/insect-orders", "/api/timeline", "/healthz", "/quiz", "/daily",
            "/quiz/play", "/quiz/play?mode=silhouette&level=hard", "/quiz/play?mode=traits&level=medium",
            "/quiz/play?mode=nonsense&level=nonsense", "/quiz/play?list=3", "/me", "/credits",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        paths.extend(database::all().map(|a| format!("/animal/{}", url(&slug(a)))));
        for p in paths {
            let (status, _, body) = get(&p).await;
            assert_eq!(status, StatusCode::OK, "{p}");
            assert!(!body.is_empty(), "{p} is empty");
        }
    }

    #[tokio::test]
    async fn profile_shows_history_and_eyes() {
        let (_, _, body) = get("/animal/tyrannosaurus-rex").await;
        assert!(body.contains("Osborn, 1905"));
        assert!(body.contains("Extinct"));
        assert!(body.contains("Forward-facing eyes"));
        assert!(body.contains("data-print"));
    }

    #[tokio::test]
    async fn study_tools_render_examples_and_keyboard_semantics() {
        let (_, _, cards) = get("/flashcards?group=Bird").await;
        assert!(cards.contains("<details class=\"flashcard\">"));
        assert!(cards.contains("Red-tailed hawk"));
        assert!(!cards.contains("African bush elephant"));

        let (_, _, vocabulary) = get("/vocabulary").await;
        assert!(vocabulary.contains("The seven ranks"));
        assert!(vocabulary.contains("Binomial") || vocabulary.contains("Scientific name"));

        let (_, _, classifier) = get("/classify").await;
        assert!(classifier.contains("Skip to main content"));
        assert!(classifier.contains("aria-label=\"Answer yes:"));
    }

    #[tokio::test]
    async fn print_styles_are_served_with_profile_controls() {
        let (_, _, css) = get("/static/style.css").await;
        assert!(css.contains("@media print"));
        assert!(css.contains(".me-actions"));
        let (_, _, script) = get("/static/app.js").await;
        assert!(script.contains("window.print()"));
    }

    #[tokio::test]
    async fn animal_profiles_link_to_inferred_region_and_habitat_pages() {
        let (_, _, body) = get("/animal/axolotl").await;
        assert!(body.contains("href=\"/region/north-america\""));
        assert!(body.contains("href=\"/habitat/freshwater\""));
    }

    #[tokio::test]
    async fn search_redirects_exact_names_and_suggests_typos() {
        let (status, headers, _) = get("/search?q=hawk").await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        assert_eq!(headers[header::LOCATION], "/animal/red-tailed-hawk");

        let (status, _, body) = get("/search?q=girafe").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("Did you mean"));
        assert!(body.contains("Giraffe"));
    }

    #[tokio::test]
    async fn live_search_returns_a_fragment() {
        let (_, _, body) = get("/search/live?q=owl").await;
        assert!(body.contains("Barn owl"));
        assert!(!body.contains("<html"), "live results should be a fragment, not a page");
        let (_, _, empty) = get("/search/live?q=").await;
        assert!(empty.trim().is_empty());
    }

    #[tokio::test]
    async fn explore_combines_filters_and_keeps_selected_values() {
        let (_, _, body) = get(
            "/explore?diet=Omnivore%20(eats%20plants%20and%20animals)&habitat=human-associated&habitat_text=alongside%20people&region=worldwide&reproduction=Gives%20birth%20to%20live%20young&covering=Fur&movement=walking",
        )
        .await;
        assert!(body.contains("Dog"));
        assert!(!body.contains("href=\"/animal/human\""));
        assert!(body.contains("value=\"Fur\" selected"));
        assert!(body.contains("IUCN lookups run per profile only"));
    }

    #[tokio::test]
    async fn place_pages_browse_and_filter_by_broad_facets() {
        let (_, _, places) = get("/places").await;
        assert!(places.contains("North America"));
        assert!(places.contains("/habitat/freshwater"));

        let (_, _, region) = get("/region/north-america").await;
        assert!(region.contains("Axolotl"));
        let (_, _, habitat) = get("/habitat/freshwater").await;
        assert!(habitat.contains("Axolotl"));

        let (status, _, _) = get("/region/not-a-region").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn user_input_is_escaped() {
        let (_, _, body) = get("/search?q=%3Cscript%3Ealert(1)%3C%2Fscript%3E").await;
        assert!(!body.contains("<script>alert(1)"));
        assert!(body.contains("&#60;script&#62;") || body.contains("&lt;script&gt;"));
    }

    #[tokio::test]
    async fn unknown_pages_are_404_with_suggestions() {
        let (status, _, _) = get("/no-such-page").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, _, body) = get("/animal/pengiun").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(body.contains("Emperor penguin"));
    }

    #[tokio::test]
    async fn security_headers_are_set() {
        let (_, headers, _) = get("/").await;
        assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
        assert!(headers.contains_key(header::CONTENT_SECURITY_POLICY));
    }

    /// POST a form, optionally with a Cookie header. Returns the status, the
    /// cookies set as "name=value" pairs, and the body.
    async fn post(path: &str, cookie: &str, form: &str) -> (StatusCode, String, String) {
        let response = app()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(path)
                    .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                    .header(header::COOKIE, cookie)
                    .body(Body::from(form.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let cookies: Vec<String> = response
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_string())
            .collect();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, cookies.join("; "), String::from_utf8(bytes.to_vec()).unwrap())
    }

    fn answer_form(seed: u64, right: bool) -> String {
        let q = quiz::question(seed, Level::Medium, Kind::Traits, icon, &[]);
        let pick = q.options.iter().find(|o| (o.common_name == q.answer.common_name) == right).unwrap();
        format!("seed={seed}&mode=traits&level=medium&pick={}", slug(pick))
    }

    #[tokio::test]
    async fn quiz_scores_answers_and_ignores_replays() {
        let (status, cookie, body) = post("/quiz/answer", "", &answer_form(7, true)).await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("Correct!"));
        assert!(body.contains("Learn something"));
        assert_eq!(cookie, format!("quiz={}", Stats { score: 2, streak: 1, best: 1, answered: 1, correct: 1, last_seed: 7 }.encode()));

        // Sending the same answer again doesn't score twice.
        let (_, again, body) = post("/quiz/answer", &cookie, &answer_form(7, true)).await;
        assert_eq!(again, cookie);
        assert!(body.contains("wasn't scored again"));

        // A wrong answer resets the streak and names the right animal.
        let (_, after, body) = post("/quiz/answer", &cookie, &answer_form(8, false)).await;
        let answer = quiz::question(8, Level::Medium, Kind::Traits, icon, &[]).answer;
        assert!(body.contains("Not quite"));
        assert!(body.contains(answer.common_name));
        let stats = Stats::parse(after.trim_start_matches("quiz="));
        assert_eq!((stats.score, stats.streak, stats.best, stats.answered), (2, 0, 1, 2));

        // A tampered or unknown pick counts as wrong rather than erroring.
        let (status, _, _) = post("/quiz/answer", "", "seed=9&mode=traits&level=easy&pick=unicorn").await;
        assert_eq!(status, StatusCode::OK);
        let (status, _, _) = post("/quiz/answer", "", "seed=abc&mode=traits&level=easy&pick=dog").await;
        assert_eq!(status, StatusCode::SEE_OTHER);
    }

    #[tokio::test]
    async fn silhouette_question_hides_the_name() {
        let (_, _, body) = get("/quiz/play?mode=silhouette&level=hard").await;
        assert!(body.contains("class=\"silhouette\""));
        assert_eq!(body.matches("class=\"choice\"").count(), 6);
    }

    #[tokio::test]
    async fn daily_challenge_plays_to_the_end() {
        let today = quiz::today();
        let answer = quiz::daily_animal(today);
        let wrong = database::all().find(|a| a.common_name != answer.common_name).unwrap();

        let (_, _, body) = get("/daily").await;
        assert!(body.contains("Clue 2"), "later clues start hidden");
        assert!(!body.contains(&format!("<h2>{}</h2>", answer.common_name)), "answer shown too early");

        // An unknown name costs nothing and gets suggestions.
        let (_, cookie, body) = post("/daily", "", "action=guess&guess=girafe").await;
        assert!(body.contains("in the database, so it didn"));
        assert!(body.contains("value=\"Giraffe\""));
        assert!(cookie.contains(&format!("daily={today}.1.p.")));

        let (_, cookie, body) = post("/daily", "", &format!("action=guess&guess={}", url(wrong.common_name))).await;
        assert!(body.contains("another clue"));
        let daily = cookie.split("; ").find_map(|c| c.strip_prefix("daily=")).unwrap().to_string();
        assert!(daily.starts_with(&format!("{today}.2.p.")));

        let (_, cookie, body) =
            post("/daily", &format!("daily={daily}"), &format!("action=guess&guess={}", url(answer.common_name))).await;
        assert!(body.contains("You got it"));
        assert!(body.contains(&format!("<h2>{}</h2>", answer.common_name)));
        assert!(cookie.contains(&format!("daily_streak={today}.1.1")));
    }

    #[tokio::test]
    async fn tree_expands_collapses_and_highlights_shared_ancestors() {
        let opened = |body: &str| body.matches("<details open>").count();
        let (_, _, collapsed) = get("/tree?open=kingdom").await;
        let (_, _, default) = get("/tree").await;
        let (_, _, expanded) = get("/tree?open=species").await;
        assert!(opened(&collapsed) < opened(&default) && opened(&default) < opened(&expanded));
        assert_eq!(expanded.matches("<details").count(), opened(&expanded), "expand all leaves nothing closed");
        assert_eq!(default.matches("<li class=\"leaf").count(), database::all().count());

        let (_, _, body) = get("/tree?a=dog&b=lion").await;
        assert!(body.contains("They share <strong>4 of 7</strong>"));
        assert!(body.contains("Common ancestor"));
        assert!(body.contains("Canidae (A) vs Felidae (B)"));
        assert!(body.contains("<svg"));
        // Kingdom, phylum, class and order are shared; the families are each animal's own line.
        assert_eq!(body.matches("<li class=\"shared\">").count(), 4);
        assert_eq!(body.matches("<li class=\"path-a\">").count(), 2);
        assert!(body.contains("class=\"swap\" href=\"/tree?a=lion&#38;b=dog\""), "swap link");

        let (_, _, body) = get("/tree?a=tyrannosaurus-rex&b=bald-eagle").await;
        assert!(body.contains("living dinosaurs"));

        let (status, _, body) = get("/tree?a=unicorn").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("in the database"));
    }

    /// GET with a Cookie header, returning the cookies set and the body.
    async fn get_with(path: &str, cookie: &str) -> (String, String) {
        let response = app()
            .oneshot(Request::builder().uri(path).header(header::COOKIE, cookie).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let cookies: Vec<String> = response
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_string())
            .collect();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (cookies.join("; "), String::from_utf8(bytes.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn favourites_and_study_lists_live_in_cookies() {
        // Save the lion: a plain form post redirects back to its page.
        let (status, cookie, _) = post("/me", "", "action=favorite&slug=lion&back=%2Fanimal%2Flion").await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        assert_eq!(cookie, "fav=lion");
        let (_, body) = get_with("/animal/lion", &cookie).await;
        assert!(body.contains("★ Saved"));

        // The in-page button gets just the updated buttons back.
        let (status, cookie, body) = post("/me", "fav=lion", "action=favorite&slug=lion&fragment=1").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(cookie, "fav=");
        assert!(body.contains("☆ Save lion") && !body.contains("<html"));

        // Create a study list with two animals; it appears on My animals and the quiz page.
        let (_, list, _) = post("/me", "", "action=create&name=Big+%26+bold&slug=lion").await;
        // The cookie library percent-encodes values on top of ours; it decodes them again on the way in.
        assert_eq!(personal::pct_decode(&list), "list1=Big%20%26%20bold~lion");
        let (_, list, _) = post("/me", &list, "action=add&list=1&slug=nile-crocodile").await;
        assert_eq!(personal::pct_decode(&list), "list1=Big%20%26%20bold~lion.nile-crocodile");
        let (_, body) = get_with("/me", &list).await;
        assert!(body.contains("Big &#38; bold") || body.contains("Big &amp; bold"));
        assert!(body.contains("Nile crocodile"));
        let (_, body) = get_with("/quiz", &list).await;
        assert!(body.contains("/quiz/play?mode=traits&#38;level=hard&#38;list=1"));

        // A quiz on the list only asks about its animals, and its answers are checked against it.
        for _ in 0..10 {
            let (_, body) = get_with("/quiz/play?level=easy&list=1", &list).await;
            assert!(body.contains("Study list: Big"));
            let seed: u64 = body.split("name=\"seed\" value=\"").nth(1).unwrap().split('"').next().unwrap().parse().unwrap();
            let only = [database::find("Lion").unwrap(), database::find("Nile crocodile").unwrap()];
            let q = quiz::question(seed, Level::Easy, Kind::Traits, icon, &only);
            assert!(only.iter().any(|a| a.common_name == q.answer.common_name));
            let form = format!("seed={seed}&mode=traits&level=easy&list=1&pool=lion.nile-crocodile&pick={}", slug(q.answer));
            let (_, _, body) = post("/quiz/answer", &list, &form).await;
            assert!(body.contains("Correct!"));
            assert!(body.contains("list=1"), "next question stays on the list");
        }

        // Deleting the list removes its cookie.
        let (_, gone, _) = post("/me", &list, "action=delete&list=1").await;
        assert!(gone.starts_with("list1=") && !gone.contains('~'));
    }

    #[tokio::test]
    async fn history_records_classifications_and_views() {
        let (cookie, _) = get_with("/classify?a=nny", "").await;
        assert!(cookie.starts_with("recent=nny-"), "{cookie}");
        let (unfinished, _) = get_with("/classify?a=nn", "").await;
        assert!(unfinished.is_empty(), "half-finished runs aren't recorded");
        let (seen, _) = get_with("/animal/barn-owl", "seen=lion").await;
        assert_eq!(seen, "seen=barn-owl.lion");

        let (_, body) = get_with("/me", &format!("{cookie}; {seen}")).await;
        assert!(body.contains("It was a bird"));
        assert!(body.contains("Barn owl"));
        let (_, cleared, _) = post("/me", &cookie, "action=clear&what=recent").await;
        assert_eq!(cleared, "recent=");
    }

    #[tokio::test]
    async fn my_animals_refuses_other_sites_and_open_redirects() {
        let response = app()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/me")
                    .header(header::HOST, "animals.example")
                    .header(header::ORIGIN, "https://evil.example")
                    .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                    .body(Body::from("action=favorite&slug=lion"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        assert!(response.headers().get(header::SET_COOKIE).is_none());

        assert_eq!(safe_back(Some("//evil.example")), "/me");
        assert_eq!(safe_back(Some("https://evil.example")), "/me");
        assert_eq!(safe_back(Some("/animal/lion")), "/animal/lion");

        // Unknown animals and list numbers change nothing.
        let (_, cookie, _) = post("/me", "", "action=favorite&slug=unicorn").await;
        assert!(cookie.is_empty());
        let (_, cookie, _) = post("/me", "", "action=add&list=9&slug=lion").await;
        assert!(cookie.is_empty());
    }

    #[tokio::test]
    async fn images_are_freely_licensed_credited_and_served() {
        for i in images::IMAGES {
            assert!(exact_slug(i.slug).is_some(), "image for an unknown animal: {}", i.slug);
            let l = i.license.to_lowercase();
            let free = ["cc0", "cc by", "public domain", "pd"].iter().any(|p| l.starts_with(p));
            assert!(free && !l.contains("-nc") && !l.contains("-nd"), "{}: licence {}", i.slug, i.license);
            assert!(!i.author.is_empty() && i.source_url.starts_with("https://"), "{} lacks a credit", i.slug);
            for f in [i.small, i.large] {
                let response = app()
                    .oneshot(Request::builder().uri(format!("/img/{f}")).body(Body::empty()).unwrap())
                    .await
                    .unwrap();
                assert_eq!(response.status(), StatusCode::OK, "{f}");
                let mime = response.headers()[header::CONTENT_TYPE].to_str().unwrap().to_string();
                assert!(mime.starts_with("image/"), "{f}: {mime}");
                let bytes = response.into_body().collect().await.unwrap().to_bytes();
                assert!(bytes.len() > 1000, "{f} looks empty");
            }
        }
        assert!(images::file("../../etc/passwd").is_none());
        let (status, _, _) = get("/img/nope.jpg").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn pages_show_images_with_credits_or_a_placeholder() {
        let first = images::IMAGES.first().expect("at least one image");
        let (_, _, body) = get(&format!("/animal/{}", first.slug)).await;
        assert!(body.contains(&format!("src=\"/img/{}\"", first.large)));
        assert!(body.contains("id=\"image-credit\""));
        assert!(body.contains("via Wikimedia Commons"));

        let (_, _, home) = get("/").await;
        let with_images = database::all().filter(|a| image_of(a).is_some()).count();
        assert_eq!(home.matches("<img class=\"thumb\"").count(), with_images);
        assert_eq!(home.matches("thumb placeholder").count(), database::all().count() - with_images);

        let (_, _, credits) = get("/credits").await;
        assert_eq!(credits.matches("rel=\"noopener\">").count() >= images::IMAGES.len(), true);
    }

    #[tokio::test]
    async fn api_lists_every_animal() {
        let (_, _, body) = get("/api/animals").await;
        let list: Vec<serde_json::Value> = serde_json::from_str(&body).unwrap();
        assert_eq!(list.len(), database::all().count());
        assert!(list.iter().all(|a| a["history"]["named"].is_string()));
    }

    #[tokio::test]
    async fn endangered_page_groups_animals_by_red_list_category() {
        let (status, _, body) = get("/endangered").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("Critically endangered"));
        assert!(body.contains("Tapanuli orangutan"));
        assert!(body.contains("rl-badge rl-CR"));
        assert!(body.contains("Least concern"));
        // Dinosaurs are not on the Red List.
        assert!(!body.contains("Tyrannosaurus rex"));
    }

    #[tokio::test]
    async fn profiles_fall_back_to_the_built_in_red_list() {
        if std::env::var_os("IUCN_API_TOKEN").is_some() {
            return; // the live lookup takes over
        }
        let (_, _, body) = get("/animal/tapanuli-orangutan").await;
        assert!(body.contains("Critically endangered (CR)"));
        assert!(body.contains("conservation-panel threatened"));
        let (_, _, body) = get("/animal/tyrannosaurus-rex").await;
        assert!(body.contains("died out long before the Red List began"));
    }

    #[tokio::test]
    async fn new_species_page_lists_recent_discoveries_newest_first() {
        let (status, _, body) = get("/new-species").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("Described in 2022"));
        let wrasse = body.find("Rose-veiled fairy wrasse").unwrap();
        let frog = body.find("Purple frog").unwrap();
        assert!(wrasse < frog, "newest first");
        assert!(!body.contains("Panthera leo"));
        let (_, _, home) = get("/").await;
        assert!(home.contains("/new-species") && home.contains("/endangered"));
    }
}
