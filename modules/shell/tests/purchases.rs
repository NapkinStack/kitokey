//! What the Mac App Store sells of Kitokey (PDR-0010, D139): the trial, the unlock, a restore, and the moment after a
//! purchase when the account still says nothing of it. The store is stood in; Apple's own is mac/tests/.

use std::{fs, time::Duration};

use kitokey_shell::{
    licence::{self, Licence},
    purchases::{self, Answer, Product},
};

/// The one test that names the stand-in in the environment: the environment is the process's.
#[test]
fn the_stand_in_sells_in_a_build_for_the_tests_alone() {
    // SAFETY: no other test of this file reads or writes the environment.
    unsafe { std::env::remove_var("KITOKEY_LICENCE") };
    assert_eq!(purchases::sells(), cfg!(target_os = "macos"));
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("licence");
    // SAFETY: as above.
    unsafe { std::env::set_var("KITOKEY_LICENCE", &file) };
    fs::write(
        &file,
        "not bought\nprice 69,00 €\ntrial trial since 1793869200\nunlock cancelled\nrestore bought\n",
    )
    .unwrap();
    if !cfg!(debug_assertions) {
        // A build made for release never reads it: `cargo test --release --test purchases`.
        assert_eq!(purchases::sells(), cfg!(target_os = "macos"));
        assert_ne!(purchases::price(), Ok("69,00 €".into()));
        assert_ne!(licence::read(None), Ok(Licence::NotBought));
        return;
    }
    assert!(purchases::sells());
    assert_eq!(purchases::price(), Ok("69,00 €".into()));
    // Closed by the person: nothing changed.
    assert_eq!(purchases::buy(Product::Unlock), Ok(Answer::Cancelled));
    assert_eq!(licence::read(None), Ok(Licence::NotBought));
    // The trial started: read so at once, without a restart.
    let trial = Licence::TrialSince(1_793_869_200);
    assert_eq!(purchases::buy(Product::Trial), Ok(Answer::Given(trial)));
    assert_eq!(licence::read(None), Ok(trial));
    assert_eq!(purchases::restore(), Ok(Answer::Given(Licence::Bought)));
    assert_eq!(licence::read(None), Ok(Licence::Bought));
    // Waiting for an approval, then a store that does not answer: neither gives anything.
    fs::write(&file, "not bought\nprice unread\nunlock pending\ntrial unread\nrestore unread\n").unwrap();
    assert!(purchases::price().is_err());
    assert_eq!(purchases::buy(Product::Unlock), Ok(Answer::Pending));
    assert!(purchases::buy(Product::Trial).is_err());
    assert!(purchases::restore().is_err());
    assert_eq!(licence::read(None), Ok(Licence::NotBought));
    // Nothing restored is an answer: this account bought nothing.
    fs::write(&file, "not bought\nprice 69,00 €\nrestore not bought\n").unwrap();
    assert_eq!(purchases::restore(), Ok(Answer::Given(Licence::NotBought)));
    // Apple's sign-in closed by the person: no failure.
    fs::write(&file, "not bought\nprice 69,00 €\nrestore cancelled\n").unwrap();
    assert_eq!(purchases::restore(), Ok(Answer::Cancelled));
    // A stand-in without a price is another store's: nothing sold here.
    fs::write(&file, "trial\n").unwrap();
    assert!(!purchases::sells());
}

/// Apple's account says what was just bought about 0.6 s late (GitHub's Mac, 2026-12-26): a recording started at once
/// is not refused.
#[test]
fn what_was_just_bought_holds_until_the_account_says_it() {
    let soon = Duration::from_secs(2);
    let trial = Licence::TrialSince(1_793_869_200);
    assert_eq!(purchases::settled(Licence::NotBought, Some((trial, soon))), trial);
    assert_eq!(purchases::settled(trial, Some((Licence::Bought, soon))), Licence::Bought);
    // The account knows more than the purchase: it is right.
    assert_eq!(purchases::settled(Licence::Bought, Some((trial, soon))), Licence::Bought);
    // Later, the account alone: a refund is one.
    let late = Duration::from_secs(60);
    assert_eq!(
        purchases::settled(Licence::NotBought, Some((Licence::Bought, late))),
        Licence::NotBought
    );
    assert_eq!(purchases::settled(Licence::NotBought, None), Licence::NotBought);
}
