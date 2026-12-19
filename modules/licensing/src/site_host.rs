//! The identity of a licensed site and its kind, ported from the old License Manager's `SiteHost`.
//! A site is its bare host (`example.com`), and its kind decides whether it takes one of the
//! license's sites: a local install is free, staging copies are free up to a pool, live sites count.

mod public_suffix;

pub use public_suffix::registrable_domain;

use std::net::Ipv4Addr;

use idna::AsciiDenyList;
use idna::uts46::{DnsLength, Hyphens, Uts46};

/// The longest host stored as a site.
pub const MAX_LENGTH: usize = 191;

/// Free staging sites for each site the license pays for.
pub const STAGING_SITES_PER_SLOT: i64 = 3;

/// Top-level names a public site can never sit on, including the translations of ".test".
const RESERVED_SUFFIXES: &[&str] = &[
    "corp",
    "home",
    "internal",
    "intranet",
    "invalid",
    "lan",
    "local",
    "localdomain",
    "localhost",
    "test",
    "www",
    "xn--0zwm56d",
    "xn--11b5bs3a9aj6g",
    "xn--80akhbyknj4f",
    "xn--9t4b11yi5a",
    "xn--deba0ad",
    "xn--g6w251d",
    "xn--hgbk6aj7f53bba",
    "xn--hlcj6aya9esc7a",
    "xn--jxalpdlp",
    "xn--kgbechtv",
    "xn--zckzah",
];

/// Hosting providers' staging and temporary domains.
pub const STAGING_SUFFIXES: &[&str] = &[
    "cloudwaysapps.com",
    "dreamhosters.com",
    "flywheelsites.com",
    "flywheelstaging.com",
    "hostingersite.com",
    "instawp.dev",
    "instawp.site",
    "kinsta.cloud",
    "kinsta.com",
    "mybluehost.com",
    "myftpupload.com",
    "pantheonlocal.com",
    "pantheonsite.io",
    "updraftclone.com",
    "wpengine.com",
    "wpenginepowered.com",
    "wpstagecoach.com",
];

pub const STAGING_FIRST_LABELS: &[&str] = &["dev", "devsite", "local", "localhost", "sandbox", "staging"];

pub const STAGING_ANY_LABELS: &[&str] = &["staging", "temp", "test"];

pub const STAGING_LAST_LABELS: &[&str] = &["sandbox", "stage", "staging"];

pub const STAGING_SUBDOMAIN_PREFIXES: &[&str] = &["dev", "preview", "sandbox", "stag", "stg", "test"];

pub const STAGING_SUBDOMAIN_WORDS: &[&str] = &[
    "clone", "copy", "dev", "preview", "qa", "sandbox", "stage", "staging", "stg", "temp", "test", "testing", "tmp",
    "uat",
];

/// Platforms whose subdomain is the site's own production name.
pub const SUBDOMAIN_RULE_EXEMPT_SUFFIXES: &[&str] = &["wpcomstaging.com"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteKind {
    /// Somebody's own machine: free, unlimited and never stored.
    Local,
    /// Free up to the staging allowance; never counts against the license's sites.
    Staging,
    /// Counts against the license's sites.
    Live,
}

/// Reduces a site URL or host to a bare, lowercase, ASCII host without scheme, port, path or
/// leading "www.". None for anything that can't identify a site.
pub fn normalize(raw: &str) -> Option<String> {
    let value = clean(raw)?;
    let authority = authority(&value)?;
    let mut host = ascii_host(authority)?.to_ascii_lowercase();

    if host.ends_with('.') {
        host.pop();
    }

    // Every "www." is decoration, so they come off together and the result stays idempotent...
    let mut offset = 0;
    while host[offset..].starts_with("www.") && host[offset + 4..].contains('.') {
        offset += 4;
    }
    let host = &host[offset..];

    if host.is_empty() || host.len() > MAX_LENGTH {
        return None;
    }

    // "www." plus a single label is a bare TLD or an invented internal name, never a site...
    if host.starts_with("www.") || host.ends_with('.') {
        return None;
    }

    if is_ipv4(host) {
        return Some(host.to_owned());
    }

    (is_hostname(host) && is_registrable_name(host)).then(|| host.to_owned())
}

/// Local, staging or live, from the host alone.
pub fn classify(raw: &str) -> SiteKind {
    let host = normalize(raw);
    let kind = classify_by_labels(host.as_deref());

    if kind == SiteKind::Live && is_staging_by_subdomain_label(host.as_deref()) {
        return SiteKind::Staging;
    }

    kind
}

/// The kind of a stored site: support's override ("live" or "staging") wins, but a local host
/// stays local.
pub fn kind_for(raw: &str, kind_override: Option<&str>) -> SiteKind {
    let kind = classify(raw);

    match (kind, kind_override) {
        (SiteKind::Local, _) => SiteKind::Local,
        (_, Some("staging")) => SiteKind::Staging,
        (_, Some("live")) => SiteKind::Live,
        _ => kind,
    }
}

pub fn staging_allowance(site_limit: i64) -> i64 {
    STAGING_SITES_PER_SLOT * site_limit.max(0)
}

fn classify_by_labels(host: Option<&str>) -> SiteKind {
    let Some(host) = host else {
        return SiteKind::Local;
    };

    if let Ok(ip) = host.parse::<Ipv4Addr>() {
        return if is_private(ip) {
            SiteKind::Local
        } else {
            SiteKind::Live
        };
    }

    // Lando's default domain resolves to 127.0.0.1 for every project...
    if host.ends_with(".lndo.site") {
        return SiteKind::Local;
    }

    if STAGING_SUFFIXES.iter().any(|suffix| ends_with_label(host, suffix)) {
        return SiteKind::Staging;
    }

    let labels: Vec<&str> = host.split('.').collect();

    if STAGING_LAST_LABELS.contains(labels.last().expect("a host has labels")) {
        return SiteKind::Staging;
    }

    let checked = &labels[..labels.len().saturating_sub(2)];

    let Some(first) = checked.first() else {
        return SiteKind::Live;
    };

    if STAGING_FIRST_LABELS.contains(first) || is_word_then_digits(first, "staging") || first.starts_with("staging-") {
        return SiteKind::Staging;
    }

    if checked
        .iter()
        .any(|label| STAGING_ANY_LABELS.contains(label) || label.ends_with("-staging"))
    {
        return SiteKind::Staging;
    }

    SiteKind::Live
}

/// The broader rule: a first label above the registrable domain that names a copy
/// ("dev2.shop.com", "shop-dev.example.com"). It can only turn a live host into a staging one.
fn is_staging_by_subdomain_label(host: Option<&str>) -> bool {
    let Some(host) = host else {
        return false;
    };

    if host.parse::<Ipv4Addr>().is_ok()
        || SUBDOMAIN_RULE_EXEMPT_SUFFIXES
            .iter()
            .any(|suffix| ends_with_label(host, suffix))
    {
        return false;
    }

    match public_suffix::registrable_domain(host) {
        Some(registrable) if registrable != host => {}
        _ => return false,
    }

    let first = host.split('.').next().unwrap_or_default();

    // Punycode's ASCII tail would match by accident...
    if first.starts_with("xn--") {
        return false;
    }

    STAGING_SUBDOMAIN_PREFIXES
        .iter()
        .any(|prefix| first.starts_with(prefix))
        || first.split('-').any(|part| STAGING_SUBDOMAIN_WORDS.contains(&part))
        || STAGING_SUBDOMAIN_WORDS
            .iter()
            .any(|word| is_word_then_digits(first, word))
}

fn ends_with_label(host: &str, suffix: &str) -> bool {
    host.strip_suffix(suffix).is_some_and(|rest| rest.ends_with('.'))
}

fn is_word_then_digits(label: &str, word: &str) -> bool {
    label
        .strip_prefix(word)
        .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
}

fn is_private(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();

    a == 127 || a == 10 || (a == 172 && (16..=31).contains(&b)) || (a == 192 && b == 168)
}

/// Drops control characters and trims whitespace, including the invisible kinds a paste carries.
fn clean(raw: &str) -> Option<String> {
    let value: String = raw
        .chars()
        .filter(|character| !matches!(character, '\u{0}'..='\u{1F}' | '\u{7F}'..='\u{9F}'))
        .collect();

    let trimmed = value.trim_matches(|character: char| {
        character.is_whitespace() || matches!(character, '\u{FEFF}' | '\u{200B}'..='\u{200F}')
    });

    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// The host part of a URL, refusing userinfo, IPv6 literals, bad ports and foreign schemes.
fn authority(value: &str) -> Option<&str> {
    let value = match scheme(value) {
        Some((scheme, rest)) => match scheme.to_ascii_lowercase().as_str() {
            "http" | "https" => rest,
            _ => return None,
        },
        None => value.strip_prefix("//").unwrap_or(value),
    };

    let authority = value.split(['/', '?', '#']).next().unwrap_or_default();

    if authority.is_empty() || authority.contains(['@', '[', ']']) {
        return None;
    }

    let authority = match authority.rsplit_once(':') {
        Some((host, port)) if (1..=5).contains(&port.len()) && port.bytes().all(|byte| byte.is_ascii_digit()) => {
            if !(1..=65535).contains(&port.parse::<u32>().ok()?) {
                return None;
            }

            host
        }
        _ => authority,
    };

    (!authority.is_empty()).then_some(authority)
}

/// A leading `scheme://`, where the scheme is a letter followed by letters, digits, "+", "." or "-".
fn scheme(value: &str) -> Option<(&str, &str)> {
    let (scheme, rest) = value.split_once("://")?;
    let mut characters = scheme.chars();

    let valid = characters.next()?.is_ascii_alphabetic()
        && characters.all(|character| character.is_ascii_alphanumeric() || matches!(character, '+' | '.' | '-'));

    valid.then_some((scheme, rest))
}

/// Punycode, so unicode and ACE spellings of one host share an identity. ACE input is converted
/// too, which refuses malformed punycode.
fn ascii_host(host: &str) -> Option<String> {
    if host.is_ascii() && !host.to_ascii_lowercase().contains("xn--") {
        return Some(host.to_owned());
    }

    Uts46::new()
        .to_ascii(
            host.as_bytes(),
            AsciiDenyList::EMPTY,
            Hyphens::Check,
            DnsLength::VerifyAllowRootDot,
        )
        .ok()
        .map(|ascii| ascii.into_owned())
        .filter(|ascii| !ascii.is_empty())
}

fn is_ipv4(host: &str) -> bool {
    let octets: Vec<&str> = host.split('.').collect();

    octets.len() == 4
        && octets.iter().all(|octet| {
            !octet.is_empty()
                && octet.len() <= 3
                && octet.bytes().all(|byte| byte.is_ascii_digit())
                && (octet.len() == 1 || !octet.starts_with('0'))
                && octet.parse::<u16>().is_ok_and(|value| value <= 255)
        })
}

/// Letters, digits and inner hyphens, 63 characters a label at most.
fn is_hostname(host: &str) -> bool {
    host.len() <= 253
        && host.split('.').all(|label| {
            (1..=63).contains(&label.len())
                && label.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                && !label.starts_with('-')
                && !label.ends_with('-')
        })
}

/// Two or more labels, ending in a top-level name that could be delegated: letters only (at least
/// two) or an "xn--" label, and not a reserved one.
fn is_registrable_name(host: &str) -> bool {
    let Some((_, tld)) = host.rsplit_once('.') else {
        return false;
    };

    let delegable = tld.starts_with("xn--") || (tld.len() >= 2 && tld.bytes().all(|byte| byte.is_ascii_lowercase()));

    delegable && !RESERVED_SUFFIXES.contains(&tld)
}
