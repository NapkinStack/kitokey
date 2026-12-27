//! The written list of the codes a failed step is reported by (D268): every code a contract names is on it, once,
//! with whose failure it is; one that only the person or their service can end makes no report.

use std::{collections::BTreeSet, fs, path::Path};

use kitokey_shell::{
    errors::codes::{LIST, Whose, whose},
    sending,
};

/// The codes a contract's page lists: the first cell of a table's row, `word.word`.
fn named_by(contract: &str) -> BTreeSet<String> {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../contracts/{contract}/v1/README.md"));
    let text = fs::read_to_string(&page).unwrap();
    let codes: BTreeSet<String> = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("| `")?.split_once('`'))
        .map(|(code, _)| code.to_string())
        .filter(|code| {
            code.split_once('.').is_some_and(|(what, which)| {
                [what, which]
                    .iter()
                    .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'))
            })
        })
        .collect();
    codes
}

#[test]
fn every_code_a_contract_names_is_on_the_list() {
    for (contract, at_least) in [("transcript", 11), ("summarising", 14), ("exporting", 5), ("posting", 11)] {
        let named = named_by(contract);
        assert!(named.len() >= at_least, "{contract}: its table is no longer read: {named:?}");
        let absent: Vec<_> = named.iter().filter(|code| whose(code).is_none()).collect();
        assert!(absent.is_empty(), "{contract}: on no list: {absent:?}");
    }
    let absent: Vec<_> = sending::CODES.iter().filter(|code| whose(code).is_none()).collect();
    assert!(absent.is_empty(), "sending: on no list: {absent:?}");
}

#[test]
fn a_code_is_listed_once_in_its_form() {
    let codes: BTreeSet<&str> = LIST.iter().map(|(code, _)| *code).collect();
    assert_eq!(codes.len(), LIST.len());
    for code in codes {
        assert!(
            code.contains('.') && code.bytes().all(|b| b.is_ascii_lowercase() || b == b'_' || b == b'.'),
            "{code}"
        );
    }
}

#[test]
fn what_only_the_person_or_their_service_can_end_is_marked_so() {
    for code in [
        "transcript.no_speech",
        "network.unreachable",
        "download.cut",
        "meeting.confidential",
    ] {
        assert_eq!(whose(code), Some(Whose::Person), "{code}");
    }
    for code in [
        "provider.refused_key",
        "provider.no_credit",
        "provider.unreachable",
        "destination.busy",
    ] {
        assert_eq!(whose(code), Some(Whose::Service), "{code}");
    }
    for code in [
        "file.unwritable",
        "minutes.unwritable",
        "answer.not_minutes",
        "download.no_room",
        "page.failed",
    ] {
        assert_eq!(whose(code), Some(Whose::Kitokey), "{code}");
    }
    assert_eq!(whose("marguerite.said"), None);
}
