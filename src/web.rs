//! The web interface: server-rendered HTML pages plus a small JSON API.
//! No JavaScript: every page, including the step-by-step classifier, is plain HTML.

use std::fmt::Write;

use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use crate::animal::Animal;
use crate::class::AnimalClass;
use crate::compare::{self, Measure};
use crate::database::insects::{self, InsectOrder};
use crate::physical::LengthType;
use crate::taxonomy::RANKS;
use crate::{classes, classifier, database};

pub async fn run(port: u16) -> std::io::Result<()> {
    let app = Router::new()
        .route("/", get(home))
        .route("/animal/:slug", get(animal_page))
        .route("/rank/:value", get(rank_page))
        .route("/search", get(search))
        .route("/classify", get(classify_page))
        .route("/groups", get(groups_page))
        .route("/insects", get(insects_page))
        .route("/compare", get(compare_page))
        .route("/tree", get(tree_page))
        .route("/api/animals", get(api_list))
        .route("/api/animals/:slug", get(api_one))
        .route("/api/insect-orders", get(api_insect_orders))
        .route("/healthz", get(|| async { "ok" }))
        .fallback(|| async { not_found("That page doesn't exist.") });

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    println!("Listening on http://0.0.0.0:{port}");
    axum::serve(listener, app).with_graceful_shutdown(shutdown_signal()).await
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

/// Escape text for HTML.
fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

/// Percent-encode a value for use in a URL path or query.
fn url(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            o.push(b as char);
        } else {
            let _ = write!(o, "%{b:02X}");
        }
    }
    o
}

fn group_of(a: &Animal) -> &'static str {
    a.taxonomy.group()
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
fn icon(a: &Animal) -> &'static str {
    const BY_NAME: &[(&str, &str)] = &[
        ("dog", "🐕"), ("human", "🧑"), ("whale shark", "🦈"), ("whale", "🐋"), ("elephant", "🐘"),
        ("bat", "🦇"), ("platypus", "🦫"), ("lion", "🦁"), ("giraffe", "🦒"), ("kangaroo", "🦘"),
        ("cobra", "🐍"), ("anaconda", "🐍"), ("turtle", "🐢"), ("tortoise", "🐢"), ("crocodile", "🐊"),
        ("komodo", "🦎"), ("iguana", "🦎"), ("tyrannosaurus", "🦖"), ("velociraptor", "🦖"),
        ("triceratops", "🦕"), ("stegosaurus", "🦕"), ("brachiosaurus", "🦕"),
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
    if a.taxonomy.class == "Insecta" {
        return order_icon(a.taxonomy.order);
    }
    group_icon(group_of(a))
}

/// A labelled group chip: colour dot plus the group's name, never colour alone.
fn chip(group: &str) -> String {
    format!(
        "<span class=\"chip {}\"><span class=\"dot\"></span>{}</span>",
        group_class(group),
        esc(group)
    )
}

/// "a mammal", "an invertebrate".
fn with_article(name: &str) -> String {
    let n = name.to_lowercase();
    let article = if n.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
    format!("{article} {n}")
}

/// Length label with what it measures when that isn't body length.
fn length_with_kind(a: &Animal) -> String {
    let p = &a.physical;
    match p.length_type {
        LengthType::Body => p.length_cm.as_length(),
        t => format!("{} ({})", p.length_cm.as_length(), t.label().to_lowercase()),
    }
}

const CSS: &str = r#"
:root {
  color-scheme: light;
  --bg: #f6f4ee; --surface: #ffffff; --surface-2: #efece3; --line: #e3ded1;
  --text: #191919; --text-2: #5c5c5c; --brand: #1f5c45; --brand-ink: #ffffff;
  --bar: #257de0; --track: #eceae3; --shadow: 0 1px 2px rgba(0,0,0,.05), 0 4px 16px rgba(0,0,0,.04);
  --g-mammal: #257de0; --g-reptile: #f47230; --g-bird: #00b894;
  --g-amphibian: #f2a600; --g-fish: #ee7fac; --g-invertebrate: #008a17; --g-unknown: #999;
}
@media (prefers-color-scheme: dark) {
  :root {
    color-scheme: dark;
    --bg: #121212; --surface: #191919; --surface-2: #222; --line: #2e2e2e;
    --text: #efefef; --text-2: #9c9c9c; --brand: #2c7a5c; --brand-ink: #ffffff;
    --bar: #338ced; --track: #262626; --shadow: none;
    --g-mammal: #338ced; --g-reptile: #e76624; --g-bird: #00a888;
    --g-amphibian: #d28e05; --g-fish: #e24d8b; --g-invertebrate: #0aac23;
  }
}
* { box-sizing: border-box; }
html { -webkit-text-size-adjust: 100%; }
body { margin: 0; font: 16px/1.55 ui-sans-serif, system-ui, -apple-system, "Segoe UI", Roboto, sans-serif; background: var(--bg); color: var(--text); }
a { color: var(--brand); text-underline-offset: 2px; }
@media (prefers-color-scheme: dark) { a { color: #7cc4a5; } }
h1, h2, h3 { line-height: 1.2; letter-spacing: -0.01em; }
h1 { font-size: clamp(1.8rem, 4vw, 2.6rem); margin: 0 0 .4rem; }
h2 { font-size: 1.35rem; margin: 2.2rem 0 .8rem; }
h3 { font-size: 1.05rem; margin: 0 0 .4rem; }
.muted { color: var(--text-2); }
.sci { font-style: italic; color: var(--text-2); }

/* Header */
.top { position: sticky; top: 0; z-index: 10; background: var(--brand); color: var(--brand-ink); box-shadow: 0 1px 0 rgba(0,0,0,.08); }
.top-inner { max-width: 1100px; margin: 0 auto; padding: .7rem 1.2rem; display: flex; align-items: center; gap: .3rem 1.2rem; flex-wrap: wrap; }
.brand { font-weight: 750; font-size: 1.1rem; color: var(--brand-ink) !important; text-decoration: none; margin-right: auto; }
.nav { display: flex; flex-wrap: wrap; gap: .2rem; }
.nav a { color: var(--brand-ink) !important; text-decoration: none; padding: .3rem .7rem; border-radius: 99px; opacity: .85; font-size: .95rem; }
.nav a:hover { opacity: 1; background: rgba(255,255,255,.12); }
.nav a.on { opacity: 1; background: rgba(255,255,255,.2); font-weight: 600; }

main { max-width: 1100px; margin: 0 auto; padding: 2rem 1.2rem 4rem; }
footer { max-width: 1100px; margin: 0 auto; padding: 0 1.2rem 2.5rem; color: var(--text-2); font-size: .85rem; }

/* Hero */
.hero { background: var(--surface); border: 1px solid var(--line); border-radius: 18px; padding: 2rem; box-shadow: var(--shadow); margin-bottom: 1.5rem; }
.hero p.lead { font-size: 1.1rem; color: var(--text-2); max-width: 46rem; margin: 0 0 1.2rem; }
.tiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: .8rem; margin-top: 1.3rem; }
.tile { background: var(--surface-2); border-radius: 12px; padding: .8rem 1rem; }
.tile .k { font-size: .8rem; color: var(--text-2); text-transform: uppercase; letter-spacing: .05em; }
.tile .v { font-size: 1.6rem; font-weight: 700; }
.tile .s { font-size: .85rem; color: var(--text-2); }
.tile a { font-size: .85rem; }

/* Search & buttons */
form.search { display: flex; gap: .5rem; flex-wrap: wrap; }
form.search input { flex: 1 1 260px; padding: .75rem 1rem; font-size: 1rem; border: 1px solid var(--line); border-radius: 12px; background: var(--surface); color: var(--text); }
form.search input:focus { outline: 2px solid var(--brand); outline-offset: 1px; }
.btn { display: inline-block; padding: .7rem 1.2rem; font-size: 1rem; font-weight: 600; border: none; border-radius: 12px; background: var(--brand); color: var(--brand-ink) !important; text-decoration: none; cursor: pointer; }
.btn:hover { filter: brightness(1.1); }
.btn.ghost { background: var(--surface-2); color: var(--text) !important; }
.btn.big { font-size: 1.15rem; padding: .9rem 2rem; min-width: 8rem; text-align: center; }

/* Chips */
.chip { display: inline-flex; align-items: center; gap: .4rem; padding: .15rem .7rem; border-radius: 99px; background: var(--surface-2); font-size: .85rem; font-weight: 600; color: var(--text); white-space: nowrap; }
.chip .dot { width: .6rem; height: .6rem; border-radius: 50%; background: var(--gc); }
.g-mammal { --gc: var(--g-mammal); } .g-reptile { --gc: var(--g-reptile); } .g-bird { --gc: var(--g-bird); }
.g-amphibian { --gc: var(--g-amphibian); } .g-fish { --gc: var(--g-fish); } .g-invertebrate { --gc: var(--g-invertebrate); }
.g-unknown { --gc: var(--g-unknown); }

/* Section headings */
.sec { display: flex; align-items: baseline; gap: .7rem; flex-wrap: wrap; }
.sec .count { color: var(--text-2); font-size: .95rem; font-weight: 500; }

/* Animal cards */
.grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: .8rem; }
.card { position: relative; display: flex; gap: .8rem; background: var(--surface); border: 1px solid var(--line); border-radius: 14px; padding: .9rem 1rem .9rem 1.1rem; text-decoration: none; color: var(--text) !important; box-shadow: var(--shadow); transition: transform .12s ease, border-color .12s ease; overflow: hidden; }
.card::before { content: ""; position: absolute; left: 0; top: 0; bottom: 0; width: 4px; background: var(--gc); }
.card:hover { transform: translateY(-2px); border-color: var(--gc); }
.card .emoji { font-size: 1.8rem; line-height: 1; }
.card strong { display: block; }
.card .sci { display: block; font-size: .9rem; }
.card .meta { display: block; font-size: .8rem; color: var(--text-2); margin-top: .35rem; line-height: 1.45; }

/* Profile */
.profile-head { display: flex; gap: 1.2rem; align-items: center; flex-wrap: wrap; background: var(--surface); border: 1px solid var(--line); border-left: 6px solid var(--gc); border-radius: 18px; padding: 1.5rem 1.8rem; box-shadow: var(--shadow); }
.profile-head .emoji { font-size: 3.5rem; line-height: 1; }
.profile-head h1 { margin: 0; }
.profile-head .chips { display: flex; gap: .4rem; flex-wrap: wrap; margin-top: .5rem; }
.why { margin: .9rem 0 0; color: var(--text-2); }
.cols { display: grid; grid-template-columns: repeat(auto-fit, minmax(320px, 1fr)); gap: 1.2rem; align-items: start; }
.panel { background: var(--surface); border: 1px solid var(--line); border-radius: 16px; padding: 1.2rem 1.4rem; box-shadow: var(--shadow); }
.panel h2 { margin: 0 0 .7rem; font-size: 1.1rem; }
.panel.wide { grid-column: 1 / -1; }
dl.facts { display: grid; grid-template-columns: max-content 1fr; gap: .45rem 1rem; margin: 0; }
dl.facts dt { color: var(--text-2); font-size: .9rem; }
dl.facts dd { margin: 0; }
.ladder { list-style: none; margin: 0; padding: 0; }
.ladder li { display: grid; grid-template-columns: 5.5rem 1fr; gap: .6rem; padding: .3rem 0; border-bottom: 1px dashed var(--line); }
.ladder li:last-child { border-bottom: none; }
.ladder .rk { color: var(--text-2); font-size: .85rem; }
ul.facts-list { margin: 0; padding-left: 1.2rem; }
ul.facts-list li { margin: .3rem 0; }

/* Compare: ranked bars (single series, log scale) */
.tabs { display: flex; gap: .4rem; flex-wrap: wrap; margin: 1rem 0 .6rem; }
.tabs a { padding: .4rem .9rem; border-radius: 99px; background: var(--surface-2); color: var(--text) !important; text-decoration: none; font-weight: 600; font-size: .95rem; }
.tabs a.on { background: var(--brand); color: var(--brand-ink) !important; }
.filters { display: flex; gap: .4rem; flex-wrap: wrap; margin-bottom: 1rem; }
.filters a { text-decoration: none; }
.filters a.on .chip { outline: 2px solid var(--text); }
.bars { background: var(--surface); border: 1px solid var(--line); border-radius: 16px; padding: .8rem 1rem; box-shadow: var(--shadow); }
.bar-row { position: relative; display: grid; grid-template-columns: 2.4rem minmax(9rem, 15rem) 1fr minmax(7rem, 11rem); gap: .6rem; align-items: center; padding: 3px .3rem; margin: 2px 0; border-radius: 8px; color: var(--text) !important; text-decoration: none; }
.bar-row:hover, .bar-row:focus, .bar-row:target { background: var(--surface-2); outline: none; }
.bar-row .pos { color: var(--text-2); font-size: .85rem; text-align: right; font-variant-numeric: tabular-nums; }
.bar-row .nm { font-size: .92rem; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.bar-row .nm .dot { display: inline-block; width: .55rem; height: .55rem; border-radius: 50%; background: var(--gc); margin-right: .4rem; }
.bar-row .track { height: 14px; background: var(--track); border-radius: 0 4px 4px 0; }
.bar-row .fill { display: block; height: 100%; background: var(--bar); border-radius: 0 4px 4px 0; }
.bar-row .val { font-size: .85rem; color: var(--text-2); font-variant-numeric: tabular-nums; }
.bar-row .tip { display: none; position: absolute; left: 17rem; top: -2.6rem; z-index: 5; background: var(--text); color: var(--bg); padding: .4rem .7rem; border-radius: 8px; font-size: .82rem; white-space: nowrap; pointer-events: none; }
.bar-row:hover .tip, .bar-row:focus .tip { display: block; }
@media (max-width: 640px) {
  .bar-row { grid-template-columns: 2rem 1fr; }
  .bar-row .track { grid-column: 2; }
  .bar-row .val { grid-column: 2; }
  .bar-row .tip { left: 2.5rem; }
}

/* Insects */
.orders { display: grid; grid-template-columns: repeat(auto-fit, minmax(330px, 1fr)); gap: 1rem; }
.order { background: var(--surface); border: 1px solid var(--line); border-radius: 16px; padding: 1.2rem 1.3rem; box-shadow: var(--shadow); }
.order-head { display: flex; gap: .8rem; align-items: center; margin-bottom: .5rem; }
.order-head .emoji { font-size: 2.2rem; }
.order ul { margin: .5rem 0 .8rem; padding-left: 1.1rem; }
.order .examples { display: flex; flex-wrap: wrap; gap: .4rem; }
.order .examples a { font-size: .9rem; background: var(--surface-2); padding: .2rem .65rem; border-radius: 99px; text-decoration: none; color: var(--text) !important; }
.order .examples a:hover { outline: 1px solid var(--g-invertebrate); }
.callout { background: var(--surface-2); border-radius: 14px; padding: 1rem 1.2rem; margin: 1rem 0 1.5rem; }

/* Classifier */
.quiz { background: var(--surface); border: 1px solid var(--line); border-radius: 18px; padding: 2rem; box-shadow: var(--shadow); max-width: 44rem; }
.progress { height: 6px; background: var(--track); border-radius: 99px; overflow: hidden; margin: .4rem 0 1.4rem; }
.progress span { display: block; height: 100%; background: var(--brand); }
.question { font-size: 1.4rem; font-weight: 600; margin: 0 0 1.4rem; }
.answers { display: flex; gap: .8rem; flex-wrap: wrap; }
ol.recap { color: var(--text-2); padding-left: 1.2rem; }

/* Tree */
.tree { background: var(--surface); border: 1px solid var(--line); border-radius: 16px; padding: 1rem 1.4rem; box-shadow: var(--shadow); font-size: .95rem; }
.tree div { padding: .12rem 0; border-left: 1px solid var(--line); padding-left: .6rem; }
.tree .rank { color: var(--text-2); font-size: .78rem; text-transform: uppercase; letter-spacing: .04em; margin-right: .35rem; }
"#;

fn page(title: &str, active: &str, body: &str) -> Html<String> {
    let mut nav = String::new();
    for (href, key, label) in [
        ("/", "home", "Animals"),
        ("/insects", "insects", "Insects"),
        ("/compare", "compare", "Compare"),
        ("/classify", "classify", "Classify"),
        ("/groups", "groups", "Groups"),
        ("/tree", "tree", "Tree"),
    ] {
        let on = if key == active { " class=\"on\" aria-current=\"page\"" } else { "" };
        let _ = write!(nav, "<a href=\"{href}\"{on}>{label}</a>");
    }
    Html(format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"UTF-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n\
         <title>{} · Animal Classifier</title>\n<style>{CSS}</style>\n</head>\n<body>\n\
         <header class=\"top\"><div class=\"top-inner\"><a class=\"brand\" href=\"/\">🐾 Animal Classifier</a>\
         <nav class=\"nav\">{nav}</nav></div></header>\n<main>\n{body}\n</main>\n\
         <footer>Sizes, weights and lifespans are approximate ranges for typical adults. \
         Data also available as <a href=\"/api/animals\">JSON</a>.</footer>\n</body>\n</html>",
        esc(title)
    ))
}

fn not_found(msg: &str) -> Response {
    let body = format!(
        "<div class=\"hero\"><h1>Not found</h1><p class=\"lead\">{}</p><a class=\"btn\" href=\"/\">Back to all animals</a></div>",
        esc(msg)
    );
    (StatusCode::NOT_FOUND, page("Not found", "", &body)).into_response()
}

fn search_form(value: &str) -> String {
    format!(
        "<form class=\"search\" action=\"/search\" method=\"get\" role=\"search\">\
         <input name=\"q\" value=\"{}\" placeholder=\"Search: hawk, Panthera leo, Squamata, beetle…\" aria-label=\"Search animals\">\
         <button class=\"btn\" type=\"submit\">Search</button></form>",
        esc(value)
    )
}

fn card(a: &Animal) -> String {
    let p = &a.physical;
    let weight = p.weight_kg.map_or("Not well measured".to_string(), |w| w.as_weight());
    format!(
        "<a class=\"card {gc}\" href=\"/animal/{slug}\"><span class=\"emoji\" aria-hidden=\"true\">{icon}</span>\
         <span><strong>{name}</strong><span class=\"sci\">{sci}</span>\
         <span class=\"meta\">📏 {len}<br>⚖️ {weight}<br>⏳ {life}<br>👁 {eyes}</span></span></a>",
        gc = group_class(group_of(a)),
        slug = url(&slug(a)),
        icon = icon(a),
        name = esc(a.common_name),
        sci = esc(a.taxonomy.species),
        len = esc(&length_with_kind(a)),
        weight = esc(&weight),
        life = esc(&p.lifespan_years.as_lifespan()),
        eyes = esc(&a.eyes_summary()),
    )
}

fn grid(animals: &[&Animal]) -> String {
    let mut b = String::from("<div class=\"grid\">");
    for a in animals {
        b.push_str(&card(a));
    }
    b.push_str("</div>");
    b
}

// ---------- pages ----------

async fn home() -> Html<String> {
    let all: Vec<&Animal> = database::all().collect();
    let insect_count = all.iter().filter(|a| a.taxonomy.class == "Insecta").count();
    let mut phyla: Vec<&str> = all.iter().map(|a| a.taxonomy.phylum).collect();
    phyla.sort();
    phyla.dedup();
    let longest = compare::ranked(Measure::Length)[0].0;
    let oldest = compare::ranked(Measure::Lifespan)[0].0;

    let mut b = String::new();
    let _ = write!(
        b,
        "<section class=\"hero\"><h1>Every animal, classified</h1>\
         <p class=\"lead\">Mammals, reptiles, birds, amphibians, fish and invertebrates, each with its full \
         taxonomy from kingdom to species, its body, its eyes and how it lives.</p>{search}\
         <div class=\"tiles\">\
         <div class=\"tile\"><div class=\"k\">Animals</div><div class=\"v\">{n}</div><div class=\"s\">across {p} phyla</div></div>\
         <div class=\"tile\"><div class=\"k\">Insects</div><div class=\"v\">{ni}</div><a href=\"/insects\">{no} types of insect →</a></div>\
         <div class=\"tile\"><div class=\"k\">Longest</div><div class=\"v\" style=\"font-size:1.15rem\">{ln}</div><a href=\"/compare?by=length\">Compare lengths →</a></div>\
         <div class=\"tile\"><div class=\"k\">Longest-lived</div><div class=\"v\" style=\"font-size:1.15rem\">{on}</div><a href=\"/compare?by=lifespan\">Compare lifespans →</a></div>\
         </div></section>\
         <p>Thinking of an animal that isn't here? <a href=\"/classify\">Classify it with a few yes/no questions →</a></p>",
        search = search_form(""),
        n = all.len(),
        p = phyla.len(),
        ni = insect_count,
        no = insects::ORDERS.len(),
        ln = esc(longest.common_name),
        on = esc(oldest.common_name),
    );

    for g in GROUPS {
        let members: Vec<&Animal> = all.iter().copied().filter(|a| group_of(a) == g).collect();
        let (other, insects_in_group): (Vec<&Animal>, Vec<&Animal>) =
            members.iter().copied().partition(|a| a.taxonomy.class != "Insecta");
        let _ = write!(
            b,
            "<h2 class=\"sec\" id=\"{}\">{} {}s <span class=\"count\">{}</span></h2>",
            g.to_lowercase(),
            group_icon(g),
            g,
            members.len()
        );
        b.push_str(&grid(&other));
        if !insects_in_group.is_empty() {
            let _ = write!(
                b,
                "<h3 style=\"margin-top:1.4rem\">🐞 Insects <span class=\"count muted\">{}</span> · <a href=\"/insects\">by type</a></h3>",
                insects_in_group.len()
            );
            b.push_str(&grid(&insects_in_group));
        }
    }
    page("All animals", "home", &b)
}

async fn animal_page(Path(s): Path<String>) -> Response {
    match by_slug(&s) {
        Some(a) => page(a.common_name, "", &animal_html(a)).into_response(),
        None => not_found(&format!("No animal called \"{s}\".")),
    }
}

fn fact(b: &mut String, label: &str, value: &str) {
    let _ = write!(b, "<dt>{}</dt><dd>{}</dd>", esc(label), value);
}

fn stat_tile(a: &Animal, m: Measure, label: &str) -> String {
    let value = m.value(a).map_or("Not well measured".to_string(), |r| m.format(&r));
    let rank = match compare::position(m, a) {
        Some((i, n)) => format!(
            "<a href=\"/compare?by={}#{}\">#{i} of {n} {}</a>",
            m.key(),
            url(&slug(a)),
            match m {
                Measure::Length => "longest",
                Measure::Weight => "heaviest",
                Measure::Lifespan => "longest-lived",
            }
        ),
        None => "<span class=\"s\">Not ranked</span>".to_string(),
    };
    format!(
        "<div class=\"tile\"><div class=\"k\">{}</div><div class=\"v\" style=\"font-size:1.15rem\">{}</div>{rank}</div>",
        esc(label),
        esc(&value)
    )
}

fn animal_html(a: &Animal) -> String {
    let p = &a.physical;
    let t = &a.traits;
    let g = group_of(a);
    let mut b = String::new();

    // Header
    let mut chips = chip(g);
    let order = insects::order_of(a);
    if let Some(o) = order {
        let _ = write!(chips, "<a class=\"chip\" href=\"/insects#{}\">{} {}</a>", url(o.order), order_icon(o.order), esc(o.name));
    }
    let _ = write!(
        b,
        "<section class=\"profile-head {}\"><span class=\"emoji\" aria-hidden=\"true\">{}</span>\
         <div><h1>{}</h1><div class=\"sci\">{}</div><div class=\"chips\">{}</div></div></section>",
        group_class(g),
        icon(a),
        esc(a.common_name),
        esc(a.taxonomy.species),
        chips
    );
    if let Some(c) = classifier::classify(&a.features()) {
        let _ = write!(
            b,
            "<p class=\"why\">Why it's {}: <em>“{}”</em> Yes.</p>",
            esc(&with_article(c.name())),
            esc(c.question())
        );
    }

    // Headline numbers
    b.push_str("<div class=\"tiles\">");
    b.push_str(&stat_tile(a, Measure::Length, p.length_type.label()));
    b.push_str(&stat_tile(a, Measure::Weight, "Weight"));
    b.push_str(&stat_tile(a, Measure::Lifespan, "Lifespan"));
    let _ = write!(
        b,
        "<div class=\"tile\"><div class=\"k\">Eyes</div><div class=\"v\" style=\"font-size:1.15rem\">{}</div><span class=\"s\">{}</span></div>",
        esc(&a.eyes_summary()),
        esc(p.eyes.kind.label())
    );
    b.push_str("</div>");

    b.push_str("<div class=\"cols\" style=\"margin-top:1.2rem\">");

    // Taxonomy ladder
    b.push_str("<section class=\"panel\"><h2>Taxonomy</h2><ol class=\"ladder\">");
    for (i, (rank, value)) in RANKS.iter().zip(a.taxonomy.ranks()).enumerate() {
        let shown = if i >= 5 { format!("<i>{}</i>", esc(value)) } else { esc(value) };
        let _ = write!(
            b,
            "<li><span class=\"rk\">{rank}</span><a href=\"/rank/{}\">{shown}</a></li>",
            url(value)
        );
    }
    b.push_str("</ol></section>");

    // Body
    b.push_str("<section class=\"panel\"><h2>Physical features</h2><dl class=\"facts\">");
    fact(&mut b, p.length_type.label(), &esc(&p.length_cm.as_length()));
    fact(
        &mut b,
        "Weight",
        &esc(&p.weight_kg.map_or("Not well measured".to_string(), |w| w.as_weight())),
    );
    fact(&mut b, "Body covering", &esc(p.covering.label()));
    fact(&mut b, "Skeleton", &esc(p.skeleton.label()));
    fact(&mut b, "Legs", &p.legs.to_string());
    fact(&mut b, "Body heat", &esc(p.body_temp.label()));
    fact(&mut b, "Breathing", &esc(p.breathing.label()));
    fact(&mut b, "Eyes", &format!("{} · {}", esc(&a.eyes_summary()), esc(p.eyes.kind.label())));
    fact(&mut b, "Vision", &esc(p.eyes.vision));
    b.push_str("</dl></section>");

    // Way of life
    let moves: Vec<&str> = t.movement.iter().map(|m| m.label()).collect();
    b.push_str("<section class=\"panel\"><h2>Traits</h2><dl class=\"facts\">");
    fact(&mut b, "Diet", &esc(t.diet.label()));
    fact(&mut b, "Region", &esc(a.region()));
    fact(&mut b, "Reproduction", &esc(t.reproduction.label()));
    if let Some(o) = order {
        fact(&mut b, "Grows by", &esc(o.metamorphosis.label()));
    }
    fact(&mut b, "Feeds milk", if t.feeds_milk { "Yes" } else { "No" });
    fact(&mut b, "Moves by", &esc(&moves.join(", ")));
    b.push_str("</dl></section>");

    b.push_str("<section class=\"panel wide\"><h2>Did you know?</h2><ul class=\"facts-list\">");
    for f in t.notable {
        let _ = write!(b, "<li>{}</li>", esc(f));
    }
    b.push_str("</ul></section></div>");

    // Relatives: other animals sharing the deepest rank possible (below kingdom).
    for (i, value) in a.taxonomy.ranks().iter().enumerate().rev().skip(1) {
        if i == 0 {
            break;
        }
        let rel: Vec<&Animal> = database::all()
            .filter(|o| o.common_name != a.common_name && o.taxonomy.ranks()[i] == *value)
            .collect();
        if !rel.is_empty() {
            let _ = write!(
                b,
                "<h2>Relatives in the same {} <span class=\"muted\">({})</span></h2>",
                RANKS[i].to_lowercase(),
                esc(value)
            );
            b.push_str(&grid(&rel));
            break;
        }
    }
    b
}

async fn rank_page(Path(value): Path<String>) -> Response {
    let matches = database::at_rank(&value);
    if matches.is_empty() {
        return not_found(&format!("No animals at a rank called \"{value}\"."));
    }
    let rank = matches[0].0;
    let animals: Vec<&Animal> = matches.iter().map(|(_, a)| *a).collect();
    let mut b = format!(
        "<section class=\"hero\"><div class=\"muted\">{}</div><h1>{}</h1>\
         <p class=\"lead\">{} animal(s) in this {}.</p></section>",
        esc(rank),
        esc(&value),
        animals.len(),
        esc(&rank.to_lowercase())
    );
    b.push_str(&grid(&animals));
    page(&value, "", &b).into_response()
}

#[derive(Deserialize)]
struct SearchParams {
    q: Option<String>,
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

    let needle = q.to_lowercase();
    let order_hits: Vec<&InsectOrder> =
        insects::ORDERS.iter().filter(|o| o.name.to_lowercase().contains(&needle)).collect();
    let hits: Vec<&Animal> = database::all()
        .filter(|a| {
            a.common_name.to_lowercase().contains(&needle)
                || a.taxonomy.species.to_lowercase().contains(&needle)
                || a.aliases.iter().any(|al| al.contains(&needle))
                || a.taxonomy.ranks().iter().any(|r| r.to_lowercase().contains(&needle))
                || order_hits.iter().any(|o| o.order == a.taxonomy.order && a.taxonomy.class == "Insecta")
        })
        .collect();

    let mut b = format!("<section class=\"hero\"><h1>Search: {}</h1>{}</section>", esc(&q), search_form(&q));
    if hits.is_empty() {
        b.push_str(
            "<p>No matching animals in the database.</p>\
             <p><a class=\"btn\" href=\"/classify\">Classify it with yes/no questions instead</a></p>",
        );
    } else {
        let _ = write!(b, "<p class=\"muted\">{} match(es)</p>", hits.len());
        b.push_str(&grid(&hits));
    }
    page("Search", "", &b).into_response()
}

#[derive(Deserialize)]
struct ClassifyParams {
    /// Answers so far, one letter per question: "nny" = no, no, yes.
    a: Option<String>,
}

async fn classify_page(Query(p): Query<ClassifyParams>) -> Html<String> {
    let answers: String = p.a.unwrap_or_default().chars().filter(|c| *c == 'y' || *c == 'n').take(6).collect();
    let all = classes::all();
    let mut b = String::from(
        "<h1>Classify an animal</h1><p class=\"muted\">Think of any animal and answer one question at a time.</p><div class=\"quiz\">",
    );

    if let Some(i) = answers.find('y') {
        let c = all[i];
        let _ = write!(
            b,
            "<div style=\"font-size:3rem\" aria-hidden=\"true\">{}</div><h2 style=\"margin-top:.3rem\">It's {}!</h2>{}",
            group_icon(c.name()),
            esc(&with_article(c.name())),
            chip(c.name())
        );
        b.push_str(&class_html(c));
        b.push_str("<p><a class=\"btn\" href=\"/classify\">Classify another</a></p>");
    } else if answers.len() >= all.len() {
        b.push_str(
            "<h2 style=\"margin-top:0\">I couldn't place it</h2><p>It has a backbone but none of the traits I check for. \
             Double-check the answers and try again.</p><p><a class=\"btn\" href=\"/classify\">Start again</a></p>",
        );
    } else {
        let c = all[answers.len()];
        let pct = answers.len() * 100 / all.len();
        let _ = write!(
            b,
            "<div class=\"muted\">Question {} of up to {}</div>\
             <div class=\"progress\" role=\"progressbar\" aria-valuenow=\"{pct}\" aria-valuemin=\"0\" aria-valuemax=\"100\"><span style=\"width:{pct}%\"></span></div>\
             <p class=\"question\">{}</p>\
             <div class=\"answers\"><a class=\"btn big\" href=\"/classify?a={answers}y\">Yes</a>\
             <a class=\"btn big ghost\" href=\"/classify?a={answers}n\">No</a></div>",
            answers.len() + 1,
            all.len(),
            esc(c.question())
        );
        if !answers.is_empty() {
            b.push_str("<p style=\"margin-top:1.4rem\"><a href=\"/classify\">Start again</a></p>");
        }
    }

    // Recap of the questions answered so far.
    if !answers.is_empty() {
        b.push_str("<h3 style=\"margin-top:1.6rem\">Your answers</h3><ol class=\"recap\">");
        for (c, ans) in all.iter().zip(answers.chars()) {
            let _ = write!(b, "<li>{} <strong>{}</strong></li>", esc(c.question()), if ans == 'y' { "Yes" } else { "No" });
        }
        b.push_str("</ol>");
    }
    b.push_str("</div>");
    page("Classify", "classify", &b)
}

fn class_html(c: &dyn AnimalClass) -> String {
    let mut b = String::from("<ul class=\"facts-list\" style=\"margin:1rem 0\">");
    for t in c.traits() {
        let _ = write!(b, "<li>{}</li>", esc(t));
    }
    let _ = write!(b, "</ul><p class=\"muted\">Examples: {}</p>", esc(&c.examples().join(", ")));
    b
}

async fn groups_page() -> Html<String> {
    let mut b = String::from(
        "<h1>The six groups</h1><p class=\"muted\">The classifier asks these questions in this order; the first “yes” decides the group.</p><div class=\"cols\">",
    );
    for (i, c) in classes::all().iter().enumerate() {
        let count = database::all().filter(|a| group_of(a) == c.name()).count();
        let _ = write!(
            b,
            "<section class=\"panel\"><div style=\"font-size:2rem\" aria-hidden=\"true\">{}</div>\
             <h2>{}. {}</h2>{} <span class=\"muted\">· <a href=\"/#{}\">{} in database</a></span>\
             <p><em>“{}”</em></p>",
            group_icon(c.name()),
            i + 1,
            esc(c.name()),
            chip(c.name()),
            c.name().to_lowercase(),
            count,
            esc(c.question())
        );
        b.push_str(&class_html(*c));
        b.push_str("</section>");
    }
    b.push_str("</div>");
    page("Groups", "groups", &b)
}

async fn insects_page() -> Html<String> {
    let mut b = String::from(
        "<section class=\"hero\"><h1>🐞 Types of insect</h1>\
         <p class=\"lead\">Insects are the most diverse animals on Earth: over a million species have been described. \
         They are invertebrates in phylum Arthropoda, class Insecta, and scientists sort them into orders.</p>\
         <div class=\"callout\"><strong>What makes an insect?</strong> Six legs, a body in three parts \
         (head, thorax, abdomen), one pair of antennae and a hard exoskeleton. Most adults have wings. \
         Spiders (8 legs) and crabs (10 legs) are arthropods too, but not insects.</div>\
         <p class=\"muted\" style=\"margin:0\">Insects grow in one of two ways. In <strong>complete metamorphosis</strong> \
         the young (larvae) look nothing like the adult and change inside a pupa. In <strong>incomplete metamorphosis</strong> \
         the young (nymphs) look like small wingless adults.</p></section><div class=\"orders\">",
    );
    for o in insects::ORDERS {
        let examples: Vec<&Animal> = insects::ANIMALS.iter().filter(|a| a.taxonomy.order == o.order).collect();
        let _ = write!(
            b,
            "<section class=\"order\" id=\"{}\"><div class=\"order-head\"><span class=\"emoji\" aria-hidden=\"true\">{}</span>\
             <div><h3>{}</h3><div class=\"sci\">Order {} · {} species</div></div></div>\
             <span class=\"chip\">{}</span><ul>",
            url(o.order),
            order_icon(o.order),
            esc(o.name),
            esc(o.order),
            esc(o.species),
            esc(o.metamorphosis.label())
        );
        for f in o.features {
            let _ = write!(b, "<li>{}</li>", esc(f));
        }
        b.push_str("</ul><div class=\"examples\">");
        for a in examples {
            let _ = write!(
                b,
                "<a href=\"/animal/{}\">{} {} <span class=\"sci\">{}</span></a>",
                url(&slug(a)),
                icon(a),
                esc(a.common_name),
                esc(a.taxonomy.species)
            );
        }
        b.push_str("</div></section>");
    }
    b.push_str("</div>");
    page("Insects", "insects", &b)
}

#[derive(Deserialize)]
struct CompareParams {
    by: Option<String>,
    group: Option<String>,
}

async fn compare_page(Query(p): Query<CompareParams>) -> Html<String> {
    let m = p.by.as_deref().and_then(Measure::parse).unwrap_or(Measure::Length);
    let group = p.group.filter(|g| GROUPS.contains(&g.as_str()));

    let all_rows = compare::ranked(m);
    let left_out = database::all().count() - all_rows.len();
    let rows: Vec<_> = all_rows
        .into_iter()
        .filter(|(a, _)| group.as_deref().map_or(true, |g| group_of(a) == g))
        .collect();

    let mut b = format!(
        "<h1>Compare by {}</h1><p class=\"muted\">Largest first, by the middle of each animal's typical range. \
         Bars use a <strong>log scale</strong> so a flea and a blue whale fit on one chart; hover a row for details.</p>",
        m.title().to_lowercase()
    );

    // Measure tabs and group filter, in one row of controls above the chart.
    let group_q = group.as_deref().map_or(String::new(), |g| format!("&group={g}"));
    b.push_str("<div class=\"tabs\">");
    for mm in Measure::ALL {
        let on = if mm == m { " class=\"on\"" } else { "" };
        let _ = write!(b, "<a href=\"/compare?by={}{group_q}\"{on}>{}</a>", mm.key(), mm.title());
    }
    b.push_str("</div><div class=\"filters\">");
    let all_on = if group.is_none() { " class=\"on\"" } else { "" };
    let _ = write!(b, "<a href=\"/compare?by={}\"{all_on}><span class=\"chip\">All groups</span></a>", m.key());
    for g in GROUPS {
        let on = if group.as_deref() == Some(g) { " class=\"on\"" } else { "" };
        let _ = write!(b, "<a href=\"/compare?by={}&group={g}\"{on}>{}</a>", m.key(), chip(g));
    }
    b.push_str("</div>");

    if rows.is_empty() {
        b.push_str("<p>No animals to show.</p>");
        return page("Compare", "compare", &b);
    }

    let min = rows.iter().map(|(_, r)| r.mid()).fold(f32::MAX, f32::min);
    let max = rows.iter().map(|(_, r)| r.mid()).fold(0.0, f32::max);
    b.push_str("<div class=\"bars\" role=\"list\">");
    for (i, (a, r)) in rows.iter().enumerate() {
        let width = compare::log_fraction(r.mid(), min, max) * 100.0;
        let value = m.format(r);
        let kind = match (m, a.physical.length_type) {
            (Measure::Length, LengthType::Body) | (Measure::Weight, _) | (Measure::Lifespan, _) => String::new(),
            (Measure::Length, t) => format!(" ({})", t.label().to_lowercase()),
        };
        let _ = write!(
            b,
            "<a class=\"bar-row {gc}\" role=\"listitem\" id=\"{slug}\" href=\"/animal/{slug}\">\
             <span class=\"pos\">{pos}</span>\
             <span class=\"nm\"><span class=\"dot\" aria-hidden=\"true\"></span>{name}</span>\
             <span class=\"track\" aria-hidden=\"true\"><span class=\"fill\" style=\"width:{width:.1}%\"></span></span>\
             <span class=\"val\">{val}{kind}</span>\
             <span class=\"tip\">{name} · {group} · {title}: {val}{kind}</span></a>",
            gc = group_class(group_of(a)),
            slug = url(&slug(a)),
            pos = i + 1,
            name = esc(a.common_name),
            val = esc(&value),
            kind = esc(&kind),
            group = esc(group_of(a)),
            title = m.title(),
        );
    }
    b.push_str("</div>");
    if m == Measure::Weight && left_out > 0 {
        let _ = write!(b, "<p class=\"muted\">{left_out} animals without a well-measured weight are left out.</p>");
    }
    page("Compare", "compare", &b)
}

async fn tree_page() -> Html<String> {
    let mut animals: Vec<&Animal> = database::all().collect();
    animals.sort_by_key(|a| a.taxonomy.ranks());

    let mut b = String::from(
        "<h1>Taxonomy tree</h1><p class=\"muted\">Kingdom → phylum → class → order → family → genus → species. Click any rank to see its animals.</p><div class=\"tree\">",
    );
    let mut prev: Option<[&str; 7]> = None;
    for a in animals {
        let cur = a.taxonomy.ranks();
        let start = match prev {
            None => 0,
            Some(p) => (0..7).find(|&i| p[i] != cur[i]).unwrap_or(7),
        };
        for (i, value) in cur.iter().enumerate().skip(start) {
            let label = if i == 6 {
                format!(
                    "<a href=\"/animal/{}\"><i>{}</i></a> <span class=\"muted\">{} {}</span>",
                    url(&slug(a)),
                    esc(value),
                    icon(a),
                    esc(a.common_name)
                )
            } else {
                format!("<a href=\"/rank/{}\">{}</a>", url(value), esc(value))
            };
            let _ = write!(
                b,
                "<div style=\"margin-left:{}rem\"><span class=\"rank\">{}</span>{}</div>",
                i as f32 * 1.2,
                RANKS[i],
                label
            );
        }
        prev = Some(cur);
    }
    b.push_str("</div>");
    page("Taxonomy tree", "tree", &b)
}

// ---------- JSON API ----------

#[derive(Serialize)]
struct ApiAnimal {
    slug: String,
    group: &'static str,
    insect_order: Option<&'static str>,
    #[serde(flatten)]
    animal: &'static Animal,
}

fn api_animal(a: &'static Animal) -> ApiAnimal {
    ApiAnimal { slug: slug(a), group: group_of(a), insect_order: insects::order_of(a).map(|o| o.name), animal: a }
}

async fn api_list() -> Json<Vec<ApiAnimal>> {
    Json(database::all().map(api_animal).collect())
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

#[derive(Serialize)]
struct ApiError {
    error: String,
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn escapes_html() {
        assert_eq!(esc("<a href=\"x\">&'"), "&lt;a href=&quot;x&quot;&gt;&amp;&#39;");
    }

    #[test]
    fn url_encodes() {
        assert_eq!(url("Canis familiaris"), "Canis%20familiaris");
    }
}
