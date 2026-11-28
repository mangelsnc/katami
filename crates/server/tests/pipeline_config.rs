//! The check-in pipeline's configuration (ADR 0016).
//!
//! A configuration that parses but cannot mean anything is a switch that
//! fails years later, on the one day it has to work. Every test here is a
//! way that happens.

use eternia_server::config::{Config, ConfigError};
use eternia_server::pipeline::{
    Channel, Delivery, Duration, Message, OutboxProvider, PipelineConfig, PipelineError, Provider,
    ProviderType, SevenIoProvider, OUTBOX_DIRECTORY,
};

const MAIL_API_KEY: &str = "sk-live-the-owners-mail-credential";
const SMS_TOKEN: &str = "the-owners-sms-token";

/// The card's shape, with values filled in.
fn card_shaped_config() -> String {
    format!(
        r#"
ownerUsername = "owner"
ownerPassword = "a-password-only-the-owner-knows"
dataDirectory = "/var/lib/eternia"
publicBaseUrl = "https://eternia.example"
language = "en"

[pipeline]
email = "owner@example.org"
phoneNumber = "+34600000000"

[[pipeline.mailProviders]]
id = "primary-mail"
type = "outbox"
settings = {{ apiKey = "{MAIL_API_KEY}" }}

[[pipeline.smsProviders]]
id = "backup-sms"
type = "outbox"
settings = {{ token = "{SMS_TOKEN}" }}

[[pipeline.notificationPipeline]]
order = 1
provider = "primary-mail"
frequency = "7d"
gracePeriod = "30d"
reminders = ["7d", "1d"]

[[pipeline.notificationPipeline]]
order = 2
provider = "backup-sms"
frequency = "2d"
gracePeriod = "10d"
reminders = ["1d"]
"#
    )
}

fn rejection_of(text: &str) -> PipelineError {
    match Config::parse(text).expect_err("the configuration is refused") {
        ConfigError::Pipeline(error) => error,
        other => panic!("the refusal is a pipeline rejection: {other}"),
    }
}

fn pipeline_of(text: &str) -> PipelineConfig {
    Config::parse(text)
        .expect("the configuration is valid")
        .pipeline
        .expect("the configuration declares a pipeline")
}

#[test]
fn card_shaped_config_parses() {
    let pipeline = pipeline_of(&card_shaped_config());

    assert_eq!(pipeline.email.as_deref(), Some("owner@example.org"));
    assert_eq!(pipeline.phone_number.as_deref(), Some("+34600000000"));
    assert_eq!(pipeline.mail_providers.len(), 1);
    assert_eq!(pipeline.mail_providers[0].id, "primary-mail");
    assert_eq!(
        pipeline.mail_providers[0].provider_type,
        ProviderType::Outbox
    );
    assert_eq!(
        pipeline.mail_providers[0].settings.get("apiKey"),
        Some(MAIL_API_KEY)
    );
    assert_eq!(pipeline.sms_providers.len(), 1);
    assert_eq!(pipeline.sms_providers[0].id, "backup-sms");

    let steps = pipeline.steps_in_order();
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[0].order, 1);
    assert_eq!(steps[0].provider, "primary-mail");
    assert_eq!(steps[0].frequency.as_secs(), 7 * 86_400);
    assert_eq!(steps[0].grace_period.as_secs(), 30 * 86_400);
    assert_eq!(
        steps[0]
            .reminders
            .iter()
            .map(Duration::as_secs)
            .collect::<Vec<_>>(),
        vec![7 * 86_400, 86_400]
    );
    assert_eq!(steps[1].order, 2);
    assert_eq!(steps[1].provider, "backup-sms");
}

#[test]
fn unknown_provider_is_rejected() {
    let text = card_shaped_config().replace(r#"provider = "backup-sms""#, r#"provider = "typo""#);
    assert!(text.contains(r#"provider = "typo""#));

    let error = Config::parse(&text).expect_err("a step naming no declared provider is refused");

    assert!(
        format!("{error}").contains("typo"),
        "the owner is told which provider is undeclared: {error}"
    );
}

#[test]
fn duplicate_order_is_rejected() {
    let text = card_shaped_config().replacen("order = 2", "order = 1", 1);
    assert_eq!(text.matches("order = 1").count(), 2);

    let error = Config::parse(&text).expect_err("two steps with one order are refused");

    assert!(
        format!("{error}").contains("order 1"),
        "the owner is told which order collides: {error}"
    );
}

#[test]
fn reminder_outside_grace_is_rejected() {
    let at_grace =
        card_shaped_config().replace(r#"reminders = ["7d", "1d"]"#, r#"reminders = ["30d"]"#);
    assert!(at_grace.contains(r#"reminders = ["30d"]"#));
    assert!(
        Config::parse(&at_grace).is_err(),
        "a reminder exactly at the grace period is refused"
    );

    let beyond =
        card_shaped_config().replace(r#"reminders = ["7d", "1d"]"#, r#"reminders = ["31d"]"#);
    assert!(
        Config::parse(&beyond).is_err(),
        "a reminder beyond the grace period is refused"
    );

    let inside =
        card_shaped_config().replace(r#"reminders = ["7d", "1d"]"#, r#"reminders = ["29d"]"#);
    assert!(
        Config::parse(&inside).is_ok(),
        "a reminder inside the grace period is accepted"
    );
}

#[test]
fn durations_parse_with_units() {
    for (text, seconds) in [
        ("1s", 1),
        ("90s", 90),
        ("1m", 60),
        ("15m", 900),
        ("1h", 3_600),
        ("6h", 21_600),
        ("1d", 86_400),
        ("30d", 2_592_000),
    ] {
        assert_eq!(
            Duration::parse(text).expect("the unit is known").as_secs(),
            seconds,
            "{text}"
        );
    }

    for rejected in ["1w", "7", "d", "", "1 d", "-1s", "1dd", "ten d"] {
        assert!(
            Duration::parse(rejected).is_err(),
            "{rejected:?} is not a duration"
        );
    }
}

#[test]
fn empty_pipeline_and_zero_durations_are_rejected() {
    let no_steps = card_shaped_config()
        .split("[[pipeline.notificationPipeline]]")
        .next()
        .expect("the fixture has steps")
        .to_string()
        + "notificationPipeline = []\n";
    assert!(
        Config::parse(&no_steps).is_err(),
        "a pipeline with no steps is refused"
    );

    for zero in [
        (r#"frequency = "7d""#, r#"frequency = "0d""#),
        (r#"gracePeriod = "30d""#, r#"gracePeriod = "0s""#),
    ] {
        let text = card_shaped_config().replace(zero.0, zero.1);
        assert!(text.contains(zero.1));
        assert!(Config::parse(&text).is_err(), "{} is refused", zero.1);
    }
}

#[test]
fn a_step_needs_the_address_its_channel_sends_to() {
    let no_email = card_shaped_config().replace(r#"email = "owner@example.org""#, r#"email = """#);
    assert!(no_email.contains(r#"email = """#));
    assert_eq!(
        rejection_of(&no_email),
        PipelineError::MissingOwnerEmail("primary-mail".to_string()),
        "the mail step names its own mail provider"
    );

    let no_phone =
        card_shaped_config().replace(r#"phoneNumber = "+34600000000""#, r#"phoneNumber = """#);
    assert!(no_phone.contains(r#"phoneNumber = """#));
    assert_eq!(
        rejection_of(&no_phone),
        PipelineError::MissingOwnerPhone("backup-sms".to_string()),
        "the SMS step names its own SMS provider"
    );
}

#[test]
fn credentials_are_redacted_in_debug() {
    let config = Config::parse(&card_shaped_config()).expect("the configuration is valid");

    let rendered = format!("{config:?}");

    for secret in [MAIL_API_KEY, SMS_TOKEN, "apiKey", "token"] {
        assert!(
            !rendered.contains(secret),
            "the debug output carries {secret}:\n{rendered}"
        );
    }
    assert!(
        rendered.contains("primary-mail"),
        "the rest of the configuration stays legible:\n{rendered}"
    );
}

#[test]
fn outbox_provider_writes_one_file_per_message() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let outbox = OutboxProvider::new(directory.path());

    let messages = [
        Message {
            recipient: "owner@example.org".to_string(),
            subject: "Eternia check-in".to_string(),
            body: "https://eternia.example/check-in/0123456789abcdef".to_string(),
        },
        Message {
            recipient: "heir@example.org".to_string(),
            subject: "Eternia: a vault is ready for you to open".to_string(),
            body: "https://eternia.example/unlock/fedcba9876543210".to_string(),
        },
    ];

    for message in &messages {
        assert_eq!(outbox.send(message), Delivery::Accepted);
    }

    let written: Vec<_> = std::fs::read_dir(directory.path().join(OUTBOX_DIRECTORY))
        .expect("the outbox directory exists")
        .map(|entry| entry.expect("the entry is readable").path())
        .collect();
    assert_eq!(written.len(), messages.len(), "one file per message");

    let contents: Vec<String> = written
        .iter()
        .map(|path| std::fs::read_to_string(path).expect("the message is readable"))
        .collect();
    for message in &messages {
        assert!(
            contents
                .iter()
                .any(|text| text.contains(&message.recipient) && text.contains(&message.body)),
            "no file carries {} and its body",
            message.recipient
        );
    }
}

/// The outbox holds heir addresses and unlock links, which are capability
/// URLs: it is no more readable than the vaults beside it.
#[cfg(unix)]
#[test]
fn the_outbox_is_readable_by_its_owner_alone() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().expect("a temporary data directory");
    let outbox = OutboxProvider::new(directory.path());

    outbox.send(&Message {
        recipient: "heir@example.org".to_string(),
        subject: "Eternia: a vault is ready for you to open".to_string(),
        body: "https://eternia.example/unlock/fedcba9876543210".to_string(),
    });

    let mode = |path: &std::path::Path| {
        std::fs::metadata(path)
            .expect("the path exists")
            .permissions()
            .mode()
            & 0o077
    };
    assert_eq!(
        mode(outbox.directory()),
        0,
        "the outbox directory is private"
    );
    for entry in std::fs::read_dir(outbox.directory()).expect("the outbox exists") {
        let path = entry.expect("the entry is readable").path();
        assert_eq!(mode(&path), 0, "{} is private", path.display());
    }
}

/// The shipped example must work when the owner uncomments it: a documented
/// configuration that does not parse teaches the owner to distrust the file.
#[test]
fn the_shipped_examples_pipeline_parses_when_uncommented() {
    let shipped = include_str!("../../../deploy/eternia.toml");

    let block: String = shipped
        .lines()
        .skip_while(|line| !line.starts_with("# [pipeline]"))
        .map(|line| {
            line.strip_prefix("# ")
                .expect("every line of the block is commented configuration")
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        block.contains("[[pipeline.notificationPipeline]]"),
        "the shipped file documents the pipeline:\n{block}"
    );

    let uncommented = format!(
        "{}\n{block}",
        shipped
            .lines()
            .take_while(|line| !line.starts_with("# The dead man's switch"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    Config::parse(&uncommented).expect("the shipped example is a working configuration");
}

/// Two different channel types, because the mail account the owner loses
/// takes every mail step behind it (ADR 0023).
#[test]
fn mail_only_pipeline_is_rejected() {
    let text = card_shaped_config()
        .replace(r#"id = "backup-sms""#, r#"id = "backup-mail""#)
        .replace("[[pipeline.smsProviders]]", "[[pipeline.mailProviders]]")
        .replace(r#"provider = "backup-sms""#, r#"provider = "backup-mail""#);
    assert!(!text.contains("smsProviders"), "the fixture is mail only");

    let error = rejection_of(&text);

    assert_eq!(
        error,
        PipelineError::SingleChannelType {
            missing: Channel::Sms
        }
    );
    assert_eq!(
        format!("{error}"),
        "every notification step sends mail, and they all fail together: add a step on SMS"
    );
}

#[test]
fn sms_only_pipeline_is_rejected() {
    let text = card_shaped_config()
        .replace(r#"id = "primary-mail""#, r#"id = "primary-sms""#)
        .replace("[[pipeline.mailProviders]]", "[[pipeline.smsProviders]]")
        .replace(
            r#"provider = "primary-mail""#,
            r#"provider = "primary-sms""#,
        );
    assert!(!text.contains("mailProviders"), "the fixture is SMS only");

    let error = rejection_of(&text);

    assert_eq!(
        error,
        PipelineError::SingleChannelType {
            missing: Channel::Mail
        }
    );
    assert_eq!(
        format!("{error}"),
        "every notification step sends SMS, and they all fail together: add a step on mail"
    );
}

/// The minimum counts channel types, not steps: two addresses behind two mail
/// providers still fail together.
#[test]
fn two_steps_of_one_type_do_not_satisfy_the_minimum() {
    assert!(
        Config::parse(&card_shaped_config()).is_ok(),
        "one mail step and one SMS step is a valid pipeline"
    );

    let two_mail = card_shaped_config()
        .replace(r#"id = "backup-sms""#, r#"id = "backup-mail""#)
        .replace("[[pipeline.smsProviders]]", "[[pipeline.mailProviders]]")
        .replace(r#"provider = "backup-sms""#, r#"provider = "backup-mail""#);
    assert_eq!(
        two_mail
            .matches("[[pipeline.notificationPipeline]]")
            .count(),
        2,
        "the second fixture still has two steps"
    );
    assert!(
        Config::parse(&two_mail).is_err(),
        "two mail steps to two providers are still one channel type"
    );
}

#[test]
fn absent_final_grace_defaults_to_seven_days() {
    let text = card_shaped_config();
    assert!(
        !text.contains("finalGracePeriod"),
        "the fixture leaves the field out"
    );

    let pipeline = pipeline_of(&text);

    assert_eq!(pipeline.final_grace_period().as_secs(), 7 * 86_400);
}

/// `0s` is ADR 0016's timing exactly: the switch fires as the last step ends.
#[test]
fn explicit_zero_final_grace_is_kept() {
    let text = card_shaped_config().replace(
        r#"phoneNumber = "+34600000000""#,
        "phoneNumber = \"+34600000000\"\nfinalGracePeriod = \"0s\"",
    );
    assert!(text.contains(r#"finalGracePeriod = "0s""#));

    let pipeline = pipeline_of(&text);

    assert_eq!(pipeline.final_grace_period().as_secs(), 0);
    assert!(pipeline.final_grace_period().is_zero());
}

/// The channel minimum is checked last, so a configuration that is broken in
/// a worse way is still told about that first.
#[test]
fn a_worse_problem_is_reported_before_the_channel_minimum() {
    let text = card_shaped_config()
        .replace(r#"id = "backup-sms""#, r#"id = "backup-mail""#)
        .replace("[[pipeline.smsProviders]]", "[[pipeline.mailProviders]]")
        .replace(r#"provider = "backup-sms""#, r#"provider = "backup-mail""#)
        .replacen("order = 2", "order = 1", 1);
    assert!(!text.contains("smsProviders"), "the fixture is mail only");
    assert_eq!(text.matches("order = 1").count(), 2);

    let error = Config::parse(&text).expect_err("the duplicate order is refused");

    let rendered = format!("{error}");
    assert!(
        rendered.contains("order 1"),
        "the duplicate order is what the owner is told about: {rendered}"
    );
    assert!(
        !rendered.contains("SMS"),
        "the channel minimum did not pre-empt the duplicate order: {rendered}"
    );
}

/// ADR 0023 section 1 gives `validate()` one rejection for the channel
/// minimum, carrying the channel the pipeline is missing. One discriminant
/// for both cases, and the two errors still differ.
#[test]
fn one_rejection_carries_the_missing_channel() {
    let mail_only = card_shaped_config()
        .replace(r#"id = "backup-sms""#, r#"id = "backup-mail""#)
        .replace("[[pipeline.smsProviders]]", "[[pipeline.mailProviders]]")
        .replace(r#"provider = "backup-sms""#, r#"provider = "backup-mail""#);
    let sms_only = card_shaped_config()
        .replace(r#"id = "primary-mail""#, r#"id = "primary-sms""#)
        .replace("[[pipeline.mailProviders]]", "[[pipeline.smsProviders]]")
        .replace(
            r#"provider = "primary-mail""#,
            r#"provider = "primary-sms""#,
        );

    let missing_sms = match Config::parse(&mail_only).expect_err("a pipeline on mail alone") {
        ConfigError::Pipeline(error) => error,
        other => panic!("the channel minimum is a pipeline rejection: {other}"),
    };
    let missing_mail = match Config::parse(&sms_only).expect_err("a pipeline on SMS alone") {
        ConfigError::Pipeline(error) => error,
        other => panic!("the channel minimum is a pipeline rejection: {other}"),
    };

    assert_eq!(
        std::mem::discriminant(&missing_sms),
        std::mem::discriminant(&missing_mail),
        "both cases are the same rejection: {missing_sms} / {missing_mail}"
    );
    assert_ne!(
        missing_sms, missing_mail,
        "the rejection carries which channel is missing"
    );

    let sms_text = format!("{missing_sms}");
    assert!(
        sms_text.contains("add a step on SMS") && !sms_text.contains("add a step on mail"),
        "the mail-only pipeline is told to add SMS: {sms_text}"
    );
    let mail_text = format!("{missing_mail}");
    assert!(
        mail_text.contains("add a step on mail") && !mail_text.contains("add a step on SMS"),
        "the SMS-only pipeline is told to add mail: {mail_text}"
    );
}

// ── The SMS provider against a stubbed gateway ──────────────────────────────
//
// Nothing here reaches seven.io. The stub listens on loopback, which is why
// the whole file passes with outbound network disabled.

const SEVEN_IO_KEY: &str = "sevenio-live-the-owners-api-key";
const SEVEN_IO_SENDER: &str = "Eternia";

/// What one request to the stub carried.
struct StubRequest {
    headers: Vec<(String, String)>,
    body: String,
}

impl StubRequest {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

/// A loopback server that answers one request with a canned response and
/// hands the request it received back to the test.
struct Stub {
    address: std::net::SocketAddr,
    received: std::sync::mpsc::Receiver<StubRequest>,
}

impl Stub {
    fn answering(status_line: &'static str, body: &'static str) -> Self {
        let listener =
            std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port is available");
        let address = listener.local_addr().expect("the socket has an address");
        let (sender, received) = std::sync::mpsc::channel();

        std::thread::spawn(move || {
            use std::io::{BufRead, BufReader, Read, Write};

            let (mut stream, _) = listener.accept().expect("the provider connects");
            let mut reader = BufReader::new(stream.try_clone().expect("the stream clones"));

            let mut request_line = String::new();
            reader.read_line(&mut request_line).expect("a request line");

            let mut headers = Vec::new();
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).expect("a header line");
                let line = line.trim_end();
                if line.is_empty() {
                    break;
                }
                let (name, value) = line.split_once(':').expect("a header is name: value");
                headers.push((name.trim().to_string(), value.trim().to_string()));
            }

            let length: usize = headers
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                .map(|(_, value)| value.parse().expect("a numeric content length"))
                .unwrap_or(0);
            let mut raw = vec![0u8; length];
            reader.read_exact(&mut raw).expect("the whole body arrives");

            let _ = sender.send(StubRequest {
                headers,
                body: String::from_utf8(raw).expect("the body is text"),
            });
            let _ = write!(
                stream,
                "{status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.flush();
        });

        Self { address, received }
    }

    fn endpoint(&self) -> String {
        format!("http://{}/api/sms", self.address)
    }

    fn request(&self) -> StubRequest {
        self.received
            .recv_timeout(std::time::Duration::from_secs(10))
            .expect("the provider sent a request to the stub")
    }
}

fn sms_settings() -> eternia_server::pipeline::ProviderSettings {
    toml::from_str(&format!(
        r#"apiKey = "{SEVEN_IO_KEY}"
from = "{SEVEN_IO_SENDER}""#
    ))
    .expect("the settings parse")
}

const ACCEPTED_BODY: &str = r#"{"success":"100","messages":[{"id":"1","success":true}]}"#;

#[test]
fn the_sms_provider_reports_an_accepted_send() {
    let stub = Stub::answering("HTTP/1.1 200 OK", ACCEPTED_BODY);
    let provider = SevenIoProvider::at(&stub.endpoint(), &sms_settings());

    let delivery = provider.send(&Message {
        recipient: "+34600000000".to_string(),
        subject: "Eternia check-in".to_string(),
        body: "https://eternia.example/check-in/0123456789abcdef".to_string(),
    });

    assert_eq!(delivery, Delivery::Accepted);

    let request = stub.request();
    assert_eq!(
        request.header("X-Api-Key"),
        Some(SEVEN_IO_KEY),
        "the API key goes in the header seven.io documents"
    );
    assert_eq!(
        request.body,
        format!(
            "to=%2B34600000000&text=https%3A%2F%2Feternia.example%2Fcheck-in%2F0123456789abcdef&from={SEVEN_IO_SENDER}"
        ),
        "the request carries the recipient and the body it was given"
    );
}

#[test]
fn an_sms_failure_carries_no_credential() {
    for (status_line, body) in [
        ("HTTP/1.1 200 OK", r#"{"success":"900"}"#),
        ("HTTP/1.1 401 Unauthorized", "unauthorized"),
        ("HTTP/1.1 500 Internal Server Error", "boom"),
    ] {
        let stub = Stub::answering(status_line, body);
        let provider = SevenIoProvider::at(&stub.endpoint(), &sms_settings());

        let delivery = provider.send(&Message {
            recipient: "+34600000000".to_string(),
            subject: "Eternia check-in".to_string(),
            body: "https://eternia.example/check-in/0123456789abcdef".to_string(),
        });

        let reason = match delivery {
            Delivery::Failed(reason) => reason,
            Delivery::Accepted => panic!("{status_line} with {body} is not an accepted send"),
        };
        assert!(
            !reason.contains(SEVEN_IO_KEY),
            "the failure carries the API key: {reason}"
        );
    }

    // A gateway that is not there at all: the one failure whose string the
    // provider does not write itself.
    let unreachable = {
        let listener =
            std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port is available");
        listener.local_addr().expect("the socket has an address")
    };
    let provider = SevenIoProvider::at(&format!("http://{unreachable}/api/sms"), &sms_settings());

    let delivery = provider.send(&Message {
        recipient: "+34600000000".to_string(),
        subject: "Eternia check-in".to_string(),
        body: "https://eternia.example/check-in/0123456789abcdef".to_string(),
    });

    let reason = match delivery {
        Delivery::Failed(reason) => reason,
        Delivery::Accepted => panic!("a closed port is not an accepted send"),
    };
    assert!(
        !reason.contains(SEVEN_IO_KEY),
        "the transport failure carries the API key: {reason}"
    );
}

fn sevenio_config() -> String {
    card_shaped_config().replace(
        &format!(
            r#"id = "backup-sms"
type = "outbox"
settings = {{ token = "{SMS_TOKEN}" }}"#
        ),
        &format!(
            r#"id = "backup-sms"
type = "sevenio"
settings = {{ apiKey = "{SEVEN_IO_KEY}", from = "{SEVEN_IO_SENDER}" }}"#
        ),
    )
}

#[test]
fn sms_credentials_are_redacted_in_debug() {
    let text = sevenio_config();
    assert!(
        text.contains(r#"type = "sevenio""#),
        "the fixture declares the SMS provider"
    );
    let config = Config::parse(&text).expect("the configuration is valid");

    let rendered = format!("{config:?}");

    for value in [SEVEN_IO_KEY, SEVEN_IO_SENDER, "apiKey", "from"] {
        assert!(
            !rendered.contains(value),
            "the debug output carries the setting {value}:\n{rendered}"
        );
    }
    assert!(
        rendered.contains("backup-sms") && rendered.contains("SevenIo"),
        "the rest of the configuration stays legible:\n{rendered}"
    );
}

/// The provider is declared under `smsProviders`, so a pipeline that names it
/// beside a mail step is two channel types and passes ADR 0023's minimum.
#[test]
fn the_sms_provider_satisfies_the_channel_minimum() {
    let pipeline = pipeline_of(&sevenio_config());

    assert_eq!(pipeline.sms_providers.len(), 1);
    assert_eq!(
        pipeline.sms_providers[0].provider_type,
        ProviderType::SevenIo
    );
    assert_eq!(pipeline.channel_of("backup-sms"), Some(Channel::Sms));
    assert_eq!(pipeline.channel_of("primary-mail"), Some(Channel::Mail));
    pipeline
        .validate()
        .expect("one mail step and one seven.io step are two channel types");

    // Without the mail step the same provider is one channel type, so what
    // passed above is the provider's own channel and not a weakened rule.
    let sms_only = sevenio_config()
        .replace(r#"id = "primary-mail""#, r#"id = "primary-sms""#)
        .replace("[[pipeline.mailProviders]]", "[[pipeline.smsProviders]]")
        .replace(
            r#"provider = "primary-mail""#,
            r#"provider = "primary-sms""#,
        );
    assert!(
        !sms_only.contains("mailProviders"),
        "the second fixture is SMS only"
    );
    assert_eq!(
        rejection_of(&sms_only),
        PipelineError::SingleChannelType {
            missing: Channel::Mail
        }
    );
}
