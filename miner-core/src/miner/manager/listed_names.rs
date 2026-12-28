// ! The listed channels by their Twitch id, what stays when a channel is renamed: one renamed
// keeps its place and its options under its new name, and one Twitch no longer knows is told. An
// excluded channel takes its new name too.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::*;
use crate::miner::record_account_event;
use crate::twitch::channels::ChannelName;

// ! Late enough for the accounts to have read their channels.
const FIRST_CHECK: Duration = Duration::from_secs(5 * 60);
const CHECK_INTERVAL: Duration = Duration::from_secs(60 * 60);

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct KnownChannel {
    // ! None until Twitch was asked: a name brought by a file, or one already changed when listed here.
    #[serde(default)]
    pub(super) id: Option<String>,
    // ! Told already, until Twitch knows it again.
    #[serde(default)]
    pub(super) gone: bool,
}

pub(super) type KnownChannels = BTreeMap<String, KnownChannel>;

pub(crate) fn store_key(account_id: &str) -> String {
    format!("listed_channels:{account_id}")
}

// ! The listed channels no id names: their names are asked.
pub(super) fn unnamed(known: &KnownChannels, names: &HashMap<String, ChannelName>) -> Vec<String> {
    known
        .iter()
        .filter(|(_, channel)| !channel.id.as_ref().is_some_and(|id| names.contains_key(id)))
        .map(|(login, _)| login.clone())
        .collect()
}

// ! A name Twitch knows gives the id that follows it from now on; one kept from before stays, the
// name may be another channel's by now.
pub(super) fn learn_ids(known: &mut KnownChannels, read: &[Channel]) {
    for channel in read {
        if let Some(entry) = known.get_mut(&channel.login) {
            if entry.id.is_none() {
                entry.id = Some(channel.id.clone());
                entry.gone = false;
            }
        }
    }
}

impl Manager {
    // ! One account after the other: they may share an address.
    pub(super) async fn listed_names_loop(self: Arc<Self>) {
        let mut wait = FIRST_CHECK;

        loop {
            tokio::select! {
                _ = self.cancel.cancelled() => return,
                _ = tokio::time::sleep(wait) => {}
            }

            wait = CHECK_INTERVAL;

            for account_id in self.listed_names_due(Timestamp::now()).await {
                tokio::select! {
                    _ = self.cancel.cancelled() => return,
                    check = self.check_listed_names(&account_id) => {
                        if let Err(error) = check {
                            tracing::debug!(%error, account = %account_id, "the names of the listed channels were not checked");
                        }
                    }
                }
            }
        }
    }

    // ! A paused account asks Twitch nothing.
    async fn listed_names_due(&self, now: Timestamp) -> Vec<String> {
        if *self.quiet_window.borrow() {
            return Vec::new();
        }

        self.accounts
            .lock()
            .await
            .iter()
            .filter(|(_, handle)| {
                let settings = handle.settings.borrow();

                let listed =
                    settings.farms_points() && !settings.channel_points.streamers.is_empty();

                settings.enabled
                    && (listed || !settings.exclusions.channels.is_empty())
                    && !settings.paused_until.is_some_and(|until| now < until)
                    && handle.snapshot.borrow().status != AccountStatus::LoginRequired
            })
            .map(|(id, _)| id.clone())
            .collect()
    }

    async fn check_listed_names(&self, account_id: &str) -> Result<()> {
        let mut known = self.known_channels(account_id).await?;
        let ids: Vec<String> = known
            .values()
            .filter_map(|channel| channel.id.clone())
            .chain(self.excluded_channel_ids(account_id)?)
            .collect::<HashSet<String>>()
            .into_iter()
            .collect();

        if known.is_empty() && ids.is_empty() {
            return Ok(());
        }

        let client = self.account_access(account_id).await?.client;
        let names = client.channel_names(&ids).await?;
        let missing = unnamed(&known, &names);
        let unknown = if missing.is_empty() {
            Vec::new()
        } else {
            let read = client.channels(&missing).await?;

            learn_ids(&mut known, &read.channels);
            missing
                .into_iter()
                .filter(|login| {
                    !read.unchecked.contains(login)
                        && !read.channels.iter().any(|channel| &channel.login == login)
                })
                .collect()
        };

        self.apply_listed_names(account_id, known, &names, &unknown)
            .await
    }

    fn excluded_channel_ids(&self, account_id: &str) -> Result<Vec<String>> {
        Ok(self
            .store
            .account(account_id)?
            .ok_or_else(|| Error::UnknownAccount(account_id.to_owned()))?
            .settings
            .exclusions
            .channels
            .into_iter()
            .map(|channel| channel.id)
            .collect())
    }

    // ! The ids kept from before first: once a channel is renamed, its old name may be another's.
    pub(super) async fn known_channels(&self, account_id: &str) -> Result<KnownChannels> {
        let listed: Vec<String> = self
            .store
            .account(account_id)?
            .ok_or_else(|| Error::UnknownAccount(account_id.to_owned()))?
            .settings
            .channel_points
            .streamers
            .into_iter()
            .map(|streamer| streamer.login)
            .collect();
        let mut known: KnownChannels = self
            .store
            .get_setting(&store_key(account_id))?
            .and_then(|stored| serde_json::from_str(&stored).ok())
            .unwrap_or_default();

        for (login, id) in self.listed_channel_ids(account_id).await {
            known.entry(login).or_default().id.get_or_insert(id);
        }

        known.retain(|login, _| listed.contains(login));

        for login in listed {
            known.entry(login).or_default();
        }

        Ok(known)
    }

    // ! `unknown`: the channels Twitch knows neither by their id nor by their name.
    pub(super) async fn apply_listed_names(
        &self,
        account_id: &str,
        known: KnownChannels,
        names: &HashMap<String, ChannelName>,
        unknown: &[String],
    ) -> Result<()> {
        let _guard = self.account_settings.lock().await;
        let record = self
            .store
            .account(account_id)?
            .ok_or_else(|| Error::UnknownAccount(account_id.to_owned()))?;
        let mut settings = record.settings;
        let before = settings.channel_points.clone();
        let renamed = settings.exclusions.rename_channels(|id| {
            names
                .get(id)
                .map(|name| (name.login.as_str(), Some(name.display_name.as_str())))
        });
        let points = &mut settings.channel_points;
        // ! The follow list renames the channels it added, along with what it remembers of them.
        let synced: HashSet<String> = if points.follow_sync.enabled {
            self.follow_syncs
                .view(account_id)
                .channels
                .into_iter()
                .map(|channel| channel.login)
                .collect()
        } else {
            HashSet::new()
        };
        let mut next = KnownChannels::new();
        let mut told: Vec<(String, EventContext)> = Vec::new();

        for (login, mut channel) in known {
            let Some(place) = points.streamers.iter().position(|s| s.login == login) else {
                continue;
            };

            let Some(name) = channel.id.as_ref().and_then(|id| names.get(id)) else {
                if unknown.contains(&login) && !channel.gone {
                    channel.gone = true;
                    told.push((
                        format!("Twitch no longer knows {login}: it stays in the channel list"),
                        EventContext {
                            notice: Some(Notice::ChannelGone),
                            ..EventContext::channel(&login)
                        },
                    ));
                }

                next.insert(login, channel);

                continue;
            };

            channel.gone = false;

            if name.login == login || synced.contains(&login) {
                next.insert(login, channel);

                continue;
            }

            if points.streamers.iter().any(|s| s.login == name.login) {
                points.streamers.remove(place);
            } else {
                points.streamers[place].login.clone_from(&name.login);
                self.store
                    .rename_milestones(account_id, &login, &name.login)?;
            }

            told.push((
                format!("{login} is now called {} on Twitch", name.login),
                EventContext {
                    notice: Some(Notice::ChannelRenamed),
                    previous_channel: Some(login),
                    channel_name: Some(name.display_name.clone()),
                    ..EventContext::channel(&name.login)
                },
            ));
            next.insert(name.login.clone(), channel);
        }

        if renamed || points.streamers != before.streamers {
            points.keep_support_last(&before);
            self.store.save_account_settings(account_id, &settings)?;
            self.send_settings(account_id, settings).await;
        }

        if let Ok(next) = serde_json::to_string(&next) {
            self.store.set_setting(&store_key(account_id), &next)?;
        }

        for (title, context) in told {
            let event = MinerEvent::new(account_id, &record.login, EventKind::Info, title).context(
                EventContext {
                    miner: Some(MinerKind::Points),
                    ..context
                },
            );

            record_account_event(&self.store, &self.events, event);
        }

        Ok(())
    }
}
