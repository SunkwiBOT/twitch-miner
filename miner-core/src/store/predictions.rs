use chrono::{DateTime, Utc};
use rusqlite::params;
use serde::Serialize;

use super::{foreign_data, AccountIdsParam, Store};
use crate::config::Strategy;
use crate::domain::PredictionEvent;
use crate::error::{Error, Result};
use crate::events::BetResult;
use crate::prediction_history::{OutcomeRecord, OutcomeSnapshot, PredictionRecord};
use crate::predictions::Skip;

const ACTIVE: &str = "ACTIVE";
const LOCKED: &str = "LOCKED";
const ENDED: [&str; 2] = ["RESOLVED", "CANCELED"];

pub struct PredictionBet<'a> {
    pub strategy: Strategy,
    pub outcome_id: &'a str,
    pub reason: Option<String>,
    pub stake: i64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PredictionExportFilter<'a> {
    pub account_ids: Option<&'a [String]>,
    pub channels: Option<&'a [String]>,
    pub since: Option<DateTime<Utc>>,
    pub until: Option<DateTime<Utc>>,
}

// ! Strategies, skips and results are kept under their API names, the ones
// the export shows.
fn name(value: impl Serialize) -> Result<String> {
    match serde_json::to_value(value)? {
        serde_json::Value::String(name) => Ok(name),
        other => Err(Error::Storage(format!("{other} is not a name"))),
    }
}

fn time(millis: Option<i64>) -> Option<DateTime<Utc>> {
    millis.and_then(DateTime::from_timestamp_millis)
}

struct ExportRow {
    account_id: String,
    id: String,
    account: String,
    channel: String,
    title: String,
    created_at: i64,
    window_seconds: i64,
    locked_at: Option<i64>,
    ended_at: Option<i64>,
    status: String,
    winning_outcome: Option<String>,
    bet_at: Option<i64>,
    strategy: Option<String>,
    pick: Option<String>,
    pick_reason: Option<String>,
    stake: Option<i64>,
    result: Option<String>,
    payout: Option<i64>,
    skip: Option<String>,
    outcome: Option<OutcomeRecord>,
}

fn snapshot(points: Option<i64>, users: Option<i64>, odds: Option<f64>) -> Option<OutcomeSnapshot> {
    Some(OutcomeSnapshot {
        points: points?,
        users: users?,
        odds: odds?,
    })
}

impl ExportRow {
    fn record(self) -> Result<PredictionRecord> {
        let created_at = DateTime::from_timestamp_millis(self.created_at)
            .ok_or_else(|| foreign_data("a prediction date", "out of range"))?;

        Ok(PredictionRecord {
            id: self.id,
            account_id: self.account_id,
            account: self.account,
            channel: self.channel,
            title: self.title,
            created_at,
            window_seconds: self.window_seconds,
            locked_at: time(self.locked_at),
            ended_at: time(self.ended_at),
            status: self.status,
            winning_outcome_id: self.winning_outcome,
            bet_at: time(self.bet_at),
            strategy: self.strategy,
            picked_outcome_id: self.pick,
            pick_reason: self.pick_reason,
            stake: self.stake,
            result: self.result,
            payout: self.payout,
            skip_reason: self.skip,
            outcomes: self.outcome.into_iter().collect(),
        })
    }
}

impl Store {
    // ! Every update Twitch sends for the prediction: its header, its outcome
    // titles and, once betting is over, the closing numbers.
    pub fn record_prediction(
        &self,
        account_id: &str,
        channel: &str,
        event: &PredictionEvent,
        now: DateTime<Utc>,
    ) -> Result<()> {
        let status = event.status.as_str();
        let closed = status != ACTIVE;
        let seen_locked = (status == LOCKED).then_some(now.timestamp_millis());
        let seen_ended = ENDED.contains(&status).then_some(now.timestamp_millis());
        let mut connection = self.lock();
        let transaction = connection.transaction()?;
        let written = transaction.execute(
            "INSERT INTO prediction(account_id, id, channel, title, created_at, window_seconds,
                                    locked_at, ended_at, status, winning_outcome)
             SELECT ?1, ?2, ?3, ?4, ?5, ?6, COALESCE(?7, ?11), COALESCE(?8, ?12), ?9, ?10
             WHERE EXISTS (SELECT 1 FROM account WHERE id = ?1)
             ON CONFLICT(account_id, id) DO UPDATE SET
                 channel = excluded.channel,
                 title = excluded.title,
                 window_seconds = excluded.window_seconds,
                 locked_at = COALESCE(?7, prediction.locked_at, ?11),
                 ended_at = COALESCE(?8, prediction.ended_at, ?12),
                 status = excluded.status,
                 winning_outcome = COALESCE(excluded.winning_outcome, prediction.winning_outcome)",
            params![
                account_id,
                event.id,
                channel,
                event.title,
                event.created_at.timestamp_millis(),
                event.window_seconds,
                event.locked_at.map(|at| at.timestamp_millis()),
                event.ended_at.map(|at| at.timestamp_millis()),
                status,
                event.winning_outcome_id,
                seen_locked,
                seen_ended,
            ],
        )?;

        if written == 0 {
            return Ok(());
        }

        {
            let mut outcome = transaction.prepare_cached(
                "INSERT INTO prediction_outcome(account_id, prediction_id, id, position, title, color,
                                                close_points, close_users, close_odds)
                 VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                 ON CONFLICT(account_id, prediction_id, id) DO UPDATE SET
                     position = excluded.position,
                     title = excluded.title,
                     color = excluded.color,
                     close_points = COALESCE(excluded.close_points, close_points),
                     close_users = COALESCE(excluded.close_users, close_users),
                     close_odds = COALESCE(excluded.close_odds, close_odds)",
            )?;

            for (position, o) in event.outcomes.iter().enumerate() {
                outcome.execute(params![
                    account_id,
                    event.id,
                    o.id,
                    position as i64,
                    o.title,
                    o.color,
                    closed.then_some(o.total_points),
                    closed.then_some(o.total_users),
                    closed.then_some(o.odds),
                ])?;
            }
        }

        if closed {
            transaction.execute(
                "UPDATE prediction SET skip = ?3
                 WHERE account_id = ?1 AND id = ?2
                   AND bet_at IS NULL AND stake IS NULL AND skip IS NULL",
                params![account_id, event.id, name(Skip::ClosedBeforeBetTime)?],
            )?;
        }

        transaction.commit()?;

        Ok(())
    }

    // ! Taken once, at the first bet time reached: a later look at the same
    // prediction leaves these numbers alone.
    pub fn record_prediction_bet_time(
        &self,
        account_id: &str,
        event: &PredictionEvent,
        now: DateTime<Utc>,
    ) -> Result<()> {
        let mut connection = self.lock();
        let transaction = connection.transaction()?;
        let first = transaction.execute(
            "UPDATE prediction SET bet_at = ?3 WHERE account_id = ?1 AND id = ?2 AND bet_at IS NULL",
            params![account_id, event.id, now.timestamp_millis()],
        )?;

        if first == 0 {
            return Ok(());
        }

        {
            let mut outcome = transaction.prepare_cached(
                "UPDATE prediction_outcome SET bet_points = ?4, bet_users = ?5, bet_odds = ?6
                 WHERE account_id = ?1 AND prediction_id = ?2 AND id = ?3",
            )?;

            for o in &event.outcomes {
                outcome.execute(params![
                    account_id,
                    event.id,
                    o.id,
                    o.total_points,
                    o.total_users,
                    o.odds,
                ])?;
            }
        }

        transaction.commit()?;

        Ok(())
    }

    pub fn record_prediction_bet(
        &self,
        account_id: &str,
        event_id: &str,
        bet: &PredictionBet,
    ) -> Result<()> {
        self.lock().execute(
            "UPDATE prediction
             SET strategy = ?3, pick = ?4, pick_reason = ?5, stake = ?6, skip = NULL
             WHERE account_id = ?1 AND id = ?2",
            params![
                account_id,
                event_id,
                name(bet.strategy)?,
                bet.outcome_id,
                bet.reason,
                bet.stake,
            ],
        )?;

        Ok(())
    }

    // ! A later look may find another reason, never one over a placed bet.
    pub fn record_prediction_skip(
        &self,
        account_id: &str,
        event_id: &str,
        skip: Skip,
    ) -> Result<()> {
        self.lock().execute(
            "UPDATE prediction SET skip = ?3 WHERE account_id = ?1 AND id = ?2 AND stake IS NULL",
            params![account_id, event_id, name(skip)?],
        )?;

        Ok(())
    }

    // ! Twitch's own word on the account's bet: the miner's echo changes
    // nothing, a bet placed elsewhere is kept without a strategy.
    pub fn record_prediction_made(
        &self,
        account_id: &str,
        event_id: &str,
        outcome_id: &str,
        points: i64,
    ) -> Result<()> {
        self.lock().execute(
            "UPDATE prediction SET pick = COALESCE(pick, ?3), stake = COALESCE(stake, ?4)
             WHERE account_id = ?1 AND id = ?2",
            params![account_id, event_id, outcome_id, points],
        )?;

        Ok(())
    }

    pub fn record_prediction_result(
        &self,
        account_id: &str,
        event_id: &str,
        result: BetResult,
        payout: i64,
    ) -> Result<()> {
        self.lock().execute(
            "UPDATE prediction SET result = ?3, payout = ?4 WHERE account_id = ?1 AND id = ?2",
            params![account_id, event_id, name(result)?, payout],
        )?;

        Ok(())
    }

    // ! Newest first, each with its outcomes in Twitch's order.
    pub fn predictions(
        &self,
        filter: &PredictionExportFilter,
        limit: usize,
    ) -> Result<Vec<PredictionRecord>> {
        let connection = self.lock();
        let account_param = filter.account_ids.map(AccountIdsParam::new);
        let channel_keys: Vec<String> = filter
            .channels
            .unwrap_or_default()
            .iter()
            .enumerate()
            .map(|(index, _)| format!(":channel{index}"))
            .collect();
        let since = filter.since.map(|at| at.timestamp_millis());
        let until = filter.until.map(|at| at.timestamp_millis());
        let mut conditions = Vec::new();

        if let Some(param) = &account_param {
            conditions.push(param.condition("p."));
        }

        if filter.channels.is_some() {
            conditions.push(if channel_keys.is_empty() {
                "0".to_owned()
            } else {
                format!("p.channel IN ({})", channel_keys.join(", "))
            });
        }

        if since.is_some() {
            conditions.push("p.created_at >= :since".to_owned());
        }

        if until.is_some() {
            conditions.push("p.created_at < :until".to_owned());
        }

        if conditions.is_empty() {
            conditions.push("1".to_owned());
        }

        let sql = format!(
            "WITH picked AS (
                 SELECT p.rowid AS seq, p.* FROM prediction p
                 WHERE {}
                 ORDER BY p.created_at DESC, p.rowid DESC LIMIT :limit
             )
             SELECT picked.account_id, picked.id, COALESCE(a.login, ''), picked.channel,
                    picked.title, picked.created_at, picked.window_seconds, picked.locked_at,
                    picked.ended_at, picked.status, picked.winning_outcome, picked.bet_at,
                    picked.strategy, picked.pick, picked.pick_reason, picked.stake,
                    picked.result, picked.payout, picked.skip,
                    o.id, o.title, o.color, o.bet_points, o.bet_users, o.bet_odds,
                    o.close_points, o.close_users, o.close_odds
             FROM picked
             LEFT JOIN account a ON a.id = picked.account_id
             LEFT JOIN prediction_outcome o
                 ON o.account_id = picked.account_id AND o.prediction_id = picked.id
             ORDER BY picked.created_at DESC, picked.seq DESC, o.position",
            conditions.join(" AND ")
        );
        let mut statement = connection
            .prepare(&sql)
            .map_err(|error| foreign_data("the prediction table", error))?;
        let limit = limit as i64;
        let mut named: Vec<(&str, &dyn rusqlite::ToSql)> = vec![(":limit", &limit)];

        if let Some(param) = &account_param {
            param.bind(&mut named);
        }

        for (key, channel) in channel_keys.iter().zip(filter.channels.unwrap_or_default()) {
            named.push((key.as_str(), channel));
        }

        if let Some(since) = &since {
            named.push((":since", since));
        }

        if let Some(until) = &until {
            named.push((":until", until));
        }

        let rows: Vec<ExportRow> = statement
            .query_map(named.as_slice(), |row| {
                let outcome = row
                    .get::<_, Option<String>>(19)?
                    .map(|id| -> rusqlite::Result<OutcomeRecord> {
                        Ok(OutcomeRecord {
                            id,
                            title: row.get(20)?,
                            color: row.get(21)?,
                            at_bet: snapshot(row.get(22)?, row.get(23)?, row.get(24)?),
                            at_close: snapshot(row.get(25)?, row.get(26)?, row.get(27)?),
                        })
                    })
                    .transpose()?;

                Ok(ExportRow {
                    account_id: row.get(0)?,
                    id: row.get(1)?,
                    account: row.get(2)?,
                    channel: row.get(3)?,
                    title: row.get(4)?,
                    created_at: row.get(5)?,
                    window_seconds: row.get(6)?,
                    locked_at: row.get(7)?,
                    ended_at: row.get(8)?,
                    status: row.get(9)?,
                    winning_outcome: row.get(10)?,
                    bet_at: row.get(11)?,
                    strategy: row.get(12)?,
                    pick: row.get(13)?,
                    pick_reason: row.get(14)?,
                    stake: row.get(15)?,
                    result: row.get(16)?,
                    payout: row.get(17)?,
                    skip: row.get(18)?,
                    outcome,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        let mut records: Vec<PredictionRecord> = Vec::new();

        for row in rows {
            if let Some(last) = records
                .last_mut()
                .filter(|last| last.account_id == row.account_id && last.id == row.id)
            {
                last.outcomes.extend(row.outcome);
            } else {
                records.push(row.record()?);
            }
        }

        Ok(records)
    }

    pub fn prune_predictions(&self, cutoff: DateTime<Utc>) -> Result<usize> {
        self.delete_in_batches(
            "DELETE FROM prediction WHERE rowid IN
                 (SELECT rowid FROM prediction WHERE created_at < ?1 LIMIT ?2)",
            &cutoff.timestamp_millis(),
        )
    }
}
