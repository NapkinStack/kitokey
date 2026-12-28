//! D115, criterion 2: an action's *by when* read against the meeting's day. An absolute date only for an
//! explicit date, a weekday, « demain », « dans N jours|semaines » and their English forms; « not said »
//! (`None`) for anything else; no procedural rule; the reference day the meeting's local start, as its
//! folder names it (session-audio/v3, *The folder*), never UTC.

use jiff::civil::Date;
use kitokey_shell::{
    dates::{Line, instant, now, offered, reference_day, resolve, written},
    example, sessions,
    words::Language,
};

fn day(y: i16, m: i8, d: i8) -> Date {
    jiff::civil::date(y, m, d)
}

/// Tuesday 24 November 2026.
fn tuesday() -> Date {
    day(2026, 11, 24)
}

#[test]
fn an_explicit_date_with_its_year_is_that_date() {
    assert_eq!(resolve("12 décembre 2026", tuesday()), Some(day(2026, 12, 12)));
    assert_eq!(resolve("December 12, 2026", tuesday()), Some(day(2026, 12, 12)));
    assert_eq!(resolve("le 3 mars 2027", tuesday()), Some(day(2027, 3, 3)));
    // A year said is kept, even a later one than the next 12 December.
    assert_eq!(resolve("12 décembre 2027", tuesday()), Some(day(2027, 12, 12)));
    assert_eq!(resolve("2026-12-12", tuesday()), Some(day(2026, 12, 12)));
}

#[test]
fn an_explicit_date_without_its_year_is_the_next_one_on_or_after_the_day() {
    assert_eq!(resolve("12 décembre", tuesday()), Some(day(2026, 12, 12)));
    assert_eq!(resolve("le 1er décembre", tuesday()), Some(day(2026, 12, 1)));
    assert_eq!(resolve("24 novembre", tuesday()), Some(day(2026, 11, 24)));
    assert_eq!(resolve("3 mars", tuesday()), Some(day(2027, 3, 3)));
    assert_eq!(resolve("by March 3rd", tuesday()), Some(day(2027, 3, 3)));
    assert_eq!(resolve("3rd of March", tuesday()), Some(day(2027, 3, 3)));
    assert_eq!(resolve("12/12", tuesday()), Some(day(2026, 12, 12)));
    assert_eq!(resolve("15/01", tuesday()), Some(day(2027, 1, 15)));
}

#[test]
fn a_date_that_does_not_exist_or_reads_two_ways_is_not_said() {
    assert_eq!(resolve("31 février", tuesday()), None);
    assert_eq!(resolve("30/02", tuesday()), None);
    // 3 April or 4 March: which one is not said.
    assert_eq!(resolve("3/4", tuesday()), None);
}

#[test]
fn a_weekday_is_the_next_one_strictly_after_the_day() {
    assert_eq!(resolve("jeudi", tuesday()), Some(day(2026, 11, 26)));
    assert_eq!(resolve("d'ici lundi", tuesday()), Some(day(2026, 11, 30)));
    assert_eq!(resolve("by Friday", tuesday()), Some(day(2026, 11, 27)));
    assert_eq!(resolve("Monday", tuesday()), Some(day(2026, 11, 30)));
    // Said on that very weekday: this one or the next, not said.
    assert_eq!(resolve("mardi", tuesday()), None);
    assert_eq!(resolve("Tuesday", tuesday()), None);
}

#[test]
fn a_weekday_said_next_is_the_first_one_strictly_after_the_day() {
    // The decision of 2026-12-23 (#1860): never a choice between two dates.
    let wednesday = day(2026, 12, 23);
    assert_eq!(resolve("mardi prochain", wednesday), Some(day(2026, 12, 29)));
    assert_eq!(resolve("next Tuesday", wednesday), Some(day(2026, 12, 29)));
    assert_eq!(resolve("vendredi prochain", wednesday), Some(day(2026, 12, 25)));
    assert_eq!(resolve("by next Friday", wednesday), Some(day(2026, 12, 25)));
    // Said on that very weekday, « prochain » says which: a week later.
    assert_eq!(resolve("mardi prochain", tuesday()), Some(day(2026, 12, 1)));
    assert_eq!(resolve("Next Tuesday", tuesday()), Some(day(2026, 12, 1)));
}

#[test]
fn tomorrow_and_in_n_days_or_weeks() {
    assert_eq!(resolve("demain", tuesday()), Some(day(2026, 11, 25)));
    assert_eq!(resolve("Tomorrow", tuesday()), Some(day(2026, 11, 25)));
    assert_eq!(resolve("dans 3 jours", tuesday()), Some(day(2026, 11, 27)));
    assert_eq!(resolve("dans deux semaines", tuesday()), Some(day(2026, 12, 8)));
    assert_eq!(resolve("in 10 days", tuesday()), Some(day(2026, 12, 4)));
    assert_eq!(resolve("in two weeks", tuesday()), Some(day(2026, 12, 8)));
    assert_eq!(resolve("in a week", tuesday()), Some(day(2026, 12, 1)));
    // French counts « huit jours » a week and « quinze jours » two.
    assert_eq!(resolve("dans huit jours", tuesday()), Some(day(2026, 12, 1)));
    assert_eq!(resolve("dans quinze jours", tuesday()), Some(day(2026, 12, 8)));
}

#[test]
fn anything_else_is_not_said() {
    for when in [
        "fin du mois",
        "end of the month",
        "cet été",
        "this summer",
        "bientôt",
        "soon",
        "ASAP",
        "après-demain",
        "la semaine prochaine",
        "next week",
        "",
        "—",
        "non précisé",
        "not specified",
    ] {
        assert_eq!(resolve(when, tuesday()), None, "{when:?}");
    }
}

#[test]
fn no_procedural_rule_moves_a_date() {
    // Friday 27 November: tomorrow is a Saturday, and stays one.
    assert_eq!(resolve("demain", day(2026, 11, 27)), Some(day(2026, 11, 28)));
    assert_eq!(resolve("samedi", tuesday()), Some(day(2026, 11, 28)));
    // 25 December, a holiday, stays itself.
    assert_eq!(resolve("25 décembre", tuesday()), Some(day(2026, 12, 25)));
}

#[test]
fn the_reference_day_is_the_folders_local_day() {
    assert_eq!(reference_day("2026-11-24_14-05"), Some(tuesday()));
    assert_eq!(reference_day("2026-11-24_14-05-2"), Some(tuesday()));
    // Started at 23:30 local: its day, whatever UTC says.
    let late = reference_day("2026-11-24_23-30").unwrap();
    assert_eq!(late, tuesday());
    assert_eq!(resolve("demain", late), Some(day(2026, 11, 25)));
    // Across a daylight saving change (Europe, 25 October 2026 at 03:00): calendar days, not 24-hour spans.
    let changed = reference_day("2026-10-25_01-30").unwrap();
    assert_eq!(resolve("demain", changed), Some(day(2026, 10, 26)));
    assert_eq!(resolve("dans une semaine", changed), Some(day(2026, 11, 1)));
    assert_eq!(reference_day("notes"), None);
    assert_eq!(reference_day("2026-13-01_10-00"), None);
}

// What the verifier found at fb5cd4f (marc, #1187): a date's guess, never a date.

#[test]
fn a_count_out_of_reach_is_not_said_and_never_panics() {
    for when in [
        "dans 999999999999 jours",
        "in 9999999999999999 weeks",
        "dans 9223372036854775807 semaines",
        "dans 99999999999999999999999 jours",
        "dans 0 jours",
        "dans -3 jours",
        "in -2 weeks",
    ] {
        assert_eq!(resolve(when, tuesday()), None, "{when:?}");
    }
}

/// The first two traps of ADR-0029: an instant in « Z » is read, and an offset is kept, the day being its writer's.
#[test]
fn an_instant_is_read_with_its_own_offset_and_written_back_the_same() {
    for (text, seconds, back) in [
        ("2026-11-24T07:00:00Z", 1_795_503_600, "2026-11-24T07:00:00+00:00"),
        ("2026-11-24T07:00:00+01:00", 1_795_500_000, "2026-11-24T07:00:00+01:00"),
        // The 23rd in UTC, then the 25th: the day is the one said, wherever this test runs.
        ("2026-11-24T00:30:00+13:00", 1_795_433_400, "2026-11-24T00:30:00+13:00"),
        ("2026-11-24T23:30:00-03:30", 1_795_575_600, "2026-11-24T23:30:00-03:30"),
        ("2026-11-24T07:00:00.123456789+01:00", 1_795_500_000, "2026-11-24T07:00:00+01:00"),
        ("2026-11-24t07:00:00z", 1_795_503_600, "2026-11-24T07:00:00+00:00"),
    ] {
        let read = instant(text).unwrap_or_else(|| panic!("{text} is not read"));
        assert_eq!(read.date(), tuesday(), "{text}");
        assert_eq!(read.timestamp().as_second(), seconds, "{text}");
        assert_eq!(written(&read), back, "{text}");
    }
}

/// The third: what jiff reads beyond RFC 3339 is refused, as it was before it.
#[test]
fn an_instant_no_contract_allows_is_refused() {
    for text in [
        "2026-11-24T07:00+01:00",
        "2026-11-24T07:00:00+0100",
        "2026-11-24T07:00:00+01",
        "2026-11-24T07:00:00+01:00[Europe/Paris]",
        "2026-11-24T07:00:00Z[Europe/Paris]",
        "2026-11-24T07:00:00[Europe/Paris]",
        "2026-11-24T07:00:00+01:00:00",
        "2026-11-24T07:00:00+24:00",
        "2026-11-24T07:00:00+01:60",
        "2026-11-24T07:00:00",
        "2026-11-24T07:00:00.+01:00",
        "2026-11-24T07:00:00,5+01:00",
        "2026-11-24T07:00:00+01:00 ",
        "20261124T070000+0100",
        "20261124T070000.123+01:00",
        "2026-11-24T070000.1+01:00",
        "2026-02-30T07:00:00+01:00",
        "2026-11-24T24:00:00+01:00",
        "2026-11-24",
        "é026-11-24T07:00:00Z",
        "",
    ] {
        assert!(instant(text).is_none(), "{text:?} is read");
    }
}

/// Now, as the files write it: this computer's time to the second, which reads back as it was written.
#[test]
fn now_is_written_with_this_computers_offset() {
    let before = jiff::Timestamp::now().as_second();
    let said = now();
    let read = instant(&said).unwrap_or_else(|| panic!("{said} is not read"));
    assert!(
        (before..=jiff::Timestamp::now().as_second()).contains(&read.timestamp().as_second()),
        "{said}"
    );
    assert_eq!(said, written(&read.with_time_zone(jiff::tz::TimeZone::system())));
}

/// What a command of the system answers, on one line.
fn answer(program: &str, arguments: &[&str]) -> String {
    let output = std::process::Command::new(program)
        .args(arguments)
        .env_remove("TZ")
        .output()
        .unwrap();
    assert!(output.status.success(), "{program} {arguments:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

/// Now, as a child of this test writes it: `zone` in its `TZ`, or none, as on a person's computer.
fn now_of_a_child(zone: Option<&str>) -> String {
    let folder = tempfile::tempdir().unwrap();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap());
    child
        .args(["--exact", "the_offset_written_is_the_systems_own", "--test-threads=1"])
        .env_remove("TZ")
        .env("KITOKEY_TEST_NOW_IN", folder.path());
    if let Some(zone) = zone {
        child.env("TZ", zone);
    }
    assert!(child.status().unwrap().success());
    std::fs::read_to_string(folder.path().join("now")).unwrap()
}

/// This computer's own time, not UTC, whatever the zone of the machine that runs the test: a zone with no summer time.
/// On Windows too, where the zone is read in the table the program carries (ADR-0029).
#[test]
fn now_is_written_in_the_zone_named() {
    let said = now_of_a_child(Some("Asia/Kolkata"));
    assert!(said.ends_with("+05:30"), "{said} is not Kolkata's time");
}

/// The offset written is the one the system itself says, no `TZ` set (ADR-0029). A zone jiff does not find is
/// written as UTC, which a computer in UTC would not tell from its own: GitHub's Windows machine, which is, is given
/// Nepal's zone for the time of the test. A developer's computer is left as it is.
#[test]
fn the_offset_written_is_the_systems_own() {
    if let Some(folder) = std::env::var_os("KITOKEY_TEST_NOW_IN") {
        std::fs::write(std::path::Path::new(&folder).join("now"), now()).unwrap();
        return;
    }
    let own_zone = (cfg!(windows) && std::env::var_os("GITHUB_ACTIONS").is_some()).then(|| answer("tzutil", &["/g"]));
    if own_zone.is_some() {
        answer("tzutil", &["/s", "Nepal Standard Time"]);
    }
    let system = match cfg!(windows) {
        true => answer("powershell", &["-NoProfile", "-Command", "[DateTimeOffset]::Now.ToString('zzz')"]),
        false => answer("date", &["+%z"]),
    };
    let made = now_of_a_child(None);
    if let Some(zone) = &own_zone {
        answer("tzutil", &["/s", zone]);
        assert_eq!(system, "+05:45", "the zone given to this machine was not taken");
    }
    assert_eq!(
        made[19..].replace(':', ""),
        system.replace(':', ""),
        "{made}, where the system says {system}"
    );
}

#[test]
fn a_past_a_negation_a_range_or_a_rule_is_not_said() {
    for when in [
        "après demain",
        "apres demain",
        "pas demain",
        "jeudi dernier",
        "last Friday",
        "dans 2 jours ouvrés",
        "in 2 business days",
        "lundi ou mardi",
        "Monday or Tuesday",
        "demain ou jeudi",
        "vendredi de la semaine prochaine",
        "jeudi ou vendredi prochain",
        "Friday next week",
        "le premier vendredi du mois prochain",
        "lundi, mardi prochain",
        "demain, mardi prochain",
        "next Monday and Tuesday",
        "pas mardi prochain",
        "dans 1 semaine et 2 jours",
        "2 jours",
        "dans les 2 jours",
        "12 décembre, 15 décembre",
        "lundi, mardi",
        "lundi et mardi",
    ] {
        assert_eq!(resolve(when, tuesday()), None, "{when:?}");
    }
}

#[test]
fn a_weekday_and_a_date_that_disagree_are_not_said() {
    assert_eq!(resolve("jeudi 27 novembre", tuesday()), None);
    assert_eq!(resolve("lundi 25 décembre", tuesday()), None);
    assert_eq!(resolve("vendredi 27 novembre", tuesday()), Some(day(2026, 11, 27)));
    assert_eq!(resolve("Friday, December 25", tuesday()), Some(day(2026, 12, 25)));
}

#[test]
fn n_in_digits_is_taken_as_written() {
    assert_eq!(resolve("dans 15 jours", tuesday()), Some(day(2026, 12, 9)));
    assert_eq!(resolve("dans 8 jours", tuesday()), Some(day(2026, 12, 2)));
}

#[test]
fn the_next_29_february_is_the_next_one_that_exists() {
    assert_eq!(resolve("29 février", tuesday()), Some(day(2028, 2, 29)));
}

/// The example's folder names no day (#1877): the one it was tried on, by its own clock, is in its `session.json`.
#[test]
fn an_example_is_read_against_the_day_it_was_tried() {
    let meetings = tempfile::tempdir().unwrap();
    for (language, when) in [(Language::French, "lundi prochain"), (Language::English, "next Monday")] {
        for _ in 0..2 {
            // 23:30 on the Tuesday there, UTC already on the Wednesday; 00:30 on the Wednesday, UTC still on the Tuesday.
            for (now, tried) in [
                ("2026-11-24T23:30:00-05:00", tuesday()),
                ("2026-11-25T00:30:00+01:00", day(2026, 11, 25)),
            ] {
                let folder = example::place(meetings.path(), language, now).unwrap();
                let name = folder.file_name().unwrap().to_str().unwrap();
                assert_eq!(reference_day(name), None, "{name}");
                let read = sessions::day(meetings.path(), name);
                assert_eq!(read, Some(tried), "{name}, tried at {now}");
                assert_eq!(resolve(when, read.unwrap()), Some(day(2026, 11, 30)), "{name}: {when}");
            }
        }
    }
}

#[test]
fn a_folder_that_names_its_day_keeps_it_whatever_its_session_says() {
    let meetings = tempfile::tempdir().unwrap();
    let folder = meetings.path().join("2026-11-24_23-30");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(
        folder.join("session.json"),
        r#"{"contract":"session-audio/v3","started":"2026-11-25T08:00:00+01:00"}"#,
    )
    .unwrap();
    assert_eq!(sessions::day(meetings.path(), "2026-11-24_23-30"), Some(tuesday()));
}

#[test]
fn a_folder_that_names_no_day_and_no_readable_start_has_none() {
    let meetings = tempfile::tempdir().unwrap();
    std::fs::create_dir(meetings.path().join("empty")).unwrap();
    for (name, session) in [
        ("unread", "not json"),
        ("unsaid", r#"{"contract":"session-audio/v3"}"#),
        ("no-instant", r#"{"contract":"session-audio/v3","started":"yesterday"}"#),
        ("no-offset", r#"{"contract":"session-audio/v3","started":"2026-11-24T14:05:12"}"#),
    ] {
        std::fs::create_dir(meetings.path().join(name)).unwrap();
        std::fs::write(meetings.path().join(name).join("session.json"), session).unwrap();
        assert_eq!(sessions::day(meetings.path(), name), None, "{name}");
    }
    assert_eq!(sessions::day(meetings.path(), "empty"), None);
    assert_eq!(sessions::day(meetings.path(), "gone"), None);
}

#[test]
fn a_folder_whose_hour_is_not_one_names_no_day() {
    for folder in [
        "2026-11-24_24-00",
        "2026-11-24_99-00",
        "2026-11-24_14-75",
        "2026-11-24_1430",
        "2026-11-24_14-30x",
        "2026-11-24_",
    ] {
        assert_eq!(reference_day(folder), None, "{folder:?}");
    }
}

use kitokey_shell::dates::{Event, google};

fn event<'a>(date: Date, who: Option<&'a str>, passage: Option<&'a str>) -> Event<'a> {
    Event {
        date,
        what: "Envoyer le devis & la grille #2",
        who,
        passage,
        meeting: "Point client — Dupont",
    }
}

#[test]
fn a_google_link_is_an_all_day_event_pre_filled_unsaved() {
    let link = google(&event(day(2026, 11, 26), Some("Léa"), Some("on se dit jeudi\npour le devis")));
    assert_eq!(
        link,
        "https://calendar.google.com/calendar/render?action=TEMPLATE\
         &text=Envoyer%20le%20devis%20%26%20la%20grille%20%232%20%E2%80%94%20L%C3%A9a\
         &dates=20261126/20261127\
         &details=on%20se%20dit%20jeudi%0Apour%20le%20devis%0A%0APoint%20client%20%E2%80%94%20Dupont"
    );
}

#[test]
fn a_google_link_ends_the_next_day_across_a_year_and_says_no_one_unnamed() {
    let link = google(&event(day(2026, 12, 31), None, None));
    assert!(link.contains("&dates=20261231/20270101&"), "{link}");
    assert!(link.contains("&text=Envoyer%20le%20devis%20%26%20la%20grille%20%232&"), "{link}");
    assert!(link.ends_with("&details=Point%20client%20%E2%80%94%20Dupont"), "{link}");
    // Every value percent-encoded: nothing but unreserved characters and escapes after each `=`.
    for value in link
        .split('?')
        .nth(1)
        .unwrap()
        .split('&')
        .map(|pair| pair.split_once('=').unwrap().1)
    {
        assert!(value.chars().all(|c| c.is_ascii_alphanumeric() || "-._~%/".contains(c)), "{value}");
    }
}

const MADE: Option<&str> = Some("2026-11-24T23:55:00+01:00");

fn action(place: usize, what: &str, who: &str, when: &str) -> Line {
    Line {
        what: what.into(),
        who: Some(who.into()),
        when: when.into(),
        place,
        action: true,
    }
}

/// A line of a section that is not the actions' (D260).
fn line(place: usize, said: &str) -> Line {
    Line {
        what: said.into(),
        who: None,
        when: said.into(),
        place,
        action: false,
    }
}

fn days(lines: &[Line]) -> Vec<Option<Date>> {
    offered(lines, MADE, tuesday())
        .into_iter()
        .map(|offer| offer.map(|offer| offer.date))
        .collect()
}

#[test]
fn a_line_of_any_section_offers_its_one_clear_date_and_nothing_otherwise() {
    let said = [
        line(1, "Réunion de suivi : lundi prochain"),
        line(2, "Follow-up meeting: next Monday, room 4"),
        line(3, "Point budget : mardi ou jeudi"),
        line(4, "Livraison le 12 décembre, bilan le 15 janvier"),
        line(5, "Les tickets baissent de 15 % ce mois-ci."),
        line(6, "Point d’équipe chaque lundi"),
        line(7, "Stand-up every Monday"),
    ];
    let monday = Some(day(2026, 11, 30));
    // The second names the first's event in other words: what is not told the same is offered, never dropped.
    assert_eq!(days(&said), [monday, monday, None, None, None, None, None]);
}

#[test]
fn an_event_named_by_an_action_and_by_another_section_is_offered_once_by_the_action() {
    let test = "Ouvrir une version de test aux deux clients";
    // In whichever order they come.
    assert_eq!(
        days(&[line(1, "Version de test : vendredi"), action(1, test, "Camille", "vendredi")]),
        [None, Some(day(2026, 11, 27))]
    );
    // Said twice outside the actions: once, by the first.
    assert_eq!(
        days(&[
            line(1, "Réunion de suivi : lundi prochain"),
            line(2, "La réunion de suivi aura lieu lundi.")
        ]),
        [Some(day(2026, 11, 30)), None]
    );
    // Who does it is told as the words are.
    assert_eq!(
        days(&[
            action(1, "Prévenir le support", "Hugo", "demain"),
            line(1, "Hugo : prévenir le support demain")
        ]),
        [Some(day(2026, 11, 25)), None]
    );
    // The date's own numbers and an article tell no event.
    assert_eq!(
        days(&[
            action(1, "Ouvrir la version de test", "Camille", "12 décembre"),
            line(1, "Comité budget le 12 décembre"),
            line(2, "Tests de la version : samedi 12 décembre"),
        ])[2],
        None
    );
}

#[test]
fn two_events_of_one_day_that_differ_by_one_word_are_both_offered() {
    let friday = Some(day(2026, 11, 27));
    for (one, other) in [
        ("Point RH : vendredi", "Point IT : vendredi"),
        ("Réunion équipe Nord vendredi", "Réunion équipe Sud vendredi"),
        ("Réunion équipe vendredi", "Réunion équipe Sud vendredi"),
        // Only an action absorbs a line that says less than it does.
        ("Réunion équipe Sud vendredi", "Réunion équipe vendredi"),
        ("Point équipe A vendredi", "Point équipe B vendredi"),
        ("Appel client Dupont vendredi", "Appel client Durand vendredi"),
        ("Appel client Martin vendredi", "Appel client Martinez vendredi"),
        ("Sprint 12 : revue vendredi", "Sprint 13 : revue vendredi"),
        ("Call with client Acme on Friday", "Call with client Zeta on Friday"),
    ] {
        assert_eq!(days(&[line(1, one), line(2, other)]), [friday, friday], "{one:?}, {other:?}");
    }
    for (what, said) in [
        ("Envoyer le devis au client Dupont", "Démo au client Dupont vendredi"),
        ("Préparer le point équipe B", "Point équipe A vendredi"),
        ("Préparer la revue du sprint 12", "Revue du sprint 13 vendredi"),
        ("Envoyer le devis", "Devis vendredi"),
    ] {
        assert_eq!(
            days(&[action(1, what, "Hugo", "vendredi"), line(1, said)]),
            [friday, friday],
            "{what:?}, {said:?}"
        );
    }
}

#[test]
fn a_line_that_tells_a_past_a_range_or_a_score_offers_nothing() {
    for said in [
        "Le bail a commencé le 3 mars 2025",
        "Livré le 2026-11-23",
        "Le contrat signé le 12 novembre",
        "Lancement le 25 mai",
        "Réunion du 12 au 15 décembre",
        "Salon du 12 au vendredi 15 décembre",
        "Salon entre le 12 et le 15 décembre",
        "Salon les 12 – 15 décembre",
        "Salon 12-15 décembre",
        "Salon du 12 au 15/12",
        "Fair from 12 to 15 December",
        "Fair on December 12 to 15",
        "Note de 7/7",
        "Point 15/12",
        "Support 24/7",
    ] {
        assert_eq!(days(&[line(1, said)]), [None], "{said:?}");
    }
    let clear = [
        ("Livraison le 24 mai", day(2027, 5, 24)),
        ("Lancement le 25 mai 2027", day(2027, 5, 25)),
        ("Livraison le 15/12", day(2026, 12, 15)),
        ("Livraison le 15 décembre à 14 h", day(2026, 12, 15)),
        ("Revue du sprint 12 le 15 décembre", day(2026, 12, 15)),
        ("Bilan aujourd’hui même, le 24 novembre", day(2026, 11, 24)),
        ("Bilan dans 40 semaines", day(2027, 8, 31)),
    ];
    for (said, date) in clear {
        assert_eq!(days(&[line(1, said)]), [Some(date)], "{said:?}");
    }
    // An action's by when is a due date: read as before.
    assert_eq!(days(&[action(1, "Relire", "Inès", "12 novembre")]), [Some(day(2027, 11, 12))]);
    assert_eq!(days(&[action(1, "Relire", "Inès", "15/12")]), [Some(day(2026, 12, 15))]);
}

#[test]
fn another_day_another_event_or_two_actions_are_each_offered() {
    let friday = Some(day(2026, 11, 27));
    let test = "Ouvrir une version de test";
    // The same words another day; other words the same day; one word shared is not the same event.
    assert_eq!(
        days(&[
            action(1, test, "Camille", "vendredi"),
            line(1, "Version de test : jeudi"),
            line(2, "Comité budget vendredi"),
            line(3, "Version finale vendredi")
        ]),
        [friday, Some(day(2026, 11, 26)), friday, friday]
    );
    // Two actions are two things to do, whatever their words.
    assert_eq!(
        days(&[action(1, test, "Camille", "vendredi"), action(2, test, "Hugo", "vendredi")]),
        [friday, friday]
    );
    // One same person's too: said twice, or the second within the first.
    for first in ["Envoyer le devis", "Préparer et envoyer le devis"] {
        assert_eq!(
            days(&[
                action(1, first, "Hugo", "vendredi"),
                action(2, "Envoyer le devis", "Hugo", "vendredi")
            ]),
            [friday, friday],
            "{first:?}"
        );
    }
    // A date alone has no words to tell it by.
    assert_eq!(days(&[line(1, "Vendredi"), line(2, "Vendredi")]), [friday, friday]);
}

#[test]
fn no_event_takes_the_identity_of_another_line_whatever_changed_in_the_minutes() {
    let ids = |lines: &[Line], made| -> Vec<String> {
        offered(lines, made, tuesday())
            .into_iter()
            .flatten()
            .map(|offer| offer.id)
            .collect()
    };
    let said = [action(1, "Envoyer le devis", "Inès", "jeudi"), line(1, "Comité budget vendredi")];
    let first = ids(&said, MADE);
    // Saved twice, the same events; an action's is the one D115's files already hold.
    assert_eq!(first, ids(&said, MADE));
    assert_eq!(first[0], "a1-1795560900000");
    // The minutes made again: the same places, other events.
    let again = ids(
        &[action(1, "Relire le contrat", "Marc", "jeudi"), line(1, "Point produit vendredi")],
        Some("2026-12-01T09:00:00+01:00"),
    );
    let mut every = [first, again].concat();
    // `exporting/v1`: unique, `[a-z0-9][a-z0-9-]*`, 64 characters at most.
    assert!(
        every
            .iter()
            .all(|id| id.len() <= 64 && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')),
        "{every:?}"
    );
    every.sort();
    every.dedup();
    assert_eq!(every.len(), 4, "{every:?}");
}
