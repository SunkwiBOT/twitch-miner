use super::*;
use crate::miner::channel_reads::Ask;

// ! A listed channel off the air whose start Twitch tells has nothing else to say. A live one is
// read at every pass: no message carries its category nor its title.
const OFF_AIR_INTERVAL: Duration = Duration::from_secs(5 * 60);
// ! Twitch's pages may say otherwise for this long after its message.
const TOLD_TRUSTED: Duration = Duration::from_secs(5 * 60);

struct Told {
    live: bool,
    at: tokio::time::Instant,
}

// ! When each channel of the list is read again, by login.
#[derive(Default)]
pub(super) struct ListedReads {
    read_at: HashMap<String, tokio::time::Instant>,
    // ! A read made after this is wanted, once this time comes.
    again: HashMap<String, tokio::time::Instant>,
    told: HashMap<String, Told>,
    // ! Every channel, by a read made after this.
    all_since: Option<tokio::time::Instant>,
}

impl ListedReads {
    pub(super) fn read_all(&mut self) {
        self.all_since = Some(tokio::time::Instant::now());
    }

    pub(super) fn read_all_unless_asked(&mut self) {
        if self.all_since.is_none() {
            self.read_all();
        }
    }

    pub(super) fn read_again(&mut self, login: &str, wait: Duration) {
        self.again
            .insert(login.to_owned(), tokio::time::Instant::now() + wait);
    }

    pub(super) fn told(&mut self, login: &str, live: bool) {
        let at = tokio::time::Instant::now();

        self.told.insert(login.to_owned(), Told { live, at });
        self.read_again(login, if live { STREAM_UP_READ } else { Duration::ZERO });
    }

    pub(super) fn read_before(&self, login: &str, wait: Duration) -> bool {
        self.read_at
            .get(login)
            .is_some_and(|at| at.elapsed() >= wait)
    }

    pub(super) fn awaits_proof(&self, login: &str) -> bool {
        self.told.contains_key(login)
    }

    pub(super) fn starting(&self, login: &str) -> bool {
        self.told.get(login).is_some_and(|told| told.live)
    }

    pub(super) fn ask(
        &self,
        login: &str,
        interval: Duration,
        now: tokio::time::Instant,
    ) -> Option<Ask> {
        let before = |wait: Duration| now.checked_sub(wait).unwrap_or(now);
        let since = match self.read_at.get(login) {
            None => Some(before(CHANNELS_INTERVAL)),
            Some(_) if self.all_since.is_some() => self.all_since,
            Some(_) if self.again.get(login).is_some_and(|at| *at <= now) => {
                self.again.get(login).copied()
            }
            Some(at) => (now.duration_since(*at) >= interval).then(|| before(interval)),
        }?;

        Some(Ask {
            login: login.to_owned(),
            since,
        })
    }

    fn answered(&mut self, login: &str, read_at: tokio::time::Instant, live: bool) {
        self.read_at.insert(login.to_owned(), read_at);

        if self.again.get(login).is_some_and(|at| *at <= read_at) {
            self.again.remove(login);
        }

        let Some(told) = self.told.get(login) else {
            return;
        };

        if told.live == live || told.at.elapsed() >= TOLD_TRUSTED {
            self.told.remove(login);
        } else if !self.again.contains_key(login) {
            self.read_again(login, STREAM_UP_READ);
        }
    }

    fn left_unread(&mut self, login: &str) {
        self.read_at
            .insert(login.to_owned(), tokio::time::Instant::now());
        self.read_again(login, CHANNELS_INTERVAL);
    }

    fn keep(&mut self, logins: &[String]) {
        self.all_since = None;
        self.read_at.retain(|login, _| logins.contains(login));
        self.again.retain(|login, _| logins.contains(login));
        self.told.retain(|login, _| logins.contains(login));
    }
}

impl<T: TwitchApi> AccountMiner<T> {
    // ! Asks for a pass over the campaigns' channels, the listed ones left as they are.
    pub(super) fn look_up_again(&mut self) {
        self.channels_at = tokio::time::Instant::now().checked_sub(CHANNELS_INTERVAL);
    }

    pub(super) fn drops_channels_due(&self, now: tokio::time::Instant) -> bool {
        self.channels_at
            .is_none_or(|at| now.duration_since(at) >= CHANNELS_INTERVAL)
    }

    fn listed_interval(&self, login: &str) -> Duration {
        let told_of = self
            .streamer_channels
            .get(login)
            .filter(|channel| !channel.live)
            .zip(self.pubsub.as_ref())
            .is_some_and(|(channel, pubsub)| pubsub.hears(&channel.id));

        if told_of {
            OFF_AIR_INTERVAL
        } else {
            CHANNELS_INTERVAL
        }
    }

    pub(super) fn listed_logins(&self) -> Vec<String> {
        self.settings
            .channel_points
            .streamers
            .iter()
            .filter(|s| s.enabled)
            .map(|s| s.login.clone())
            .collect()
    }

    pub(super) fn listed_due(&self, logins: &[String], now: tokio::time::Instant) -> Vec<Ask> {
        logins
            .iter()
            .filter_map(|login| self.listed.ask(login, self.listed_interval(login), now))
            .collect()
    }

    // ! The listed channels due, as Twitch tells them now. One Twitch no longer knows (banned,
    // renamed) is offline. Twitch answers many channels in one request, so the ones read longest
    // ago fill it.
    pub(super) async fn read_listed(&mut self, logins: &[String]) -> Result<Vec<Channel>> {
        let now = tokio::time::Instant::now();
        let asks = self.listed_due(logins, now);

        if asks.is_empty() {
            self.listed.keep(logins);

            return Ok(Vec::new());
        }

        let mut spare: Vec<String> = logins
            .iter()
            .filter(|login| !asks.iter().any(|ask| &ask.login == *login))
            .cloned()
            .collect();

        spare.sort_by_key(|login| self.listed.read_at.get(login).copied());

        let asked: Vec<String> = asks.iter().map(|ask| ask.login.clone()).collect();
        let answers = self
            .context
            .channel_reads
            .read(&self.client, asks, spare)
            .await?;

        for login in &asked {
            if !answers.iter().any(|answer| &answer.login == login) {
                self.listed.left_unread(login);
            }
        }

        let mut read = Vec::new();

        for answer in answers {
            let live = answer.channel.as_ref().is_some_and(|channel| channel.live);

            self.listed.answered(&answer.login, answer.read_at, live);
            read.extend(answer.channel.or_else(|| {
                self.streamer_channels
                    .get(&answer.login)
                    .filter(|channel| channel.live)
                    .map(|channel| Channel {
                        live: false,
                        broadcast_id: None,
                        viewers: None,
                        ..channel.clone()
                    })
            }));
        }

        self.listed.keep(logins);
        self.context.box_arts.fill(&mut read);

        Ok(read)
    }

    // ! Whether a listed channel read anew may change where a Drop is farmed.
    pub(super) fn moves_a_drop(&self, before: Option<&Channel>, now: &Channel) -> bool {
        let same = before.is_some_and(|before| {
            before.live == now.live
                && before.broadcast_id == now.broadcast_id
                && before.category.as_ref().map(|c| &c.id) == now.category.as_ref().map(|c| &c.id)
        });

        !same
            && self.campaigns.values().any(|campaign| {
                [before, Some(now)]
                    .into_iter()
                    .flatten()
                    .any(|channel| channel.live && self.counts(channel, campaign))
            })
    }
}
