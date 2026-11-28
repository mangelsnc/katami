//! What happens the moment the dead man's switch fires (ADR 0016's
//! *Activation*, ADR 0015's *Unlock*).
//!
//! Two effects, and nothing else: every heir of every vault is told once, and
//! every vault's unlock address starts answering. Both are driven by
//! [`crate::schedule::Event::Activate`], which the clock produces and no
//! provider can.
//!
//! A notice is an output. [`notify_heirs`] is handed providers it can only
//! `send` to, and it returns nothing that re-enters the schedule: whether a
//! provider accepted decides only which provider is tried next, within this
//! one call. That is the property `docs/notes/salvaged-from-the-companion-
//! design.md` §1 asks for, and [`crate::pipeline::Delivery`] holds the other
//! half by not deriving `Deserialize`.
//!
//! What a notice may contain is fixed by construction: [`compose`] takes an
//! heir's name, a vault name and a vault id, and the vault id is a public
//! address. No vault password, destruction key, data key or share is a
//! parameter of it, so there is nothing for a template to interpolate.
//! `heir_notice_contains_no_secret` in `tests/activation.rs` holds that
//! against the real values a creation returns.

use eternia_store::{RecordedHeir, Store, VaultRecord};

use crate::check_in::ProviderSet;
use crate::config::Language;
use crate::pipeline::{Delivery, Message, PipelineConfig};

/// The notice catalogues. Spanish here is message content for an heir, which
/// ADR 0017 scopes as an exception to ADR 0010; the code around it is
/// English.
const EN: &str = include_str!("../notices/en.json");
const ES: &str = include_str!("../notices/es.json");

/// What an heir's notice says, before an heir, a vault and a link are put in.
struct Catalogue {
    subject: String,
    greeting: String,
    body: String,
    closing: String,
}

impl Catalogue {
    fn of(language: Language) -> Self {
        let raw = match language {
            Language::En => EN,
            Language::Es => ES,
        };
        let parsed: serde_json::Value =
            serde_json::from_str(raw).expect("the notice catalogues are valid JSON");
        let field = |key: &str| {
            parsed[key]
                .as_str()
                .unwrap_or_else(|| panic!("the notice catalogue has no {key}"))
                .to_string()
        };
        Self {
            subject: field("subject"),
            greeting: field("greeting"),
            body: field("body"),
            closing: field("closing"),
        }
    }
}

/// The address an heir is sent to. The vault id is 128 random bits
/// (`crates/store/src/vault.rs`), and the link alone opens nothing: unlock
/// still needs k shares (ADR 0015).
pub fn unlock_link(base_url: &str, vault_id: &str) -> String {
    format!("{}/unlock/{}", base_url.trim_end_matches('/'), vault_id)
}

/// One heir's notice.
///
/// Every parameter is either the heir's own name, the vault's name, or an
/// address derived from the vault id. There is no parameter a secret could
/// arrive through.
pub fn compose(
    language: Language,
    recipient: &str,
    heir_name: &str,
    vault_name: &str,
    link: &str,
) -> Message {
    let catalogue = Catalogue::of(language);
    let greeting = catalogue.greeting.replace("{heir}", heir_name);
    let body = catalogue
        .body
        .replace("{vault}", vault_name)
        .replace("{link}", link);
    Message {
        recipient: recipient.to_string(),
        subject: catalogue.subject,
        body: format!("{greeting}\n\n{body}\n\n{}", catalogue.closing),
    }
}

/// What one heir's notice did. It is a report, not an input: its only reader
/// is the log line [`crate::runner`] writes, and nothing feeds it back into
/// the schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notified {
    pub vault_id: String,
    pub heir_id: String,
    pub outcome: Outcome,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    AcceptedBy(String),
    RefusedByEveryProvider,
    /// No provider was called: the heir has no email to send to.
    NoAddress,
}

/// The line the runner logs for one heir. It names the vault and the heir by
/// id, never by address: a log line is the one place a notice could leak who
/// the heirs are.
pub fn log_line(notified: &Notified) -> String {
    let (vault, heir) = (&notified.vault_id, &notified.heir_id);
    match &notified.outcome {
        Outcome::AcceptedBy(provider) => {
            format!("activation: vault {vault} heir {heir} accepted by {provider}")
        }
        Outcome::RefusedByEveryProvider => {
            format!("activation: vault {vault} heir {heir} reached no provider")
        }
        Outcome::NoAddress => format!(
            "activation: vault {vault} heir {heir} has no email address and was not notified"
        ),
    }
}

/// Tells every heir of every vault, once each.
///
/// The mail providers are tried in their configured order and the first to
/// accept ends that heir's notice; an heir no provider accepted is reported
/// and the next heir is still attempted, because one broken address must not
/// silence the rest. An heir with no email is reported without any provider
/// being called, so no notice is ever handed over with an empty recipient.
///
/// SMS providers are not used: ADR 0016's activation is mail only.
pub fn notify_heirs(
    store: &Store,
    pipeline: &PipelineConfig,
    providers: &dyn ProviderSet,
    base_url: &str,
    language: Language,
) -> eternia_store::Result<Vec<Notified>> {
    let mut report = Vec::new();
    for record in store.records()? {
        for heir in &record.heirs {
            report.push(notify_one(
                pipeline, providers, base_url, language, &record, heir,
            ));
        }
    }
    Ok(report)
}

fn notify_one(
    pipeline: &PipelineConfig,
    providers: &dyn ProviderSet,
    base_url: &str,
    language: Language,
    record: &VaultRecord,
    heir: &RecordedHeir,
) -> Notified {
    let report = |outcome| Notified {
        vault_id: record.id.clone(),
        heir_id: heir.id.clone(),
        outcome,
    };
    if heir.email.trim().is_empty() {
        return report(Outcome::NoAddress);
    }
    let message = compose(
        language,
        &heir.email,
        &heir.name,
        &record.name,
        &unlock_link(base_url, &record.id),
    );
    let accepted_by = pipeline
        .mail_providers
        .iter()
        .find(|provider| providers.send(&provider.id, &message) == Delivery::Accepted);
    report(match accepted_by {
        Some(provider) => Outcome::AcceptedBy(provider.id.clone()),
        None => Outcome::RefusedByEveryProvider,
    })
}
