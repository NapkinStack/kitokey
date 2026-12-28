//! The dates a summary mentions: an action's *by when* (D115), a line of any other section (D260), read against the
//! meeting's day.
//!
//! An absolute date only for what names one without a guess — an explicit date, a weekday, « mardi prochain »
//! (#1860), « demain », « dans N jours|semaines » and their English forms —; anything else is « not said »
//! (`None`): a month's end, a season, « bientôt », « la semaine prochaine », a weekday said on that very weekday, a numeric date
//! that reads two ways. No procedural rule moves a date (no weekend, no holiday): the user ticks what they
//! keep. Days are calendar days, so a change of daylight saving time moves nothing.

use std::collections::BTreeSet;

use jiff::{Span, ZonedDateTime, civil::Date, fmt::temporal::Pieces, tz::TimeZone};

const MONTHS: [(&str, u32); 24] = [
    ("janvier", 1),
    ("fevrier", 2),
    ("mars", 3),
    ("avril", 4),
    ("mai", 5),
    ("juin", 6),
    ("juillet", 7),
    ("aout", 8),
    ("septembre", 9),
    ("octobre", 10),
    ("novembre", 11),
    ("decembre", 12),
    ("january", 1),
    ("february", 2),
    ("march", 3),
    ("april", 4),
    ("may", 5),
    ("june", 6),
    ("july", 7),
    ("august", 8),
    ("september", 9),
    ("october", 10),
    ("november", 11),
    ("december", 12),
];

const DAYS: [(&str, u32); 14] = [
    ("lundi", 0),
    ("mardi", 1),
    ("mercredi", 2),
    ("jeudi", 3),
    ("vendredi", 4),
    ("samedi", 5),
    ("dimanche", 6),
    ("monday", 0),
    ("tuesday", 1),
    ("wednesday", 2),
    ("thursday", 3),
    ("friday", 4),
    ("saturday", 5),
    ("sunday", 6),
];

const NUMBERS: [(&str, i64); 34] = [
    ("un", 1),
    ("une", 1),
    ("deux", 2),
    ("trois", 3),
    ("quatre", 4),
    ("cinq", 5),
    ("six", 6),
    ("sept", 7),
    ("huit", 8),
    ("neuf", 9),
    ("dix", 10),
    ("onze", 11),
    ("douze", 12),
    ("quinze", 15),
    ("vingt", 20),
    ("trente", 30),
    ("a", 1),
    ("an", 1),
    ("one", 1),
    ("two", 2),
    ("three", 3),
    ("four", 4),
    ("five", 5),
    ("six", 6),
    ("seven", 7),
    ("eight", 8),
    ("nine", 9),
    ("ten", 10),
    ("eleven", 11),
    ("twelve", 12),
    ("fourteen", 14),
    ("fifteen", 15),
    ("twenty", 20),
    ("thirty", 30),
];

/// Words that make a date a guess, a past, a range or a rule of its own — « pas demain », « jeudi dernier »,
/// « la semaine prochaine » (« vendredi prochain » is read before: `said_next`), « lundi ou mardi »,
/// « après demain », « jours ouvrés » (a working-day rule), « chaque lundi » (no one date): with one of them, nothing is said.
const GUESSES: [&str; 28] = [
    "pas",
    "not",
    "dernier",
    "derniere",
    "last",
    "passe",
    "passee",
    "past",
    "ago",
    "prochain",
    "prochaine",
    "next",
    "ou",
    "or",
    "apres",
    "after",
    "ouvre",
    "ouvres",
    "ouvrable",
    "ouvrables",
    "business",
    "working",
    "environ",
    "around",
    "about",
    "vers",
    "chaque",
    "every",
];

/// How an instant is written in the files, to the second: RFC 3339, its offset said.
const WRITTEN: &str = "%Y-%m-%dT%H:%M:%S%:z";

/// An instant as the files hold it (RFC 3339), its own offset kept: its day is the one its writer lived. The one
/// reader of them all. jiff reads more than RFC 3339 — no seconds, « +0100 », a zone's name —, which no contract
/// allows: refused here (ADR-0029).
pub fn instant(text: &str) -> Option<ZonedDateTime> {
    let (clock, rest) = text.split_at_checked(19)?;
    let clocked = clock.bytes().zip(*b"0000-00-00T00:00:00").all(|(is, like)| match like {
        b'0' => is.is_ascii_digit(),
        b'T' => matches!(is, b'T' | b't' | b' '),
        _ => is == like,
    });
    let offset = rest.trim_start_matches(|c: char| c == '.' || c.is_ascii_digit());
    let known = match offset.as_bytes() {
        [b'Z' | b'z'] => true,
        [b'+' | b'-', tens, units, b':', _, _] => [*tens, *units] < *b"24",
        _ => false,
    };
    let read = Pieces::parse(text).ok().filter(|_| clocked && known)?;
    let zone = TimeZone::fixed(read.to_numeric_offset()?);
    read.date().to_datetime(read.time()?).to_zoned_datetime(zone).ok()
}

/// An instant as the files write it, to the second.
pub fn written(at: &ZonedDateTime) -> String {
    at.strftime(WRITTEN).to_string()
}

/// This computer's time now, its offset said, as the files write it.
pub fn now() -> String {
    written(&ZonedDateTime::now())
}

/// The meeting's day, as its folder names it (session-audio/v3, *The folder*: `2026-10-14_14-05`, then
/// `-2` for a second session in the same minute): the local day the recording started.
pub fn reference_day(folder: &str) -> Option<Date> {
    let (date, time) = folder.split_once('_')?;
    let mut parts = time.split('-');
    let hour = parts.next().filter(|h| h.len() == 2)?.parse::<u32>().ok().filter(|h| *h < 24);
    let minute = parts.next().filter(|m| m.len() == 2)?.parse::<u32>().ok().filter(|m| *m < 60);
    let rest = parts.next().is_none_or(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    if hour.is_none() || minute.is_none() || !rest || parts.next().is_some() {
        return None;
    }
    Date::strptime("%Y-%m-%d", date).ok()
}

/// The date an action's *by when* names against `day`, or `None` when it names none without a guess: exactly
/// one date said — an explicit one, a weekday, « mardi prochain », « demain », a count of days or weeks —, or an
/// explicit date and the weekday it falls on; never a word of `GUESSES`.
pub fn resolve(when: &str, day: Date) -> Option<Date> {
    let text = plain(when);
    let words = split(&text);
    let (nexts, words) = said_next(&words, day);
    let guessed = |w: &&str| w.split('-').any(|part| GUESSES.contains(&part));
    if words.iter().any(guessed) {
        return None;
    }
    // Each date said, `None` for one said that does not exist or cannot be read: then nothing is.
    let mut explicit = iso(&words);
    explicit.extend(named_month(&words, day));
    explicit.extend(numeric(&words, day));
    let mut relative: Vec<Option<Date>> = words
        .iter()
        .filter(|w| matches!(**w, "demain" | "tomorrow"))
        .map(|_| day.tomorrow().ok())
        .collect();
    relative.extend(within(&words, day));
    relative.extend(nexts);
    let mut weekdays: Vec<u32> = words.iter().filter_map(|w| weekday(w)).collect();
    weekdays.dedup();
    match (explicit.as_slice(), relative.as_slice(), weekdays.as_slice()) {
        ([date], [], []) | ([], [date], []) => *date,
        // A date and its weekday: said twice, the same day; two days that differ, which one is not said.
        ([Some(date)], [], [weekday]) => (weekday_of(*date) == *weekday).then_some(*date),
        // Said on that very weekday: this one or the next, not said.
        ([], [], [weekday]) if weekday_of(day) != *weekday => next_weekday(*weekday, day),
        _ => None,
    }
}

/// The date a line outside the actions tells, or `None`: a sentence, not a by when, so nothing for a day gone, for a day
/// and month whose year is not said more than six months ahead (« signé le 12 novembre », told in November), for
/// « du 12 au 15 décembre », nor for a « 7/7 » or a « 24/7 » nothing says is a day.
fn told(line: &str, day: Date) -> Option<Date> {
    let text = plain(line);
    let words = split(&text);
    let slashed = |at: usize| words[at].contains('/');
    let said_a_day = |at: usize| {
        words[at].matches('/').count() > 1
            || at
                .checked_sub(1)
                .is_some_and(|i| weekday(words[i]).is_some() || ["le", "au", "du", "on", "the", "by"].contains(&words[i]))
    };
    let months = named_days(&words);
    let ranged = months
        .iter()
        .any(|said| ends_a_range(&words, said.day) || (said.day > said.month && starts_a_range(&words, said.day)))
        || (0..words.len()).any(|at| slashed(at) && ends_a_range(&words, at));
    if ranged || (0..words.len()).any(|at| slashed(at) && !said_a_day(at)) {
        return None;
    }
    let yearless =
        months.iter().any(|said| year(words.get(said.year)).is_none()) || (0..words.len()).any(|at| words[at].matches('/').count() == 1);
    let reach = day.checked_add(Span::new().months(6)).ok()?;
    resolve(line, day).filter(|date| *date >= day && (!yearless || *date <= reach))
}

/// Whether the day said at `at` ends a range, a bare day before it: « 12 au 15 », « 12 et le 15 », « 12 to 15 ».
fn ends_a_range(words: &[&str], at: usize) -> bool {
    let before: Vec<&str> = words[..at]
        .iter()
        .rev()
        .filter(|w| !matches!(**w, "le" | "the") && weekday(w).is_none())
        .take(2)
        .copied()
        .collect();
    matches!(before[..], ["au" | "a" | "et" | "and" | "to" | "until" | "-", day] if ordinal(day).is_some())
}

/// Whether the day said at `at`, its month before it, starts a range: « December 12 to 15 ».
fn starts_a_range(words: &[&str], at: usize) -> bool {
    matches!(words[at + 1..], ["to" | "until" | "-", day, ..] if ordinal(day).is_some())
}

/// The words of a `plain` text, a date's own signs kept in them.
fn split(text: &str) -> Vec<&str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '/' && c != '-')
        .filter(|w| !w.is_empty())
        .collect()
}

/// Lower case, no accent, French elisions split off (« d'ici » is « d ici »).
fn plain(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            '\'' | '’' => ' ',
            '–' => '-',
            other => other,
        })
        .collect()
}

fn ordinal(word: &str) -> Option<u32> {
    let digits = word.trim_end_matches(|c: char| c.is_alphabetic());
    let suffix = &word[digits.len()..];
    if digits.is_empty() || digits.len() > 2 || !["", "er", "st", "nd", "rd", "th"].contains(&suffix) {
        return None;
    }
    digits.parse().ok()
}

fn month(word: &str) -> Option<u32> {
    MONTHS.iter().find(|(name, _)| *name == word).map(|(_, m)| *m)
}

fn weekday(word: &str) -> Option<u32> {
    DAYS.iter().find(|(name, _)| *name == word).map(|(_, d)| *d)
}

fn year(word: Option<&&str>) -> Option<i32> {
    word.filter(|w| w.len() == 4).and_then(|w| w.parse().ok())
}

/// A day and month with a year is that day; without, the next one that exists on or after `day` (a 29
/// February within the next eight years). `None`: it names a date that does not exist.
fn dated(d: u32, m: u32, y: Option<i32>, day: Date) -> Option<Date> {
    if let Some(y) = y {
        return calendar(y, m, d);
    }
    let year = i32::from(day.year());
    (year..=year + 8).find_map(|y| calendar(y, m, d).filter(|found| *found >= day))
}

/// That day, when the calendar has it.
fn calendar(y: i32, m: u32, d: u32) -> Option<Date> {
    Date::new(y.try_into().ok()?, m.try_into().ok()?, d.try_into().ok()?).ok()
}

/// A day of the week counted from Monday, as `DAYS` counts them.
fn weekday_of(day: Date) -> u32 {
    day.weekday().to_monday_zero_offset() as u32
}

fn iso(words: &[&str]) -> Vec<Option<Date>> {
    words
        .iter()
        .filter(|w| w.len() == 10 && w.as_bytes()[4] == b'-' && w.as_bytes()[7] == b'-')
        .map(|w| Date::strptime("%Y-%m-%d", w).ok())
        .collect()
}

/// Where a day and its month are said, and where their year would be.
struct NamedDay {
    day: usize,
    month: usize,
    year: usize,
}

/// « 12 décembre [2026] », « le 1er décembre », « December 12[, 2026] », « 3rd of March »; a month named
/// with no day is no date.
fn named_days(words: &[&str]) -> Vec<NamedDay> {
    let day_at = |at: usize| words.get(at).is_some_and(|w| ordinal(w).is_some());
    let mut found = Vec::new();
    for at in (0..words.len()).filter(|at| month(words[*at]).is_some()) {
        let of = at > 0 && words[at - 1] == "of";
        match at.checked_sub(if of { 2 } else { 1 }).filter(|before| day_at(*before)) {
            Some(day) => found.push(NamedDay {
                day,
                month: at,
                year: at + 1,
            }),
            None if day_at(at + 1) => found.push(NamedDay {
                day: at + 1,
                month: at,
                year: at + 2,
            }),
            None => {}
        }
    }
    found
}

fn named_month(words: &[&str], day: Date) -> Vec<Option<Date>> {
    named_days(words)
        .iter()
        .map(|said| {
            dated(
                ordinal(words[said.day])?,
                month(words[said.month])?,
                year(words.get(said.year)),
                day,
            )
        })
        .collect()
}

/// « 12/12 », « 15/01[/2027] »: day then month, read only when it cannot be month then day.
fn numeric(words: &[&str], day: Date) -> Vec<Option<Date>> {
    let mut found = Vec::new();
    for word in words.iter().filter(|w| w.contains('/')) {
        let parts: Vec<&str> = word.split('/').collect();
        let digits = parts
            .iter()
            .all(|p| !p.is_empty() && p.len() <= 4 && p.chars().all(|c| c.is_ascii_digit()));
        if !(2..=3).contains(&parts.len()) || !digits {
            found.push(None);
            continue;
        }
        let (a, b): (u32, u32) = (parts[0].parse().unwrap_or(0), parts[1].parse().unwrap_or(0));
        found.push(if a != b && a <= 12 && b <= 12 {
            None
        } else {
            dated(a, b, year(parts.get(2)), day)
        });
    }
    found
}

/// « dans N jours|semaines », « in N days|weeks », N one or more, its date within the calendar's reach; French counts « huit jours »
/// a week and « quinze jours » two when said in words, as written when in digits. A count of days or weeks with
/// no « dans » or « in » before it (« et 2 jours », « dans les 2 jours ») is not read: `None`.
fn within(words: &[&str], day: Date) -> Vec<Option<Date>> {
    let mut found = Vec::new();
    for (at, unit) in words.iter().enumerate() {
        let week = match *unit {
            "jour" | "jours" | "day" | "days" => false,
            "semaine" | "semaines" | "week" | "weeks" => true,
            _ => continue,
        };
        let Some(count) = at.checked_sub(1).and_then(|i| words.get(i)) else {
            continue;
        };
        let worded = NUMBERS.iter().find(|(w, _)| w == count).map(|(_, n)| *n);
        let n = worded.or_else(|| {
            count
                .chars()
                .all(|c| c.is_ascii_digit())
                .then(|| count.parse::<i64>().ok())
                .flatten()
        });
        if n.is_none() && !count.chars().all(|c| c.is_ascii_digit()) {
            // « une semaine » with no count word before it is no count: « la semaine prochaine » is left to GUESSES.
            continue;
        }
        let said = at
            .checked_sub(2)
            .and_then(|i| words.get(i))
            .is_some_and(|w| matches!(*w, "dans" | "in"));
        let days = n.filter(|_| said).and_then(|n| match (week, worded) {
            (true, _) => n.checked_mul(7),
            (false, Some(8 | 15)) => Some(n - 1),
            (false, _) => Some(n),
        });
        found.push(days.filter(|d| *d >= 1).and_then(|d| ahead(day, d)));
    }
    found
}

/// The first such weekday strictly after `day`: a week later when `day` is one.
fn next_weekday(target: u32, day: Date) -> Option<Date> {
    ahead(day, i64::from(7 - (7 + weekday_of(day) - target) % 7))
}

/// So many days after `day`, within the calendar's reach: a count past it (« in 99999999999 days ») is none.
fn ahead(day: Date, days: i64) -> Option<Date> {
    day.checked_add(Span::new().try_days(days).ok()?).ok()
}

/// « mardi prochain », « next Tuesday » (#1860): each one's date, and the words left once they are read. « prochain »
/// or « next » beside any other word is left, for `GUESSES`.
fn said_next<'a>(words: &[&'a str], day: Date) -> (Vec<Option<Date>>, Vec<&'a str>) {
    let (mut found, mut left) = (Vec::new(), Vec::new());
    let mut at = 0;
    while at < words.len() {
        let named = match words[at..] {
            ["next", name, ..] | [name, "prochain", ..] => weekday(name),
            _ => None,
        };
        if let Some(target) = named {
            found.push(next_weekday(target, day));
            at += 2;
        } else {
            left.push(words[at]);
            at += 1;
        }
    }
    (found, left)
}

/// What the minutes say on one line: an action's what, who and by when, or a line of another section, its `when` the
/// line itself (D260). `place` counts it from one among the actions, or among the other lines.
#[derive(serde::Deserialize)]
pub struct Line {
    pub what: String,
    pub who: Option<String>,
    pub when: String,
    pub place: usize,
    pub action: bool,
}

/// A date offered to the calendar, and its event's identity within the meeting (`exporting/v1`, `id`).
#[derive(Debug, PartialEq)]
pub struct Offer {
    pub id: String,
    pub date: Date,
}

/// What each line offers: the date read in it, once per event — a line of another section that names the
/// event of an action, or of a line before it, offers nothing; two actions are always two. The identity holds the
/// line's place and when the minutes were made (#1860), so that no line's event replaces another's.
pub fn offered(lines: &[Line], made: Option<&str>, day: Date) -> Vec<Option<Offer>> {
    let making = made.and_then(instant).map_or(0, |made| made.timestamp().as_millisecond());
    let mut offers: Vec<Option<Offer>> = lines.iter().map(|_| None).collect();
    let mut events: Vec<(Date, bool, BTreeSet<String>)> = Vec::new();
    for action in [true, false] {
        for (line, offer) in lines.iter().zip(&mut offers).filter(|(line, _)| line.action == action) {
            let read = if action { resolve(&line.when, day) } else { told(&line.when, day) };
            let Some(date) = read else { continue };
            let words = telling(line);
            let named = |(on, by_action, known): &(Date, bool, BTreeSet<String>)| *on == date && same_event(known, *by_action, &words);
            if !action && events.iter().any(named) {
                continue;
            }
            events.push((date, action, words));
            let kind = if action { 'a' } else { 'l' };
            *offer = Some(Offer {
                id: format!("{kind}{}-{making}", line.place),
                date,
            });
        }
    }
    offers
}

/// The words that tell a line's event: its own and who does it, without its date nor the words that only join others,
/// a plural as its singular. A number or a two-letter name is one of them: « Sprint 12 », « Point RH ».
fn telling(line: &Line) -> BTreeSet<String> {
    const JOINING: [&str; 47] = [
        "le", "la", "les", "un", "une", "des", "du", "de", "au", "aux", "en", "et", "ce", "cet", "cette", "ces", "son", "sa", "ses",
        "leur", "nos", "notre", "pour", "par", "avec", "sur", "dans", "chez", "est", "sera", "aura", "lieu", "the", "an", "of", "to",
        "for", "with", "on", "in", "at", "by", "and", "is", "will", "be", "our",
    ];
    let said = format!("{} {}", line.what, line.who.as_deref().unwrap_or_default()).to_lowercase();
    // « à » and an elision (« l’équipe ») join; the « A » of « équipe A » tells.
    let said: Vec<&str> = said
        .split_whitespace()
        .filter(|word| *word != "à")
        .map(|word| match word.split_once(['\'', '’']) {
            Some((elided, rest)) if elided.chars().count() <= 2 => rest,
            _ => word,
        })
        .collect();
    let text = plain(&said.join(" "));
    let words = split(&text);
    let dates = date_words(&words);
    (0..words.len())
        .filter(|at| !dates.contains(at))
        .flat_map(|at| words[at].split(['/', '-']))
        .filter(|word| !word.is_empty() && !JOINING.contains(word))
        .map(|word| match word.strip_suffix(['s', 'x']) {
            Some(one) if one.chars().count() >= 3 => one.to_string(),
            _ => word.to_string(),
        })
        .collect()
}

/// Where the words that say a date are: nothing of them tells the event.
fn date_words(words: &[&str]) -> BTreeSet<usize> {
    let mut found = BTreeSet::new();
    for said in named_days(words) {
        found.extend([said.day, said.month]);
        found.extend(year(words.get(said.year)).map(|_| said.year));
    }
    for (at, word) in words.iter().enumerate() {
        let digits = word.contains(['/', '-']) && word.chars().all(|c| c.is_ascii_digit() || c == '/' || c == '-');
        if digits || matches!(*word, "demain" | "tomorrow") {
            found.insert(at);
        }
        if weekday(word).is_some() {
            found.insert(at);
            found.extend((words.get(at + 1) == Some(&"prochain")).then_some(at + 1));
            found.extend(at.checked_sub(1).filter(|before| words[*before] == "next"));
        }
        if let [
            "dans" | "in",
            _,
            "jour" | "jours" | "day" | "days" | "semaine" | "semaines" | "week" | "weeks",
            ..,
        ] = words[at..]
        {
            found.extend(at..at + 3);
        }
    }
    found
}

/// Whether a line outside the actions names an event already offered: an action's when each of the line's words is one of
/// the action's, two at least; another line's when both hold the same words. Short of that both are offered: one card too
/// many is seen, a date left out is not.
fn same_event(known: &BTreeSet<String>, by_action: bool, words: &BTreeSet<String>) -> bool {
    !words.is_empty() && (known == words || (by_action && words.len() >= 2 && words.is_subset(known)))
}

/// One ticked item, as a calendar shows it: its day, all day long; its title the action's what, then « — who »
/// when someone is named; its notes the passage, a blank line, then the meeting's name — as `exporting/v1`'s
/// `.ics` writes SUMMARY and DESCRIPTION, so a link and the file say the same.
pub struct Event<'a> {
    pub date: Date,
    pub what: &'a str,
    pub who: Option<&'a str>,
    pub passage: Option<&'a str>,
    pub meeting: &'a str,
}

impl Event<'_> {
    fn title(&self) -> String {
        match self.who.map(str::trim).filter(|who| !who.is_empty()) {
            Some(who) => format!("{} — {who}", self.what),
            None => self.what.to_string(),
        }
    }

    fn notes(&self) -> String {
        match self.passage.map(str::trim).filter(|passage| !passage.is_empty()) {
            Some(passage) => format!("{passage}\n\n{}", self.meeting),
            None => self.meeting.to_string(),
        }
    }

    /// The day after, an all-day event's end as Google's link and RFC 5545 count it.
    fn end(&self) -> Date {
        self.date.tomorrow().unwrap_or(self.date)
    }
}

/// Google Calendar's own screen, the event pre-filled and unsaved: `render?action=TEMPLATE`, `text`, `dates` as
/// `YYYYMMDD/YYYYMMDD` ending the next day for an all-day event, `details`. Google publishes no reference page
/// for this link; the form followed is the Interaction Design Foundation's add-event-to-calendar-docs
/// (`services/google.md`), the one calendar buttons use.
pub fn google(event: &Event) -> String {
    format!(
        "https://calendar.google.com/calendar/render?action=TEMPLATE&text={}&dates={}/{}&details={}",
        encoded(&event.title()),
        event.date.strftime("%Y%m%d"),
        event.end().strftime("%Y%m%d"),
        encoded(&event.notes()),
    )
}

/// Percent-encoded as RFC 3986 says: its unreserved characters kept, every other byte of its UTF-8 escaped.
fn encoded(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
