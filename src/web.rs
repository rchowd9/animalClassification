//! The web interface: server-rendered HTML pages plus a small JSON API.

use std::fmt::Write;

use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use crate::animal::Animal;
use crate::class::AnimalClass;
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
        .route("/tree", get(tree_page))
        .route("/api/animals", get(api_list))
        .route("/api/animals/:slug", get(api_one))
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

/// Group order used on the home page; anything else (e.g. dinosaurs, which are
/// class Reptilia) falls under its taxonomic group.
const GROUPS: [&str; 6] = ["Mammal", "Reptile", "Bird", "Amphibian", "Fish", "Invertebrate"];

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

fn page(title: &str, body: &str) -> Html<String> {
    Html(format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>{title} · Animal Classifier</title>
<style>
  :root {{ --bg:#f7f5ef; --card:#fff; --ink:#1f2a24; --muted:#5f6b63; --accent:#2f6b4f; --line:#e2ddd0; }}
  * {{ box-sizing: border-box; }}
  body {{ margin:0; font-family: system-ui, -apple-system, Segoe UI, Roboto, sans-serif; background:var(--bg); color:var(--ink); line-height:1.5; }}
  header {{ background:var(--accent); color:#fff; padding:0.8rem 1.2rem; display:flex; flex-wrap:wrap; gap:1rem; align-items:center; }}
  header a {{ color:#fff; text-decoration:none; opacity:0.9; }}
  header a:hover {{ opacity:1; text-decoration:underline; }}
  header .brand {{ font-weight:700; font-size:1.15rem; margin-right:auto; }}
  main {{ max-width:960px; margin:0 auto; padding:1.5rem 1.2rem 3rem; }}
  h1 {{ margin-top:0; }}
  a {{ color:var(--accent); }}
  .muted {{ color:var(--muted); }}
  .grid {{ display:grid; grid-template-columns:repeat(auto-fill, minmax(200px, 1fr)); gap:0.7rem; }}
  .card {{ background:var(--card); border:1px solid var(--line); border-radius:10px; padding:0.8rem 1rem; text-decoration:none; color:inherit; display:block; }}
  a.card:hover {{ border-color:var(--accent); }}
  .card i {{ color:var(--muted); font-size:0.9rem; }}
  table {{ border-collapse:collapse; width:100%; background:var(--card); border:1px solid var(--line); border-radius:10px; overflow:hidden; margin-bottom:1.2rem; }}
  th, td {{ text-align:left; padding:0.45rem 0.8rem; border-bottom:1px solid var(--line); vertical-align:top; }}
  th {{ width:11rem; color:var(--muted); font-weight:600; }}
  tr:last-child th, tr:last-child td {{ border-bottom:none; }}
  form.search {{ display:flex; gap:0.5rem; margin:1rem 0 1.5rem; }}
  form.search input {{ flex:1; padding:0.6rem 0.8rem; font-size:1rem; border:1px solid var(--line); border-radius:8px; }}
  button, .btn {{ padding:0.6rem 1.1rem; font-size:1rem; border:none; border-radius:8px; background:var(--accent); color:#fff; cursor:pointer; text-decoration:none; display:inline-block; }}
  .btn.secondary {{ background:#8a948d; }}
  .pill {{ display:inline-block; background:#e6efe9; color:var(--accent); border-radius:99px; padding:0.1rem 0.7rem; font-size:0.9rem; font-weight:600; }}
  .tree div {{ padding:0.1rem 0; }}
  .tree .rank {{ color:var(--muted); font-size:0.85rem; }}
  .question {{ font-size:1.3rem; margin:1rem 0; }}
  code {{ background:#ece8dc; padding:0.1rem 0.35rem; border-radius:4px; }}
</style>
</head>
<body>
<header>
  <a class="brand" href="/">🐾 Animal Classifier</a>
  <a href="/">Animals</a>
  <a href="/classify">Classify</a>
  <a href="/groups">Groups</a>
  <a href="/tree">Taxonomy tree</a>
  <a href="/api/animals">API</a>
</header>
<main>
{body}
</main>
</body>
</html>"#,
        title = esc(title),
    ))
}

fn not_found(msg: &str) -> Response {
    let body = format!(
        "<h1>Not found</h1><p>{}</p><p><a href=\"/\">Back to all animals</a></p>",
        esc(msg)
    );
    (StatusCode::NOT_FOUND, page("Not found", &body)).into_response()
}

fn search_form(value: &str) -> String {
    format!(
        r#"<form class="search" action="/search" method="get">
  <input name="q" value="{}" placeholder="Search by name, scientific name or any rank (e.g. hawk, Panthera leo, Squamata)" aria-label="Search">
  <button type="submit">Search</button>
</form>"#,
        esc(value)
    )
}

fn card(a: &Animal) -> String {
    format!(
        r#"<a class="card" href="/animal/{}"><strong>{}</strong><br><i>{}</i></a>"#,
        url(&slug(a)),
        esc(a.common_name),
        esc(a.taxonomy.species)
    )
}

// ---------- pages ----------

async fn home() -> Html<String> {
    let total = database::all().count();
    let mut b = String::new();
    let _ = write!(
        b,
        "<h1>Animal Classifier</h1>\
         <p class=\"muted\">{total} animals sorted into mammals, reptiles, birds, amphibians, fish and invertebrates, \
         each with its full taxonomy, physical features and traits.</p>"
    );
    b.push_str(&search_form(""));
    b.push_str(
        "<p>Thinking of an animal that isn't listed? <a class=\"btn\" href=\"/classify\">Classify it with yes/no questions</a></p>",
    );
    for g in GROUPS {
        let members: Vec<&Animal> = database::all().filter(|a| group_of(a) == g).collect();
        let _ = write!(b, "<h2>{} {}s <span class=\"pill\">{}</span></h2><div class=\"grid\">", group_icon(g), g, members.len());
        for a in members {
            b.push_str(&card(a));
        }
        b.push_str("</div>");
    }
    page("All animals", &b)
}

async fn animal_page(Path(s): Path<String>) -> Response {
    match by_slug(&s) {
        Some(a) => page(a.common_name, &animal_html(a)).into_response(),
        None => not_found(&format!("No animal called \"{s}\".")),
    }
}

fn row(b: &mut String, label: &str, value: &str) {
    let _ = write!(b, "<tr><th>{}</th><td>{}</td></tr>", esc(label), value);
}

fn animal_html(a: &Animal) -> String {
    let p = &a.physical;
    let t = &a.traits;
    let mut b = String::new();
    let _ = write!(
        b,
        "<h1>{} {}</h1><p><i>{}</i> &nbsp; <span class=\"pill\">{}</span></p>",
        group_icon(group_of(a)),
        esc(a.common_name),
        esc(a.taxonomy.species),
        esc(group_of(a))
    );

    if let Some(c) = classifier::classify(&a.features()) {
        let _ = write!(
            b,
            "<p class=\"muted\">Why it's a {}: <em>“{}”</em> Yes.</p>",
            esc(&c.name().to_lowercase()),
            esc(c.question())
        );
    }

    b.push_str("<h2>Taxonomy</h2><table>");
    for (rank, value) in RANKS.iter().zip(a.taxonomy.ranks()) {
        let link = format!("<a href=\"/rank/{}\">{}</a>", url(value), esc(value));
        row(&mut b, rank, &link);
    }
    b.push_str("</table>");

    b.push_str("<h2>Physical features</h2><table>");
    row(&mut b, "Length", &esc(&p.length_cm.as_length()));
    row(
        &mut b,
        "Weight",
        &esc(&p.weight_kg.map_or("Not well measured".to_string(), |w| w.as_weight())),
    );
    row(&mut b, "Lifespan", &esc(&p.lifespan_years.as_lifespan()));
    row(&mut b, "Body covering", &esc(p.covering.label()));
    row(&mut b, "Skeleton", &esc(p.skeleton.label()));
    row(&mut b, "Legs", &p.legs.to_string());
    row(&mut b, "Body heat", &esc(p.body_temp.label()));
    row(&mut b, "Breathing", &esc(p.breathing.label()));
    b.push_str("</table>");

    let moves: Vec<&str> = t.movement.iter().map(|m| m.label()).collect();
    b.push_str("<h2>Traits</h2><table>");
    row(&mut b, "Diet", &esc(t.diet.label()));
    row(&mut b, "Region / habitat", &esc(a.region()));
    row(&mut b, "Reproduction", &esc(t.reproduction.label()));
    row(&mut b, "Feeds milk", if t.feeds_milk { "Yes" } else { "No" });
    row(&mut b, "Moves by", &esc(&moves.join(", ")));
    b.push_str("</table>");

    b.push_str("<h2>Did you know?</h2><ul>");
    for fact in t.notable {
        let _ = write!(b, "<li>{}</li>", esc(fact));
    }
    b.push_str("</ul>");

    // Relatives: other animals sharing the deepest rank possible.
    for (i, value) in a.taxonomy.ranks().iter().enumerate().rev().skip(1) {
        let rel: Vec<&Animal> = database::all()
            .filter(|o| o.common_name != a.common_name && o.taxonomy.ranks()[i] == *value)
            .collect();
        if !rel.is_empty() {
            let _ = write!(b, "<h2>Relatives in the same {} ({})</h2><div class=\"grid\">", RANKS[i].to_lowercase(), esc(value));
            for o in rel {
                b.push_str(&card(o));
            }
            b.push_str("</div>");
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
    let mut b = format!(
        "<h1>{} <i>{}</i></h1><p class=\"muted\">{} animal(s) in this {}.</p><div class=\"grid\">",
        esc(rank),
        esc(&value),
        matches.len(),
        esc(&rank.to_lowercase())
    );
    for (_, a) in matches {
        b.push_str(&card(a));
    }
    b.push_str("</div>");
    page(&value, &b).into_response()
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
    let hits: Vec<&Animal> = database::all()
        .filter(|a| {
            a.common_name.to_lowercase().contains(&needle)
                || a.taxonomy.species.to_lowercase().contains(&needle)
                || a.aliases.iter().any(|al| al.contains(&needle))
                || a.taxonomy.ranks().iter().any(|r| r.to_lowercase().contains(&needle))
        })
        .collect();

    let mut b = format!("<h1>Search: {}</h1>", esc(&q));
    b.push_str(&search_form(&q));
    if hits.is_empty() {
        b.push_str(
            "<p>No matching animals in the database.</p>\
             <p><a class=\"btn\" href=\"/classify\">Classify it with yes/no questions instead</a></p>",
        );
    } else {
        b.push_str("<div class=\"grid\">");
        for a in hits {
            b.push_str(&card(a));
        }
        b.push_str("</div>");
    }
    page("Search", &b).into_response()
}

#[derive(Deserialize)]
struct ClassifyParams {
    /// Answers so far, one letter per question: "nny" = no, no, yes.
    a: Option<String>,
}

async fn classify_page(Query(p): Query<ClassifyParams>) -> Html<String> {
    let answers: String = p.a.unwrap_or_default().chars().filter(|c| *c == 'y' || *c == 'n').take(6).collect();
    let all = classes::all();
    let mut b = String::from("<h1>Classify an animal</h1>");

    // Recap of the questions answered so far.
    if !answers.is_empty() {
        b.push_str("<ol class=\"muted\">");
        for (c, ans) in all.iter().zip(answers.chars()) {
            let _ = write!(b, "<li>{} <strong>{}</strong></li>", esc(c.question()), if ans == 'y' { "Yes" } else { "No" });
        }
        b.push_str("</ol>");
    }

    if let Some(i) = answers.find('y') {
        let c = all[i];
        let _ = write!(b, "<h2>{} It's a {}!</h2>", group_icon(c.name()), esc(&c.name().to_lowercase()));
        b.push_str(&class_html(c));
        b.push_str("<p><a class=\"btn\" href=\"/classify\">Classify another</a></p>");
    } else if answers.len() >= all.len() {
        b.push_str(
            "<h2>I couldn't place it</h2><p>It has a backbone but none of the traits I check for. \
             Double-check the answers and try again.</p><p><a class=\"btn\" href=\"/classify\">Start again</a></p>",
        );
    } else {
        let c = all[answers.len()];
        let _ = write!(
            b,
            "<p class=\"muted\">Question {} of up to {}</p><p class=\"question\">{}</p>\
             <p><a class=\"btn\" href=\"/classify?a={answers}y\">Yes</a> \
             <a class=\"btn secondary\" href=\"/classify?a={answers}n\">No</a></p>",
            answers.len() + 1,
            all.len(),
            esc(c.question())
        );
        if !answers.is_empty() {
            b.push_str("<p><a href=\"/classify\">Start again</a></p>");
        }
    }
    page("Classify", &b)
}

fn class_html(c: &dyn AnimalClass) -> String {
    let mut b = String::from("<ul>");
    for t in c.traits() {
        let _ = write!(b, "<li>{}</li>", esc(t));
    }
    let _ = write!(b, "</ul><p class=\"muted\">Examples: {}</p>", esc(&c.examples().join(", ")));
    b
}

async fn groups_page() -> Html<String> {
    let mut b = String::from(
        "<h1>The six groups</h1><p class=\"muted\">The classifier asks these questions in this order; the first “yes” decides the group.</p>",
    );
    for (i, c) in classes::all().iter().enumerate() {
        let count = database::all().filter(|a| group_of(a) == c.name()).count();
        let _ = write!(
            b,
            "<h2>{} {}. {} <span class=\"pill\">{} in database</span></h2><p><em>“{}”</em></p>",
            group_icon(c.name()),
            i + 1,
            esc(c.name()),
            count,
            esc(c.question())
        );
        b.push_str(&class_html(*c));
    }
    page("Groups", &b)
}

async fn tree_page() -> Html<String> {
    let mut animals: Vec<&Animal> = database::all().collect();
    animals.sort_by_key(|a| a.taxonomy.ranks());

    let mut b = String::from("<h1>Taxonomy tree</h1><div class=\"tree\">");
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
                    "<a href=\"/animal/{}\"><i>{}</i></a> ({})",
                    url(&slug(a)),
                    esc(value),
                    esc(a.common_name)
                )
            } else {
                format!("<a href=\"/rank/{}\">{}</a>", url(value), esc(value))
            };
            let _ = write!(
                b,
                "<div style=\"padding-left:{}rem\"><span class=\"rank\">{}</span> {}</div>",
                i as f32 * 1.3,
                RANKS[i],
                label
            );
        }
        prev = Some(cur);
    }
    b.push_str("</div>");
    page("Taxonomy tree", &b)
}

// ---------- JSON API ----------

#[derive(Serialize)]
struct ApiAnimal {
    slug: String,
    group: &'static str,
    #[serde(flatten)]
    animal: &'static Animal,
}

fn api_animal(a: &'static Animal) -> ApiAnimal {
    ApiAnimal { slug: slug(a), group: group_of(a), animal: a }
}

async fn api_list() -> Json<Vec<ApiAnimal>> {
    Json(database::all().map(api_animal).collect())
}

async fn api_one(Path(s): Path<String>) -> Response {
    match by_slug(&s) {
        Some(a) => Json(api_animal(a)).into_response(),
        None => (StatusCode::NOT_FOUND, Json(serde_json_error(&s))).into_response(),
    }
}

#[derive(Serialize)]
struct ApiError {
    error: String,
}

fn serde_json_error(s: &str) -> ApiError {
    ApiError { error: format!("no animal called \"{s}\"") }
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
