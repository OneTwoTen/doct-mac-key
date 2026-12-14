//! English words whose literal keystrokes look like Vietnamese Telex
//! (SPEC §5.5, the "literal fallback").
//!
//! Telex eats operator letters: the `s` of `best` becomes `sắc`, the `o`+`w` of
//! `down` becomes `ơ`, the `r` of `corn` becomes `hỏi`. When the same keystrokes
//! also spell a Vietnamese syllable, spelling alone cannot tell the two readings
//! apart, so the engine needs a list. `WORDS` is a list of *collisions*, not a
//! dictionary. A small second list covers common English spellings created when
//! a user repeats a Telex operator to escape it (`serrvice` → `service`).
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
//! 3. **Repeated-operator collisions** (`boss`, `pass`, `less`, `mass`, `basis`,
//!    `amass`, …): the last letter repeats an earlier Telex operator, so the
//!    repeat *undoes* that mark. A Vietnamese typist uses exactly this to cancel
//!    a wrong tone (`serr` → `ser`, `tooss` → `tôs`), so the undo wins whenever
//!    the word before the repeat was a valid Vietnamese reading; the English
//!    words where it is (`boss`, `mass`, …) are listed here so their doubled
//!    letters survive.
//! 4. **Repeated-key escapes** (`serrvice` → `service`): some English input
//!    requires doubling a Telex operator key. A small allowlist recognizes the
//!    resulting spelling, while real English double letters such as `message`
//!    continue to use the literal fallback.
//!
//! The most recent additions follow group 1 and group 2 for words reported by
//! users: `chore` (`choẻ`) and the whole `-ore` family (`bore`, `tore`, `sore`,
//! `pore`, `lore`), developer shorthand (`diff`, `dist`, `misc`, `param`,
//! `params`, `perf`, `refs`), and cluster/plural forms whose reading is rare
//! (`charts`, `parts`, `ports`, `sorts`, `texts`, `gifts`, `lenses`, `pasta`,
//! `vary`, `verse`). Plurals of an already-listed short word (`tests`, `lists`,
//! `posts`, `hosts`, `costs`, `trusts`) do not need an entry: the engine keeps
//! them literal because the prefix was English (see `prefix_was_valid` in
//! `engine.rs`), so a repeated `s` no longer undoes a mark that was never shown
//! (`horses` used to render `hoes`).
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
//! `free_order.tsv` for the cluster shape, `repeated_key.tsv` for the undo).

/// Shortest word considered; shorter words are always Telex.
pub const MIN_WORD_LEN: usize = 2;
/// Longest word considered; longer keystroke runs are never a single syllable.
pub const MAX_WORD_LEN: usize = 16;

/// Sorted, lowercase English words that must keep their literal keystrokes.
pub const WORDS: &[&str] = &[
    "afara", "air", "amara", "amass", "anasa",
    "angara", "aranga", "arar", "araua", "arm",
    "arms", "arn", "arna", "arsis", "asana",
    "asp", "ast", "asta", "aurar", "axis",
    "baff", "banff", "barff", "barm", "barn",
    "barns", "bars", "basis", "basos", "bass",
    "bast", "basta", "beep", "beest", "benshee",
    "bepress", "berm", "berms", "bern", "berne",
    "bernese", "besee", "bess", "best", "biff",
    "birn", "birr", "boar", "boast", "boats",
    "boom", "boost", "boot", "booze", "bore",
    "borer", "bores", "born", "bortz", "bosc",
    "bosn", "bosom", "boss", "box", "boxer",
    "boxes", "buff", "burn", "burns", "burr",
    "burst", "bury", "buss", "bust", "busy",
    "buys", "caama", "camara", "camass", "caraja",
    "carajura", "caranga", "carcass", "carr", "cars",
    "casa", "cass", "cast", "cerer", "cern",
    "cess", "cest", "chaff", "chairs", "chaps",
    "charm", "charms", "charr", "charts", "chasm",
    "chasma", "cheer", "cheers", "cheese", "chermes",
    "chess", "chest", "chiefess", "chiefest", "chieftess",
    "chirm", "chirr", "choir", "chore", "chores",
    "chose", "chosen", "chuff", "churm", "churn",
    "churns", "churr", "cist", "coast", "coats",
    "coff", "congo", "cons", "coop", "coost",
    "core", "corer", "corm", "corms", "corn",
    "corns", "corps", "cosmos", "coss", "cost",
    "cuff", "curn", "curr", "curst", "cusp",
    "cuss", "daff", "damara", "darn", "darns",
    "darr", "darst", "darts", "data", "dawn",
    "days", "decess", "deep", "deer", "def",
    "defense", "dense", "densher", "depress", "derm",
    "dern", "dess", "destress", "didst", "diff",
    "dir", "direness", "disc", "diss", "dist",
    "docs", "dodd", "does", "doest", "doff",
    "donor", "donors", "doom", "door", "doors",
    "dorm", "dorms", "dorn", "dorts", "dos",
    "dose", "dosis", "doss", "dots", "down",
    "downs", "dueness", "duff", "durn", "durst",
    "dust", "emerse", "enfree", "epee", "erne",
    "esere", "esne", "excess", "express", "gaff",
    "gangs", "gaps", "garn", "gary", "gas",
    "gasp", "gast", "gauss", "geese", "geest",
    "gene", "genes", "genre", "genres", "geoff",
    "germ", "germfree", "germs", "gest", "geste",
    "gets", "ghana", "ghost", "gifts", "girn",
    "girr", "gist", "goats", "goes", "goff",
    "gore", "gorer", "goto", "gown", "guarana",
    "guff", "guns", "gurr", "guss", "gust",
    "guys", "haff", "harass", "haraya", "harm",
    "harms", "harn", "harr", "has", "hasp",
    "hasta", "her", "here", "hermes", "hern",
    "herne", "hero", "herpes", "hertz", "hest",
    "hexene", "hips", "his", "hisn", "hiss",
    "hist", "hoast", "honor", "honors", "hormos",
    "horn", "horns", "horse", "horst", "hose",
    "host", "how", "howff", "huff", "hums",
    "hurr", "hurst", "huss", "ierne", "if",
    "inf", "is", "ism", "ist", "kamass",
    "kanara", "karaya", "karma", "kaross", "karst",
    "kasm", "keen", "keep", "keeps", "keest",
    "kermes", "kern", "kerner", "kerns", "khass",
    "kirn", "kirsch", "kiss", "kist", "kits",
    "koff", "larnax", "lass", "last", "laura",
    "law", "laws", "lenses", "lesche", "less",
    "lest", "lets", "liar", "lienee", "lierne",
    "lips", "lisa", "lisp", "liss", "list",
    "loaf", "loans", "loess", "loop", "loot",
    "lore", "lores", "lorn", "lose", "loser",
    "loss", "lost", "lows", "luff", "luis",
    "lust", "major", "manga", "mangrass", "maps",
    "marasca", "marm", "marmar", "mars", "mary",
    "mass", "mast", "matrass", "meece", "meese",
    "meet", "meets", "mens", "menses", "mere",
    "mesne", "mess", "mestee", "meters", "metres",
    "miff", "mins", "misc", "misexpress", "miss",
    "mist", "mix", "mixeress", "moans", "moff",
    "moms", "moorn", "moost", "morass", "more",
    "mormo", "morn", "moron", "morosis", "moses",
    "moss", "most", "muff", "muss", "must",
    "narr", "nasa", "nasch", "nast", "nasus",
    "neese", "ness", "nest", "niece", "nisus",
    "nor", "norm", "norms", "norn", "nose",
    "now", "nuns", "oasis", "oast", "of",
    "off", "oops", "or", "ore", "oromo",
    "osc", "pair", "pairs", "pajama", "papa",
    "para", "param", "params", "paris", "parma",
    "parnas", "parr", "parts", "pasch", "paso",
    "pass", "past", "pasta", "pastas", "pawn",
    "pays", "peenge", "peer", "peers", "pens",
    "per", "perf", "perfs", "perjurer", "perjuress",
    "perm", "perms", "pern", "pess", "pest",
    "peste", "pete", "pets", "phasis", "phasm",
    "phasma", "phosis", "photo", "phys", "pics",
    "piece", "pieces", "piff", "pins", "pirn",
    "pirr", "piss", "pist", "pits", "poems",
    "poets", "poor", "pore", "porer", "pores",
    "porosis", "porr", "ports", "pos", "pose",
    "poss", "post", "potoo", "pots", "puerer",
    "puff", "pureness", "purr", "puss", "puts",
    "quaff", "quartz", "queens", "queest", "quern",
    "querns", "quest", "queue", "quiesce", "quiff",
    "raff", "ramass", "rasp", "raw", "rays",
    "recess", "reef", "reenge", "reese", "reest",
    "ref", "refers", "refs", "refuse", "renege",
    "repress", "reree", "res", "resee", "resene",
    "resp", "rest", "restes", "restress", "rifeness",
    "riff", "risp", "riss", "rist", "roar",
    "roars", "roast", "roof", "room", "rooms",
    "roost", "root", "rosa", "rose", "ross",
    "row", "rows", "ruff", "runs", "russ",
    "rust", "samara", "samsara", "sara", "sarna",
    "sass", "saw", "says", "secesh", "see",
    "seem", "seems", "sees", "semese", "serene",
    "serer", "sess", "sexern", "sienese", "sims",
    "sins", "siss", "sist", "sofa", "sons",
    "soon", "sore", "sores", "sorn", "sorosis",
    "sorts", "soss", "suff", "sureness", "surf",
    "swiss", "sworn", "sys", "tamara", "tanagra",
    "tarasc", "tariff", "tarn", "tarns", "tarr",
    "tarsus", "tass", "taxi", "teens", "teest",
    "teff", "tengere", "tense", "tepee", "term",
    "termer", "termes", "terms", "tern", "terne",
    "terns", "tess", "test", "teste", "testee",
    "testes", "tex", "texts", "tharm", "thats",
    "therese", "therm", "therms", "theses", "theseus",
    "thirst", "this", "thisn", "thongs", "thorn",
    "thorns", "those", "thurm", "thyestes", "tierer",
    "tiff", "tips", "tirr", "toast", "toff",
    "tons", "tops", "tore", "tores", "torn",
    "toss", "tost", "town", "towns", "toxosis",
    "traps", "trass", "tree", "trees", "tress",
    "trest", "trips", "trist", "troop", "troops",
    "trueness", "truff", "truss", "trust", "tuff",
    "turm", "turn", "turns", "turps", "turr",
    "turwar", "tyrr", "urn", "urns", "usa",
    "usr", "ust", "varna", "vary", "vast",
    "vermes", "vern", "verse", "verses", "verst",
    "vespers", "vest", "vestee", "virus", "waff",
    "war", "wars", "was", "wax", "whew",
    "wirr", "wiss", "won", "worm", "worms",
    "worn", "worst", "wow", "wraw", "wrong",
    "wuss", "xanax", "xerox", "yengee",
];

/// English spellings that a user can reach by doubling a Telex operator to
/// escape it, for example `serrvice` → `service`. Ordinary English words with
/// real doubled letters still use the literal fallback above.
const ESCAPED_WORDS: &[&str] = &[
    "coffee",
    "cooperation",
    "cooperate",
    "correct",
    "correction",
    "current",
    "different",
    "difference",
    "effect",
    "effective",
    "message",
    "messages",
    "office",
    "offices",
    "offer",
    "offered",
    "offering",
    "offers",
    "official",
    "officially",
    "officials",
    "press",
    "process",
    "professional",
    "professor",
    "service",
    "services",
    "serve",
    "served",
    "server",
    "servers",
    "serves",
    "serving",
    "success",
    "successful",
    "suffer",
    "sufficient",
    "traffic",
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

/// Whether `word` is a common English spelling that can be reached by
/// collapsing one repeated Telex operator key.
pub fn is_escaped_english(word: &str) -> bool {
    word.len() <= MAX_WORD_LEN
        && word.is_ascii()
        && ESCAPED_WORDS
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(word))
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
            "data", "tense", "dense", "chore", "chores", "perf", "perfs", "lenses", "cheer",
            "bury", "liar", "loser", "moron", "niece", "pasta", "verse", "vary", "rays", "ore",
            "bore", "tore", "sore", "pore", "lore", "boar", "booze", "bosom", "boxer", "gown",
            "pawn", "whew", "diff", "dist", "misc", "refs", "param", "params",
        ] {
            assert!(is_english(word), "{word} should be English");
        }
        // Group 2: cluster collisions. A Vietnamese typist may press the tone
        // key before the final consonant (`carm` -> `cảm`), so this shape is
        // ambiguous and must be decided by the list, not by a spelling rule.
        for word in [
            "best", "test", "rest", "nest", "lest", "pest", "vest", "chest", "quest", "list",
            "last", "lost", "most", "must", "post", "cost", "host", "past", "cast", "corn",
            "turn", "arm", "harm", "dust", "burst", "thirst", "worst", "trust", "charts",
            "parts", "ports", "sorts", "texts", "gifts",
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

    #[test]
    fn detects_repeated_operator_english_spellings() {
        for word in [
            "service",
            "services",
            "server",
            "press",
            "offer",
            "office",
            "message",
            "coffee",
            "cooperation",
            "Service",
        ] {
            assert!(is_escaped_english(word), "{word} should be escaped English");
        }
        for word in ["servie", "pres", "mesage", "ofice", "cofee", "ñ"] {
            assert!(
                !is_escaped_english(word),
                "{word} should not be escaped English"
            );
        }
    }
}
