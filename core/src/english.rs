//! English words whose literal keystrokes look like Vietnamese Telex
//! (SPEC §5.5, the "literal fallback").
//!
//! Telex eats operator letters: the `s` of `best` becomes `sắc`, the `o`+`w` of
//! `down` becomes `ơ`, the `r` of `corn` becomes `hỏi`. When the same keystrokes
//! also spell a Vietnamese syllable, spelling alone cannot tell the two readings
//! apart, so the engine needs a list. This is a list of *collisions*, not a
//! dictionary.
//!
//! # Curation policy
//!
//! A word belongs here when its raw keystrokes would otherwise be turned into a
//! **different** rendering *and* that Vietnamese reading is not the one the user
//! almost certainly meant. Two groups are listed:
//!
//! 1. **Common English words** whose Vietnamese reading is obscure or rare
//!    (`this`, `does`, `door`, `down`, `wrong`, `photo`, `docs`, …).
//! 2. **Cluster collisions** (`best`, `cast`, `corn`, `turn`, …): the word has a
//!    Telex tone letter (`s f r x`) right before another consonant. Vietnamese
//!    writes the tone mark after the syllable, but a Vietnamese typist may also
//!    press the tone key *before* the final consonant (`carm` → `cảm`,
//!    `toasn` → `toán`), so the shape is genuinely ambiguous: it must be decided
//!    by the word list, never by a spelling rule. Group 2 is generated from the
//!    macOS system dictionary — every lowercase word whose Telex reading changes
//!    only because of such a cluster — so those English words keep their
//!    letters while arbitrary keystroke sequences stay Vietnamese-first.
//!
//! When both readings are common the Vietnamese one wins — the project's
//! Vietnamese-first rule — so words such as `these` (`thế`), `there` (`thể`),
//! `been` (`bên`), `queen` (`quên`), `chair` (`chải`), `cats` (`cát`), `hats`
//! (`hát`), `sets` (`sét`), `songs` (`sóng`), `sense` (`sến`), `reset` (`rết`),
//! `hair` (`hải`), `theme` (`thêm`) are deliberately **absent** below: typing
//! them stays Vietnamese. Use the alternative operator order (`thees`, `theer`,
//! `theem`, `reets`) or English mode (`⌃⌥V`) instead.
//!
//! To extend the list, add the lowercase word in sorted order and a fixture row
//! in `core/tests/fixtures/` (`smart.tsv` for ordinary collisions,
//! `free_order.tsv` for the cluster shape).

/// Shortest word considered; shorter words are always Telex.
pub const MIN_WORD_LEN: usize = 2;
/// Longest word considered; longer keystroke runs are never a single syllable.
pub const MAX_WORD_LEN: usize = 16;

/// Sorted, lowercase English words that must keep their literal keystrokes.
pub const WORDS: &[&str] = &[
    "air", "arm", "arms", "arn", "arna",
    "asp", "ast", "asta", "axis", "barm",
    "barn", "barns", "bars", "bast", "basta",
    "beest", "berm", "berms", "bern", "berne",
    "best", "birn", "boast", "boats", "boom",
    "boost", "boot", "born", "bortz", "bosc",
    "bosn", "box", "boxes", "burn", "burns",
    "burst", "bust", "busy", "buys", "cars",
    "casa", "cast", "cern", "cest", "chairs",
    "charm", "charms", "chasm", "chasma", "cheers",
    "chermes", "chest", "chiefest", "chirm", "choir",
    "chose", "chosen", "churm", "churn", "churns",
    "cist", "coast", "congo", "cons", "coost",
    "core", "corm", "corms", "corn", "corns",
    "corps", "cost", "curn", "curst", "cusp",
    "darn", "darns", "darst", "darts", "data",
    "dawn", "days", "deep", "deer", "def",
    "dense", "densher", "derm", "dern", "didst",
    "dir", "disc", "docs", "does", "doest",
    "donor", "donors", "doom", "door", "doors",
    "dorm", "dorms", "dorn", "dorts", "dos",
    "dose", "down", "durn", "durst", "dust",
    "erne", "esne", "gaps", "garn", "gary",
    "gas", "gasp", "gast", "geest", "gene",
    "genes", "genre", "genres", "germ", "germs",
    "gest", "geste", "gets", "ghana", "ghost",
    "girn", "gist", "goes", "gore", "goto",
    "guns", "gust", "guys", "harm", "harms",
    "harn", "has", "hasp", "hasta", "her",
    "here", "hermes", "hern", "herne", "hero",
    "herpes", "hertz", "hest", "his", "hisn",
    "hist", "hoast", "honor", "honors", "hormos",
    "horn", "horns", "horse", "horst", "hose",
    "host", "how", "hurst", "ierne", "if",
    "inf", "is", "ism", "ist", "karma",
    "karst", "kasm", "keen", "keep", "keeps",
    "keest", "kermes", "kern", "kerns", "kirn",
    "kirsch", "kist", "kits", "larnax", "last",
    "laura", "law", "laws", "lesche", "lest",
    "lets", "lierne", "lips", "lisa", "lisp",
    "list", "loans", "loop", "lorn", "lose",
    "lost", "lows", "luis", "lust", "major",
    "manga", "maps", "marm", "mars", "mary",
    "mast", "meet", "meets", "mens", "mere",
    "mesne", "meters", "metres", "mins", "mist",
    "mix", "moms", "moorn", "moost", "more",
    "mormo", "morn", "most", "must", "nasa",
    "nasch", "nast", "nest", "nor", "norm",
    "norms", "norn", "nose", "now", "oast",
    "of", "off", "oops", "or", "osc",
    "pair", "pairs", "para", "paris", "parma",
    "parnas", "pasch", "paso", "past", "pays",
    "peer", "peers", "pens", "per", "perm",
    "perms", "pern", "pest", "peste", "pete",
    "pets", "phasm", "phasma", "photo", "phys",
    "pics", "piece", "pieces", "pins", "pirn",
    "pist", "poems", "poor", "pos", "pose",
    "post", "puts", "quartz", "queens", "queest",
    "quern", "querns", "quest", "queue", "quiesce",
    "rasp", "raw", "reef", "reest", "ref",
    "refers", "refuse", "res", "resp", "rest",
    "risp", "rist", "roast", "roof", "room",
    "rooms", "roost", "root", "rosa", "rose",
    "row", "rows", "runs", "rust", "sara",
    "sarna", "saw", "says", "secesh", "see",
    "seem", "seems", "sees", "sexern", "sims",
    "sist", "sofa", "sons", "soon", "sorn",
    "surf", "sworn", "sys", "tarasc", "tarn",
    "tarns", "taxi", "teens", "teest", "tense",
    "term", "termes", "terms", "tern", "terne",
    "terns", "test", "teste", "tex", "tharm",
    "thats", "therm", "therms", "thirst", "this",
    "thisn", "thongs", "thorn", "thorns", "those",
    "thurm", "tips", "toast", "tons", "tops",
    "torn", "tost", "town", "towns", "tree",
    "trees", "trest", "trips", "trist", "troops",
    "trust", "turm", "turn", "turns", "turps",
    "urn", "urns", "usa", "usr", "ust",
    "varna", "vast", "vermes", "vern", "verst",
    "vespers", "vest", "virus", "war", "wars",
    "was", "wax", "won", "worm", "worms",
    "worn", "worst", "wow", "wrong", "xanax",
    "xerox",
];

/// Whether `word` (lowercase literal keystrokes) is a known English collision.
///
/// Binary search over [`WORDS`]; `word` must already be lowercase.
pub fn is_english(word: &str) -> bool {
    if !(MIN_WORD_LEN..=MAX_WORD_LEN).contains(&word.len()) {
        return false;
    }
    WORDS.binary_search(&word).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_whole_word_collisions() {
        // Group 1: these keys spell a valid Vietnamese syllable *and* a common
        // English word whose Vietnamese reading is obscure.
        for word in [
            "this", "those", "does", "goes", "door", "down", "says", "wrong", "photo", "here",
            "hero", "virus", "roof", "docs", "was", "how", "now", "see", "his", "box", "air",
            "data", "tense", "dense",
        ] {
            assert!(is_english(word), "{word} should be English");
        }
        // Group 2: cluster collisions. A Vietnamese typist may press the tone
        // key before the final consonant (`carm` -> `cảm`), so this shape is
        // ambiguous and must be decided by the list, not by a spelling rule.
        for word in [
            "best", "test", "rest", "nest", "lest", "pest", "vest", "chest", "quest", "list",
            "last", "lost", "most", "must", "post", "cost", "host", "past", "cast", "corn",
            "turn", "arm", "harm", "dust", "burst", "thirst", "worst", "trust",
        ] {
            assert!(is_english(word), "{word} should be English");
        }
    }

    #[test]
    fn leaves_common_vietnamese_spellings_to_vietnamese() {
        for word in [
            "these", "there", "been", "queen", "chair", "char", "cats", "hats", "sets", "mats",
            "lots", "songs", "sense", "seen", "reset", "hair", "theme", "themes", "photos",
            "teen", "thus", "moon", "noon", "bus", "tax", "sir", "as", "us", "at", "its",
        ] {
            assert!(!is_english(word), "{word} must not be English");
        }
        // Free-order Vietnamese keystrokes are not English words: the tone key
        // before the coda must stay an operator (`carm` -> `cảm`).
        for word in [
            "carm", "toasn", "vasn", "asnh", "casrn", "basng", "oosng", "uwsc", "tieengs",
        ] {
            assert!(!is_english(word), "{word} must not be English");
        }
    }

    #[test]
    fn list_is_sorted_lowercase_and_within_bounds() {
        assert!(WORDS.windows(2).all(|pair| pair[0] < pair[1]), "WORDS must be sorted");
        for &word in WORDS {
            assert_eq!(word, word.to_ascii_lowercase(), "not lowercase: {word}");
            assert!(
                (MIN_WORD_LEN..=MAX_WORD_LEN).contains(&word.len()),
                "out of bounds: {word}"
            );
            assert!(word.bytes().all(|b| b.is_ascii_lowercase()), "bad byte: {word}");
        }
    }

    #[test]
    fn rejects_uncollided_and_non_ascii_input() {
        for word in ["", "vieejt", "tieengs", "hello", "meeting", "google", "x", "ñ"] {
            assert!(!is_english(word), "{word} should not be English");
        }
    }
}
