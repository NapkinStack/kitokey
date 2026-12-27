//! The window's words for the Mac App Store's trial and purchase (PDR-0010, D139).

use super::*;

/// The window's words, for the page said before the trial starts and for a purchase.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Window {
    /// The trial and its length, said before it starts. Shows: the page before the trial, as its heading. When:
    /// neither the trial nor Kitokey is bought. At most: about 40 characters. Placeholders: none.
    pub offer_title: &'static str,
    /// Under it: what the trial gives. Shows: the page before the trial. When: always there. At most: one line.
    /// Placeholders: none.
    pub offer_gives: &'static str,
    /// What stops when it ends, and what stays (App Review Guidelines, 3.1.1). Shows: the page before the trial,
    /// under `offer_gives`. When: always there. At most: three lines. Placeholders: none.
    pub offer_after: &'static str,
    /// What Kitokey costs then. Shows: the page before the trial, under `offer_after`. When: Apple said the price.
    /// At most: one line. Placeholders: {} the price, as Apple writes it.
    pub offer_price: &'static str,
    /// Shows: the page before the trial, in place of `offer_price`. When: Apple is asked for it. At most: one line.
    /// Placeholders: none.
    pub offer_price_coming: &'static str,
    /// The price is not known, so the trial cannot start yet. Shows: the page before the trial, in place of
    /// `offer_price`, as an error, `try_again` beside. When: Apple did not say it. At most: two lines. Placeholders: none.
    pub offer_price_unread: &'static str,
    /// Shows: the page before the trial, as its primary button. When: always there. At most: about 24 characters.
    /// Placeholders: none.
    pub offer_start: &'static str,
    /// Goes on without choosing: the meetings are read, nothing is recorded. Shows: the page before the trial, as a
    /// button. When: always there. At most: 12 characters. Placeholders: none.
    pub offer_later: &'static str,
    /// Apple's own words for it on the Mac. Shows: beside every « Buy Kitokey » of the Mac, as a button. When: the
    /// Mac App Store sells it. At most: about 24 characters. Placeholders: none.
    pub restore: &'static str,
    /// Shows: beside the buttons, as a status. When: someone else approves the purchase first (Ask to Buy). At most:
    /// two lines. Placeholders: none.
    pub store_pending: &'static str,
    /// Shows: beside the buttons, as a status. When: a restore found nothing, or a trial that is over. At most: one line. Placeholders: none.
    pub store_nothing: &'static str,
    /// Shows: beside the buttons, as an error. When: Apple did not answer a purchase, a trial or a restore. At most:
    /// two lines. Placeholders: none.
    pub store_failed: &'static str,
}

pub fn window(language: Language) -> Window {
    match language {
        Language::English => Window {
            offer_title: "Try Kitokey free for 14 days.",
            offer_gives: "Record all your meetings, with nothing left out.",
            offer_after: "After 14 days, new recordings stop. Your meetings stay yours: you can still read, play and export them.",
            offer_price: "To keep recording, buy Kitokey once for {}.",
            offer_price_coming: "The price is coming from the App Store.",
            offer_price_unread: "The App Store didn’t give the price. Check your connection, then try again.",
            offer_start: "Start the trial",
            offer_later: "Later",
            restore: "Restore Purchases",
            store_pending: "Your purchase is waiting for approval. Kitokey unlocks as soon as it is given.",
            store_nothing: "This Apple Account has no purchase to restore.",
            store_failed: "The App Store didn’t answer. Check your connection, then try again.",
        },
        Language::French => Window {
            offer_title: "Essayez Kitokey gratuitement pendant 14 jours.",
            offer_gives: "Enregistrez toutes vos réunions, sans rien en moins.",
            offer_after: "Après 14 jours, les nouveaux enregistrements s’arrêtent. Vos réunions restent à vous\u{a0}: vous pouvez toujours les lire, les écouter et les exporter.",
            offer_price: "Pour continuer à enregistrer, achetez Kitokey une seule fois, à {}.",
            offer_price_coming: "Le prix arrive de l’App Store.",
            offer_price_unread: "L’App Store n’a pas donné le prix. Vérifiez votre connexion, puis réessayez.",
            offer_start: "Commencer l’essai",
            offer_later: "Plus tard",
            restore: "Restaurer les achats",
            store_pending: "Votre achat attend une approbation. Kitokey se débloque dès qu’elle est donnée.",
            store_nothing: "Ce compte Apple n’a aucun achat à restaurer.",
            store_failed: "L’App Store n’a pas répondu. Vérifiez votre connexion, puis réessayez.",
        },
    }
}
