use std::sync::OnceLock;
use std::time::{Duration, Instant};

use reqwest::header::{HeaderValue, AUTHORIZATION};
use serde_json::Value;

use crate::animal::Animal;

const API_BASE: &str = "https://api.iucnredlist.org/api/v4/";
const MIN_REQUEST_INTERVAL: Duration = Duration::from_secs(1);

static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
static REQUEST_GATE: OnceLock<tokio::sync::Mutex<Option<Instant>>> = OnceLock::new();

#[derive(Debug, Clone)]
pub struct Assessment {
    pub id: u64,
    pub sis_taxon_id: Option<u64>,
    pub category_code: String,
    pub category: String,
    pub population_trend: Option<String>,
    pub assessment_date: Option<String>,
    pub threats: Vec<String>,
}

impl Assessment {
    pub fn is_threatened(&self) -> bool {
        matches!(self.category_code.as_str(), "VU" | "EN" | "CR")
    }

    pub fn source_url(&self) -> String {
        let taxon = self
            .sis_taxon_id
            .map_or_else(|| self.id.to_string(), |id| id.to_string());
        format!("https://www.iucnredlist.org/species/{taxon}/{}", self.id)
    }
}

/// Fetches only the current species profile. Results are not cached or persisted.
pub async fn lookup(animal: &Animal) -> Result<Option<Assessment>, String> {
    let token = std::env::var("IUCN_API_TOKEN")
        .map_err(|_| "Live IUCN lookup is not configured (set IUCN_API_TOKEN).".to_string())?;
    let token = token.trim();
    if token.is_empty() {
        return Err("Live IUCN lookup is not configured (set IUCN_API_TOKEN).".to_string());
    }
    let authorization = HeaderValue::from_str(token)
        .map_err(|_| "IUCN_API_TOKEN contains an invalid header value.".to_string())?;

    let mut names = animal.taxonomy.species.split_whitespace();
    let genus = names.next().ok_or_else(|| "This animal has no scientific name.".to_string())?;
    let species = names.next().ok_or_else(|| "This animal has no species epithet.".to_string())?;
    let infra = names.collect::<Vec<_>>().join(" ");
    let mut query = vec![("genus_name", genus), ("species_name", species)];
    if !infra.is_empty() {
        query.push(("infra_name", infra.as_str()));
    }

    let client = CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("valid IUCN API client configuration")
    });

    wait_for_request_slot().await;
    let summary = send_json(
        get_json(client, authorization.clone(), "taxa/scientific_name").query(&query),
    )
    .await?;
    let Some((assessment_id, taxon_id)) = latest_assessment(&summary)? else {
        return Ok(None);
    };

    wait_for_request_slot().await;
    let details = send_json(get_json(
        client,
        authorization,
        &format!("assessment/{assessment_id}"),
    ))
    .await?;

    parse_assessment(assessment_id, taxon_id, &details).map(Some)
}

fn get_json(
    client: &reqwest::Client,
    authorization: HeaderValue,
    endpoint: &str,
) -> reqwest::RequestBuilder {
    client
        .get(format!("{API_BASE}{endpoint}"))
        .header(AUTHORIZATION, authorization)
}

async fn send_json(builder: reqwest::RequestBuilder) -> Result<Value, String> {
    let response = builder
        .send()
        .await
        .map_err(|e| format!("IUCN API request failed: {e}"))?;
    let status = response.status();
    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        return Err("IUCN rejected the configured API token.".to_string());
    }
    if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
        return Err("IUCN rate limit reached; please try again later.".to_string());
    }
    if !status.is_success() {
        return Err(format!("IUCN API returned HTTP {}.", status.as_u16()));
    }
    response
        .json()
        .await
        .map_err(|e| format!("IUCN returned invalid JSON: {e}"))
}

async fn wait_for_request_slot() {
    let gate = REQUEST_GATE.get_or_init(|| tokio::sync::Mutex::new(None));
    let mut last_request = gate.lock().await;
    if let Some(last) = *last_request {
        let elapsed = last.elapsed();
        if elapsed < MIN_REQUEST_INTERVAL {
            tokio::time::sleep(MIN_REQUEST_INTERVAL - elapsed).await;
        }
    }
    *last_request = Some(Instant::now());
}

fn latest_assessment(summary: &Value) -> Result<Option<(u64, Option<u64>)>, String> {
    let assessments = summary
        .get("assessments")
        .and_then(Value::as_array)
        .ok_or_else(|| "IUCN response did not contain an assessments list.".to_string())?;
    let latest = assessments
        .iter()
        .filter(|item| item.get("latest").and_then(Value::as_bool) == Some(true))
        .max_by_key(|item| published_order(item))
        .or_else(|| assessments.iter().max_by_key(|item| published_order(item)));

    latest
        .map(|item| {
            let id = number_field(item, &["assessment_id"])
                .ok_or_else(|| "IUCN assessment is missing its ID.".to_string())?;
            Ok((id, number_field(item, &["sis_taxon_id", "sis_id"])))
        })
        .transpose()
}

fn published_order(item: &Value) -> (u64, u64) {
    (
        number_field(item, &["year_published", "assessment_year"]).unwrap_or(0),
        number_field(item, &["assessment_id"]).unwrap_or(0),
    )
}

fn number_field(value: &Value, names: &[&str]) -> Option<u64> {
    names.iter().find_map(|name| {
        let field = value.get(*name)?;
        field
            .as_u64()
            .or_else(|| field.as_str().and_then(|s| s.parse().ok()))
    })
}

fn parse_assessment(id: u64, taxon_id: Option<u64>, raw: &Value) -> Result<Assessment, String> {
    let raw_category = string_field(
        raw,
        &[
            "red_list_category_code",
            "category_code",
            "red_list_category",
            "category",
        ],
    )
    .ok_or_else(|| "IUCN assessment is missing its Red List category.".to_string())?;
    let category_code = category_code(&raw_category);
    let category = category_name(&category_code)
        .map(str::to_string)
        .unwrap_or(raw_category);
    let population_trend = string_field(raw, &["population_trend", "trend"]);
    let assessment_date = string_field(raw, &["assessment_date"]);
    let mut threats = Vec::new();
    if let Some(threat_data) = raw.get("threats") {
        collect_threats(threat_data, &mut threats);
    }
    threats.sort();
    threats.dedup();
    threats.truncate(8);

    Ok(Assessment {
        id,
        sis_taxon_id: taxon_id,
        category_code,
        category,
        population_trend,
        assessment_date,
        threats,
    })
}

fn string_field(value: &Value, names: &[&str]) -> Option<String> {
    names
        .iter()
        .find_map(|name| text_value(value.get(*name)?))
}

fn text_value(value: &Value) -> Option<String> {
    if let Some(text) = value.as_str() {
        let text = text.trim();
        return (!text.is_empty()).then(|| text.to_string());
    }
    let object = value.as_object()?;
    ["code", "description", "name", "label", "value"]
        .iter()
        .find_map(|key| object.get(*key).and_then(text_value))
}

fn category_code(category: &str) -> String {
    let normalized = category.trim().to_ascii_lowercase();
    match normalized.as_str() {
        "least concern" => "LC".to_string(),
        "near threatened" => "NT".to_string(),
        "vulnerable" => "VU".to_string(),
        "endangered" => "EN".to_string(),
        "critically endangered" => "CR".to_string(),
        "extinct in the wild" => "EW".to_string(),
        "extinct" => "EX".to_string(),
        "data deficient" => "DD".to_string(),
        "not evaluated" => "NE".to_string(),
        _ => category.trim().to_ascii_uppercase(),
    }
}

fn category_name(code: &str) -> Option<&'static str> {
    match code {
        "LC" => Some("Least Concern"),
        "NT" => Some("Near Threatened"),
        "VU" => Some("Vulnerable"),
        "EN" => Some("Endangered"),
        "CR" => Some("Critically Endangered"),
        "EW" => Some("Extinct in the Wild"),
        "EX" => Some("Extinct"),
        "DD" => Some("Data Deficient"),
        "NE" => Some("Not Evaluated"),
        _ => None,
    }
}

fn collect_threats(value: &Value, output: &mut Vec<String>) {
    match value {
        Value::Array(items) => {
            for item in items {
                collect_threats(item, output);
            }
        }
        Value::Object(object) => {
            for key in ["threat", "threat_name", "name", "title", "description"] {
                if let Some(value) = object.get(key) {
                    if let Some(text) = text_value(value) {
                        output.push(text);
                    }
                }
            }
            for key in ["threat", "threats", "level", "levels"] {
                if let Some(value) = object.get(key) {
                    if value.is_array() || value.is_object() {
                        collect_threats(value, output);
                    }
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_live_assessment_and_threatened_categories() {
        let summary = json!({
            "assessments": [
                {"assessment_id": 10, "year_published": 2018, "latest": false},
                {"assessment_id": 12, "year_published": 2022, "latest": true, "sis_taxon_id": 42}
            ]
        });
        let selected = latest_assessment(&summary).unwrap().unwrap();
        assert_eq!(selected, (12, Some(42)));

        let assessment = parse_assessment(
            selected.0,
            selected.1,
            &json!({
                "red_list_category_code": "CR",
                "population_trend": "decreasing",
                "assessment_date": "2022-01-01",
                "threats": [{"threat": {"description": "Habitat loss"}}]
            }),
        )
        .unwrap();
        assert_eq!(assessment.category, "Critically Endangered");
        assert!(assessment.is_threatened());
        assert_eq!(assessment.threats, ["Habitat loss"]);
    }

    #[test]
    fn vulnerable_is_highlighted_but_least_concern_is_not() {
        let make_assessment = |category| {
            parse_assessment(1, None, &json!({"category": category})).unwrap()
        };
        assert!(make_assessment("Vulnerable").is_threatened());
        assert!(!make_assessment("Least Concern").is_threatened());
    }
}
