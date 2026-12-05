use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::api::ExportFormat;
use crate::error::Result;
use crate::util::{push_csv_row, CSV_BOM};

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct OutcomeSnapshot {
    pub points: i64,
    pub users: i64,
    pub odds: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OutcomeRecord {
    pub id: String,
    pub title: String,
    pub color: String,
    pub at_bet: Option<OutcomeSnapshot>,
    pub at_close: Option<OutcomeSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PredictionRecord {
    pub id: String,
    pub account_id: String,
    pub account: String,
    pub channel: String,
    pub title: String,
    pub created_at: DateTime<Utc>,
    pub window_seconds: i64,
    pub locked_at: Option<DateTime<Utc>>,
    pub ended_at: Option<DateTime<Utc>>,
    pub status: String,
    pub winning_outcome_id: Option<String>,
    pub bet_at: Option<DateTime<Utc>>,
    pub strategy: Option<String>,
    pub picked_outcome_id: Option<String>,
    pub pick_reason: Option<String>,
    pub stake: Option<i64>,
    pub result: Option<String>,
    pub payout: Option<i64>,
    pub skip_reason: Option<String>,
    pub outcomes: Vec<OutcomeRecord>,
}

const CSV_HEADER: [&str; 25] = [
    "Prediction ID",
    "Account",
    "Channel",
    "Title",
    "Created",
    "Locked",
    "Ended",
    "Status",
    "Outcome ID",
    "Outcome",
    "Winner",
    "Bet-time points",
    "Bet-time users",
    "Bet-time odds",
    "Closing points",
    "Closing users",
    "Closing odds",
    "Bet time",
    "Strategy",
    "Picked",
    "Pick reason",
    "Stake",
    "Result",
    "Payout",
    "Skip reason",
];

pub fn render(records: &[PredictionRecord], format: ExportFormat) -> Result<String> {
    match format {
        ExportFormat::Csv => Ok(csv(records)),
        ExportFormat::Json => Ok(serde_json::to_string_pretty(records)?),
    }
}

// ! One row per outcome, the prediction's own columns repeated on each: a
// long table any spreadsheet or dataframe filters and pivots without
// unpacking nested cells.
fn csv(records: &[PredictionRecord]) -> String {
    let mut csv = String::from(CSV_BOM);

    push_csv_row(&mut csv, CSV_HEADER);

    let time = |at: Option<DateTime<Utc>>| at.map(|at| at.to_rfc3339()).unwrap_or_default();
    let number = |value: Option<i64>| value.map(|value| value.to_string()).unwrap_or_default();
    let flag = |value: Option<bool>| value.map(|value| value.to_string()).unwrap_or_default();
    let snapshot = |snapshot: Option<OutcomeSnapshot>| match snapshot {
        Some(s) => [
            s.points.to_string(),
            s.users.to_string(),
            s.odds.to_string(),
        ],
        None => Default::default(),
    };

    for record in records {
        let created = record.created_at.to_rfc3339();
        let locked = time(record.locked_at);
        let ended = time(record.ended_at);
        let bet_at = time(record.bet_at);
        let stake = number(record.stake);
        let payout = number(record.payout);

        for outcome in &record.outcomes {
            let winner = flag(
                record
                    .winning_outcome_id
                    .as_ref()
                    .map(|winner| *winner == outcome.id),
            );
            let picked = flag(
                record
                    .picked_outcome_id
                    .as_ref()
                    .map(|picked| *picked == outcome.id),
            );
            let [bet_points, bet_users, bet_odds] = snapshot(outcome.at_bet);
            let [close_points, close_users, close_odds] = snapshot(outcome.at_close);

            push_csv_row(
                &mut csv,
                [
                    record.id.as_str(),
                    record.account.as_str(),
                    record.channel.as_str(),
                    record.title.as_str(),
                    created.as_str(),
                    locked.as_str(),
                    ended.as_str(),
                    record.status.as_str(),
                    outcome.id.as_str(),
                    outcome.title.as_str(),
                    winner.as_str(),
                    bet_points.as_str(),
                    bet_users.as_str(),
                    bet_odds.as_str(),
                    close_points.as_str(),
                    close_users.as_str(),
                    close_odds.as_str(),
                    bet_at.as_str(),
                    record.strategy.as_deref().unwrap_or_default(),
                    picked.as_str(),
                    record.pick_reason.as_deref().unwrap_or_default(),
                    stake.as_str(),
                    record.result.as_deref().unwrap_or_default(),
                    payout.as_str(),
                    record.skip_reason.as_deref().unwrap_or_default(),
                ],
            );
        }
    }

    csv
}
