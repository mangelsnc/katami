# Mail and SMS providers: what was researched, and what is still unverified

Researched 2026-10-26, in answer to Q-014. This note records the findings and
their sources so a later decision does not start from nothing. **It is not a
decision**: ADR 0023 makes the one decision that follows from it (SMS is sent
from a numeric sender), and the provider choice itself is still the owner's.

Several claims below are marked unverified. They are the ones that decide the
answer, and they are left as gaps rather than filled in.

## The finding that shaped everything: Spain's alias registry

Since **15 September 2026**, Spanish operators must block any SMS whose sender
is alphanumeric unless that name is registered in the CNMC *Registro de Alias*
(Orden TDF/149/2025). Registration needs a tax ID, legal representative and
proof of a legitimate claim to the name — a registered trademark, trade name,
Commercial Registry entry or domain — and takes up to a month. A provider may
not fill in the holder's details for the sender.

**Numeric senders are outside the regulation.** That exemption is why Eternia
can send SMS at all without a month of paperwork, and ADR 0023 §6 records it as
a decision.

* <https://www.instasent.com/blog/sms-sender-registration-spain-2026-cnmc>
* <https://www.labsmobile.com/en/blog/new-mandatory-sms-alias-registration-in-spain-whats-changing-and-how-it-affects-you>
* <https://api.support.vonage.com/hc/en-us/articles/26815427978396-Spain-Sender-ID-Alias-Registration-for-SMS-and-RCS>

The enforcement date moved twice before landing (7 June → 15 September 2026) and
interpretation is still settling. **Re-check before February 2027.**

## US A2P 10DLC, and a claim in circulation that is wrong

An aggregator states that from 2026 a sole proprietor needs an EIN. Twilio's own
documentation (last modified 21 July 2026) says the opposite: Sole Proprietor
registration exists *for* senders without a business tax ID and uses an SSN/SIN;
holding an EIN makes a sender ineligible for that path.

Real cost and friction: ~$4.50 one-time brand fee, $15 campaign vetting, ~$2 a
month per campaign, an OTP that must be answered within 24 hours, one mobile
number backing at most three registrations, and one phone number per campaign.

**This matters far less here than it appears.** 10DLC governs sending *to* US
numbers. A European owner messaging their own European phone never touches it.

* <https://www.twilio.com/docs/messaging/compliance/a2p-10dlc/direct-sole-proprietor-registration-overview>
* <https://help.twilio.com/articles/1260803965530-What-pricing-and-fees-are-associated-with-the-A2P-10DLC-service->

The UK has no general sender-ID registration; it applies only to protected brand
names. AWS documentation claims otherwise while Twilio, Telnyx and Sinch do not,
and that discrepancy was not settled.

## SMS

| Provider | Base | Signup | Monthly floor | Data held |
|---|---|---|---|---|
| seven.io | Germany | name + email, €0.50 test credit | none | Germany only, ISO 27001, Art. 28 DPA |
| GatewayAPI | Denmark | free account | none | "EU Setup": hosting, ownership and routing in the EU |
| 46elks | Sweden | account | none to send | EU (third-party claim, absent from their own pages) |
| Messente | Estonia | unverified | unverified | EU |
| Twilio | US | **government photo ID upload** | $2/mo per US campaign | US-operated, extraterritorial access |

**seven.io is the researched recommendation.** Registration is a name and an
email, and the account arrives with credit, so an owner can prove the alarm
fires before paying — which for this product is worth more than it sounds. The
API is one `POST` with an `X-Api-Key` header and `to`/`from`/`text`: no SDK, no
OAuth, no callback, which matches the rule that a delivery receipt is never an
input, and makes a competitor a config change rather than a rewrite.

What it costs the owner: a small German firm rather than a public company, and
**no independent deliverability or uptime data was found**. For a dead man's
switch a silently failing SMS is the worst failure mode there is, which is the
strongest argument for mail being the primary channel and SMS the redundancy.

A first paid top-up can take up to 24 hours to clear, and the billing step asks
for a company billing address.

**GatewayAPI** has the most explicit sovereignty claim found — hosting,
ownership *and* routing in the EU, offered as a deliberate alternative to their
global setup, and the EU Setup is not the default. Whether a private individual
can register without a company **is unverified**, and it is the one thing that
would decide it against seven.io.

**Twilio is not a bad provider, it is a poorly matched one.** Leaving trial mode
needs a government photo ID uploaded to a US company, which is an awkward thing
to put in the user guide of a privacy entry, and the 10DLC machinery is pure
overhead for a European owner. Its real advantages — reach, carrier depth,
documentation — address problems this product does not have.

## Mail

Resend and generic SMTP are chosen (Q-014). The research found no reason to add
a third, and one real gap.

**Resend's region selection is routing, not residency.** Their own documentation
states that selecting `eu-west-1` dispatches from Ireland while "all account
data, including email metadata, logs, and API records, is stored in the United
States regardless of the sending region". For Eternia the metadata *is* the
sensitive part: who the heirs are, and when the activation mail went out.

* <https://resend.com/docs/dashboard/domains/regions>

**Generic SMTP has the lowest barrier of anything researched** — no new account
at all, just the host, port and credentials of a mail account the owner already
has. That argues for presenting it as the default in the user guide, with Resend
as the upgrade, rather than the other way round.

If a genuinely EU-resident third is ever wanted: **Scaleway TEM** (France), 300
mails a month free and no monthly fee, which is permanently free at this volume.
Its retention periods and whether a new account faces review are **unverified**.
Its DNS burden is heavier than Resend's — SPF, DKIM, MX and DMARC, with
verification up to 48 hours.

**Postmark** is unsuitable for this entry: US-only storage, no EU region, stated
in their own GDPR FAQ. **SendGrid** gates EU residency behind $89.95/month and
is Twilio-owned.

**Brevo is recommended against, on a specific detail.** Its free plan stamps a
"Sent with Brevo" footer that cannot be removed on that tier; removal needs a
paid plan plus a $10/month add-on. The mail telling an heir that someone has
died, carrying a third party's marketing footer, is both undignified and an
unwanted disclosure of which vendor the owner uses. Whether the footer reaches
API/SMTP transactional mail or only campaigns is **unverified** — the help page
returned 403 — so treat it as probable rather than certain. Separately, their EU
storage is real but access is not EU-only: their terms permit group entities in
the US and India to access data stored in France and Belgium under SCCs, so
"no US transfers" as the comparison sites put it is overstated.

## What an owner must do before anything can be sent

The usability cost, which the contest weighs second. Per provider, in plain
steps:

**Generic SMTP** — host, port, username and password from a mail account they
already have, pasted into the config. No new account.

**Resend** — sign up, add a domain, publish SPF and DKIM DNS records, copy the
API key. **The DNS step is what defeats a non-technical owner** and needs the
clearest writing in the install guide. The free tier needs no payment details.

**seven.io** — register with a name and email, send a test with the included
credit, add a billing address and top up (allow up to 24 h for a first top-up),
copy the API key. Leave the sender numeric.

**GatewayAPI** — create an account, select the EU Setup explicitly, top up, copy
the token.

**Twilio** — sign up, upload a government photo ID to upgrade, buy a number,
and for US destinations register a brand, answer an OTP within 24 hours, submit
a campaign and wait for approval. Days rather than minutes.

**Scaleway TEM** — create an account, activate TEM, configure SPF, DKIM, MX and
DMARC, wait up to 48 h for verification, copy the API key.

## Still unverified

Left as gaps on purpose:

* whether GatewayAPI, 46elks or Messente let a private individual register
  without a company or VAT number — the decisive question for the runner-up;
* Scaleway TEM's retention periods and any new-account review;
* whether Brevo's free-plan footer reaches transactional API/SMTP mail;
* 46elks' server location, claimed EU by a third party and absent from their own
  pages;
* Messente's pricing and signup entirely;
* **seven.io's independent deliverability and uptime record** — the main
  residual risk in the recommendation.

## Two consequences for the design

1. **Numeric sender IDs by default** — recorded as ADR 0023 §6, because it looks
   like a cosmetic shortcoming and a later reader will be tempted to improve it
   into a branded sender, silently breaking delivery to Spain.
2. **Mail primary, SMS redundant.** SMS carries more regulatory fragility, one
   per-country registry at a time, and the recommended provider has no
   deliverability evidence. Generic SMTP has the lowest signup cost of anything
   researched and the fewest ways for a regulator to block it.
