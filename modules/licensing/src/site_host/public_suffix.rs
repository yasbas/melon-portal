//! Registrable domains from the ICANN section of the Public Suffix List. The list is the old
//! License Manager's committed snapshot, so both systems classify sites alike.

use std::collections::HashSet;
use std::sync::LazyLock;

use idna::AsciiDenyList;
use idna::uts46::{DnsLength, Hyphens, Uts46};

const SNAPSHOT: &str = include_str!("../../resources/psl/public_suffix_list.dat");

static RULES: LazyLock<HashSet<String>> = LazyLock::new(|| icann_rules(SNAPSHOT));

/// The registrable domain of a lowercase ASCII host, or None when the host is itself a public
/// suffix ("co.uk").
pub fn registrable_domain(host: &str) -> Option<String> {
    let labels: Vec<&str> = host.split('.').collect();
    let suffix_length = suffix_length(&labels);

    (suffix_length < labels.len()).then(|| labels[labels.len() - suffix_length - 1..].join("."))
}

/// How many trailing labels form the public suffix. An exception rule wins over every other
/// match; otherwise the longest match wins, and with none the last label is the suffix.
fn suffix_length(labels: &[&str]) -> usize {
    let count = labels.len();

    for i in 0..count {
        if RULES.contains(&format!("!{}", labels[i..].join("."))) {
            return count - i - 1;
        }
    }

    for i in 0..count {
        if RULES.contains(&labels[i..].join(".")) {
            return count - i;
        }

        if i + 1 < count && RULES.contains(&format!("*.{}", labels[i + 1..].join("."))) {
            return count - i;
        }
    }

    1
}

fn icann_rules(snapshot: &str) -> HashSet<String> {
    let begin = snapshot
        .find("// ===BEGIN ICANN DOMAINS===")
        .expect("the snapshot marks its ICANN section");
    let end = snapshot
        .find("// ===END ICANN DOMAINS===")
        .expect("the snapshot marks its ICANN section");

    snapshot[begin..end]
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .map(|line| ascii_rule(line.split([' ', '\t']).next().unwrap_or_default()))
        .collect()
}

fn ascii_rule(rule: &str) -> String {
    let (prefix, name) = match (rule.strip_prefix('!'), rule.strip_prefix("*.")) {
        (Some(name), _) => ("!", name),
        (_, Some(name)) => ("*.", name),
        _ => ("", rule),
    };

    let ascii = Uts46::new()
        .to_ascii(name.as_bytes(), AsciiDenyList::EMPTY, Hyphens::Check, DnsLength::Ignore)
        .expect("every rule in the snapshot converts to punycode");

    format!("{prefix}{ascii}")
}
