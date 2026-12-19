use std::borrow::Cow;
use std::sync::LazyLock;

use miner_kit::logs::{LogBuffer, LogLayer, Redactor, Rule};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::util::TryInitError;

// ! Twitch's tokens are plain alphanumeric runs: the shared rules cover them.
const RULES: [Rule; 0] = [];

const OWN_TARGETS: [&str; 4] = ["miner_core", "miner_kit", "twitch_miner", "twitchminer"];

static REDACTOR: LazyLock<Redactor> = LazyLock::new(|| Redactor::new(&RULES));

pub fn redactor() -> &'static Redactor {
    &REDACTOR
}

pub fn redact(text: &str) -> Cow<'_, str> {
    REDACTOR.redact(text)
}

pub fn install<F>(buffer: LogBuffer, file: Option<F>) -> Result<(), TryInitError>
where
    F: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    miner_kit::logs::install(&REDACTOR, layer(buffer), file)
}

pub fn layer(buffer: LogBuffer) -> LogLayer {
    LogLayer::new(buffer, &REDACTOR, &OWN_TARGETS)
}
