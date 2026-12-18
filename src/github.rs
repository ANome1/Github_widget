use std::fmt;
use std::time::Duration;

use chrono::NaiveDate;
use serde::Deserialize;
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::data::{Calendar, Day, Level};

const ENDPOINT: &str = "https://api.github.com/graphql";
const QUERY: &str = "query { viewer { contributionsCollection { contributionCalendar { weeks { contributionDays { date contributionCount contributionLevel } } } } } }";
const MAX_BODY: u64 = 2 * 1024 * 1024;

#[derive(Debug)]
pub enum FetchError {
    Unauthorized,
    Network(String),
    Api(String),
}

impl FetchError {
    pub fn detail(&self) -> &str {
        match self {
            FetchError::Unauthorized => "HTTP 401",
            FetchError::Network(detail) | FetchError::Api(detail) => detail,
        }
    }
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FetchError::Unauthorized => write!(f, "Jeton refusé par GitHub"),
            FetchError::Network(_) => write!(f, "GitHub injoignable, nouvel essai automatique"),
            FetchError::Api(_) => {
                write!(f, "Réponse de GitHub illisible, nouvel essai automatique")
            }
        }
    }
}

pub struct Client {
    agent: Agent,
}

impl Client {
    pub fn new() -> Self {
        let tls = TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let agent: Agent = Agent::config_builder()
            .tls_config(tls)
            .timeout_global(Some(Duration::from_secs(20)))
            .user_agent(concat!("contrib-widget/", env!("CARGO_PKG_VERSION")))
            .build()
            .into();
        Self { agent }
    }

    pub fn fetch_calendar(&self, token: &str, weeks: usize) -> Result<Calendar, FetchError> {
        let auth = format!("bearer {token}");
        let mut response = self
            .agent
            .post(ENDPOINT)
            .header("Authorization", &auth)
            .send_json(serde_json::json!({ "query": QUERY }))
            .map_err(|e| match e {
                ureq::Error::StatusCode(401) => FetchError::Unauthorized,
                ureq::Error::StatusCode(code) => FetchError::Api(format!("HTTP {code}")),
                other => FetchError::Network(other.to_string()),
            })?;

        let body: GraphQlResponse = response
            .body_mut()
            .with_config()
            .limit(MAX_BODY)
            .read_json()
            .map_err(|e| FetchError::Api(e.to_string()))?;

        if let Some(error) = body.errors.and_then(|errors| errors.into_iter().next()) {
            return Err(FetchError::Api(error.message));
        }
        let data = body
            .data
            .ok_or_else(|| FetchError::Api("réponse vide".into()))?;

        let mut all: Vec<Vec<Day>> = data
            .viewer
            .contributions_collection
            .contribution_calendar
            .weeks
            .into_iter()
            .map(|week| {
                week.contribution_days
                    .into_iter()
                    .map(|d| Day {
                        date: d.date,
                        count: d.contribution_count,
                        level: parse_level(&d.contribution_level),
                    })
                    .collect()
            })
            .collect();

        let skip = all.len().saturating_sub(weeks);
        Ok(Calendar {
            weeks: all.split_off(skip),
        })
    }
}

fn parse_level(raw: &str) -> Level {
    match raw {
        "FIRST_QUARTILE" => Level::First,
        "SECOND_QUARTILE" => Level::Second,
        "THIRD_QUARTILE" => Level::Third,
        "FOURTH_QUARTILE" => Level::Fourth,
        _ => Level::None,
    }
}

#[derive(Deserialize)]
struct GraphQlResponse {
    data: Option<ResponseData>,
    errors: Option<Vec<GraphQlError>>,
}

#[derive(Deserialize)]
struct GraphQlError {
    message: String,
}

#[derive(Deserialize)]
struct ResponseData {
    viewer: Viewer,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Viewer {
    contributions_collection: ContributionsCollection,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ContributionsCollection {
    contribution_calendar: ContributionCalendar,
}

#[derive(Deserialize)]
struct ContributionCalendar {
    weeks: Vec<Week>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Week {
    contribution_days: Vec<RawDay>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawDay {
    date: NaiveDate,
    contribution_count: u32,
    contribution_level: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_github_level_maps_to_its_own_level() {
        assert_eq!(parse_level("NONE"), Level::None);
        assert_eq!(parse_level("FIRST_QUARTILE"), Level::First);
        assert_eq!(parse_level("SECOND_QUARTILE"), Level::Second);
        assert_eq!(parse_level("THIRD_QUARTILE"), Level::Third);
        assert_eq!(parse_level("FOURTH_QUARTILE"), Level::Fourth);
    }

    #[test]
    fn unknown_level_is_shown_as_empty() {
        assert_eq!(parse_level("FIFTH_QUARTILE"), Level::None);
        assert_eq!(parse_level(""), Level::None);
    }

    #[test]
    fn graphql_payload_is_parsed_into_days() {
        let payload = r#"{"data":{"viewer":{"contributionsCollection":{"contributionCalendar":{"weeks":[
            {"contributionDays":[{"date":"2026-12-13","contributionCount":0,"contributionLevel":"NONE"},
                                 {"date":"2026-12-14","contributionCount":7,"contributionLevel":"THIRD_QUARTILE"}]}
        ]}}}}}"#;
        let response: GraphQlResponse = serde_json::from_str(payload).unwrap();
        let weeks = response
            .data
            .unwrap()
            .viewer
            .contributions_collection
            .contribution_calendar
            .weeks;
        let day = &weeks[0].contribution_days[1];
        assert_eq!(day.date, NaiveDate::from_ymd_opt(2026, 12, 14).unwrap());
        assert_eq!(day.contribution_count, 7);
        assert_eq!(parse_level(&day.contribution_level), Level::Third);
    }
}
