//! The check-in pipeline's configuration and its provider interface
//! (ADR 0016).
//!
//! A configuration that parses but cannot mean anything is refused when the
//! instance starts, because the alternative is discovering it years later,
//! on the one day the switch has to work.
//!
//! Nothing here reads a reply. A provider answers whether it *accepted* a
//! message for delivery, and that answer only paces retries; no reply,
//! receipt or callback is an input to activation. Whoever controls a provider
//! can therefore silence the owner's notices but cannot move the switch.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use rand::Rng;
use serde::Deserialize;
use zeroize::Zeroize;

/// ADR 0023: the default delay between the last step and activation.
const DEFAULT_FINAL_GRACE_DAYS: u64 = 7;

/// A number and a unit, as the owner writes it: `30s`, `15m`, `6h`, `30d`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Duration(std::time::Duration);

impl Duration {
    pub fn as_secs(&self) -> u64 {
        self.0.as_secs()
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_zero()
    }

    pub fn parse(text: &str) -> Result<Self, DurationError> {
        let text = text.trim();
        let (digits, unit) = text.split_at(
            text.find(|c: char| !c.is_ascii_digit())
                .ok_or_else(|| DurationError(text.to_string()))?,
        );
        let seconds_per_unit = match unit {
            "s" => 1,
            "m" => 60,
            "h" => 3_600,
            "d" => 86_400,
            _ => return Err(DurationError(text.to_string())),
        };
        let count: u64 = digits
            .parse()
            .map_err(|_| DurationError(text.to_string()))?;
        let seconds = count
            .checked_mul(seconds_per_unit)
            .ok_or_else(|| DurationError(text.to_string()))?;
        Ok(Self(std::time::Duration::from_secs(seconds)))
    }
}

impl std::fmt::Debug for Duration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}s", self.0.as_secs())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct DurationError(pub String);

impl<'de> Deserialize<'de> for Duration {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        Self::parse(&text).map_err(|e| serde::de::Error::custom(format!("{e}")))
    }
}

impl std::fmt::Display for DurationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "the duration {:?} is not a number followed by s, m, h or d",
            self.0
        )
    }
}

impl std::error::Error for DurationError {}

/// The implementation behind a provider id.
///
/// `outbox` delivers nothing: it writes each message to a file. `sevenio`
/// sends a real text message through that vendor's gateway. No mail vendor
/// has been chosen (ADR 0016).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderType {
    Outbox,
    #[serde(rename = "sevenio")]
    SevenIo,
}

/// A provider's own settings, including the owner's credentials with the
/// vendor. They never render through `Debug`, so no `{:?}` of the
/// configuration puts them in a log.
#[derive(Clone, Default, Deserialize)]
#[serde(transparent)]
pub struct ProviderSettings(std::collections::BTreeMap<String, String>);

impl Zeroize for ProviderSettings {
    fn zeroize(&mut self) {
        for value in self.0.values_mut() {
            value.zeroize();
        }
        self.0.clear();
    }
}

impl Drop for ProviderSettings {
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ProviderSettings {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }
}

impl std::fmt::Debug for ProviderSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ProviderSettings(<{} hidden>)", self.0.len())
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProviderConfig {
    pub id: String,
    #[serde(rename = "type")]
    pub provider_type: ProviderType,
    #[serde(default)]
    pub settings: ProviderSettings,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PipelineStep {
    pub order: u32,
    pub provider: String,
    pub frequency: Duration,
    pub grace_period: Duration,
    #[serde(default)]
    pub reminders: Vec<Duration>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PipelineConfig {
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone_number: Option<String>,
    #[serde(default)]
    pub mail_providers: Vec<ProviderConfig>,
    #[serde(default)]
    pub sms_providers: Vec<ProviderConfig>,
    pub notification_pipeline: Vec<PipelineStep>,
    #[serde(default)]
    final_grace_period: Option<Duration>,
}

/// Which list a step's provider was declared in, which is what decides
/// whether the owner needs an email or a phone number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Channel {
    Mail,
    Sms,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PipelineError {
    EmptyPipeline,
    DuplicateOrder(u32),
    UnknownProvider(String),
    DuplicateProviderId(String),
    ZeroFrequency(u32),
    ZeroGracePeriod(u32),
    ReminderOutsideGrace {
        order: u32,
        reminder: u64,
    },
    MissingOwnerEmail(String),
    MissingOwnerPhone(String),
    /// Every step resolves to the same channel, so one lost account silences
    /// all of them at once (ADR 0023). `missing` is the channel to add.
    SingleChannelType {
        missing: Channel,
    },
}

impl std::fmt::Display for PipelineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPipeline => f.write_str("the notification pipeline has no steps"),
            Self::DuplicateOrder(order) => {
                write!(f, "two notification steps share the order {order}")
            }
            Self::UnknownProvider(id) => write!(
                f,
                "the notification step names the provider {id:?}, which is not declared"
            ),
            Self::DuplicateProviderId(id) => {
                write!(f, "two providers share the id {id:?}")
            }
            Self::ZeroFrequency(order) => write!(
                f,
                "the notification step {order} has a frequency of zero, so it would never send"
            ),
            Self::ZeroGracePeriod(order) => write!(
                f,
                "the notification step {order} has a grace period of zero, so it would expire at once"
            ),
            Self::ReminderOutsideGrace { order, reminder } => write!(
                f,
                "the notification step {order} has a reminder at {reminder}s, at or beyond its grace period"
            ),
            Self::MissingOwnerEmail(id) => write!(
                f,
                "the step using the mail provider {id:?} has no owner email to send to"
            ),
            Self::MissingOwnerPhone(id) => write!(
                f,
                "the step using the SMS provider {id:?} has no owner phone number to send to"
            ),
            Self::SingleChannelType { missing } => {
                let (present, absent) = match missing {
                    Channel::Mail => ("SMS", "mail"),
                    Channel::Sms => ("mail", "SMS"),
                };
                write!(
                    f,
                    "every notification step sends {present}, and they all fail together: add a step on {absent}"
                )
            }
        }
    }
}

impl std::error::Error for PipelineError {}

impl PipelineConfig {
    /// Every way the configuration can parse and still mean nothing.
    pub fn validate(&self) -> Result<(), PipelineError> {
        if self.notification_pipeline.is_empty() {
            return Err(PipelineError::EmptyPipeline);
        }

        let mut declared = std::collections::BTreeMap::new();
        for (provider, channel) in self
            .mail_providers
            .iter()
            .map(|p| (p, Channel::Mail))
            .chain(self.sms_providers.iter().map(|p| (p, Channel::Sms)))
        {
            if declared.insert(provider.id.clone(), channel).is_some() {
                return Err(PipelineError::DuplicateProviderId(provider.id.clone()));
            }
        }

        let mut orders = BTreeSet::new();
        let mut channels = BTreeSet::new();
        for step in &self.notification_pipeline {
            if !orders.insert(step.order) {
                return Err(PipelineError::DuplicateOrder(step.order));
            }
            if step.frequency.is_zero() {
                return Err(PipelineError::ZeroFrequency(step.order));
            }
            if step.grace_period.is_zero() {
                return Err(PipelineError::ZeroGracePeriod(step.order));
            }
            for reminder in &step.reminders {
                if reminder >= &step.grace_period {
                    return Err(PipelineError::ReminderOutsideGrace {
                        order: step.order,
                        reminder: reminder.as_secs(),
                    });
                }
            }
            let channel = declared
                .get(&step.provider)
                .ok_or_else(|| PipelineError::UnknownProvider(step.provider.clone()))?;
            match channel {
                Channel::Mail if self.owner_email().is_none() => {
                    return Err(PipelineError::MissingOwnerEmail(step.provider.clone()))
                }
                Channel::Sms if self.owner_phone().is_none() => {
                    return Err(PipelineError::MissingOwnerPhone(step.provider.clone()))
                }
                _ => {}
            }
            channels.insert(*channel);
        }

        if channels.len() < 2 {
            return Err(PipelineError::SingleChannelType {
                missing: if channels.contains(&Channel::Mail) {
                    Channel::Sms
                } else {
                    Channel::Mail
                },
            });
        }
        Ok(())
    }

    /// The delay between the last step running out and activation
    /// (ADR 0023). Absent means seven days; an explicit `0s` is kept.
    pub fn final_grace_period(&self) -> Duration {
        self.final_grace_period
            .unwrap_or(Duration(std::time::Duration::from_secs(
                DEFAULT_FINAL_GRACE_DAYS * 86_400,
            )))
    }

    /// Steps in the order they take over from one another.
    pub fn steps_in_order(&self) -> Vec<&PipelineStep> {
        let mut steps: Vec<&PipelineStep> = self.notification_pipeline.iter().collect();
        steps.sort_by_key(|step| step.order);
        steps
    }

    pub fn provider(&self, id: &str) -> Option<&ProviderConfig> {
        self.mail_providers
            .iter()
            .chain(self.sms_providers.iter())
            .find(|provider| provider.id == id)
    }

    pub fn channel_of(&self, id: &str) -> Option<Channel> {
        if self.mail_providers.iter().any(|p| p.id == id) {
            return Some(Channel::Mail);
        }
        if self.sms_providers.iter().any(|p| p.id == id) {
            return Some(Channel::Sms);
        }
        None
    }

    fn owner_email(&self) -> Option<&str> {
        self.email.as_deref().filter(|value| !value.is_empty())
    }

    fn owner_phone(&self) -> Option<&str> {
        self.phone_number
            .as_deref()
            .filter(|value| !value.is_empty())
    }
}

/// What a provider is given: who to reach and what to say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub recipient: String,
    pub subject: String,
    pub body: String,
}

/// A provider's answer. It paces retries and nothing else: activation is
/// decided by the clock, never by what a provider reports (ADR 0016).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Delivery {
    Accepted,
    Failed(String),
}

pub trait Provider: Send + Sync {
    fn send(&self, message: &Message) -> Delivery;
}

/// Writes each message to its own file under the data directory and answers
/// accepted. It delivers nothing.
///
/// What it writes is what a real provider would be handed anyway — an heir's
/// address and an unlock link, which is a capability URL — so the directory is
/// created readable by its owner alone and lives inside the data directory,
/// under the same protection as the vaults.
pub struct OutboxProvider {
    directory: PathBuf,
}

pub const OUTBOX_DIRECTORY: &str = "outbox";

impl OutboxProvider {
    pub fn new(data_directory: &Path) -> Self {
        Self {
            directory: data_directory.join(OUTBOX_DIRECTORY),
        }
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    fn write(&self, message: &Message) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(&self.directory)?;
        restrict_to_owner(&self.directory)?;

        let mut raw = [0u8; 16];
        rand::rng().fill_bytes(&mut raw);
        let name: String = raw.iter().map(|b| format!("{b:02x}")).collect();
        let path = self.directory.join(format!("{name}.txt"));

        std::fs::write(
            &path,
            format!(
                "To: {}\nSubject: {}\n\n{}\n",
                message.recipient, message.subject, message.body
            ),
        )?;
        restrict_to_owner(&path)?;
        Ok(path)
    }
}

impl Provider for OutboxProvider {
    fn send(&self, message: &Message) -> Delivery {
        match self.write(message) {
            Ok(_) => Delivery::Accepted,
            Err(error) => Delivery::Failed(error.to_string()),
        }
    }
}

#[cfg(unix)]
fn restrict_to_owner(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let mut permissions = std::fs::metadata(path)?.permissions();
    let mode = permissions.mode();
    permissions.set_mode(mode & 0o700);
    std::fs::set_permissions(path, permissions)
}

#[cfg(not(unix))]
fn restrict_to_owner(_path: &Path) -> std::io::Result<()> {
    Ok(())
}

/// Sends the check-in link as a text message through seven.io's gateway.
///
/// The request is the one the vendor's SMS endpoint documents: a form-encoded
/// POST with `to`, `text` and an optional `from`, authenticated by the API key
/// in an `X-Api-Key` header. The gateway answers 200 with a JSON body whose
/// top-level `success` is a return code, so a send is accepted only when that
/// code is `100`; every other code, and every transport failure, is `Failed`.
///
/// Only the body is sent. A `Message`'s subject has no place in a text
/// message, and the vendor has no field for one.
pub struct SevenIoProvider {
    endpoint: String,
    api_key: String,
    sender: Option<String>,
}

/// seven.io's documented SMS endpoint.
pub const SEVEN_IO_ENDPOINT: &str = "https://gateway.seven.io/api/sms";

/// The return code seven.io answers when the gateway has taken the message.
const SEVEN_IO_ACCEPTED: &str = "100";

/// The settings key holding the owner's API key with the vendor.
pub const SEVEN_IO_API_KEY: &str = "apiKey";

/// The settings key holding the sender identity shown on the owner's phone.
pub const SEVEN_IO_FROM: &str = "from";

/// A send never waits longer than this. The pipeline retries every
/// `frequency`, so a gateway that hangs must not hold the switch's tick.
const SEVEN_IO_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

impl SevenIoProvider {
    pub fn new(settings: &ProviderSettings) -> Self {
        Self::at(SEVEN_IO_ENDPOINT, settings)
    }

    /// The same provider against another endpoint, so the client can be
    /// exercised without a request ever leaving the test process.
    pub fn at(endpoint: &str, settings: &ProviderSettings) -> Self {
        Self {
            endpoint: endpoint.to_string(),
            api_key: settings
                .get(SEVEN_IO_API_KEY)
                .unwrap_or_default()
                .to_string(),
            sender: settings
                .get(SEVEN_IO_FROM)
                .filter(|value| !value.is_empty())
                .map(str::to_string),
        }
    }

    fn post(&self, message: &Message) -> Result<(http::StatusCode, String), ureq::Error> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(SEVEN_IO_TIMEOUT))
            .http_status_as_error(false)
            .build()
            .into();

        let mut form = vec![
            ("to", message.recipient.as_str()),
            ("text", message.body.as_str()),
        ];
        if let Some(sender) = &self.sender {
            form.push(("from", sender.as_str()));
        }

        let mut response = agent
            .post(&self.endpoint)
            .header("X-Api-Key", &self.api_key)
            .header("Accept", "application/json")
            .send_form(form)?;
        let status = response.status();
        Ok((status, response.body_mut().read_to_string()?))
    }
}

impl Provider for SevenIoProvider {
    fn send(&self, message: &Message) -> Delivery {
        let (status, body) = match self.post(message) {
            Ok(answer) => answer,
            // `ureq`'s errors carry the endpoint and the transport fault, never
            // a header, so the API key cannot reach this string.
            Err(error) => {
                return Delivery::Failed(format!("the SMS gateway could not be reached: {error}"))
            }
        };
        if !status.is_success() {
            return Delivery::Failed(format!("the SMS gateway answered {}", status.as_u16()));
        }
        match serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|answer| answer.get("success")?.as_str().map(str::to_string))
        {
            Some(code) if code == SEVEN_IO_ACCEPTED => Delivery::Accepted,
            Some(code) => Delivery::Failed(format!("the SMS gateway refused the message: {code}")),
            None => Delivery::Failed("the SMS gateway answered something unreadable".to_string()),
        }
    }
}
