//
// jja: swiss army knife for chess file formats
// src/access.rs: Accessible text for blind and visually impaired players
//
// Copyright (c) 2026 Ali Polatel <alip@chesswob.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessible text for blind and visually impaired players.
//!
//! Games are written as plain text which reads well with a screen reader, a braille display or
//! text-to-speech, in one of two formats:
//!
//! - Accessible text, `foo.LANG.txt`, in English (`en`), German (`de`) or Turkish (`tr`). Moves
//!   are written in words, e.g. `Knight takes Echo 5, check`, one full move per line. The files
//!   are spoken with the spelling alphabet of the language: the NATO alphabet in English
//!   (Alpha Bravo Charlie Delta Echo Foxtrot Golf Hotel), the names of the FIDE Laws of Chess,
//!   appendix D.2.1, in German (Anna Bella Cäsar David Eva Felix Gustav Hector), and the
//!   Turkish spelling alphabet, TDK/TS 13148, in Turkish (Adana Bolu Ceyhan Denizli Edirne
//!   Fatsa Giresun Hatay). Comments and variations are framed by start and end markers, e.g.
//!   `Comment:` and `End of comment.`, NAGs and the commands in comments, e.g. coloured squares
//!   and arrows `[%csl]` and `[%cal]`, are written in words, so no information is lost.
//! - Blind Game Notation, `foo.bgn`, developed in 2022 by FIDE Master Kevin Bachler with
//!   members of the US Blind Chess Association. Moves are written in SAN, one full move per
//!   line. Comments start with `| ` and end with a line `||`, variations are labeled `A`, `B`,
//!   nested variations `A1`, `A2`.

use std::{
    error::Error,
    fmt::{self, Display, Formatter},
    path::Path,
};

use shakmaty::{
    san::{San, SanPlus, Suffix},
    CastlingMode, CastlingSide, Chess, Color, EnPassantMode, File, Piece, Position, Rank, Role,
    Square,
};

use crate::{
    game::{Game, GameDate, GameLine, GameResult, PgnError},
    tr,
};

/// Language of accessible text.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Language {
    /// English, `en`.
    English,
    /// German, `de`.
    German,
    /// Turkish, `tr`.
    Turkish,
}

/// All supported languages in the order of their documentation.
pub const LANGUAGES: [Language; 3] = [Language::English, Language::German, Language::Turkish];

impl Language {
    /// Returns the language with the given ISO 639-1 code, e.g. `en`, ignoring case.
    pub fn from_code(code: &str) -> Option<Self> {
        LANGUAGES
            .into_iter()
            .find(|language| language.code().eq_ignore_ascii_case(code))
    }

    /// Returns the language of a locale, e.g. `de_DE.UTF-8` or `tr-TR`.
    pub fn from_locale(locale: &str) -> Option<Self> {
        let code = locale
            .split(['_', '-', '.', '@'])
            .next()
            .unwrap_or_default();
        Self::from_code(code)
    }

    /// Returns the ISO 639-1 code of the language.
    pub fn code(&self) -> &'static str {
        match self {
            Language::English => "en",
            Language::German => "de",
            Language::Turkish => "tr",
        }
    }

    /// Returns the words of the language.
    fn words(&self) -> &'static Words {
        match self {
            Language::English => &ENGLISH,
            Language::German => &GERMAN,
            Language::Turkish => &TURKISH,
        }
    }
}

/// An error which may occur when the language of an accessible text file is determined.
#[derive(Debug, PartialEq, Eq)]
pub enum LanguageError {
    /// The language code in the file name is not supported.
    UnsupportedCode(String),
    /// The language of the system locale is not supported.
    UnsupportedLocale(String),
    /// The system locale could not be determined.
    NoLocale,
}

impl Display for LanguageError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            LanguageError::UnsupportedCode(code) => write!(
                f,
                "{}",
                tr!(
                    "Unsupported language `{}' for accessible text, expected one of en, de and tr.",
                    code
                )
            ),
            LanguageError::UnsupportedLocale(locale) => write!(
                f,
                "{}",
                tr!("Unsupported system language `{}' for accessible text, expected one of en, de and tr. Use an output file name like foo.en.txt to choose the language.", locale)
            ),
            LanguageError::NoLocale => write!(
                f,
                "{}",
                tr!("Failed to determine the system language for accessible text. Use an output file name like foo.en.txt to choose the language.")
            ),
        }
    }
}

impl Error for LanguageError {}

/// Returns the language of an accessible text file.
///
/// The language is the extension before `.txt`, e.g. `foo.de.txt` is German. Without such an
/// extension, e.g. `foo.txt`, the language of the system locale is used.
pub fn text_language(path: &Path) -> Result<Language, LanguageError> {
    text_language_with_locale(path, sys_locale::get_locale())
}

/// Returns the language of an accessible text file using the given system locale.
pub fn text_language_with_locale(
    path: &Path,
    locale: Option<String>,
) -> Result<Language, LanguageError> {
    let code = path
        .file_stem()
        .map(Path::new)
        .and_then(Path::extension)
        .map(|code| code.to_string_lossy().into_owned());
    if let Some(code) = code {
        return Language::from_code(&code).ok_or(LanguageError::UnsupportedCode(code));
    }
    let locale = locale.ok_or(LanguageError::NoLocale)?;
    Language::from_locale(&locale).ok_or(LanguageError::UnsupportedLocale(locale))
}

/// Format of an accessible game file.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TextFormat {
    /// Accessible text in the given language, `foo.LANG.txt`.
    Text(Language),
    /// Blind Game Notation, `foo.bgn`.
    Bgn,
}

/// All supported formats: accessible text in the order of `LANGUAGES`, then Blind Game
/// Notation.
pub const TEXT_FORMATS: [TextFormat; 4] = [
    TextFormat::Text(Language::English),
    TextFormat::Text(Language::German),
    TextFormat::Text(Language::Turkish),
    TextFormat::Bgn,
];

impl TextFormat {
    /// Returns the format with the given code, see `TextFormat::code`, ignoring case.
    pub fn from_code(code: &str) -> Option<Self> {
        TEXT_FORMATS
            .into_iter()
            .find(|format| format.code().eq_ignore_ascii_case(code))
    }

    /// Returns the code of the format: the language code for accessible text, e.g. `en`,
    /// and `bgn` for Blind Game Notation.
    pub fn code(&self) -> &'static str {
        match self {
            TextFormat::Text(language) => language.code(),
            TextFormat::Bgn => "bgn",
        }
    }

    /// Returns the file extension of the format, e.g. `en.txt` or `bgn`.
    pub fn extension(&self) -> String {
        match self {
            TextFormat::Text(language) => format!("{}.txt", language.code()),
            TextFormat::Bgn => "bgn".to_string(),
        }
    }

    /// Converts a game into this format, `number` is the number of the game in its file.
    pub fn write(&self, game: &Game, number: u64) -> Result<String, PgnError> {
        match self {
            TextFormat::Text(language) => game_to_text(game, number, *language),
            TextFormat::Bgn => game_to_bgn(game, number),
        }
    }
}

/// Words of a language.
struct Words {
    /// Spoken names of the files `a` to `h`.
    files: [&'static str; 8],
    /// Names of the pieces in the order king, queen, rook, bishop, knight, pawn.
    pieces: [&'static str; 6],
    /// Plural names of the pieces in the same order.
    plurals: [&'static str; 6],
    /// Promotion to queen, rook, bishop and knight.
    promotions: [&'static str; 4],
    /// Word for a capture.
    takes: &'static str,
    /// Word for check.
    check: &'static str,
    /// Word for checkmate.
    checkmate: &'static str,
    /// Word for an en passant capture.
    en_passant: &'static str,
    /// Kingside castling.
    short_castling: &'static str,
    /// Queenside castling.
    long_castling: &'static str,
    /// A null move.
    null_move: &'static str,
    /// White.
    white: &'static str,
    /// Black.
    black: &'static str,
    /// Template of the start of a game, `{}` is the number of the game.
    game: &'static str,
    /// Template of the end of a game, `{}` is the number of the game.
    end_of_game: &'static str,
    /// Label of the Event tag.
    event: &'static str,
    /// Label of the Site tag.
    site: &'static str,
    /// Label of the Date tag.
    date: &'static str,
    /// Label of the Round tag.
    round: &'static str,
    /// Label of the opening, the Opening and Variation tags.
    opening: &'static str,
    /// Label of the Annotator tag.
    annotator: &'static str,
    /// Label of the result.
    result: &'static str,
    /// Label of the number of moves.
    moves: &'static str,
    /// Label of the variant.
    variant: &'static str,
    /// Names of the results in the order white wins, black wins, draw.
    results: [&'static str; 3],
    /// Names of the months.
    months: [&'static str; 12],
    /// Template of a date, `{d}` is the day, `{m}` is the month, `{y}` is the year.
    full_date: &'static str,
    /// Title of the start position.
    start_position: &'static str,
    /// Label of the white pieces.
    white_pieces: &'static str,
    /// Label of the black pieces.
    black_pieces: &'static str,
    /// Templates of the side to move, White and Black, `{}` is the move number.
    to_move: [&'static str; 2],
    /// Label of the castling rights.
    castling: &'static str,
    /// Kingside castling right.
    short: &'static str,
    /// Queenside castling right.
    long: &'static str,
    /// Label of the en passant square.
    en_passant_square: &'static str,
    /// Start of a comment.
    comment: &'static str,
    /// End of a comment.
    end_of_comment: &'static str,
    /// Template of the start of a variation, `{}` is the label of the variation.
    variation: &'static str,
    /// Template of the end of a variation, `{}` is the label of the variation.
    end_of_variation: &'static str,
    /// Template of the label of a nested variation, `{n}` is the number, `{d}` the depth.
    level: &'static str,
    /// Words of the commands in comments, e.g. `[%clk 1:30:00]`.
    commands: CommandWords,
    /// Decimal separator.
    decimal: char,
    /// Wording of the NAGs, sorted by NAG.
    nags: &'static [(u8, &'static str)],
    /// Template of an unknown NAG, `{}` is its number.
    unknown_nag: &'static str,
}

const ENGLISH: Words = Words {
    files: [
        "Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel",
    ],
    pieces: ["King", "Queen", "Rook", "Bishop", "Knight", "Pawn"],
    plurals: ["Kings", "Queens", "Rooks", "Bishops", "Knights", "Pawns"],
    promotions: [
        "promotes to Queen",
        "promotes to Rook",
        "promotes to Bishop",
        "promotes to Knight",
    ],
    takes: "takes",
    check: "check",
    checkmate: "checkmate",
    en_passant: "en passant",
    short_castling: "Short castling",
    long_castling: "Long castling",
    null_move: "Null move",
    white: "White",
    black: "Black",
    game: "Game {}.",
    end_of_game: "End of game {}.",
    event: "Event",
    site: "Site",
    date: "Date",
    round: "Round",
    opening: "Opening",
    annotator: "Annotator",
    result: "Result",
    moves: "Moves",
    variant: "Variant",
    results: ["White wins", "Black wins", "Draw"],
    months: [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
    full_date: "{d} {m} {y}",
    start_position: "Start position:",
    white_pieces: "White pieces",
    black_pieces: "Black pieces",
    to_move: ["Move {}, White to move.", "Move {}, Black to move."],
    castling: "Castling",
    short: "short",
    long: "long",
    en_passant_square: "En passant",
    comment: "Comment:",
    end_of_comment: "End of comment.",
    variation: "Variation {}.",
    end_of_variation: "End of variation {}.",
    level: "{n}, level {d}",
    commands: CommandWords {
        marked_squares: "Marked squares",
        arrows: "Arrows",
        framed_squares: "Framed squares",
        circles: "Circles",
        disks: "Disks",
        text_mark: "Character {}",
        unknown_color: "colour {}",
        arrow: "from {a} to {b}",
        colors: [
            "red",
            "green",
            "yellow",
            "blue",
            "orange",
            "purple",
            "white",
            "black",
            "dark blue",
        ],
        time_left: "Time left",
        move_time: "Time for the move",
        game_time: "Total time used",
        mechanical_clock: "Mechanical clock",
        evaluation: "Evaluation",
        depth: "depth",
        mate: ["mate in {} for White", "mate in {} for Black"],
        training_question: "Training question",
        hint: "Hint",
        answer: "Answer",
        points: ["point", "points"],
        medals: "Medals",
        medal_names: [
            "best game",
            "decided tournament",
            "model game (opening plan)",
            "novelty",
            "pawn structure",
            "strategy",
            "tactics",
            "with attack",
            "sacrifice",
            "defense",
            "material",
            "piece play",
            "endgame",
            "tactical blunder",
            "strategical blunder",
            "user",
        ],
        current_move: "Current move in PocketBook Chess.",
        command: "Command {}",
    },
    decimal: '.',
    nags: &NAGS_ENGLISH,
    unknown_nag: "annotation {}",
};

const GERMAN: Words = Words {
    files: [
        "Anna", "Bella", "Cäsar", "David", "Eva", "Felix", "Gustav", "Hector",
    ],
    pieces: ["König", "Dame", "Turm", "Läufer", "Springer", "Bauer"],
    plurals: ["Könige", "Damen", "Türme", "Läufer", "Springer", "Bauern"],
    promotions: [
        "Umwandlung in Dame",
        "Umwandlung in Turm",
        "Umwandlung in Läufer",
        "Umwandlung in Springer",
    ],
    takes: "schlägt",
    check: "Schach",
    checkmate: "Schachmatt",
    en_passant: "en passant",
    short_castling: "Kurze Rochade",
    long_castling: "Lange Rochade",
    null_move: "Nullzug",
    white: "Weiss",
    black: "Schwarz",
    game: "Partie {}.",
    end_of_game: "Ende der Partie {}.",
    event: "Turnier",
    site: "Ort",
    date: "Datum",
    round: "Runde",
    opening: "Eröffnung",
    annotator: "Kommentator",
    result: "Ergebnis",
    moves: "Züge",
    variant: "Spielart",
    results: ["Weiss gewinnt", "Schwarz gewinnt", "Remis"],
    months: [
        "Januar",
        "Februar",
        "März",
        "April",
        "Mai",
        "Juni",
        "Juli",
        "August",
        "September",
        "Oktober",
        "November",
        "Dezember",
    ],
    full_date: "{d}. {m} {y}",
    start_position: "Ausgangsstellung:",
    white_pieces: "Weisse Figuren",
    black_pieces: "Schwarze Figuren",
    to_move: ["Zug {}, Weiss am Zug.", "Zug {}, Schwarz am Zug."],
    castling: "Rochade",
    short: "kurz",
    long: "lang",
    en_passant_square: "En passant",
    comment: "Kommentar:",
    end_of_comment: "Ende des Kommentars.",
    variation: "Variante {}.",
    end_of_variation: "Ende der Variante {}.",
    level: "{n}, Ebene {d}",
    commands: CommandWords {
        marked_squares: "Markierte Felder",
        arrows: "Pfeile",
        framed_squares: "Umrandete Felder",
        circles: "Kreise",
        disks: "Scheiben",
        text_mark: "Zeichen {}",
        unknown_color: "Farbe {}",
        arrow: "von {a} nach {b}",
        colors: [
            "rot",
            "grün",
            "gelb",
            "blau",
            "orange",
            "lila",
            "weiß",
            "schwarz",
            "dunkelblau",
        ],
        time_left: "Restzeit",
        move_time: "Bedenkzeit für den Zug",
        game_time: "Insgesamt verbrauchte Zeit",
        mechanical_clock: "Mechanische Uhr",
        evaluation: "Bewertung",
        depth: "Tiefe",
        mate: ["Matt in {} für Weiss", "Matt in {} für Schwarz"],
        training_question: "Trainingsfrage",
        hint: "Hinweis",
        answer: "Antwort",
        points: ["Punkt", "Punkte"],
        medals: "Medaillen",
        medal_names: [
            "beste Partie",
            "turnierentscheidende Partie",
            "Musterpartie (Eröffnungsplan)",
            "Neuerung",
            "Bauernstruktur",
            "Strategie",
            "Taktik",
            "mit Angriff",
            "Opfer",
            "Verteidigung",
            "Material",
            "Figurenspiel",
            "Endspiel",
            "taktischer Fehler",
            "strategischer Fehler",
            "Benutzer",
        ],
        current_move: "Aktueller Zug in PocketBook Chess.",
        command: "Befehl {}",
    },
    decimal: ',',
    nags: &NAGS_GERMAN,
    unknown_nag: "Anmerkung {}",
};

const TURKISH: Words = Words {
    files: [
        "Adana", "Bolu", "Ceyhan", "Denizli", "Edirne", "Fatsa", "Giresun", "Hatay",
    ],
    pieces: ["Şah", "Vezir", "Kale", "Fil", "At", "Piyon"],
    plurals: [
        "Şahlar", "Vezirler", "Kaleler", "Filler", "Atlar", "Piyonlar",
    ],
    promotions: ["vezire terfi", "kaleye terfi", "file terfi", "ata terfi"],
    takes: "alır",
    check: "şah",
    checkmate: "şah mat",
    en_passant: "geçerken alma",
    short_castling: "Kısa rok",
    long_castling: "Uzun rok",
    null_move: "Boş hamle",
    white: "Beyaz",
    black: "Siyah",
    game: "Oyun {}.",
    end_of_game: "Oyun {} bitti.",
    event: "Turnuva",
    site: "Yer",
    date: "Tarih",
    round: "Tur",
    opening: "Açılış",
    annotator: "Yorumcu",
    result: "Sonuç",
    moves: "Hamle sayısı",
    variant: "Oyun türü",
    results: ["Beyaz kazanır", "Siyah kazanır", "Berabere"],
    months: [
        "Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim",
        "Kasım", "Aralık",
    ],
    full_date: "{d} {m} {y}",
    start_position: "Başlangıç konumu:",
    white_pieces: "Beyaz taşlar",
    black_pieces: "Siyah taşlar",
    to_move: [
        "Hamle {}, hamle sırası beyazda.",
        "Hamle {}, hamle sırası siyahta.",
    ],
    castling: "Rok",
    short: "kısa",
    long: "uzun",
    en_passant_square: "Geçerken alma",
    comment: "Yorum:",
    end_of_comment: "Yorum bitti.",
    variation: "Varyant {}.",
    end_of_variation: "Varyant {} bitti.",
    level: "{n}, seviye {d}",
    commands: CommandWords {
        marked_squares: "İşaretli kareler",
        arrows: "Oklar",
        framed_squares: "Çerçeveli kareler",
        circles: "Daireler",
        disks: "Diskler",
        text_mark: "{} işareti",
        unknown_color: "{} rengi",
        arrow: "{a} karesinden {b} karesine",
        colors: [
            "kırmızı",
            "yeşil",
            "sarı",
            "mavi",
            "turuncu",
            "mor",
            "beyaz",
            "siyah",
            "lacivert",
        ],
        time_left: "Kalan süre",
        move_time: "Hamle için kullanılan süre",
        game_time: "Toplam kullanılan süre",
        mechanical_clock: "Mekanik saat",
        evaluation: "Değerlendirme",
        depth: "derinlik",
        mate: ["Beyaz için {} hamlede mat", "Siyah için {} hamlede mat"],
        training_question: "Eğitim sorusu",
        hint: "İpucu",
        answer: "Cevap",
        points: ["puan", "puan"],
        medals: "Madalyalar",
        medal_names: [
            "en iyi oyun",
            "turnuvayı belirleyen oyun",
            "örnek oyun (açılış planı)",
            "yenilik",
            "piyon yapısı",
            "strateji",
            "taktik",
            "saldırılı",
            "fedalı",
            "savunma",
            "malzeme",
            "taş oyunu",
            "oyun sonu",
            "taktik hata",
            "stratejik hata",
            "kullanıcı",
        ],
        current_move: "PocketBook Chess'te geçerli hamle.",
        command: "Komut {}",
    },
    decimal: ',',
    nags: &NAGS_TURKISH,
    unknown_nag: "işaret {}",
};

/// Words of the commands in comments.
struct CommandWords {
    /// Label of the coloured squares, `[%csl]`.
    marked_squares: &'static str,
    /// Label of the coloured arrows, `[%cal]`.
    arrows: &'static str,
    /// Label of the framed squares, `square` of `[%draw]`.
    framed_squares: &'static str,
    /// Label of the circles, `circle` of `[%draw]`.
    circles: &'static str,
    /// Label of the disks, `disk` of `[%draw]`.
    disks: &'static str,
    /// Template of a character on squares, `[%draw !,e4,red]`, `{}` is the character.
    text_mark: &'static str,
    /// Template of a colour letter without a known name, `{}` is the letter.
    unknown_color: &'static str,
    /// Template of an arrow, `{a}` is the origin, `{b}` the target square.
    arrow: &'static str,
    /// Names of the colours in the order red, green, yellow, blue, orange, purple, white,
    /// black, dark blue.
    colors: [&'static str; 9],
    /// Label of the clock time, `[%clk]`.
    time_left: &'static str,
    /// Label of the time used for a move, `[%emt]`.
    move_time: &'static str,
    /// Label of the total time used, `[%egt]`.
    game_time: &'static str,
    /// Label of the time of a mechanical clock, `[%mct]`.
    mechanical_clock: &'static str,
    /// Label of an evaluation, `[%eval]`.
    evaluation: &'static str,
    /// Depth of an evaluation.
    depth: &'static str,
    /// Templates of a mate for White and for Black, `{}` is the number of moves.
    mate: [&'static str; 2],
    /// Label of a training question, `[%tqu]`.
    training_question: &'static str,
    /// Label of a hint of a training question.
    hint: &'static str,
    /// Label of an answer of a training question.
    answer: &'static str,
    /// Point, singular and plural.
    points: [&'static str; 2],
    /// Label of the medals, `[%mdl]`.
    medals: &'static str,
    /// Names of the `ChessBase` medals, bits 0 to 15.
    medal_names: [&'static str; 16],
    /// The current move of a `PocketBook` Chess database, `[%pbcur]`.
    current_move: &'static str,
    /// Template of an unknown command, `{}` is its name.
    command: &'static str,
}

/// Wording of the NAGs in English: the system of signs of Chess Informant for the NAGs it has a
/// sign for, the PGN standard for the others. NAGs above 146 are the extensions of Scid.
const NAGS_ENGLISH: [(u8, &str); 163] = [
    (1, "a very good move"),
    (2, "a mistake"),
    (3, "an excellent move"),
    (4, "a blunder"),
    (5, "a move deserving attention"),
    (6, "a dubious move"),
    (7, "forced move"),
    (8, "only move"),
    (9, "worst move"),
    (10, "even"),
    (11, "equal chances, quiet position"),
    (12, "equal chances, active position"),
    (13, "unclear"),
    (14, "white stands slightly better"),
    (15, "black stands slightly better"),
    (16, "white has the upper hand"),
    (17, "black has the upper hand"),
    (18, "white has a decisive advantage"),
    (19, "black has a decisive advantage"),
    (20, "White has a crushing advantage"),
    (21, "Black has a crushing advantage"),
    (22, "White is in zugzwang"),
    (23, "Black is in zugzwang"),
    (24, "White has a slight space advantage"),
    (25, "Black has a slight space advantage"),
    (26, "White has a moderate space advantage"),
    (27, "Black has a moderate space advantage"),
    (28, "White has a decisive space advantage"),
    (29, "Black has a decisive space advantage"),
    (30, "White has a slight time (development) advantage"),
    (31, "Black has a slight time (development) advantage"),
    (32, "White has a moderate time (development) advantage"),
    (33, "Black has a moderate time (development) advantage"),
    (34, "White has a decisive time (development) advantage"),
    (35, "Black has a decisive time (development) advantage"),
    (36, "White has the initiative"),
    (37, "Black has the initiative"),
    (38, "White has a lasting initiative"),
    (39, "Black has a lasting initiative"),
    (40, "White has the attack"),
    (41, "Black has the attack"),
    (
        42,
        "White has insufficient compensation for material deficit",
    ),
    (
        43,
        "Black has insufficient compensation for material deficit",
    ),
    (44, "White has sufficient compensation for material deficit"),
    (45, "Black has sufficient compensation for material deficit"),
    (
        46,
        "White has more than adequate compensation for material deficit",
    ),
    (
        47,
        "Black has more than adequate compensation for material deficit",
    ),
    (48, "White has a slight center control advantage"),
    (49, "Black has a slight center control advantage"),
    (50, "White has a moderate center control advantage"),
    (51, "Black has a moderate center control advantage"),
    (52, "White has a decisive center control advantage"),
    (53, "Black has a decisive center control advantage"),
    (54, "White has a slight kingside control advantage"),
    (55, "Black has a slight kingside control advantage"),
    (56, "White has a moderate kingside control advantage"),
    (57, "Black has a moderate kingside control advantage"),
    (58, "White has a decisive kingside control advantage"),
    (59, "Black has a decisive kingside control advantage"),
    (60, "White has a slight queenside control advantage"),
    (61, "Black has a slight queenside control advantage"),
    (62, "White has a moderate queenside control advantage"),
    (63, "Black has a moderate queenside control advantage"),
    (64, "White has a decisive queenside control advantage"),
    (65, "Black has a decisive queenside control advantage"),
    (66, "White has a vulnerable first rank"),
    (67, "Black has a vulnerable first rank"),
    (68, "White has a well protected first rank"),
    (69, "Black has a well protected first rank"),
    (70, "White has a poorly protected king"),
    (71, "Black has a poorly protected king"),
    (72, "White has a well protected king"),
    (73, "Black has a well protected king"),
    (74, "White has a poorly placed king"),
    (75, "Black has a poorly placed king"),
    (76, "White has a well placed king"),
    (77, "Black has a well placed king"),
    (78, "White has a very weak pawn structure"),
    (79, "Black has a very weak pawn structure"),
    (80, "White has a moderately weak pawn structure"),
    (81, "Black has a moderately weak pawn structure"),
    (82, "White has a moderately strong pawn structure"),
    (83, "Black has a moderately strong pawn structure"),
    (84, "White has a very strong pawn structure"),
    (85, "Black has a very strong pawn structure"),
    (86, "White has poor knight placement"),
    (87, "Black has poor knight placement"),
    (88, "White has good knight placement"),
    (89, "Black has good knight placement"),
    (90, "White has poor bishop placement"),
    (91, "Black has poor bishop placement"),
    (92, "White has good bishop placement"),
    (93, "Black has good bishop placement"),
    (94, "White has poor rook placement"),
    (95, "Black has poor rook placement"),
    (96, "White has good rook placement"),
    (97, "Black has good rook placement"),
    (98, "White has poor queen placement"),
    (99, "Black has poor queen placement"),
    (100, "White has good queen placement"),
    (101, "Black has good queen placement"),
    (102, "White has poor piece coordination"),
    (103, "Black has poor piece coordination"),
    (104, "White has good piece coordination"),
    (105, "Black has good piece coordination"),
    (106, "White has played the opening very poorly"),
    (107, "Black has played the opening very poorly"),
    (108, "White has played the opening poorly"),
    (109, "Black has played the opening poorly"),
    (110, "White has played the opening well"),
    (111, "Black has played the opening well"),
    (112, "White has played the opening very well"),
    (113, "Black has played the opening very well"),
    (114, "White has played the middlegame very poorly"),
    (115, "Black has played the middlegame very poorly"),
    (116, "White has played the middlegame poorly"),
    (117, "Black has played the middlegame poorly"),
    (118, "White has played the middlegame well"),
    (119, "Black has played the middlegame well"),
    (120, "White has played the middlegame very well"),
    (121, "Black has played the middlegame very well"),
    (122, "White has played the ending very poorly"),
    (123, "Black has played the ending very poorly"),
    (124, "White has played the ending poorly"),
    (125, "Black has played the ending poorly"),
    (126, "White has played the ending well"),
    (127, "Black has played the ending well"),
    (128, "White has played the ending very well"),
    (129, "Black has played the ending very well"),
    (130, "White has slight counterplay"),
    (131, "Black has slight counterplay"),
    (132, "White has moderate counterplay"),
    (133, "Black has moderate counterplay"),
    (134, "White has decisive counterplay"),
    (135, "Black has decisive counterplay"),
    (136, "White has moderate time control pressure"),
    (137, "Black has moderate time control pressure"),
    (138, "White has severe time control pressure"),
    (139, "Black has severe time control pressure"),
    (140, "with the idea"),
    (141, "aimed against"),
    (142, "better is"),
    (143, "worse is"),
    (144, "equivalent is"),
    (145, "editorial comment"),
    (146, "a novelty"),
    (147, "weak point"),
    (148, "ending"),
    (149, "file"),
    (150, "diagonal"),
    (151, "pair of bishops"),
    (153, "bishops of opposite color"),
    (154, "bishops of the same color"),
    (190, "etc"),
    (191, "double pawns"),
    (192, "separated pawns"),
    (193, "united pawns"),
    (210, "see"),
    (211, "mate"),
    (212, "passed pawn"),
    (213, "advantage in number of pawns"),
    (214, "with"),
    (215, "without"),
];

/// Wording of the NAGs in German, see `NAGS_ENGLISH`.
const NAGS_GERMAN: [(u8, &str); 163] = [
    (1, "ein sehr guter Zug"),
    (2, "ein schwacher Zug"),
    (3, "ein ausgezeichneter Zug"),
    (4, "ein grober Fehler"),
    (5, "ein beachtenswerter Zug"),
    (6, "ein Zug von zweifelhaftem Wert"),
    (7, "erzwungener Zug"),
    (8, "der einzig spielbare Zug"),
    (9, "schlechtester Zug"),
    (10, "ausgeglichen"),
    (11, "gleiche Chancen, ruhige Stellung"),
    (12, "gleiche Chancen, aktive Stellung"),
    (13, "unklar"),
    (14, "Weiss steht etwas besser"),
    (15, "Schwarz steht etwas besser"),
    (16, "Weiss steht besser"),
    (17, "Schwarz steht besser"),
    (18, "Weiss hat entscheidenden Vorteil"),
    (19, "Schwarz hat entscheidenden Vorteil"),
    (20, "Weiss hat einen vernichtenden Vorteil"),
    (21, "Schwarz hat einen vernichtenden Vorteil"),
    (22, "Weiss ist in Zugzwang"),
    (23, "Schwarz ist in Zugzwang"),
    (24, "Weiss hat einen leichten Raumvorteil"),
    (25, "Schwarz hat einen leichten Raumvorteil"),
    (26, "Weiss hat einen mäßigen Raumvorteil"),
    (27, "Schwarz hat einen mäßigen Raumvorteil"),
    (28, "Weiss hat einen entscheidenden Raumvorteil"),
    (29, "Schwarz hat einen entscheidenden Raumvorteil"),
    (30, "Weiss hat einen leichten Entwicklungsvorsprung"),
    (31, "Schwarz hat einen leichten Entwicklungsvorsprung"),
    (32, "Weiss hat einen mäßigen Entwicklungsvorsprung"),
    (33, "Schwarz hat einen mäßigen Entwicklungsvorsprung"),
    (34, "Weiss hat einen entscheidenden Entwicklungsvorsprung"),
    (35, "Schwarz hat einen entscheidenden Entwicklungsvorsprung"),
    (36, "Weiss hat die Initiative"),
    (37, "Schwarz hat die Initiative"),
    (38, "Weiss hat eine anhaltende Initiative"),
    (39, "Schwarz hat eine anhaltende Initiative"),
    (40, "Weiss hat den Angriff"),
    (41, "Schwarz hat den Angriff"),
    (
        42,
        "Weiss hat unzureichende Kompensation für den materiellen Nachteil",
    ),
    (
        43,
        "Schwarz hat unzureichende Kompensation für den materiellen Nachteil",
    ),
    (
        44,
        "Weiss hat ausreichende Kompensation für den materiellen Nachteil",
    ),
    (
        45,
        "Schwarz hat ausreichende Kompensation für den materiellen Nachteil",
    ),
    (
        46,
        "Weiss hat mehr als ausreichende Kompensation für den materiellen Nachteil",
    ),
    (
        47,
        "Schwarz hat mehr als ausreichende Kompensation für den materiellen Nachteil",
    ),
    (
        48,
        "Weiss hat einen leichten Vorteil in der Kontrolle des Zentrums",
    ),
    (
        49,
        "Schwarz hat einen leichten Vorteil in der Kontrolle des Zentrums",
    ),
    (
        50,
        "Weiss hat einen mäßigen Vorteil in der Kontrolle des Zentrums",
    ),
    (
        51,
        "Schwarz hat einen mäßigen Vorteil in der Kontrolle des Zentrums",
    ),
    (
        52,
        "Weiss hat einen entscheidenden Vorteil in der Kontrolle des Zentrums",
    ),
    (
        53,
        "Schwarz hat einen entscheidenden Vorteil in der Kontrolle des Zentrums",
    ),
    (
        54,
        "Weiss hat einen leichten Vorteil in der Kontrolle des Königsflügels",
    ),
    (
        55,
        "Schwarz hat einen leichten Vorteil in der Kontrolle des Königsflügels",
    ),
    (
        56,
        "Weiss hat einen mäßigen Vorteil in der Kontrolle des Königsflügels",
    ),
    (
        57,
        "Schwarz hat einen mäßigen Vorteil in der Kontrolle des Königsflügels",
    ),
    (
        58,
        "Weiss hat einen entscheidenden Vorteil in der Kontrolle des Königsflügels",
    ),
    (
        59,
        "Schwarz hat einen entscheidenden Vorteil in der Kontrolle des Königsflügels",
    ),
    (
        60,
        "Weiss hat einen leichten Vorteil in der Kontrolle des Damenflügels",
    ),
    (
        61,
        "Schwarz hat einen leichten Vorteil in der Kontrolle des Damenflügels",
    ),
    (
        62,
        "Weiss hat einen mäßigen Vorteil in der Kontrolle des Damenflügels",
    ),
    (
        63,
        "Schwarz hat einen mäßigen Vorteil in der Kontrolle des Damenflügels",
    ),
    (
        64,
        "Weiss hat einen entscheidenden Vorteil in der Kontrolle des Damenflügels",
    ),
    (
        65,
        "Schwarz hat einen entscheidenden Vorteil in der Kontrolle des Damenflügels",
    ),
    (66, "Weiss hat eine anfällige Grundreihe"),
    (67, "Schwarz hat eine anfällige Grundreihe"),
    (68, "Weiss hat eine gut geschützte Grundreihe"),
    (69, "Schwarz hat eine gut geschützte Grundreihe"),
    (70, "Weiss hat einen schlecht geschützten König"),
    (71, "Schwarz hat einen schlecht geschützten König"),
    (72, "Weiss hat einen gut geschützten König"),
    (73, "Schwarz hat einen gut geschützten König"),
    (74, "Weiss hat einen schlecht stehenden König"),
    (75, "Schwarz hat einen schlecht stehenden König"),
    (76, "Weiss hat einen gut stehenden König"),
    (77, "Schwarz hat einen gut stehenden König"),
    (78, "Weiss hat eine sehr schwache Bauernstruktur"),
    (79, "Schwarz hat eine sehr schwache Bauernstruktur"),
    (80, "Weiss hat eine mäßig schwache Bauernstruktur"),
    (81, "Schwarz hat eine mäßig schwache Bauernstruktur"),
    (82, "Weiss hat eine mäßig starke Bauernstruktur"),
    (83, "Schwarz hat eine mäßig starke Bauernstruktur"),
    (84, "Weiss hat eine sehr starke Bauernstruktur"),
    (85, "Schwarz hat eine sehr starke Bauernstruktur"),
    (86, "Weiss hat schlecht stehende Springer"),
    (87, "Schwarz hat schlecht stehende Springer"),
    (88, "Weiss hat gut stehende Springer"),
    (89, "Schwarz hat gut stehende Springer"),
    (90, "Weiss hat schlecht stehende Läufer"),
    (91, "Schwarz hat schlecht stehende Läufer"),
    (92, "Weiss hat gut stehende Läufer"),
    (93, "Schwarz hat gut stehende Läufer"),
    (94, "Weiss hat schlecht stehende Türme"),
    (95, "Schwarz hat schlecht stehende Türme"),
    (96, "Weiss hat gut stehende Türme"),
    (97, "Schwarz hat gut stehende Türme"),
    (98, "Weiss hat eine schlecht stehende Dame"),
    (99, "Schwarz hat eine schlecht stehende Dame"),
    (100, "Weiss hat eine gut stehende Dame"),
    (101, "Schwarz hat eine gut stehende Dame"),
    (102, "Weiss hat eine schlechte Figurenkoordination"),
    (103, "Schwarz hat eine schlechte Figurenkoordination"),
    (104, "Weiss hat eine gute Figurenkoordination"),
    (105, "Schwarz hat eine gute Figurenkoordination"),
    (106, "Weiss hat die Eröffnung sehr schlecht gespielt"),
    (107, "Schwarz hat die Eröffnung sehr schlecht gespielt"),
    (108, "Weiss hat die Eröffnung schlecht gespielt"),
    (109, "Schwarz hat die Eröffnung schlecht gespielt"),
    (110, "Weiss hat die Eröffnung gut gespielt"),
    (111, "Schwarz hat die Eröffnung gut gespielt"),
    (112, "Weiss hat die Eröffnung sehr gut gespielt"),
    (113, "Schwarz hat die Eröffnung sehr gut gespielt"),
    (114, "Weiss hat das Mittelspiel sehr schlecht gespielt"),
    (115, "Schwarz hat das Mittelspiel sehr schlecht gespielt"),
    (116, "Weiss hat das Mittelspiel schlecht gespielt"),
    (117, "Schwarz hat das Mittelspiel schlecht gespielt"),
    (118, "Weiss hat das Mittelspiel gut gespielt"),
    (119, "Schwarz hat das Mittelspiel gut gespielt"),
    (120, "Weiss hat das Mittelspiel sehr gut gespielt"),
    (121, "Schwarz hat das Mittelspiel sehr gut gespielt"),
    (122, "Weiss hat das Endspiel sehr schlecht gespielt"),
    (123, "Schwarz hat das Endspiel sehr schlecht gespielt"),
    (124, "Weiss hat das Endspiel schlecht gespielt"),
    (125, "Schwarz hat das Endspiel schlecht gespielt"),
    (126, "Weiss hat das Endspiel gut gespielt"),
    (127, "Schwarz hat das Endspiel gut gespielt"),
    (128, "Weiss hat das Endspiel sehr gut gespielt"),
    (129, "Schwarz hat das Endspiel sehr gut gespielt"),
    (130, "Weiss hat leichtes Gegenspiel"),
    (131, "Schwarz hat leichtes Gegenspiel"),
    (132, "Weiss hat mäßiges Gegenspiel"),
    (133, "Schwarz hat mäßiges Gegenspiel"),
    (134, "Weiss hat entscheidendes Gegenspiel"),
    (135, "Schwarz hat entscheidendes Gegenspiel"),
    (136, "Weiss ist in mäßiger Zeitnot"),
    (137, "Schwarz ist in mäßiger Zeitnot"),
    (138, "Weiss ist in starker Zeitnot"),
    (139, "Schwarz ist in starker Zeitnot"),
    (140, "mit der Idee"),
    (141, "gerichtet gegen"),
    (142, "besser ist"),
    (143, "schlechter ist"),
    (144, "gleichwertig ist"),
    (145, "Anmerkung der Redaktion"),
    (146, "eine Neuerung"),
    (147, "schwacher Punkt"),
    (148, "Endspiel"),
    (149, "Linie"),
    (150, "Diagonale"),
    (151, "Läuferpaar"),
    (153, "ungleichfarbige Läufer"),
    (154, "gleichfarbige Läufer"),
    (190, "usw."),
    (191, "Doppelbauern"),
    (192, "isolierte Bauern"),
    (193, "verbundene Bauern"),
    (210, "siehe"),
    (211, "matt"),
    (212, "Freibauer"),
    (213, "im Bauernmehrbesitz"),
    (214, "mit"),
    (215, "ohne"),
];

/// Wording of the NAGs in Turkish, as in `pgn2AccessibleText_TR.py` by Uğur Deniz for NAG 1 to
/// 139.
const NAGS_TURKISH: [(u8, &str); 146] = [
    (1, "Güçlü hamle"),
    (2, "Zayıf hamle"),
    (3, "Çok güçlü hamle"),
    (4, "Büyük hata"),
    (5, "İlginç hamle"),
    (6, "Şüpheli hamle"),
    (7, "Zorunlu hamle"),
    (8, "Tek hamle"),
    (9, "En kötü hamle"),
    (10, "Kuru eşit konum"),
    (11, "Eşit konum"),
    (12, "Eşit ve aktif konum"),
    (13, "Belirsiz konum"),
    (14, "Beyaz hafif üstün"),
    (15, "Siyah hafif üstün"),
    (16, "Beyaz üstün"),
    (17, "Siyah üstün"),
    (18, "Beyaz için kazanç konum"),
    (19, "Siyah için kazanç konum"),
    (20, "ezici üstünlük"),
    (21, "ezici üstünlük"),
    (22, "bütün hamleler kaybeder"),
    (23, "bütün hamleler kaybeder"),
    (24, "hafif alan üstünlüğü"),
    (25, "hafif alan üstünlüğü"),
    (26, "alan üstünlüğü"),
    (27, "alan üstünlüğü"),
    (28, "kazandıran alan üstünlüğü"),
    (29, "kazandıran alan üstünlüğü"),
    (30, "hafif gelişim üstünlüğü"),
    (31, "hafif gelişim üstünlüğü"),
    (32, "gelişim üstünlüğü"),
    (33, "gelişim üstünlüğü"),
    (34, "kazandıran gelişim üstünlüğü"),
    (35, "kazandıran gelişim üstünlüğü"),
    (36, "İnisiyatif"),
    (37, "İnisiyatif"),
    (38, "Kalıcı inisiyatif"),
    (39, "Kalıcı inisiyatif"),
    (40, "Saldırı"),
    (41, "saldırı"),
    (42, "Yetersiz karşı oyun"),
    (43, "Yetersiz karşı oyun"),
    (44, "Yeterli karşı oyun"),
    (45, "Yeterli karşı oyun"),
    (46, "Fazlasıyla yeterli karşı oyun"),
    (47, "Fazlasıyla yeterli karşı oyun"),
    (48, "hafif merkez kontrol üstünlüğü"),
    (49, "hafif merkez kontrol üstünlüğü"),
    (50, "merkez kontrol üstünlüğü"),
    (51, "merkez kontrol üstünlüğü"),
    (52, "kazandıran merkez kontrol üstünlüğü"),
    (53, "kazandıran merkez kontrol üstünlüğü"),
    (54, "hafif şah kanadı kontrol üstünlüğü"),
    (55, "hafif şah kanadı kontrol üstünlüğü"),
    (56, "şah kanadı kontrol üstünlüğü"),
    (57, "şah kanadı kontrol üstünlüğü"),
    (58, "kazandıran şah kanadı kontrol üstünlüğü"),
    (59, "kazandıran şah kanadı kontrol üstünlüğü"),
    (60, "hafif vezir kanadı kontrol üstünlüğü"),
    (61, "hafif vezir kanadı kontrol üstünlüğü"),
    (62, "vezir kanadı kontrol üstünlüğü"),
    (63, "vezir kanadı kontrol üstünlüğü"),
    (64, "kazandıran vezir kanadı kontrol üstünlüğü"),
    (65, "kazandıran vezir kanadı kontrol üstünlüğü"),
    (66, "arka yatay zayıflığı"),
    (67, "arka yatay zayıflığı"),
    (68, "korunaklı arka yatay"),
    (69, "korunaklı arka yatay"),
    (70, "korunaksız şah"),
    (71, "korunaksız şah"),
    (72, "güvenli şah"),
    (73, "güvenli şah"),
    (74, "şah kötü konumda"),
    (75, "şah kötü konumda"),
    (76, "şah iyi konumda"),
    (77, "şah iyi konumda"),
    (78, "piyon yapısı çok zayıf"),
    (79, "piyon yapısı çok zayıf"),
    (80, "piyon yapısı zayıf"),
    (81, "piyon yapısı zayıf"),
    (82, "piyon yapısı güçlü"),
    (83, "piyon yapısı güçlü"),
    (84, "piyon yapısı çok güçlü"),
    (85, "piyon yapısı çok güçlü"),
    (86, "at kötü konumda"),
    (87, "at kötü konumda"),
    (88, "at iyi konumda"),
    (89, "at iyi konumda"),
    (90, "fil kötü konumda"),
    (91, "fil kötü konumda"),
    (92, "fil iyi konumda"),
    (93, "fil iyi konumda"),
    (94, "kale kötü konumda"),
    (95, "kale kötü konumda"),
    (96, "kale iyi konumda"),
    (97, "kale iyi konumda"),
    (98, "vezir kötü konumda"),
    (99, "vezir kötü konumda"),
    (100, "vezir iyi konumda"),
    (101, "vezir iyi konumda"),
    (102, "Kötü taş koordinasyonu"),
    (103, "Kötü taş koordinasyonu"),
    (104, "İyi taş koordinasyonu"),
    (105, "İyi taş koordinasyonu"),
    (106, "Açılış çok kötü oynandı"),
    (107, "Açılış çok kötü oynandı"),
    (108, "Açılış kötü oynandı"),
    (109, "Açılış kötü oynandı"),
    (110, "Açılış iyi oynandı"),
    (111, "Açılış iyi oynandı"),
    (112, "Açılış çok iyi oynandı"),
    (113, "Açılış çok iyi oynandı"),
    (114, "Oyun ortası çok kötü oynandı"),
    (115, "Oyun ortası çok kötü oynandı"),
    (116, "Oyun ortası kötü oynandı"),
    (117, "Oyun ortası kötü oynandı"),
    (118, "Oyun ortası iyi oynandı"),
    (119, "Oyun ortası iyi oynandı"),
    (120, "Oyun ortası çok iyi oynandı"),
    (121, "Oyun ortası çok iyi oynandı"),
    (122, "Oyun sonu çok kötü oynandı"),
    (123, "Oyun sonu çok kötü oynandı"),
    (124, "Oyun sonu kötü oynandı"),
    (125, "Oyun sonu kötü oynandı"),
    (126, "Oyun sonu iyi oynandı"),
    (127, "Oyun sonu iyi oynandı"),
    (128, "Oyun sonu çok iyi oynandı"),
    (129, "Oyun sonu çok iyi oynandı"),
    (130, "zayıf karşı oyun"),
    (131, "zayıf karşı oyun"),
    (132, "karşı oyun"),
    (133, "karşı oyun"),
    (134, "kazandıran karşı oyun"),
    (135, "kazandıran karşı oyun"),
    (136, "zaman baskısı"),
    (137, "zaman baskısı"),
    (138, "ciddi zaman baskısı"),
    (139, "ciddi zaman baskısı"),
    (140, "fikriyle"),
    (141, "karşı"),
    (142, "daha iyisi"),
    (143, "daha kötüsü"),
    (144, "eşdeğeri"),
    (145, "editör yorumu"),
    (146, "yenilik"),
];

/// Basic annotation symbols of Blind Game Notation, NAGs 1 to 6.
const BGN_SYMBOLS: [&str; 6] = ["!", "?", "!!", "??", "!?", "?!"];

/// Returns the index of a role in the arrays of `Words`.
fn role_index(role: Role) -> usize {
    match role {
        Role::King => 0,
        Role::Queen => 1,
        Role::Rook => 2,
        Role::Bishop => 3,
        Role::Knight => 4,
        Role::Pawn => 5,
    }
}

/// Spoken name of a square, e.g. `Echo 4`.
fn square_words(words: &Words, square: Square) -> String {
    format!(
        "{} {}",
        words.files[usize::from(square.file())],
        square.rank().char()
    )
}

/// Returns the name of a side.
fn color_words(words: &Words, color: Color) -> &'static str {
    match color {
        Color::White => words.white,
        Color::Black => words.black,
    }
}

/// Converts a move in SAN into words.
fn san_words(words: &Words, san: &SanPlus, en_passant: bool) -> String {
    let mut text = match san.san {
        San::Normal {
            role,
            file,
            rank,
            capture,
            to,
            promotion,
        } => {
            let mut parts: Vec<String> = Vec::new();
            if role != Role::Pawn {
                parts.push(words.pieces[role_index(role)].to_string());
            }
            if let Some(file) = file {
                parts.push(words.files[usize::from(file)].to_string());
            }
            if let Some(rank) = rank {
                parts.push(rank.char().to_string());
            }
            if capture {
                parts.push(words.takes.to_string());
            }
            parts.push(square_words(words, to));
            let mut text = parts.join(" ");
            if en_passant {
                text.push_str(", ");
                text.push_str(words.en_passant);
            }
            if let Some(promotion) = promotion {
                text.push_str(", ");
                text.push_str(
                    role_index(promotion)
                        .checked_sub(1)
                        .and_then(|index| words.promotions.get(index))
                        .unwrap_or(&words.pieces[role_index(promotion)]),
                );
            }
            text
        }
        San::Castle(CastlingSide::KingSide) => words.short_castling.to_string(),
        San::Castle(CastlingSide::QueenSide) => words.long_castling.to_string(),
        San::Put { role, to } => format!(
            "{} {}",
            words.pieces[role_index(role)],
            square_words(words, to)
        ),
        San::Null => words.null_move.to_string(),
    };
    match san.suffix {
        Some(Suffix::Check) => {
            text.push_str(", ");
            text.push_str(words.check);
        }
        Some(Suffix::Checkmate) => {
            text.push_str(", ");
            text.push_str(words.checkmate);
        }
        None => {}
    }
    text
}

/// Returns a NAG in words, `None` for the null annotation.
fn nag_words(words: &Words, nag: u8) -> Option<String> {
    if nag == 0 {
        return None;
    }
    let text = match words.nags.binary_search_by_key(&nag, |&(nag, _)| nag) {
        Ok(index) => words.nags[index].1.to_string(),
        Err(_) => words.unknown_nag.replace("{}", &nag.to_string()),
    };
    Some(text)
}

/// Appends a line to the output.
fn push_line(out: &mut String, line: &str) {
    out.push_str(line);
    out.push('\n');
}

/// Appends an empty line to the output, unless it already ends with one.
fn push_blank_line(out: &mut String) {
    if !out.ends_with("\n\n") {
        out.push('\n');
    }
}

/// Appends a sentence `label: value.` to the output, unless the value is empty or unknown.
fn push_field(out: &mut String, label: &str, value: &str) {
    let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if value.is_empty() || value == "?" || value == "-" {
        return;
    }
    out.push_str(label);
    out.push_str(": ");
    out.push_str(&value);
    if !value.ends_with(['.', '!', '?']) {
        out.push('.');
    }
    out.push('\n');
}

/// Returns a date in words, an empty string if the date is unknown.
fn date_words(words: &Words, date: &GameDate) -> String {
    if date.year == 0 {
        return String::new();
    }
    let month = usize::from(date.month);
    if month == 0 || month > 12 {
        return date.year.to_string();
    }
    if date.day == 0 {
        return format!("{} {}", words.months[month - 1], date.year);
    }
    words
        .full_date
        .replace("{d}", &date.day.to_string())
        .replace("{m}", words.months[month - 1])
        .replace("{y}", &date.year.to_string())
}

/// Returns the result of a game in words, an empty string if the result is unknown.
fn result_words(words: &Words, result: GameResult) -> &'static str {
    match result {
        GameResult::WhiteWins => words.results[0],
        GameResult::BlackWins => words.results[1],
        GameResult::Draw => words.results[2],
        GameResult::Unknown => "",
    }
}

/// Returns the value of an additional tag of a game, an empty string if there is none.
fn tag<'a>(game: &'a Game, name: &str) -> &'a str {
    game.tags
        .iter()
        .find(|(tag, _)| tag == name)
        .map_or("", |(_, value)| value.as_str())
}

/// Returns the ply of the start position of a game.
fn start_ply(start: &Chess) -> u32 {
    (start.fullmoves().get() - 1) * 2 + u32::from(start.turn() == Color::Black)
}

/// Returns the number of full moves of the main line of a game.
fn move_count(line: &GameLine, ply: u32) -> u32 {
    match line.nodes.len() {
        0 => 0,
        n => {
            let last = ply + n as u32 - 1;
            last / 2 - ply / 2 + 1
        }
    }
}

/// Appends the header of a game: the players, the event, the site, the date, the round, the
/// opening, the annotator, the result and the number of moves. Unknown fields are left out.
fn push_header(out: &mut String, words: &Words, game: &Game, number: u64) {
    push_line(out, &words.game.replace("{}", &number.to_string()));
    for (label, name, elo) in [
        (words.white, &game.white, game.white_elo),
        (words.black, &game.black, game.black_elo),
    ] {
        if elo != 0 && !name.trim().is_empty() && name.trim() != "?" {
            push_field(out, label, &format!("{}, Elo {}", name.trim(), elo));
        } else {
            push_field(out, label, name);
        }
    }
    push_field(out, words.event, &game.event);
    push_field(out, words.site, &game.site);
    push_field(out, words.date, &date_words(words, &game.date));
    push_field(out, words.round, &game.round);
    let opening = [
        game.eco.as_str(),
        tag(game, "Opening"),
        tag(game, "Variation"),
    ]
    .into_iter()
    .map(str::trim)
    .filter(|value| !value.is_empty() && *value != "?")
    .collect::<Vec<_>>()
    .join(", ");
    push_field(out, words.opening, &opening);
    push_field(out, words.annotator, tag(game, "Annotator"));
    push_field(out, words.result, result_words(words, game.result));
    let start = game.setup.clone().unwrap_or_default();
    let moves = move_count(&game.line, start_ply(&start));
    if moves > 0 {
        push_field(out, words.moves, &moves.to_string());
    }
}

/// Appends the start position of a game, the pieces of each side by type, king first, and
/// the side to move, the castling rights and the en passant square.
fn push_position(
    out: &mut String,
    words: &Words,
    position: &Chess,
    square: &dyn Fn(Square) -> String,
) {
    push_line(out, words.start_position);
    if position.castles().mode() == CastlingMode::Chess960 {
        push_field(out, words.variant, "Chess960");
    }
    for (color, label) in [
        (Color::White, words.white_pieces),
        (Color::Black, words.black_pieces),
    ] {
        let board = position.board();
        push_field(out, label, &board.by_color(color).count().to_string());
        for role in [
            Role::King,
            Role::Queen,
            Role::Rook,
            Role::Bishop,
            Role::Knight,
            Role::Pawn,
        ] {
            let piece = Piece { color, role };
            let mut squares = Vec::new();
            for file in File::ALL {
                for rank in Rank::ALL {
                    let sq = Square::from_coords(file, rank);
                    if board.piece_at(sq) == Some(piece) {
                        squares.push(square(sq));
                    }
                }
            }
            let name = if squares.len() > 1 {
                words.plurals[role_index(role)]
            } else {
                words.pieces[role_index(role)]
            };
            push_field(out, name, &squares.join(", "));
        }
    }
    let to_move = match position.turn() {
        Color::White => words.to_move[0],
        Color::Black => words.to_move[1],
    };
    push_line(
        out,
        &to_move.replace("{}", &position.fullmoves().to_string()),
    );
    let mut rights = Vec::new();
    for color in [Color::White, Color::Black] {
        for (side, name) in [
            (CastlingSide::KingSide, words.short),
            (CastlingSide::QueenSide, words.long),
        ] {
            if position.castles().has(color, side) {
                rights.push(format!("{} {}", color_words(words, color), name));
            }
        }
    }
    push_field(out, words.castling, &rights.join(", "));
    if let Some(sq) = position.ep_square(EnPassantMode::Legal) {
        push_field(out, words.en_passant_square, &square(sq));
    }
}

/// Notation of the squares and the moves in the commands of comments.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Notation {
    /// Spoken file names and moves in words, e.g. `Echo 4`, for accessible text.
    Words,
    /// Algebraic squares and SAN, e.g. `e4`, for Blind Game Notation.
    Algebraic,
}

/// A command in a comment, e.g. `[%cal Gd2d4,Re7e5]`.
#[derive(Debug, PartialEq, Eq)]
struct Command {
    /// Name of the command, e.g. `cal`.
    name: String,
    /// The parameters of the command as written, e.g. `Gd2d4,Re7e5`.
    value: String,
    /// The comma separated operands of the command, without the quotes of quoted operands.
    operands: Vec<String>,
}

/// Parses a command at the start of `text`, which starts with `[%`, returns the command and
/// its length.
///
/// The syntax follows the PGN Specification Supplement: the name of the command consists of
/// alphanumeric characters and is followed by whitespace and the parameters, a comma
/// separated list of operands which may be quoted with double quotes. Returns `None` if the
/// command is not terminated by `]` or its name is invalid.
fn parse_command(text: &str) -> Option<(Command, usize)> {
    let body = text.strip_prefix("[%")?;
    let mut quoted = false;
    let mut end = None;
    for (index, c) in body.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ']' if !quoted => {
                end = Some(index);
                break;
            }
            _ => {}
        }
    }
    let inner = &body[..end?];
    let name_end = inner.find(char::is_whitespace).unwrap_or(inner.len());
    let name = &inner[..name_end];
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    let value = inner[name_end..].trim();

    let mut operands = Vec::new();
    let mut operand = String::new();
    let mut quoted = false;
    for c in value.chars() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => operands.push(std::mem::take(&mut operand).trim().to_string()),
            c => operand.push(c),
        }
    }
    if !value.is_empty() {
        operands.push(operand.trim().to_string());
    }

    Some((
        Command {
            name: name.to_string(),
            value: value.to_string(),
            operands,
        },
        2 + inner.len() + 1,
    ))
}

/// Converts a comment into sentences, one per element.
///
/// The text of the comment is split into sentences and runs of whitespace are collapsed.
/// Commands are written in words as sentences of their own, see `command_sentences`, so no
/// information of the comment is lost. `position` is the position the comment refers to.
fn comment_sentences(
    words: &Words,
    notation: Notation,
    position: &Chess,
    comment: &str,
) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut text = String::new();
    let mut rest = comment;
    while let Some(start) = rest.find("[%") {
        text.push_str(&rest[..start]);
        rest = &rest[start..];
        match parse_command(rest) {
            Some((command, len)) => {
                split_sentences(&text, &mut sentences);
                text.clear();
                command_sentences(words, notation, position, &command, &mut sentences);
                rest = &rest[len..];
            }
            None => {
                text.push_str("[%");
                rest = &rest[2..];
            }
        }
    }
    text.push_str(rest);
    split_sentences(&text, &mut sentences);
    sentences
}

/// Splits text into sentences, a sentence ends with `.`, `!` or `?`, optionally followed by a
/// closing quote or parenthesis, before a word which starts with an uppercase letter.
fn split_sentences(text: &str, sentences: &mut Vec<String>) {
    let mut sentence: Vec<&str> = Vec::new();
    let mut tokens = text.split_whitespace().peekable();
    while let Some(token) = tokens.next() {
        sentence.push(token);
        let end = token
            .trim_end_matches(['"', '\'', ')', '»', '”'])
            .ends_with(['.', '!', '?']);
        let next_starts = tokens.peek().is_some_and(|next| {
            next.trim_start_matches(['"', '\'', '(', '«', '“'])
                .chars()
                .next()
                .is_some_and(char::is_uppercase)
        });
        if end && next_starts {
            sentences.push(sentence.join(" "));
            sentence.clear();
        }
    }
    if !sentence.is_empty() {
        sentences.push(sentence.join(" "));
    }
}

/// Appends a sentence, adding a full stop unless it ends with `.`, `!` or `?`.
fn push_sentence(sentences: &mut Vec<String>, mut sentence: String) {
    if !sentence.ends_with(['.', '!', '?']) {
        sentence.push('.');
    }
    sentences.push(sentence);
}

/// Returns the index of a colour in `CommandWords::colors` for a `ChessBase` colour letter, as
/// used by `[%csl]` and `[%cal]`.
fn letter_color(letter: char) -> Option<usize> {
    match letter {
        'R' => Some(0),
        'G' => Some(1),
        'Y' => Some(2),
        'B' => Some(3),
        _ => None,
    }
}

/// Returns the index of a colour in `CommandWords::colors` for a Scid colour name, as used by
/// `[%mark]` and `[%arrow]`.
fn name_color(name: &str) -> Option<usize> {
    [
        "red", "green", "yellow", "blue", "orange", "purple", "white", "black", "darkBlue",
    ]
    .iter()
    .position(|color| color.eq_ignore_ascii_case(name))
}

/// Returns the spoken name of a square in the given notation.
fn notation_square(words: &Words, notation: Notation, square: Square) -> String {
    match notation {
        Notation::Words => square_words(words, square),
        Notation::Algebraic => square.to_string(),
    }
}

/// Converts a move in SAN in a command into the given notation, playing it in `position`.
/// The move is kept as it is if it is not legal.
fn notation_move(words: &Words, notation: Notation, position: &Chess, san: &str) -> String {
    if notation == Notation::Algebraic {
        return san.to_string();
    }
    let Ok(parsed) = san.parse::<SanPlus>() else {
        return san.to_string();
    };
    let Ok(m) = parsed.san.to_move(position) else {
        return san.to_string();
    };
    let mut position = position.clone();
    let en_passant = m.is_en_passant();
    san_words(
        words,
        &SanPlus::from_move_and_play_unchecked(&mut position, m),
        en_passant,
    )
}

/// Returns true if a value is a duration, `h:mm:ss`, `m:ss` or seconds, optionally with a
/// fraction of a second, e.g. `1:05:00` or `0:00:01.5`. Durations are written in clock digits,
/// as they are.
fn is_duration(value: &str) -> bool {
    let parts: Vec<&str> = value.split(':').collect();
    if parts.len() > 3 {
        return false;
    }
    let last = parts.len() - 1;
    parts.iter().enumerate().all(|(index, part)| {
        let part = match part.split_once('.') {
            Some((whole, fraction)) if index == last => {
                if fraction.is_empty() || !fraction.bytes().all(|b| b.is_ascii_digit()) {
                    return false;
                }
                whole
            }
            _ => part,
        };
        !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())
    })
}

/// Converts an evaluation, e.g. `+0.25`, `-1.5` or `#-3`, into words. Returns `None` if the
/// evaluation is malformed.
fn evaluation_words(words: &Words, value: &str) -> Option<String> {
    if let Some(mate) = value.strip_prefix('#') {
        let moves: i32 = mate.parse().ok()?;
        let template = if moves < 0 && mate.starts_with('-') {
            words.commands.mate[1]
        } else {
            words.commands.mate[0]
        };
        return Some(template.replace("{}", &moves.abs().to_string()));
    }
    value.parse::<f64>().ok()?;
    Some(value.replace('.', &words.decimal.to_string()))
}

/// Appends the sentences of a command.
///
/// The commands are written in words:
///
/// - `[%csl Gd4,Re5]`: coloured squares, `[%mark d4 green]` in Scid, `[%draw full,d4,green]`
///   in Scidb, grouped by colour, e.g. `Marked squares, green: Delta 4.`, see `mark_sentences`.
/// - `[%cal Gd2d4]`: coloured arrows, `[%arrow d2 d4 green]` in Scid, `[%draw arrow,d2,d4,green]`
///   in Scidb, e.g. `Arrows, green: from Delta 2 to Delta 4.`
/// - `[%clk]`, `[%emt]`, `[%egt]`, `[%mct]`: the time left, the time used for the move, the
///   total time used and the time of a mechanical clock, e.g. `Time left: 1:05:00.`
/// - `[%eval]`: an evaluation with an optional depth, e.g. `Evaluation: +0.25 (depth 20).`
///
/// In the comments of moves, the clock commands and the evaluation are written at the end
/// of the line of the move instead, see `split_move_info`.
/// - `[%tqu]`: a `ChessBase` training question with its hints and answers.
/// - `[%mdl]`: `ChessBase` medals.
/// - `[%pbcur]`: the current move of a `PocketBook` Chess database.
///
/// Other commands, and the above with malformed parameters, are written as they are with
/// their name, e.g. `Command evp: 0,53,31.`
fn command_sentences(
    words: &Words,
    notation: Notation,
    position: &Chess,
    command: &Command,
    sentences: &mut Vec<String>,
) {
    let known = match command.name.as_str() {
        "csl" | "cal" | "mark" | "arrow" | "draw" => {
            mark_sentences(words, notation, command).map(|marks| sentences.extend(marks))
        }
        "clk" | "emt" | "egt" | "eval" | "mct" => move_info_value(words, command).map(|value| {
            let index = MOVE_INFO.iter().position(|name| *name == command.name);
            let label = move_info_label(words, index.unwrap_or_default());
            push_sentence(sentences, format!("{label}: {value}"));
        }),
        "tqu" => training_sentences(words, notation, position, command)
            .map(|training| sentences.extend(training)),
        "mdl" => medal_sentence(words, &command.value).map(|mdl| push_sentence(sentences, mdl)),
        "pbcur" if command.value.is_empty() => {
            sentences.push(words.commands.current_move.to_string());
            Some(())
        }
        _ => None,
    };
    if known.is_none() {
        let name = words.commands.command.replace("{}", &command.name);
        if command.value.is_empty() {
            push_sentence(sentences, name);
        } else {
            push_sentence(sentences, format!("{}: {}", name, command.value));
        }
    }
}

/// The shape of a mark on the board.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum MarkKind {
    /// A coloured square, `[%csl]`, `[%mark]` or `full` of `[%draw]`.
    Square,
    /// A framed square, `square` of `[%draw]`.
    Frame,
    /// A circle, `circle` of `[%draw]`.
    Circle,
    /// A disk, `disk` of `[%draw]`.
    Disk,
    /// An arrow, `[%cal]`, `[%arrow]` or `arrow` of `[%draw]`.
    Arrow,
    /// A character on a square, e.g. `!` of `[%draw !,e4,red]`.
    Text(char),
}

/// The colour of a mark on the board.
#[derive(Clone, Debug, PartialEq, Eq)]
enum MarkColor {
    /// No colour is given.
    None,
    /// A known colour, the index in `CommandWords::colors`.
    Known(usize),
    /// A colour letter or name which is not known, as it is written.
    Other(String),
}

/// Returns the sentences of the marks of a command, `[%csl]`, `[%cal]`, `[%mark]`, `[%arrow]`
/// or `[%draw]`, one per shape and colour in the order of their first appearance. Returns
/// `None` if the command is malformed.
///
/// The marks of `ChessBase` and lichess, `[%csl Gd4,Re5]` and `[%cal Gd2d4]`, have the colour
/// letters `R` red, `G` green, `Y` yellow and `B` blue. The marks of Scid, `[%mark d4 red]`
/// and `[%arrow d2 d4 red]`, and of Scidb, `[%draw full,d4,red]` and
/// `[%draw arrow,d2,d4,red]`, have the colours red, orange, yellow, green, blue, darkBlue,
/// purple, white and black. Other colours are named as they are written, e.g. `colour C`.
fn mark_sentences(words: &Words, notation: Notation, command: &Command) -> Option<Vec<String>> {
    let cw = &words.commands;
    let square = |s: &str| -> Option<String> {
        Square::from_ascii(s.as_bytes())
            .ok()
            .map(|sq| notation_square(words, notation, sq))
    };
    let arrow = |from: &str, to: &str| -> Option<String> {
        Some(
            cw.arrow
                .replace("{a}", &square(from)?)
                .replace("{b}", &square(to)?),
        )
    };
    let named = |name: &str| -> MarkColor {
        name_color(name).map_or_else(|| MarkColor::Other(name.to_string()), MarkColor::Known)
    };

    let mut marks: Vec<(MarkKind, MarkColor, String)> = Vec::new();
    match command.name.as_str() {
        "csl" | "cal" => {
            for operand in &command.operands {
                let mut chars = operand.chars();
                let letter = chars.next()?;
                if !letter.is_ascii_uppercase() {
                    return None;
                }
                let color = letter_color(letter)
                    .map_or_else(|| MarkColor::Other(letter.to_string()), MarkColor::Known);
                let squares = chars.as_str();
                marks.push(match (command.name.as_str(), squares.len()) {
                    ("csl", 2) => (MarkKind::Square, color, square(squares)?),
                    ("cal", 4) => (MarkKind::Arrow, color, arrow(&squares[..2], &squares[2..])?),
                    _ => return None,
                });
            }
        }
        "mark" | "arrow" => {
            let args: Vec<&str> = command.value.split_whitespace().collect();
            let (kind, count) = if command.name == "arrow" {
                (MarkKind::Arrow, 2)
            } else {
                (MarkKind::Square, 1)
            };
            if args.len() < count || args.len() > count + 1 {
                return None;
            }
            let color = match args.get(count) {
                Some(name) => named(name),
                None => MarkColor::None,
            };
            let text = if count == 2 {
                arrow(args[0], args[1])?
            } else {
                square(args[0])?
            };
            marks.push((kind, color, text));
        }
        "draw" => {
            let mut args = command.operands.as_slice();
            let kind = match args.first().map(String::as_str) {
                Some("full") => Some(MarkKind::Square),
                Some("square") => Some(MarkKind::Frame),
                Some("circle") => Some(MarkKind::Circle),
                Some("disk") => Some(MarkKind::Disk),
                Some("arrow") => Some(MarkKind::Arrow),
                Some(text) if text.chars().count() == 1 => {
                    Some(MarkKind::Text(text.chars().next()?))
                }
                _ => None,
            };
            let kind = match kind {
                Some(kind) => {
                    args = &args[1..];
                    kind
                }
                None => MarkKind::Square,
            };
            let count = if kind == MarkKind::Arrow { 2 } else { 1 };
            if args.len() < count || args.len() > count + 1 {
                return None;
            }
            let color = match args.get(count) {
                Some(name) => named(name),
                None => MarkColor::None,
            };
            let text = if count == 2 {
                arrow(&args[0], &args[1])?
            } else {
                square(&args[0])?
            };
            marks.push((kind, color, text));
        }
        _ => return None,
    }
    if marks.is_empty() {
        return None;
    }

    let mut groups: Vec<(MarkKind, MarkColor)> = Vec::new();
    for (kind, color, _) in &marks {
        if !groups.contains(&(*kind, color.clone())) {
            groups.push((*kind, color.clone()));
        }
    }
    Some(
        groups
            .into_iter()
            .map(|(kind, color)| {
                let label = match kind {
                    MarkKind::Square => cw.marked_squares.to_string(),
                    MarkKind::Frame => cw.framed_squares.to_string(),
                    MarkKind::Circle => cw.circles.to_string(),
                    MarkKind::Disk => cw.disks.to_string(),
                    MarkKind::Arrow => cw.arrows.to_string(),
                    MarkKind::Text(c) => cw.text_mark.replace("{}", &c.to_string()),
                };
                let items = marks
                    .iter()
                    .filter(|(k, c, _)| *k == kind && *c == color)
                    .map(|(_, _, text)| text.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                match color {
                    MarkColor::None => format!("{label}: {items}."),
                    MarkColor::Known(color) => {
                        format!("{}, {}: {}.", label, cw.colors[color], items)
                    }
                    MarkColor::Other(color) => format!(
                        "{}, {}: {}.",
                        label,
                        cw.unknown_color.replace("{}", &color),
                        items
                    ),
                }
            })
            .collect(),
    )
}

/// The names of the commands which are written at the end of the line of their move, in the
/// order they are written: the time left, the time used for the move, the total time used,
/// the time of a mechanical clock and the evaluation.
const MOVE_INFO: [&str; 5] = ["clk", "emt", "egt", "mct", "eval"];

/// Returns the label of a command of `MOVE_INFO`.
fn move_info_label(words: &Words, index: usize) -> &'static str {
    let cw = &words.commands;
    match index {
        0 => cw.time_left,
        1 => cw.move_time,
        2 => cw.game_time,
        3 => cw.mechanical_clock,
        _ => cw.evaluation,
    }
}

/// Returns the value of a clock command or an evaluation: the time in clock digits as it is
/// written, e.g. `1:05:00`, or the evaluation in words with its optional depth, e.g.
/// `+0.25 (depth 20)`. Returns `None` if the command is malformed.
fn move_info_value(words: &Words, command: &Command) -> Option<String> {
    if command.name != "eval" {
        return is_duration(&command.value).then(|| command.value.clone());
    }
    let (value, depth) = match command.operands.as_slice() {
        [value] => (value, None),
        [value, depth] => (value, Some(depth.parse::<u32>().ok()?)),
        _ => return None,
    };
    let value = evaluation_words(words, value)?;
    Some(match depth {
        Some(depth) => format!("{} ({} {})", value, words.commands.depth, depth),
        None => value,
    })
}

/// Clock times and evaluations of a move, pairs of the index in `MOVE_INFO` and the value.
type MoveInfo = Vec<(usize, String)>;

/// Splits the clock commands and the evaluation off the comment of a move, see `MOVE_INFO`.
/// Returns them and the rest of the comment. Malformed commands are kept in the comment.
fn split_move_info(words: &Words, comment: &str) -> (MoveInfo, String) {
    let mut info = MoveInfo::new();
    let mut rest = String::with_capacity(comment.len());
    let mut text = comment;
    while let Some(start) = text.find("[%") {
        rest.push_str(&text[..start]);
        text = &text[start..];
        let found = parse_command(text).and_then(|(command, len)| {
            let index = MOVE_INFO.iter().position(|name| *name == command.name)?;
            Some((index, move_info_value(words, &command)?, len))
        });
        match found {
            Some((index, value, len)) => {
                info.push((index, value));
                rest.push(' ');
                text = &text[len..];
            }
            None => {
                rest.push_str("[%");
                text = &text[2..];
            }
        }
    }
    rest.push_str(text);
    (info, rest)
}

/// Returns the clock times and the evaluations of the moves of White and Black on a line,
/// one part per kind, e.g. `Time left: White 1:05:00, Black 1:04:12`.
fn move_info_parts(words: &Words, white: &MoveInfo, black: &MoveInfo) -> Vec<String> {
    let mut parts = Vec::new();
    for index in 0..MOVE_INFO.len() {
        let mut sides = Vec::new();
        for (side, info) in [(words.white, white), (words.black, black)] {
            for (_, value) in info.iter().filter(|(i, _)| *i == index) {
                sides.push(format!("{side} {value}"));
            }
        }
        if !sides.is_empty() {
            parts.push(format!(
                "{}: {}",
                move_info_label(words, index),
                sides.join(", ")
            ));
        }
    }
    parts
}

/// Returns the sentences of a `ChessBase` training question, `[%tqu "question", "hint 1",
/// "hint 2", move, "feedback", points, ...]`: the question, the hints and the answers with
/// their points and feedback. Returns `None` if the command is malformed.
fn training_sentences(
    words: &Words,
    notation: Notation,
    position: &Chess,
    command: &Command,
) -> Option<Vec<String>> {
    let cw = &words.commands;
    let operands = &command.operands;
    let (question, rest) = operands.split_first()?;
    let (hints, answers) = if rest.len() >= 2 {
        rest.split_at(2)
    } else {
        (rest, &[][..])
    };
    if answers.len() % 3 != 0 {
        return None;
    }
    let mut sentences = Vec::new();
    let labeled = |label: &str, text: &str, sentences: &mut Vec<String>| {
        let mut parts = Vec::new();
        split_sentences(text, &mut parts);
        let mut parts = parts.into_iter();
        let first = parts.next().unwrap_or_default();
        push_sentence(sentences, format!("{label}: {first}"));
        sentences.extend(parts);
    };
    labeled(cw.training_question, question, &mut sentences);
    for hint in hints.iter().filter(|hint| !hint.is_empty()) {
        labeled(cw.hint, hint, &mut sentences);
    }
    for answer in answers.as_chunks::<3>().0 {
        let points: i64 = answer[2].parse().ok()?;
        let unit = cw.points[usize::from(points != 1)];
        push_sentence(
            &mut sentences,
            format!(
                "{}: {}, {} {}",
                cw.answer,
                notation_move(words, notation, position, &answer[0]),
                points,
                unit
            ),
        );
        split_sentences(&answer[1], &mut sentences);
    }
    Some(sentences)
}

/// Returns the sentence of `ChessBase` medals, `[%mdl bits]`. Returns `None` if the command is
/// malformed.
fn medal_sentence(words: &Words, value: &str) -> Option<String> {
    let cw = &words.commands;
    let bits: u16 = value.parse().ok()?;
    if bits == 0 {
        return None;
    }
    let names: Vec<&str> = (0..16)
        .filter(|bit| bits & (1 << bit) != 0)
        .map(|bit| cw.medal_names[bit])
        .collect();
    Some(format!("{}: {}", cw.medals, names.join(", ")))
}

/// Converts a game into accessible text, `number` is the number of the game in its file.
///
/// The text has one sentence per line: the header, the start position if the game does not
/// start from the standard position, the moves, one full move per line, e.g.
/// `12: Knight takes Echo 5, check; King Golf 8.`, and the result. A line which starts with a
/// move of Black reads `12, Black: King Golf 8.`. NAGs follow their move in parentheses,
/// comments and variations are framed by start and end markers, e.g. `Comment:` and
/// `End of comment.`. Games are separated by an empty line.
pub fn game_to_text(game: &Game, number: u64, language: Language) -> Result<String, PgnError> {
    let words = language.words();
    let mut text = TextWriter {
        out: String::new(),
        words,
        pending: None,
    };
    push_header(&mut text.out, words, game, number);
    let start = game.setup.clone().unwrap_or_default();
    if let Some(ref setup) = game.setup {
        push_position(&mut text.out, words, setup, &|sq| square_words(words, sq));
    }
    text.line(&game.line, &start, start_ply(&start), 1)?;
    text.flush();
    push_field(
        &mut text.out,
        words.result,
        result_words(words, game.result),
    );
    push_line(
        &mut text.out,
        &words.end_of_game.replace("{}", &number.to_string()),
    );
    text.out.push('\n');
    Ok(text.out)
}

/// Writer of the moves of accessible text.
struct TextWriter {
    /// The text.
    out: String,
    /// The words of the language.
    words: &'static Words,
    /// A line with a move of White which may be continued with the move of Black, and the
    /// clock times and evaluations of the move of White.
    pending: Option<(String, MoveInfo)>,
}

impl TextWriter {
    /// Appends a line of moves, followed by the clock times and evaluations of the moves.
    fn push_moves(&mut self, mut line: String, white: &MoveInfo, black: &MoveInfo) {
        line.push('.');
        for part in move_info_parts(self.words, white, black) {
            line.push(' ');
            line.push_str(&part);
            line.push('.');
        }
        push_line(&mut self.out, &line);
    }

    /// Ends the pending line of a move of White.
    fn flush(&mut self) {
        if let Some((line, white)) = self.pending.take() {
            self.push_moves(line, &white, &MoveInfo::new());
        }
    }

    /// Appends a comment framed by its start and end markers, unless it is empty. `position`
    /// is the position the comment refers to.
    fn comment(&mut self, position: &Chess, comment: &str) {
        let sentences = comment_sentences(self.words, Notation::Words, position, comment);
        if sentences.is_empty() {
            return;
        }
        self.flush();
        push_line(&mut self.out, self.words.comment);
        for sentence in sentences {
            push_line(&mut self.out, &sentence);
        }
        push_line(&mut self.out, self.words.end_of_comment);
    }

    /// Appends a line of moves which starts at `position` at the given ply, `depth` is one for
    /// the main line and is increased for each level of variations.
    fn line(
        &mut self,
        line: &GameLine,
        position: &Chess,
        mut ply: u32,
        depth: usize,
    ) -> Result<(), PgnError> {
        self.comment(position, &line.comment);

        let mut position = position.clone();
        for node in &line.nodes {
            let fullmove = ply / 2 + 1;
            let before = position.clone();
            let mut text = match node.mov {
                Some(m) => {
                    let en_passant = m.is_en_passant();
                    let san = SanPlus::from_move_and_play_unchecked(&mut position, m);
                    san_words(self.words, &san, en_passant)
                }
                None => {
                    position = position
                        .swap_turn()
                        .map_err(|_| PgnError::NullMoveInCheck)?;
                    self.words.null_move.to_string()
                }
            };
            let nags: Vec<String> = node
                .nags
                .iter()
                .filter_map(|&nag| nag_words(self.words, nag))
                .collect();
            if !nags.is_empty() {
                text.push_str(" (");
                text.push_str(&nags.join(", "));
                text.push(')');
            }

            let (info, comment) = split_move_info(self.words, &node.comment);
            if ply % 2 == 0 {
                self.flush();
                self.pending = Some((format!("{fullmove}: {text}"), info));
            } else if let Some((line, white)) = self.pending.take() {
                self.push_moves(format!("{line}; {text}"), &white, &info);
            } else {
                let line = format!("{fullmove}, {}: {text}", self.words.black);
                self.push_moves(line, &MoveInfo::new(), &info);
            }

            self.comment(&position, &comment);

            let mut index = 0;
            for variation in &node.variations {
                if variation.is_empty() {
                    continue;
                }
                index += 1;
                self.flush();
                let label = if depth == 1 {
                    index.to_string()
                } else {
                    self.words
                        .level
                        .replace("{n}", &index.to_string())
                        .replace("{d}", &depth.to_string())
                };
                push_line(&mut self.out, &self.words.variation.replace("{}", &label));
                self.line(variation, &before, ply, depth + 1)?;
                self.flush();
                push_line(
                    &mut self.out,
                    &self.words.end_of_variation.replace("{}", &label),
                );
            }

            ply += 1;
        }

        Ok(())
    }
}

/// Returns the label of a variation of Blind Game Notation.
///
/// Variations of the main line are lettered `A`, `B`, ..., `Z`, `AA`, `AB`, ... Nested
/// variations append their number to the label of their parent variation, e.g. `A1`, `A2`, and
/// the levels below alternate between lowercase letters and numbers, e.g. `A1a`, `A1a1`.
fn bgn_label(parent: &str, depth: usize, index: usize) -> String {
    if depth == 1 {
        letters(index, b'A')
    } else if depth % 2 == 0 {
        format!("{parent}{index}")
    } else {
        format!("{}{}", parent, letters(index, b'a'))
    }
}

/// Returns the letters of a number starting from one in bijective base 26, e.g. `A`, `Z`,
/// `AA` for `base` `A`.
fn letters(mut index: usize, base: u8) -> String {
    let mut label = Vec::new();
    while index > 0 {
        index -= 1;
        label.push(base + (index % 26) as u8);
        index /= 26;
    }
    label.reverse();
    String::from_utf8(label).unwrap_or_default()
}

/// Returns true if a comment starts with something which may be mistaken for a move, e.g.
/// `6.`, `Nf3`, `exd5` or `O-O`.
fn starts_with_move(sentence: &str) -> bool {
    let word = sentence.split_whitespace().next().unwrap_or_default();
    if word.starts_with(|c: char| c.is_ascii_digit()) || word.starts_with("O-O") {
        return true;
    }
    let word = word.trim_end_matches(['+', '#', '!', '?', ',', '.', ';', ':']);
    word.parse::<San>()
        .is_ok_and(|san| !matches!(san, San::Null))
}

/// Converts a game into Blind Game Notation, `number` is the number of the game in its file.
///
/// The header and the start position are written as in English accessible text, with the
/// squares in algebraic notation. The moves are written in SAN, one full move per line, e.g.
/// `1. e4 e5`, a line which starts with a move of Black reads `3... a6`. The NAGs `!`, `?`,
/// `!!`, `??`, `!?` and `?!` follow their move, the others are written in words in
/// parentheses. A comment is preceded and followed by an empty line, starts with `| `, has one
/// sentence per line and ends with a line `||`. A comment which starts with a move starts with
/// `| Comment: `. A variation starts with `|A. ` and ends with a line `||`.
pub fn game_to_bgn(game: &Game, number: u64) -> Result<String, PgnError> {
    let words = &ENGLISH;
    let mut bgn = BgnWriter {
        out: String::new(),
        pending: None,
        prefix: None,
    };
    push_header(&mut bgn.out, words, game, number);
    let start = game.setup.clone().unwrap_or_default();
    if let Some(ref setup) = game.setup {
        push_position(&mut bgn.out, words, setup, &|sq| sq.to_string());
    }
    push_blank_line(&mut bgn.out);
    bgn.line(&game.line, &start, start_ply(&start), 1, "")?;
    bgn.flush();
    push_blank_line(&mut bgn.out);
    push_field(&mut bgn.out, words.result, result_words(words, game.result));
    push_line(
        &mut bgn.out,
        &words.end_of_game.replace("{}", &number.to_string()),
    );
    bgn.out.push('\n');
    Ok(bgn.out)
}

/// Writer of the moves of Blind Game Notation.
struct BgnWriter {
    /// The text.
    out: String,
    /// A line with a move of White which may be continued with the move of Black, and the
    /// clock times and evaluations of the move of White.
    pending: Option<(String, MoveInfo)>,
    /// The start of a variation, `|A. `, to prepend to the next line.
    prefix: Option<String>,
}

impl BgnWriter {
    /// Appends a line, prepending the start of a variation if any.
    fn push(&mut self, line: &str) {
        if let Some(prefix) = self.prefix.take() {
            self.out.push_str(&prefix);
        }
        push_line(&mut self.out, line);
    }

    /// Appends a line of moves, followed by the clock times and evaluations of the moves in
    /// parentheses.
    fn push_moves(&mut self, mut line: String, white: &MoveInfo, black: &MoveInfo) {
        let parts = move_info_parts(&ENGLISH, white, black);
        if !parts.is_empty() {
            line.push_str(" (");
            line.push_str(&parts.join("; "));
            line.push(')');
        }
        self.push(&line);
    }

    /// Ends the pending line of a move of White.
    fn flush(&mut self) {
        if let Some((line, white)) = self.pending.take() {
            self.push_moves(line, &white, &MoveInfo::new());
        }
    }

    /// Ends the start of a variation which is not followed by a move.
    fn flush_prefix(&mut self) {
        if let Some(prefix) = self.prefix.take() {
            push_line(&mut self.out, prefix.trim_end());
        }
    }

    /// Appends a comment, unless it is empty. `position` is the position the comment refers
    /// to.
    fn comment(&mut self, position: &Chess, comment: &str) {
        let sentences = comment_sentences(&ENGLISH, Notation::Algebraic, position, comment);
        if sentences.is_empty() {
            return;
        }
        self.flush();
        self.flush_prefix();
        push_blank_line(&mut self.out);
        for (index, sentence) in sentences.iter().enumerate() {
            if index > 0 {
                push_line(&mut self.out, sentence);
            } else if starts_with_move(sentence) {
                push_line(&mut self.out, &format!("| Comment: {sentence}"));
            } else {
                push_line(&mut self.out, &format!("| {sentence}"));
            }
        }
        push_line(&mut self.out, "||");
        push_blank_line(&mut self.out);
    }

    /// Appends a line of moves which starts at `position` at the given ply, `depth` is one for
    /// the main line and is increased for each level of variations, `label` is the label of
    /// the variation.
    fn line(
        &mut self,
        line: &GameLine,
        position: &Chess,
        mut ply: u32,
        depth: usize,
        label: &str,
    ) -> Result<(), PgnError> {
        self.comment(position, &line.comment);

        let mut position = position.clone();
        for node in &line.nodes {
            let fullmove = ply / 2 + 1;
            let before = position.clone();
            let mut text = match node.mov {
                Some(m) => SanPlus::from_move_and_play_unchecked(&mut position, m).to_string(),
                None => {
                    position = position
                        .swap_turn()
                        .map_err(|_| PgnError::NullMoveInCheck)?;
                    "--".to_string()
                }
            };
            let mut nags = Vec::new();
            for &nag in &node.nags {
                match nag {
                    1..=6 => text.push_str(BGN_SYMBOLS[usize::from(nag) - 1]),
                    _ => nags.extend(nag_words(&ENGLISH, nag)),
                }
            }
            if !nags.is_empty() {
                text.push_str(" (");
                text.push_str(&nags.join(", "));
                text.push(')');
            }

            let (info, comment) = split_move_info(&ENGLISH, &node.comment);
            if ply % 2 == 0 {
                self.flush();
                self.pending = Some((format!("{fullmove}. {text}"), info));
            } else if let Some((line, white)) = self.pending.take() {
                self.push_moves(format!("{line} {text}"), &white, &info);
            } else {
                self.push_moves(format!("{fullmove}... {text}"), &MoveInfo::new(), &info);
            }

            self.comment(&position, &comment);

            let mut index = 0;
            for variation in &node.variations {
                if variation.is_empty() {
                    continue;
                }
                index += 1;
                self.flush();
                self.flush_prefix();
                let label = bgn_label(label, depth, index);
                self.prefix = Some(format!("|{label}. "));
                self.line(variation, &before, ply, depth + 1, &label)?;
                self.flush();
                self.flush_prefix();
                push_line(&mut self.out, "||");
            }

            ply += 1;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use shakmaty::{fen::Fen, san::San};

    use super::*;
    use crate::game::GameNode;

    fn node(position: &mut Chess, san: &str, comment: &str) -> GameNode {
        let m = san.parse::<San>().unwrap().to_move(position).unwrap();
        position.play_unchecked(m);
        GameNode {
            mov: Some(m),
            comment: comment.to_string(),
            ..GameNode::default()
        }
    }

    fn line(position: &Chess, sans: &[&str]) -> Vec<GameNode> {
        let mut position = position.clone();
        sans.iter()
            .map(|san| node(&mut position, san, ""))
            .collect()
    }

    /// A game with a header, comments, NAGs, nested variations, a capture, a check and
    /// castling.
    fn sample() -> Game {
        let start = Chess::default();
        let mut nodes = line(
            &start,
            &["e4", "e5", "Nf3", "Nc6", "Bb5", "a6", "Bxc6", "dxc6"],
        );
        nodes[4].comment = "The Spanish. A classic [%clk 1:30:00]".to_string();
        nodes[4].nags.push(1);
        nodes[5].nags.push(14);
        nodes[5].nags.push(36);
        let mut after_nc6 = start.clone();
        for node in &nodes[..4] {
            after_nc6.play_unchecked(node.mov.unwrap());
        }
        let mut italian = line(&after_nc6, &["Bc4", "Bc5"]);
        let mut after_bc4 = after_nc6.clone();
        after_bc4.play_unchecked(italian[0].mov.unwrap());
        italian[1].variations.push(GameLine {
            comment: String::new(),
            nodes: line(&after_bc4, &["Nf6"]),
        });
        nodes[4].variations.push(GameLine {
            comment: "Or".to_string(),
            nodes: italian,
        });
        nodes[4].variations.push(GameLine {
            comment: String::new(),
            nodes: line(&after_nc6, &["d4"]),
        });
        Game {
            event: "Club Championship".to_string(),
            site: "?".to_string(),
            date: GameDate {
                year: 2024,
                month: 3,
                day: 7,
            },
            round: "2".to_string(),
            white: "Deniz, Ugur".to_string(),
            black: "Martin, Che".to_string(),
            white_elo: 1850,
            result: GameResult::WhiteWins,
            eco: "C68".to_string(),
            tags: vec![
                ("Opening".to_string(), "Ruy Lopez".to_string()),
                ("Annotator".to_string(), "jja".to_string()),
            ],
            line: GameLine {
                comment: String::new(),
                nodes,
            },
            ..Game::default()
        }
    }

    #[test]
    fn test_access_language_from_path() {
        let en = Some("en_US.UTF-8".to_string());
        for (path, language) in [
            ("foo.en.txt", Language::English),
            ("foo.DE.txt", Language::German),
            ("dir.x/foo.tr.txt", Language::Turkish),
            ("foo.txt", Language::English),
        ] {
            assert_eq!(
                text_language_with_locale(Path::new(path), en.clone()),
                Ok(language),
                "{path}"
            );
        }
        assert_eq!(
            text_language_with_locale(Path::new("foo.fr.txt"), en.clone()),
            Err(LanguageError::UnsupportedCode("fr".to_string()))
        );
        assert_eq!(
            text_language_with_locale(Path::new("foo.v2.txt"), en),
            Err(LanguageError::UnsupportedCode("v2".to_string()))
        );
        assert_eq!(
            text_language_with_locale(Path::new("foo.txt"), Some("C".to_string())),
            Err(LanguageError::UnsupportedLocale("C".to_string()))
        );
        assert_eq!(
            text_language_with_locale(Path::new("foo.txt"), None),
            Err(LanguageError::NoLocale)
        );
        for (locale, language) in [
            ("de_DE.UTF-8", Some(Language::German)),
            ("tr-TR", Some(Language::Turkish)),
            ("en", Some(Language::English)),
            ("en_GB@euro", Some(Language::English)),
            ("POSIX", None),
            ("fr_FR", None),
        ] {
            assert_eq!(Language::from_locale(locale), language, "{locale}");
        }
    }

    #[test]
    fn test_access_text_format_code() {
        for format in TEXT_FORMATS {
            assert_eq!(TextFormat::from_code(format.code()), Some(format));
        }
        assert_eq!(
            TextFormat::from_code("DE"),
            Some(TextFormat::Text(Language::German))
        );
        assert_eq!(TextFormat::from_code("BGN"), Some(TextFormat::Bgn));
        assert_eq!(TextFormat::from_code("fr"), None);
        assert_eq!(TextFormat::from_code(""), None);
        assert_eq!(TextFormat::Text(Language::Turkish).extension(), "tr.txt");
        assert_eq!(TextFormat::Bgn.extension(), "bgn");
    }

    #[test]
    fn test_access_san_words() {
        let fen: Fen = "r3k2r/1P4P1/8/3pP3/3N4/8/8/R3K2R w KQkq d6 0 1"
            .parse()
            .unwrap();
        let position: Chess = fen.into_position(CastlingMode::Standard).unwrap();
        let cases = [
            ("O-O", ["Short castling", "Kurze Rochade", "Kısa rok"]),
            ("O-O-O", ["Long castling", "Lange Rochade", "Uzun rok"]),
            (
                "exd6",
                [
                    "Echo takes Delta 6, en passant",
                    "Eva schlägt David 6, en passant",
                    "Edirne alır Denizli 6, geçerken alma",
                ],
            ),
            (
                "bxa8=Q",
                [
                    "Bravo takes Alpha 8, promotes to Queen, check",
                    "Bella schlägt Anna 8, Umwandlung in Dame, Schach",
                    "Bolu alır Adana 8, vezire terfi, şah",
                ],
            ),
            (
                "g8=N",
                [
                    "Golf 8, promotes to Knight",
                    "Gustav 8, Umwandlung in Springer",
                    "Giresun 8, ata terfi",
                ],
            ),
            (
                "Nf3",
                ["Knight Foxtrot 3", "Springer Felix 3", "At Fatsa 3"],
            ),
        ];
        for (san, expected) in cases {
            for (language, expected) in LANGUAGES.into_iter().zip(expected) {
                let mut position = position.clone();
                let m = san.parse::<San>().unwrap().to_move(&position).unwrap();
                let en_passant = m.is_en_passant();
                let san = SanPlus::from_move_and_play_unchecked(&mut position, m);
                assert_eq!(
                    san_words(language.words(), &san, en_passant),
                    expected,
                    "{san}"
                );
            }
        }

        // Disambiguation by file and by rank, and checkmate.
        let fen: Fen = "6k1/5ppp/8/R7/8/8/8/R5K1 w - - 0 1".parse().unwrap();
        let position: Chess = fen.into_position(CastlingMode::Standard).unwrap();
        for (san, expected) in [
            ("R1a3", "Rook 1 Alpha 3"),
            ("Ra8#", "Rook Alpha 8, checkmate"),
        ] {
            let mut position = position.clone();
            let m = san.parse::<San>().unwrap().to_move(&position).unwrap();
            let san = SanPlus::from_move_and_play_unchecked(&mut position, m);
            assert_eq!(san_words(&ENGLISH, &san, false), expected);
        }
        let fen: Fen = "6k1/8/8/8/8/8/8/1N3NK1 w - - 0 1".parse().unwrap();
        let mut position: Chess = fen.into_position(CastlingMode::Standard).unwrap();
        let m = "Nbd2".parse::<San>().unwrap().to_move(&position).unwrap();
        let san = SanPlus::from_move_and_play_unchecked(&mut position, m);
        assert_eq!(san_words(&GERMAN, &san, false), "Springer Bella David 2");
    }

    #[test]
    fn test_access_nags() {
        assert_eq!(nag_words(&ENGLISH, 0), None);
        assert_eq!(nag_words(&ENGLISH, 3).unwrap(), "an excellent move");
        assert_eq!(nag_words(&ENGLISH, 7).unwrap(), "forced move");
        assert_eq!(
            nag_words(&ENGLISH, 15).unwrap(),
            "black stands slightly better"
        );
        assert_eq!(nag_words(&ENGLISH, 36).unwrap(), "White has the initiative");
        assert_eq!(
            nag_words(&ENGLISH, 94).unwrap(),
            "White has poor rook placement"
        );
        assert_eq!(nag_words(&ENGLISH, 146).unwrap(), "a novelty");
        assert_eq!(
            nag_words(&GERMAN, 6).unwrap(),
            "ein Zug von zweifelhaftem Wert"
        );
        assert_eq!(
            nag_words(&GERMAN, 18).unwrap(),
            "Weiss hat entscheidenden Vorteil"
        );
        assert_eq!(
            nag_words(&GERMAN, 133).unwrap(),
            "Schwarz hat mäßiges Gegenspiel"
        );
        assert_eq!(nag_words(&GERMAN, 213).unwrap(), "im Bauernmehrbesitz");
        assert_eq!(nag_words(&GERMAN, 200).unwrap(), "Anmerkung 200");
        assert_eq!(nag_words(&TURKISH, 1).unwrap(), "Güçlü hamle");
        assert_eq!(nag_words(&TURKISH, 139).unwrap(), "ciddi zaman baskısı");
        assert_eq!(nag_words(&TURKISH, 146).unwrap(), "yenilik");
        assert_eq!(nag_words(&TURKISH, 147).unwrap(), "işaret 147");
        for language in LANGUAGES {
            let nags = language.words().nags;
            assert!(nags.windows(2).all(|pair| pair[0].0 < pair[1].0));
            assert!(nags.iter().all(|&(nag, text)| nag > 0 && !text.is_empty()));
            assert!((1..=139).all(|nag| nags.binary_search_by_key(&nag, |&(n, _)| n).is_ok()));
        }
    }

    #[test]
    fn test_access_comment_sentences() {
        let start = Chess::default();
        let en = |comment: &str| comment_sentences(&ENGLISH, Notation::Words, &start, comment);
        let de = |comment: &str| comment_sentences(&GERMAN, Notation::Words, &start, comment);
        let tr = |comment: &str| comment_sentences(&TURKISH, Notation::Words, &start, comment);
        let bgn = |comment: &str| comment_sentences(&ENGLISH, Notation::Algebraic, &start, comment);

        // Sentences.
        assert_eq!(
            en("  White is better.  Why? \"Space\". e.g. f5"),
            vec!["White is better.", "Why?", "\"Space\". e.g. f5"]
        );

        // Coloured squares and arrows, grouped by colour.
        assert_eq!(
            en("Look [%csl Gd4,Re5,Gf5][%cal Rd2g5,Bd5e7] here"),
            vec![
                "Look",
                "Marked squares, green: Delta 4, Foxtrot 5.",
                "Marked squares, red: Echo 5.",
                "Arrows, red: from Delta 2 to Golf 5.",
                "Arrows, blue: from Delta 5 to Echo 7.",
                "here",
            ]
        );
        assert_eq!(
            de("[%csl Yd4][%cal Gd2d4]"),
            vec![
                "Markierte Felder, gelb: David 4.",
                "Pfeile, grün: von David 2 nach David 4.",
            ]
        );
        assert_eq!(
            tr("[%cal Gd2d4]"),
            vec!["Oklar, yeşil: Denizli 2 karesinden Denizli 4 karesine."]
        );
        assert_eq!(
            bgn("[%csl Gd4][%cal Rd2d4]"),
            vec!["Marked squares, green: d4.", "Arrows, red: from d2 to d4."]
        );
        // Scid marks.
        assert_eq!(
            en("[%mark e4 darkBlue] [%arrow e2 e4] [%mark h8]"),
            vec![
                "Marked squares, dark blue: Echo 4.",
                "Arrows: from Echo 2 to Echo 4.",
                "Marked squares: Hotel 8.",
            ]
        );

        // Scidb marks keep their shape, unknown colours are named as they are.
        assert_eq!(
            en(
                "[%draw full,e4,green] [%draw square,d4,red] [%draw circle,c3,red] \
                [%draw disk,h8] [%draw arrow,e2,e4,cyan] [%draw !,f7,red] [%draw a5]"
            ),
            vec![
                "Marked squares, green: Echo 4.",
                "Framed squares, red: Delta 4.",
                "Circles, red: Charlie 3.",
                "Disks: Hotel 8.",
                "Arrows, colour cyan: from Echo 2 to Echo 4.",
                "Character !, red: Foxtrot 7.",
                "Marked squares: Alpha 5.",
            ]
        );
        assert_eq!(
            en("[%csl Oc4,Cf4,Oe4][%cal Oe8g8]"),
            vec![
                "Marked squares, colour O: Charlie 4, Echo 4.",
                "Marked squares, colour C: Foxtrot 4.",
                "Arrows, colour O: from Echo 8 to Golf 8.",
            ]
        );
        assert_eq!(
            de("[%draw circle,c3,purple] [%csl Xd4]"),
            vec![
                "Kreise, lila: Cäsar 3.",
                "Markierte Felder, Farbe X: David 4."
            ]
        );
        assert_eq!(
            tr("[%draw disk,c3,blue] [%draw ?,d4] [%csl Xd4]"),
            vec![
                "Diskler, mavi: Ceyhan 3.",
                "? işareti: Denizli 4.",
                "İşaretli kareler, X rengi: Denizli 4.",
            ]
        );
        // Blanks around the operands.
        assert_eq!(
            en("[%csl Rd4 , Gc3,Yh8 ]"),
            vec![
                "Marked squares, red: Delta 4.",
                "Marked squares, green: Charlie 3.",
                "Marked squares, yellow: Hotel 8.",
            ]
        );

        // Clocks.
        assert_eq!(
            en("[%clk 1:05:01] [%emt 0:00:01] [%egt 0:00:00] [%mct 17:10:42] [%emt 1:42.34]"),
            vec![
                "Time left: 1:05:01.",
                "Time for the move: 0:00:01.",
                "Total time used: 0:00:00.",
                "Mechanical clock: 17:10:42.",
                "Time for the move: 1:42.34.",
            ]
        );
        assert_eq!(
            de("[%clk 2:00:00] [%clk 0:01:30.5]"),
            vec!["Restzeit: 2:00:00.", "Restzeit: 0:01:30.5."]
        );
        assert_eq!(tr("[%clk 0:03:00]"), vec!["Kalan süre: 0:03:00."]);

        // Evaluations.
        assert_eq!(
            en("[%eval -1.25] [%eval 0.17,22] [%eval #3] [%eval #-2]"),
            vec![
                "Evaluation: -1.25.",
                "Evaluation: 0.17 (depth 22).",
                "Evaluation: mate in 3 for White.",
                "Evaluation: mate in 2 for Black.",
            ]
        );
        assert_eq!(
            de("[%eval 0.5,20] Gut. [%eval #-3]"),
            vec![
                "Bewertung: 0,5 (Tiefe 20).",
                "Gut.",
                "Bewertung: Matt in 3 für Schwarz.",
            ]
        );
        assert_eq!(
            tr("[%eval #1]"),
            vec!["Değerlendirme: Beyaz için 1 hamlede mat."]
        );

        // Training questions, the moves are played in the position of the comment.
        let tqu = "[%tqu \"How does White win? Think.\",\"Look at f7\",\"\",Nf3,\"Right, \
                   develops.\",10,e4,\"\",1,Ke2,\"\",0]";
        assert_eq!(
            en(tqu),
            vec![
                "Training question: How does White win?",
                "Think.",
                "Hint: Look at f7.",
                "Answer: Knight Foxtrot 3, 10 points.",
                "Right, develops.",
                "Answer: Echo 4, 1 point.",
                "Answer: Ke2, 0 points.",
            ]
        );
        assert_eq!(
            bgn("[%tqu \"Find it\",\"\",\"\",Nf3,\"\",10]"),
            vec!["Training question: Find it.", "Answer: Nf3, 10 points."]
        );
        assert_eq!(
            en("[%tqu \"Find it\"]"),
            vec!["Training question: Find it."]
        );

        // Medals.
        assert_eq!(en("[%mdl 32768]"), vec!["Medals: user."]);
        assert_eq!(de("[%mdl 9]"), vec!["Medaillen: beste Partie, Neuerung."]);
        assert_eq!(tr("[%mdl 8192]"), vec!["Madalyalar: taktik hata."]);

        // PocketBook Chess.
        assert_eq!(en("[%pbcur]"), vec!["Current move in PocketBook Chess."]);

        // Unknown and malformed commands are kept with their name.
        assert_eq!(
            en("[%evp 0,53,31] [%csl d4] [%clk soon] [%mdl 0] [%ccsnt 2011.06.16]"),
            vec![
                "Command evp: 0,53,31.",
                "Command csl: d4.",
                "Command clk: soon.",
                "Command mdl: 0.",
                "Command ccsnt: 2011.06.16.",
            ]
        );
        assert_eq!(de("[%foo]"), vec!["Befehl foo."]);
        assert_eq!(tr("[%foo bar]"), vec!["Komut foo: bar."]);

        // Not commands: unterminated or with an invalid name.
        assert_eq!(
            en("unterminated [%clk 0:01"),
            vec!["unterminated [%clk 0:01"]
        );
        assert_eq!(en("odd [%] [%a-b c]"), vec!["odd [%] [%a-b c]"]);
        // A quoted operand may contain a closing bracket.
        assert_eq!(
            en("[%tqu \"Is ] fine?\"]"),
            vec!["Training question: Is ] fine?"]
        );
    }

    #[test]
    fn test_access_text_en() {
        assert_eq!(
            game_to_text(&sample(), 1, Language::English).unwrap(),
            "Game 1.\n\
             White: Deniz, Ugur, Elo 1850.\n\
             Black: Martin, Che.\n\
             Event: Club Championship.\n\
             Date: 7 March 2024.\n\
             Round: 2.\n\
             Opening: C68, Ruy Lopez.\n\
             Annotator: jja.\n\
             Result: White wins.\n\
             Moves: 4.\n\
             1: Echo 4; Echo 5.\n\
             2: Knight Foxtrot 3; Knight Charlie 6.\n\
             3: Bishop Bravo 5 (a very good move). Time left: White 1:30:00.\n\
             Comment:\n\
             The Spanish.\n\
             A classic\n\
             End of comment.\n\
             Variation 1.\n\
             Comment:\n\
             Or\n\
             End of comment.\n\
             3: Bishop Charlie 4; Bishop Charlie 5.\n\
             Variation 1, level 2.\n\
             3, Black: Knight Foxtrot 6.\n\
             End of variation 1, level 2.\n\
             End of variation 1.\n\
             Variation 2.\n\
             3: Delta 4.\n\
             End of variation 2.\n\
             3, Black: Alpha 6 (white stands slightly better, White has the initiative).\n\
             4: Bishop takes Charlie 6; Delta takes Charlie 6.\n\
             Result: White wins.\n\
             End of game 1.\n\n"
        );
    }

    #[test]
    fn test_access_text_de_tr() {
        let de = game_to_text(&sample(), 2, Language::German).unwrap();
        assert!(de.starts_with(
            "Partie 2.\nWeiss: Deniz, Ugur, Elo 1850.\nSchwarz: Martin, Che.\n\
             Turnier: Club Championship.\nDatum: 7. März 2024.\nRunde: 2.\n"
        ));
        assert!(de.contains(
            "3: Läufer Bella 5 (ein sehr guter Zug). Restzeit: Weiss 1:30:00.\n\
             Kommentar:\nThe Spanish.\nA classic\n\
             Ende des Kommentars.\nVariante 1.\n"
        ));
        assert!(de.contains("Variante 1, Ebene 2.\n3, Schwarz: Springer Felix 6.\n"));
        assert!(de.contains(
            "3, Schwarz: Anna 6 (Weiss steht etwas besser, Weiss hat die Initiative).\n\
             4: Läufer schlägt Cäsar 6; David schlägt Cäsar 6.\n\
             Ergebnis: Weiss gewinnt.\nEnde der Partie 2.\n\n"
        ));

        let tr = game_to_text(&sample(), 3, Language::Turkish).unwrap();
        assert!(tr.starts_with(
            "Oyun 3.\nBeyaz: Deniz, Ugur, Elo 1850.\nSiyah: Martin, Che.\n\
             Turnuva: Club Championship.\nTarih: 7 Mart 2024.\nTur: 2.\n\
             Açılış: C68, Ruy Lopez.\nYorumcu: jja.\nSonuç: Beyaz kazanır.\nHamle sayısı: 4.\n\
             1: Edirne 4; Edirne 5.\n2: At Fatsa 3; At Ceyhan 6.\n"
        ));
        assert!(tr.contains(
            "3: Fil Bolu 5 (Güçlü hamle). Kalan süre: Beyaz 1:30:00.\nYorum:\nThe Spanish.\nA classic\nYorum bitti.\n"
        ));
        assert!(tr.contains("Varyant 1, seviye 2 bitti.\nVaryant 1 bitti.\nVaryant 2.\n"));
        assert!(tr.ends_with(
            "4: Fil alır Ceyhan 6; Denizli alır Ceyhan 6.\nSonuç: Beyaz kazanır.\nOyun 3 bitti.\n\n"
        ));
    }

    #[test]
    fn test_access_bgn() {
        assert_eq!(
            game_to_bgn(&sample(), 1).unwrap(),
            "Game 1.\n\
             White: Deniz, Ugur, Elo 1850.\n\
             Black: Martin, Che.\n\
             Event: Club Championship.\n\
             Date: 7 March 2024.\n\
             Round: 2.\n\
             Opening: C68, Ruy Lopez.\n\
             Annotator: jja.\n\
             Result: White wins.\n\
             Moves: 4.\n\
             \n\
             1. e4 e5\n\
             2. Nf3 Nc6\n\
             3. Bb5! (Time left: White 1:30:00)\n\
             \n\
             | The Spanish.\n\
             A classic\n\
             ||\n\
             \n\
             |A.\n\
             \n\
             | Or\n\
             ||\n\
             \n\
             3. Bc4 Bc5\n\
             |A1. 3... Nf6\n\
             ||\n\
             ||\n\
             |B. 3. d4\n\
             ||\n\
             3... a6 (white stands slightly better, White has the initiative)\n\
             4. Bxc6 dxc6\n\
             \n\
             Result: White wins.\n\
             End of game 1.\n\n"
        );
    }

    #[test]
    fn test_access_bgn_labels() {
        assert_eq!(bgn_label("", 1, 1), "A");
        assert_eq!(bgn_label("", 1, 26), "Z");
        assert_eq!(bgn_label("", 1, 27), "AA");
        assert_eq!(bgn_label("A", 2, 2), "A2");
        assert_eq!(bgn_label("A2", 3, 1), "A2a");
        assert_eq!(bgn_label("A2a", 4, 3), "A2a3");
        assert_eq!(bgn_label("A2a3", 5, 2), "A2a3b");
    }

    #[test]
    fn test_access_bgn_comment_with_move() {
        assert!(starts_with_move("6. Ng5 is also good."));
        assert!(starts_with_move("Nf3 is the main line."));
        assert!(starts_with_move("exd5, recapturing."));
        assert!(starts_with_move("O-O was safer."));
        assert!(!starts_with_move("White is better."));
        assert!(!starts_with_move("A classic."));

        let start = Chess::default();
        let mut nodes = line(&start, &["e4"]);
        nodes[0].comment = "Nf3 is also good. White is fine.".to_string();
        let game = Game {
            line: GameLine {
                comment: String::new(),
                nodes,
            },
            ..Game::default()
        };
        assert!(game_to_bgn(&game, 1)
            .unwrap()
            .contains("\n1. e4\n\n| Comment: Nf3 is also good.\nWhite is fine.\n||\n\n"));
    }

    #[test]
    fn test_access_position() {
        let fen: Fen = "r3k3/pp6/8/3pP3/8/8/5PPP/6K1 w q d6 0 21".parse().unwrap();
        let setup: Chess = fen.into_position(CastlingMode::Standard).unwrap();
        let mut position = setup.clone();
        let nodes = vec![node(&mut position, "exd6", "")];
        let game = Game {
            setup: Some(setup),
            line: GameLine {
                comment: String::new(),
                nodes,
            },
            ..Game::default()
        };
        let text = game_to_text(&game, 1, Language::English).unwrap();
        assert!(text.contains(
            "Start position:\n\
             White pieces: 5.\n\
             King: Golf 1.\n\
             Pawns: Echo 5, Foxtrot 2, Golf 2, Hotel 2.\n\
             Black pieces: 5.\n\
             King: Echo 8.\n\
             Rook: Alpha 8.\n\
             Pawns: Alpha 7, Bravo 7, Delta 5.\n\
             Move 21, White to move.\n\
             Castling: Black long.\n\
             En passant: Delta 6.\n\
             21: Echo takes Delta 6, en passant.\n"
        ));
        let tr = game_to_text(&game, 1, Language::Turkish).unwrap();
        assert!(tr.contains("Hamle 21, hamle sırası beyazda.\nRok: Siyah uzun.\n"));
        let bgn = game_to_bgn(&game, 1).unwrap();
        assert!(bgn.contains("Pawns: e5, f2, g2, h2.\n"));
        assert!(bgn.contains("\n21. exd6\n"));

        // A game starting with a move of Black.
        let fen: Fen = "4k3/8/8/8/8/8/8/4K3 b - - 0 40".parse().unwrap();
        let setup: Chess = fen.into_position(CastlingMode::Chess960).unwrap();
        let nodes = line(&setup, &["Kd7", "Kd2"]);
        let game = Game {
            setup: Some(setup),
            line: GameLine {
                comment: String::new(),
                nodes,
            },
            ..Game::default()
        };
        let text = game_to_text(&game, 1, Language::English).unwrap();
        assert!(text.contains("Start position:\nVariant: Chess960.\n"));
        assert!(text.contains("Moves: 2.\n"));
        assert!(text.ends_with("40, Black: King Delta 7.\n41: King Delta 2.\nEnd of game 1.\n\n"));
        assert!(!text.contains("Result:"));
        assert!(game_to_bgn(&game, 1)
            .unwrap()
            .contains("\n40... Kd7\n41. Kd2\n"));
    }

    #[test]
    fn test_access_empty_game() {
        let game = Game {
            white: "?".to_string(),
            ..Game::default()
        };
        assert_eq!(
            game_to_text(&game, 7, Language::English).unwrap(),
            "Game 7.\nEnd of game 7.\n\n"
        );
        assert_eq!(
            game_to_bgn(&game, 7).unwrap(),
            "Game 7.\n\nEnd of game 7.\n\n"
        );

        // Consecutive comments are separated by a single empty line.
        let game = Game {
            line: GameLine {
                comment: "First.".to_string(),
                nodes: Vec::new(),
            },
            ..Game::default()
        };
        assert_eq!(
            game_to_bgn(&game, 1).unwrap(),
            "Game 1.\n\n| First.\n||\n\nEnd of game 1.\n\n"
        );
    }

    #[test]
    fn test_access_move_info() {
        let start = Chess::default();
        let mut nodes = line(&start, &["e4", "e5", "Nf3", "Nc6", "Bb5"]);
        nodes[0].comment = "[%clk 0:03:00] [%eval 0.3,20]".to_string();
        nodes[1].comment = "[%eval -0.1] [%clk 0:02:58]".to_string();
        nodes[2].comment = "[%clk 0:02:59] Develops. [%cal Gf3e5]".to_string();
        nodes[3].comment = "[%clk 0:02:50][%emt 0:00:08]".to_string();
        nodes[4].comment = "[%clk soon] [%eval #-3]".to_string();
        let game = Game {
            line: GameLine {
                comment: String::new(),
                nodes,
            },
            ..Game::default()
        };
        assert!(game_to_text(&game, 1, Language::English).unwrap().contains(
            "1: Echo 4; Echo 5. Time left: White 0:03:00, Black 0:02:58. \
             Evaluation: White 0.3 (depth 20), Black -0.1.\n\
             2: Knight Foxtrot 3. Time left: White 0:02:59.\n\
             Comment:\nDevelops.\nArrows, green: from Foxtrot 3 to Echo 5.\nEnd of comment.\n\
             2, Black: Knight Charlie 6. Time left: Black 0:02:50. \
             Time for the move: Black 0:00:08.\n\
             3: Bishop Bravo 5. Evaluation: White mate in 3 for Black.\n\
             Comment:\nCommand clk: soon.\nEnd of comment.\n"
        ));
        assert!(game_to_text(&game, 1, Language::German).unwrap().contains(
            "1: Eva 4; Eva 5. Restzeit: Weiss 0:03:00, Schwarz 0:02:58. \
             Bewertung: Weiss 0,3 (Tiefe 20), Schwarz -0,1.\n"
        ));
        assert!(game_to_text(&game, 1, Language::Turkish).unwrap().contains(
            "1: Edirne 4; Edirne 5. Kalan süre: Beyaz 0:03:00, Siyah 0:02:58. \
             Değerlendirme: Beyaz 0,3 (derinlik 20), Siyah -0,1.\n"
        ));
        assert!(game_to_bgn(&game, 1).unwrap().contains(
            "\n1. e4 e5 (Time left: White 0:03:00, Black 0:02:58; \
             Evaluation: White 0.3 (depth 20), Black -0.1)\n\
             2. Nf3 (Time left: White 0:02:59)\n\n\
             | Develops.\nArrows, green: from f3 to e5.\n||\n\n\
             2... Nc6 (Time left: Black 0:02:50; Time for the move: Black 0:00:08)\n\
             3. Bb5 (Evaluation: White mate in 3 for Black)\n\n\
             | Command clk: soon.\n||\n"
        ));
    }

    #[test]
    fn test_access_null_move() {
        let start = Chess::default();
        let mut nodes = line(&start, &["e4"]);
        nodes.push(GameNode::default());
        let game = Game {
            line: GameLine {
                comment: String::new(),
                nodes,
            },
            ..Game::default()
        };
        assert!(game_to_text(&game, 1, Language::German)
            .unwrap()
            .contains("1: Eva 4; Nullzug.\n"));
        assert!(game_to_bgn(&game, 1).unwrap().contains("\n1. e4 --\n"));
    }
}
