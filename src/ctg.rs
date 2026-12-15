//
// jja: swiss army knife for chess file formats
// src/ctg.rs: CTG constants and utilities
//
// Copyright (c) 2023 Ali Polatel <alip@chesswob.org>
// Based in part upon remoteglot which is:
//     Copyright 2007 Steinar H. Gunderson <steinar+remoteglot@gunderson.no>
//     Licensed under the GNU General Public License, version 2.
// Based in part upon cbvault which is:
//     Copyright (c) 2026 the cbvault contributors
//     Licensed under the MIT License.
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt::{self, Display, Formatter};

use console::style;
use shakmaty::{
    uci::UciMove, CastlingSide, Chess, Color, File, Piece, Position, Rank, Role, Square,
};

/// An enumeration representing Numeric Annotation Glyphs (NAGs)
///
/// # NAG Groupings
///
/// - `$0`: provided for the convenience of software designers as a placeholder value; should not
///   appear in PGN files and has no typographic representation.
/// - `$1-$9`: Move assessments (used by jja for weight/priority calculation during CTG->{BIN,ABK}
///   conversion)
/// - `$10-$135`: Positional assessments
/// - `$136-$139`: Time Pressure Commentaries
/// - `$140+`: not defined (some non-standard NAGs defined in this range)
#[derive(Debug, Eq, PartialEq, Copy, Clone, PartialOrd, Ord)]
#[repr(u8)]
pub enum Nag {
    /// Null annotation
    Null,
    /// A good move, commonly known as "!"
    Good,
    /// A mistake, commonly known as "?"
    Mistake,
    /// A hard move, commonly known as "!!"
    Hard,
    /// A blunder, commonly known as "??"
    Blunder,
    /// An interesting move, commonly known as "!?"
    Interesting,
    /// A dubious move, commonly known as "?!"
    Dubious,
    /// A forced move, also known as "□"
    Forced,
    /// A singular move (no reasonable alternatives)
    Only,
    /// Worst move
    Worst,
    /// Drawish position or even
    Drawish,
    /// Equal chances, quiet position
    EqualQuiet,
    /// Equal chances, active position
    EqualActive,
    /// Unclear position
    Unclear,
    /// White has a slight advantage
    SlightEdgeWhite,
    /// Black has a slight advantage
    SlightEdgeBlack,
    /// White has a moderate advantage
    ModerateAdvantageWhite,
    /// Black has a moderate advantage
    ModerateAdvantageBlack,
    /// White has a decisive advantage
    DecisiveAdvantageWhite,
    /// Black has a decisive advantage
    DecisiveAdvantageBlack,
    /// White has a crushing advantage (Black should resign)
    CrushingAdvantageWhite,
    /// Black has a crushing advantage (White should resign)
    CrushingAdvantageBlack,
    /// White is in zugzwang, also known as "⊙"
    ZugzwangWhite,
    /// Black is in zugzwang, also known as "⊙"
    ZugzwangBlack,
    /// White has a slight space advantage
    SlightSpaceAdvantageWhite,
    /// Black has a slight space advantage
    SlightSpaceAdvantageBlack,
    /// White has a moderate space advantage, also known as "○"
    ModerateSpaceAdvantageWhite,
    /// Black has a moderate space advantage, also known as "○"
    ModerateSpaceAdvantageBlack,
    /// White has a decisive space advantage
    DecisiveSpaceAdvantageWhite,
    /// Black has a decisive space advantage
    DecisiveSpaceAdvantageBlack,
    /// White has a slight time (development) advantage
    SlightDevelopmentAdvantageWhite,
    /// Black has a slight time (development) advantage
    SlightDevelopmentAdvantageBlack,
    /// White has a moderate time (development) advantage, also known as "⟳"
    ModerateDevelopmentAdvantageWhite,
    /// Black has a moderate time (development) advantage, also known as "⟳"
    ModerateDevelopmentAdvantageBlack,
    /// White has a decisive time (development) advantage
    DecisiveDevelopmentAdvantageWhite,
    /// Black has a decisive time (development) advantage
    DecisiveDevelopmentAdvantageBlack,
    /// White has the initiative, also known as "↑"
    InitiativeWhite,
    /// Black has the initiative, also known as "↑"
    InitiativeBlack,
    /// White has a lasting initiative
    LastingInitiativeWhite,
    /// Black has a lasting initiative
    LastingInitiativeBlack,
    /// White has the attack, also known as "→"
    AttackWhite,
    /// Black has the attack, also known as "→"
    AttackBlack,
    /// White has insufficient compensation for material deficit
    InsufficientCompensationWhite,
    /// Black has insufficient compensation for material deficit
    InsufficientCompensationBlack,
    /// White has sufficient compensation for material deficit, also known as "⯹"
    SufficientCompensationWhite,
    /// Black has sufficient compensation for material deficit, also known as "⯹"
    SufficientCompensationBlack,
    /// White has more than adequate compensation for material deficit
    MoreThanAdequateCompensationWhite,
    /// Black has more than adequate compensation for material deficit
    MoreThanAdequateCompensationBlack,
    /// White has a slight center control advantage
    SlightCenterControlAdvantageWhite,
    /// Black has a slight center control advantage
    SlightCenterControlAdvantageBlack,
    /// White has a moderate center control advantage
    ModerateCenterControlAdvantageWhite,
    /// Black has a moderate center control advantage
    ModerateCenterControlAdvantageBlack,
    /// White has a decisive center control advantage
    DecisiveCenterControlAdvantageWhite,
    /// Black has a decisive center control advantage
    DecisiveCenterControlAdvantageBlack,
    /// White has a slight kingside control advantage
    SlightKingSideControlAdvantageWhite,
    /// Black has a slight kingside control advantage
    SlightKingSideControlAdvantageBlack,
    /// White has a moderate kingside control advantage
    ModerateKingSideControlAdvantageWhite,
    /// Black has a moderate kingside control advantage
    ModerateKingSideControlAdvantageBlack,
    /// White has a decisive kingside control advantage
    DecisiveKingSideControlAdvantageWhite,
    /// Black has a decisive kingside control advantage
    DecisiveKingSideControlAdvantageBlack,
    /// White has a slight queenside control advantage
    SlightQueenSideControlAdvantageWhite,
    /// Black has a slight queenside control advantage
    SlightQueenSideControlAdvantageBlack,
    /// White has a moderate queenside control advantage
    ModerateQueenSideControlAdvantageWhite,
    /// Black has a moderate queenside control advantage
    ModerateQueenSideControlAdvantageBlack,
    /// White has a decisive queenside control advantage
    DecisiveQueenSideControlAdvantageWhite,
    /// Black has a decisive queenside control advantage
    DecisiveQueenSideControlAdvantageBlack,
    /// White has a vulnerable first rank
    VulnerableFirstRankWhite,
    /// Black has a vulnerable first rank
    VulnerableFirstRankBlack,
    /// White has a well protected first rank
    WellProtectedFirstRankWhite,
    /// Black has a well protected first rank
    WellProtectedFirstRankBlack,
    /// White has a poorly protected king
    PoorlyProtectedKingWhite,
    /// Black has a poorly protected king
    PoorlyProtectedKingBlack,
    /// White has a well protected king
    WellProtectedKingWhite,
    /// Black has a well protected king
    WellProtectedKingBlack,
    /// White has a poorly placed king
    PoorlyPlacedKingWhite,
    /// Black has a poorly placed king
    PoorlyPlacedKingBlack,
    /// White has a well placed king
    WellPlacedKingWhite,
    /// Black has a well placed king
    WellPlacedKingBlack,
    /// White has a very weak pawn structure
    VeryWeakPawnStructureWhite,
    /// Black has a very weak pawn structure
    VeryWeakPawnStructureBlack,
    /// White has a moderately weak pawn structure
    ModeratelyWeakPawnStructureWhite,
    /// Black has a moderately weak pawn structure
    ModeratelyWeakPawnStructureBlack,
    /// White has a moderately strong pawn structure
    ModeratelyStrongPawnStructureWhite,
    /// Black has a moderately strong pawn structure
    ModeratelyStrongPawnStructureBlack,
    /// White has a very strong pawn structure
    VeryStrongPawnStructureWhite,
    /// Black has a very strong pawn structure
    VeryStrongPawnStructureBlack,
    /// White has poor knight placement
    PoorKnightPlacementWhite,
    /// Black has poor knight placement
    PoorKnightPlacementBlack,
    /// White has good knight placement
    GoodKnightPlacementWhite,
    /// Black has good knight placement
    GoodKnightPlacementBlack,
    /// White has poor bishop placement
    PoorBishopPlacementWhite,
    /// Black has poor bishop placement
    PoorBishopPlacementBlack,
    /// White has good bishop placement
    GoodBishopPlacementWhite,
    /// Black has good bishop placement
    GoodBishopPlacementBlack,
    /// White has poor rook placement
    PoorRookPlacementWhite,
    /// Black has poor rook placement
    PoorRookPlacementBlack,
    /// White has good rook placement
    GoodRookPlacementWhite,
    /// Black has good rook placement
    GoodRookPlacementBlack,
    /// White has poor queen placement
    PoorQueenPlacementWhite,
    /// Black has poor queen placement
    PoorQueenPlacementBlack,
    /// White has good queen placement
    GoodQueenPlacementWhite,
    /// Black has good queen placement
    GoodQueenPlacementBlack,
    /// White has poor piece coordination
    PoorPieceCoordinationWhite,
    /// Black has poor piece coordination
    PoorPieceCoordinationBlack,
    /// White has good piece coordination
    GoodPieceCoordinationWhite,
    /// Black has good piece coordination
    GoodPieceCoordinationBlack,
    /// White has played the opening very poorly
    VeryPoorOpeningPlayWhite,
    /// Black has played the opening very poorly
    VeryPoorOpeningPlayBlack,
    /// White has played the opening poorly
    PoorOpeningPlayWhite,
    /// Black has played the opening poorly
    PoorOpeningPlayBlack,
    /// White has played the opening well
    WellOpeningPlayWhite,
    /// Black has played the opening well
    WellOpeningPlayBlack,
    /// White has played the opening very well
    VeryWellOpeningPlayWhite,
    /// Black has played the opening very well
    VeryWellOpeningPlayBlack,
    /// White has played the middlegame very poorly
    VeryPoorMiddleGamePlayWhite,
    /// Black has played the middlegame very poorly
    VeryPoorMiddleGamePlayBlack,
    /// White has played the middlegame poorly
    PoorMiddleGamePlayWhite,
    /// Black has played the middlegame poorly
    PoorMiddleGamePlayBlack,
    /// White has played the middlegame well
    WellMiddleGamePlayWhite,
    /// Black has played the middlegame well
    WellMiddleGamePlayBlack,
    /// White has played the middlegame very well
    VeryWellMiddleGamePlayWhite,
    /// Black has played the middlegame very well
    VeryWellMiddleGamePlayBlack,
    /// White has played the ending very poorly
    VeryPoorEndingPlayWhite,
    /// Black has played the ending very poorly
    VeryPoorEndingPlayBlack,
    /// White has played the ending poorly
    PoorEndingPlayWhite,
    /// Black has played the ending poorly
    PoorEndingPlayBlack,
    /// White has played the ending well
    WellEndingPlayWhite,
    /// Black has played the ending well
    WellEndingPlayBlack,
    /// White has played the ending very well
    VeryWellEndingPlayWhite,
    /// Black has played the ending very well
    VeryWellEndingPlayBlack,
    /// White has slight counterplay
    SlightCounterPlayWhite,
    /// Black has slight counterplay
    SlightCounterPlayBlack,
    /// White has moderate counterplay, also known as "⇆"
    ModerateCounterPlayWhite,
    /// Black has moderate counterplay, also known as "⇆"
    ModerateCounterPlayBlack,
    /// White has decisive counterplay, also known as "⇆"
    DecisiveCounterPlayWhite,
    /// Black has decisive counterplay, also known as "⇆"
    DecisiveCounterPlayBlack,
    /// White has moderate time control pressure
    ModerateTimeControlPressureWhite,
    /// Black has moderate time control pressure
    ModerateTimeControlPressureBlack,
    /// White has severe time control pressure, also known as zeitnot or "⨁"
    SevereTimeControlPressureWhite,
    /// Black has severe time control pressure, also known as zeitnot or "⨁"
    SevereTimeControlPressureBlack,
    /// With the idea..., also known as "∆"
    WithTheIdea,
    /// Aimed against..., also known as "∇"
    AimedAgainst,
    /// Better is..., also known as "⌓"
    BetterIs,
    /// Worse is..., also known as "<="
    WorseIs,
    /// Equivalent is..., also known as "=="
    EquivalentIs,
    /// Editorial Comment, also known as "RR"
    EditorialComment,
    /// Novelty, also known as "N"
    Novelty,
    /// Undefined
    Nag147,
    /// Undefined
    Nag148,
    /// Undefined
    Nag149,
    /// Undefined
    Nag150,
    /// Undefined
    Nag151,
    /// Undefined
    Nag152,
    /// Undefined
    Nag153,
    /// Undefined
    Nag154,
    /// Undefined
    Nag155,
    /// Undefined
    Nag156,
    /// Undefined
    Nag157,
    /// Undefined
    Nag158,
    /// Undefined
    Nag159,
    /// Undefined
    Nag160,
    /// Undefined
    Nag161,
    /// Undefined
    Nag162,
    /// Undefined
    Nag163,
    /// Undefined
    Nag164,
    /// Undefined
    Nag165,
    /// Undefined
    Nag166,
    /// Undefined
    Nag167,
    /// Undefined
    Nag168,
    /// Undefined
    Nag169,
    /// Undefined
    Nag170,
    /// Undefined
    Nag171,
    /// Undefined
    Nag172,
    /// Undefined
    Nag173,
    /// Undefined
    Nag174,
    /// Undefined
    Nag175,
    /// Undefined
    Nag176,
    /// Undefined
    Nag177,
    /// Undefined
    Nag178,
    /// Undefined
    Nag179,
    /// Undefined
    Nag180,
    /// Undefined
    Nag181,
    /// Undefined
    Nag182,
    /// Undefined
    Nag183,
    /// Undefined
    Nag184,
    /// Undefined
    Nag185,
    /// Undefined
    Nag186,
    /// Undefined
    Nag187,
    /// Undefined
    Nag188,
    /// Undefined
    Nag189,
    /// Undefined
    Nag190,
    /// Undefined
    Nag191,
    /// Undefined
    Nag192,
    /// Undefined
    Nag193,
    /// Undefined
    Nag194,
    /// Undefined
    Nag195,
    /// Undefined
    Nag196,
    /// Undefined
    Nag197,
    /// Undefined
    Nag198,
    /// Undefined
    Nag199,
    /// Undefined
    Nag200,
    /// Undefined
    Nag201,
    /// Undefined
    Nag202,
    /// Undefined
    Nag203,
    /// Undefined
    Nag204,
    /// Undefined
    Nag205,
    /// Undefined
    Nag206,
    /// Undefined
    Nag207,
    /// Undefined
    Nag208,
    /// Undefined
    Nag209,
    /// Undefined
    Nag210,
    /// Undefined
    Nag211,
    /// Undefined
    Nag212,
    /// Undefined
    Nag213,
    /// Undefined
    Nag214,
    /// Undefined
    Nag215,
    /// Undefined
    Nag216,
    /// Undefined
    Nag217,
    /// Undefined
    Nag218,
    /// Undefined
    Nag219,
    /// Diagram, also known as "⬒"
    Diagram,
    /// Diagram (from Black), also known as "⬓"
    DiagramFromBlack,
    /// Undefined
    Nag222,
    /// Undefined
    Nag223,
    /// Undefined
    Nag224,
    /// Undefined
    Nag225,
    /// Undefined
    Nag226,
    /// Undefined
    Nag227,
    /// Undefined
    Nag228,
    /// Undefined
    Nag229,
    /// Undefined
    Nag230,
    /// Undefined
    Nag231,
    /// Undefined
    Nag232,
    /// Undefined
    Nag233,
    /// Undefined
    Nag234,
    /// Undefined
    Nag235,
    /// Undefined
    Nag236,
    /// Undefined
    Nag237,
    /// Space advantage, also known as "○"
    SpaceAdvantage,
    /// File (columns on the chessboard labeled a-h), also known as "⇔"
    File,
    /// Diagonal, also known as "⇗"
    Diagonal,
    /// Centre, also known as "⊞"
    Centre,
    /// King-side, also known as "⟫"
    KingSide,
    /// Queen-side, also known as "⟪"
    QueenSide,
    /// Weak point, also known as "✕"
    WeakPoint,
    /// Ending, also known as "⊥"
    Ending,
    /// Bishop pair
    BishopPair,
    /// Opposite bishops
    OppositeBishops,
    /// Same bishops
    SameBishops,
    /// Connected pawns, also known as "⯺"
    ConnectedPawns,
    /// Isolated pawns, also known as "⯻"
    IsolatedPawns,
    /// Doubled pawns, also known as "⯼"
    DoubledPawns,
    /// Passed pawn, also known as "⯽"
    PassedPawn,
    /// Pawn majority
    PawnMajority,
    /// With, also known as "∟"
    With,
    /// Without, also known as "⯾"
    Without,
}

impl Display for Nag {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Nag::Null => write!(f, " "),
            Nag::Hard => write!(f, "!!"),
            Nag::Good => write!(f, "!"),
            Nag::Mistake => write!(f, "?"),
            Nag::Blunder => write!(f, "??"),
            Nag::Interesting => write!(f, "!?"),
            Nag::Dubious => write!(f, "?!"),
            Nag::Forced | Nag::Only => write!(f, "□"),
            Nag::ZugzwangWhite | Nag::ZugzwangBlack => write!(f, "⊙"),
            Nag::ModerateSpaceAdvantageWhite | Nag::ModerateSpaceAdvantageBlack => write!(f, "○"),
            Nag::ModerateDevelopmentAdvantageWhite | Nag::ModerateDevelopmentAdvantageBlack => {
                write!(f, "⟳")
            }
            Nag::InitiativeWhite | Nag::InitiativeBlack => write!(f, "↑"),
            Nag::AttackWhite | Nag::AttackBlack => write!(f, "→"),
            Nag::SufficientCompensationWhite | Nag::SufficientCompensationBlack => write!(f, "⯹"),
            Nag::ModerateCounterPlayWhite
            | Nag::DecisiveCounterPlayWhite
            | Nag::ModerateCounterPlayBlack
            | Nag::DecisiveCounterPlayBlack => write!(f, "⇆"),
            Nag::SevereTimeControlPressureWhite | Nag::SevereTimeControlPressureBlack => {
                write!(f, "⨁")
            }
            Nag::WithTheIdea => write!(f, "∆"),
            Nag::AimedAgainst => write!(f, "∇"),
            Nag::BetterIs => write!(f, "⌓"),
            Nag::WorseIs => write!(f, "<="),
            Nag::EquivalentIs => write!(f, "=="),
            Nag::EditorialComment => write!(f, "RR"),
            Nag::Novelty => write!(f, "N"),
            Nag::Diagram => write!(f, "⬒"),
            Nag::DiagramFromBlack => write!(f, "⬓"),
            Nag::SpaceAdvantage => write!(f, "○"),
            Nag::File => write!(f, "⇔"),
            Nag::Diagonal => write!(f, "⇗"),
            Nag::Centre => write!(f, "⊞"),
            Nag::KingSide => write!(f, "⟫"),
            Nag::QueenSide => write!(f, "⟪"),
            Nag::WeakPoint => write!(f, "✕"),
            Nag::Ending => write!(f, "⊥"),
            Nag::ConnectedPawns => write!(f, "⯺"),
            Nag::IsolatedPawns => write!(f, "⯻"),
            Nag::DoubledPawns => write!(f, "⯼"),
            Nag::PassedPawn => write!(f, "⯽"),
            Nag::With => write!(f, "∟"),
            Nag::Without => write!(f, "⯾"),
            n => write!(f, "${}", n),
        }
    }
}

impl From<u8> for Nag {
    fn from(num: u8) -> Self {
        match num {
            0 => Nag::Null,
            1 => Nag::Good,
            2 => Nag::Mistake,
            3 => Nag::Hard,
            4 => Nag::Blunder,
            5 => Nag::Interesting,
            6 => Nag::Dubious,
            7 => Nag::Forced,
            8 => Nag::Only,
            9 => Nag::Worst,
            10 => Nag::Drawish,
            11 => Nag::EqualQuiet,
            12 => Nag::EqualActive,
            13 => Nag::Unclear,
            14 => Nag::SlightEdgeWhite,
            15 => Nag::SlightEdgeBlack,
            16 => Nag::ModerateAdvantageWhite,
            17 => Nag::ModerateAdvantageBlack,
            18 => Nag::DecisiveAdvantageWhite,
            19 => Nag::DecisiveAdvantageBlack,
            20 => Nag::CrushingAdvantageWhite,
            21 => Nag::CrushingAdvantageBlack,
            22 => Nag::ZugzwangWhite,
            23 => Nag::ZugzwangBlack,
            24 => Nag::SlightSpaceAdvantageWhite,
            25 => Nag::SlightSpaceAdvantageBlack,
            26 => Nag::ModerateSpaceAdvantageWhite,
            27 => Nag::ModerateSpaceAdvantageBlack,
            28 => Nag::DecisiveSpaceAdvantageWhite,
            29 => Nag::DecisiveSpaceAdvantageBlack,
            30 => Nag::SlightDevelopmentAdvantageWhite,
            31 => Nag::SlightDevelopmentAdvantageBlack,
            32 => Nag::ModerateDevelopmentAdvantageWhite,
            33 => Nag::ModerateDevelopmentAdvantageBlack,
            34 => Nag::DecisiveDevelopmentAdvantageWhite,
            35 => Nag::DecisiveDevelopmentAdvantageBlack,
            36 => Nag::InitiativeWhite,
            37 => Nag::InitiativeBlack,
            38 => Nag::LastingInitiativeWhite,
            39 => Nag::LastingInitiativeBlack,
            40 => Nag::AttackWhite,
            41 => Nag::AttackBlack,
            42 => Nag::InsufficientCompensationWhite,
            43 => Nag::InsufficientCompensationBlack,
            44 => Nag::SufficientCompensationWhite,
            45 => Nag::SufficientCompensationBlack,
            46 => Nag::MoreThanAdequateCompensationWhite,
            47 => Nag::MoreThanAdequateCompensationBlack,
            48 => Nag::SlightCenterControlAdvantageWhite,
            49 => Nag::SlightCenterControlAdvantageBlack,
            50 => Nag::ModerateCenterControlAdvantageWhite,
            51 => Nag::ModerateCenterControlAdvantageBlack,
            52 => Nag::DecisiveCenterControlAdvantageWhite,
            53 => Nag::DecisiveCenterControlAdvantageBlack,
            54 => Nag::SlightKingSideControlAdvantageWhite,
            55 => Nag::SlightKingSideControlAdvantageBlack,
            56 => Nag::ModerateKingSideControlAdvantageWhite,
            57 => Nag::ModerateKingSideControlAdvantageBlack,
            58 => Nag::DecisiveKingSideControlAdvantageWhite,
            59 => Nag::DecisiveKingSideControlAdvantageBlack,
            60 => Nag::SlightQueenSideControlAdvantageWhite,
            61 => Nag::SlightQueenSideControlAdvantageBlack,
            62 => Nag::ModerateQueenSideControlAdvantageWhite,
            63 => Nag::ModerateQueenSideControlAdvantageBlack,
            64 => Nag::DecisiveQueenSideControlAdvantageWhite,
            65 => Nag::DecisiveQueenSideControlAdvantageBlack,
            66 => Nag::VulnerableFirstRankWhite,
            67 => Nag::VulnerableFirstRankBlack,
            68 => Nag::WellProtectedFirstRankWhite,
            69 => Nag::WellProtectedFirstRankBlack,
            70 => Nag::PoorlyProtectedKingWhite,
            71 => Nag::PoorlyProtectedKingBlack,
            72 => Nag::WellProtectedKingWhite,
            73 => Nag::WellProtectedKingBlack,
            74 => Nag::PoorlyPlacedKingWhite,
            75 => Nag::PoorlyPlacedKingBlack,
            76 => Nag::WellPlacedKingWhite,
            77 => Nag::WellPlacedKingBlack,
            78 => Nag::VeryWeakPawnStructureWhite,
            79 => Nag::VeryWeakPawnStructureBlack,
            80 => Nag::ModeratelyWeakPawnStructureWhite,
            81 => Nag::ModeratelyWeakPawnStructureBlack,
            82 => Nag::ModeratelyStrongPawnStructureWhite,
            83 => Nag::ModeratelyStrongPawnStructureBlack,
            84 => Nag::VeryStrongPawnStructureWhite,
            85 => Nag::VeryStrongPawnStructureBlack,
            86 => Nag::PoorKnightPlacementWhite,
            87 => Nag::PoorKnightPlacementBlack,
            88 => Nag::GoodKnightPlacementWhite,
            89 => Nag::GoodKnightPlacementBlack,
            90 => Nag::PoorBishopPlacementWhite,
            91 => Nag::PoorBishopPlacementBlack,
            92 => Nag::GoodBishopPlacementWhite,
            93 => Nag::GoodBishopPlacementBlack,
            94 => Nag::PoorRookPlacementWhite,
            95 => Nag::PoorRookPlacementBlack,
            96 => Nag::GoodRookPlacementWhite,
            97 => Nag::GoodRookPlacementBlack,
            98 => Nag::PoorQueenPlacementWhite,
            99 => Nag::PoorQueenPlacementBlack,
            100 => Nag::GoodQueenPlacementWhite,
            101 => Nag::GoodQueenPlacementBlack,
            102 => Nag::PoorPieceCoordinationWhite,
            103 => Nag::PoorPieceCoordinationBlack,
            104 => Nag::GoodPieceCoordinationWhite,
            105 => Nag::GoodPieceCoordinationBlack,
            106 => Nag::VeryPoorOpeningPlayWhite,
            107 => Nag::VeryPoorOpeningPlayBlack,
            108 => Nag::PoorOpeningPlayWhite,
            109 => Nag::PoorOpeningPlayBlack,
            110 => Nag::WellOpeningPlayWhite,
            111 => Nag::WellOpeningPlayBlack,
            112 => Nag::VeryWellOpeningPlayWhite,
            113 => Nag::VeryWellOpeningPlayBlack,
            114 => Nag::VeryPoorMiddleGamePlayWhite,
            115 => Nag::VeryPoorMiddleGamePlayBlack,
            116 => Nag::PoorMiddleGamePlayWhite,
            117 => Nag::PoorMiddleGamePlayBlack,
            118 => Nag::WellMiddleGamePlayWhite,
            119 => Nag::WellMiddleGamePlayBlack,
            120 => Nag::VeryWellMiddleGamePlayWhite,
            121 => Nag::VeryWellMiddleGamePlayBlack,
            122 => Nag::VeryPoorEndingPlayWhite,
            123 => Nag::VeryPoorEndingPlayBlack,
            124 => Nag::PoorEndingPlayWhite,
            125 => Nag::PoorEndingPlayBlack,
            126 => Nag::WellEndingPlayWhite,
            127 => Nag::WellEndingPlayBlack,
            128 => Nag::VeryWellEndingPlayWhite,
            129 => Nag::VeryWellEndingPlayBlack,
            130 => Nag::SlightCounterPlayWhite,
            131 => Nag::SlightCounterPlayBlack,
            132 => Nag::ModerateCounterPlayWhite,
            133 => Nag::ModerateCounterPlayBlack,
            134 => Nag::DecisiveCounterPlayWhite,
            135 => Nag::DecisiveCounterPlayBlack,
            136 => Nag::ModerateTimeControlPressureWhite,
            137 => Nag::ModerateTimeControlPressureBlack,
            138 => Nag::SevereTimeControlPressureWhite,
            139 => Nag::SevereTimeControlPressureBlack,
            140 => Nag::WithTheIdea,
            141 => Nag::AimedAgainst,
            142 => Nag::BetterIs,
            143 => Nag::WorseIs,
            144 => Nag::EquivalentIs,
            145 => Nag::EditorialComment,
            146 => Nag::Novelty,
            147 => Nag::Nag147,
            148 => Nag::Nag148,
            149 => Nag::Nag149,
            150 => Nag::Nag150,
            151 => Nag::Nag151,
            152 => Nag::Nag152,
            153 => Nag::Nag153,
            154 => Nag::Nag154,
            155 => Nag::Nag155,
            156 => Nag::Nag156,
            157 => Nag::Nag157,
            158 => Nag::Nag158,
            159 => Nag::Nag159,
            160 => Nag::Nag160,
            161 => Nag::Nag161,
            162 => Nag::Nag162,
            163 => Nag::Nag163,
            164 => Nag::Nag164,
            165 => Nag::Nag165,
            166 => Nag::Nag166,
            167 => Nag::Nag167,
            168 => Nag::Nag168,
            169 => Nag::Nag169,
            170 => Nag::Nag170,
            171 => Nag::Nag171,
            172 => Nag::Nag172,
            173 => Nag::Nag173,
            174 => Nag::Nag174,
            175 => Nag::Nag175,
            176 => Nag::Nag176,
            177 => Nag::Nag177,
            178 => Nag::Nag178,
            179 => Nag::Nag179,
            180 => Nag::Nag180,
            181 => Nag::Nag181,
            182 => Nag::Nag182,
            183 => Nag::Nag183,
            184 => Nag::Nag184,
            185 => Nag::Nag185,
            186 => Nag::Nag186,
            187 => Nag::Nag187,
            188 => Nag::Nag188,
            189 => Nag::Nag189,
            190 => Nag::Nag190,
            191 => Nag::Nag191,
            192 => Nag::Nag192,
            193 => Nag::Nag193,
            194 => Nag::Nag194,
            195 => Nag::Nag195,
            196 => Nag::Nag196,
            197 => Nag::Nag197,
            198 => Nag::Nag198,
            199 => Nag::Nag199,
            200 => Nag::Nag200,
            201 => Nag::Nag201,
            202 => Nag::Nag202,
            203 => Nag::Nag203,
            204 => Nag::Nag204,
            205 => Nag::Nag205,
            206 => Nag::Nag206,
            207 => Nag::Nag207,
            208 => Nag::Nag208,
            209 => Nag::Nag209,
            210 => Nag::Nag210,
            211 => Nag::Nag211,
            212 => Nag::Nag212,
            213 => Nag::Nag213,
            214 => Nag::Nag214,
            215 => Nag::Nag215,
            216 => Nag::Nag216,
            217 => Nag::Nag217,
            218 => Nag::Nag218,
            219 => Nag::Nag219,
            220 => Nag::Diagram,
            221 => Nag::DiagramFromBlack,
            222 => Nag::Nag222,
            223 => Nag::Nag223,
            224 => Nag::Nag224,
            225 => Nag::Nag225,
            226 => Nag::Nag226,
            227 => Nag::Nag227,
            228 => Nag::Nag228,
            229 => Nag::Nag229,
            230 => Nag::Nag230,
            231 => Nag::Nag231,
            232 => Nag::Nag232,
            233 => Nag::Nag233,
            234 => Nag::Nag234,
            235 => Nag::Nag235,
            236 => Nag::Nag236,
            237 => Nag::Nag237,
            238 => Nag::SpaceAdvantage,
            239 => Nag::File,
            240 => Nag::Diagonal,
            241 => Nag::Centre,
            242 => Nag::KingSide,
            243 => Nag::QueenSide,
            244 => Nag::WeakPoint,
            245 => Nag::Ending,
            246 => Nag::BishopPair,
            247 => Nag::OppositeBishops,
            248 => Nag::SameBishops,
            249 => Nag::ConnectedPawns,
            250 => Nag::IsolatedPawns,
            251 => Nag::DoubledPawns,
            252 => Nag::PassedPawn,
            253 => Nag::PawnMajority,
            254 => Nag::With,
            255 => Nag::Without,
        }
    }
}

impl Nag {
    /// Returns `true` if the Nag is `Interesting`, `Dubious`, `Mistake`, or `Blunder`, `false`
    /// otherwise.
    pub fn is_question_mark(&self) -> bool {
        matches!(
            self,
            Nag::Interesting | Nag::Dubious | Nag::Mistake | Nag::Blunder | Nag::Worst
        )
    }
}

/// Size of a CTG page in bytes.
pub const CTG_PAGE_SIZE: usize = 4096;
/// Size of the header of a CTG data page: entry count and bytes used.
pub const CTG_PAGE_HEADER_SIZE: usize = 4;
/// Size of the statistics of a CTG entry in bytes.
pub const CTG_STATS_SIZE: usize = 33;
/// Maximum size of an encoded CTG position in bytes.
pub const CTG_MAX_KEY_SIZE: usize = 31;
/// Size of the header of the CTO file in bytes.
pub const CTG_CTO_HEADER_SIZE: usize = 16;
/// Size of the header of the CTB file in bytes.
pub const CTG_CTB_HEADER_SIZE: usize = 12;

/// CTG move byte which can not be decoded into a single move.
pub const CTG_MOVE_OVERFLOW: u8 = 0x1f;

/// CTG recommendation flag: main move, shown green.
pub const CTG_MAIN_MOVE: u8 = 0x80;
/// CTG recommendation flag: don't play in tournament, shown red.
pub const CTG_DONT_PLAY: u8 = 0x40;

const CASTLE_WHITE_KING: u8 = 1;
const CASTLE_WHITE_QUEEN: u8 = 2;
const CASTLE_BLACK_KING: u8 = 4;
const CASTLE_BLACK_QUEEN: u8 = 8;

const KEY_FLAG_CASTLING: u8 = 0x40;
const KEY_FLAG_EN_PASSANT: u8 = 0x20;

/// Colour of a CTG move.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum CtgColor {
    /// No colour.
    None,
    /// Don't play in tournament.
    Red,
    /// Questionable move.
    Blue,
    /// Main move.
    Green,
}

impl CtgColor {
    /// Returns the colour of a move from its NAG and the recommendation of its position.
    pub fn new(nag: Option<Nag>, recommendation: u8) -> Self {
        if recommendation & CTG_DONT_PLAY != 0 {
            CtgColor::Red
        } else if nag.map(|nag| nag.is_question_mark()).unwrap_or(false) {
            CtgColor::Blue
        } else if recommendation & CTG_MAIN_MOVE != 0 {
            CtgColor::Green
        } else {
            CtgColor::None
        }
    }

    /// Returns the text painted with the colour.
    pub fn paint(self, text: String) -> String {
        match self {
            CtgColor::None => text,
            CtgColor::Red => style(text).red().to_string(),
            CtgColor::Blue => style(text).blue().to_string(),
            CtgColor::Green => style(text).green().to_string(),
        }
    }
}

/// Returns a coloured string representation of a UCI move.
pub fn colored_uci(uci: &UciMove, color: CtgColor) -> String {
    color.paint(uci.to_string())
}

/// Returns the evaluation NAG of a CTG position, oriented for the side to move.
pub fn ctg_evaluation(code: u8, black_to_move: bool) -> Option<Nag> {
    match code {
        0 => None,
        14..=19 if black_to_move => Some(Nag::from(code ^ 1)),
        code => Some(Nag::from(code)),
    }
}

/// Statistics of a CTG position, for the side to move of the stored position.
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq)]
pub struct CtgStats {
    /// Number of games.
    pub games: u32,
    /// Number of games won.
    pub wins: u32,
    /// Number of games lost.
    pub losses: u32,
    /// Number of games drawn.
    pub draws: u32,
    /// Score, mostly `10 * wins + 5 * draws`.
    pub score: u32,
    /// Number of games in which the side to move is rated.
    pub rated_games: u32,
    /// Sum of the ratings of the side to move.
    pub rating_sum: u32,
    /// Number of games in which the opponent is rated.
    pub opponent_rated_games: u32,
    /// Sum of the ratings of the opponent.
    pub opponent_rating_sum: u32,
    /// Recommendation of the move leading to the position.
    pub recommendation: u8,
    /// Unknown.
    pub unknown: u8,
    /// Evaluation NAG of the move leading to the position, zero if none.
    pub evaluation: u8,
}

impl CtgStats {
    /// Parses the statistics of a CTG entry.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let bytes = bytes.get(..CTG_STATS_SIZE)?;
        let u24 = |i: usize| {
            (u32::from(bytes[i]) << 16) | (u32::from(bytes[i + 1]) << 8) | u32::from(bytes[i + 2])
        };
        let u32 =
            |i: usize| u32::from_be_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);

        Some(Self {
            games: u24(0),
            wins: u24(3),
            losses: u24(6),
            draws: u24(9),
            score: u32(12),
            rated_games: u24(16),
            rating_sum: u32(19),
            opponent_rated_games: u24(23),
            opponent_rating_sum: u32(26),
            recommendation: bytes[30],
            unknown: bytes[31],
            evaluation: bytes[32],
        })
    }
}

/// A CTG move code, for White to move.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct MoveCode {
    /// Role of the moving piece.
    pub role: Role,
    /// Index of the moving piece of that role, in the order a1, a2, ..., h8.
    pub ordinal: u8,
    /// File delta, modulo 8.
    pub file_delta: u8,
    /// Rank delta, modulo 8.
    pub rank_delta: u8,
}

/// Returns the move code of a CTG move byte, `None` if unknown.
pub fn move_code(byte: u8) -> Option<MoveCode> {
    MOVE_TABLE[usize::from(byte)]
}

const fn mc(role: Role, ordinal: u8, file_delta: u8, rank_delta: u8) -> Option<MoveCode> {
    Some(MoveCode {
        role,
        ordinal,
        file_delta,
        rank_delta,
    })
}

static MOVE_TABLE: [Option<MoveCode>; 256] = [
    mc(Role::Pawn, 4, 1, 1),   // 0x00
    mc(Role::Knight, 1, 6, 7), // 0x01
    None,                      // 0x02
    mc(Role::Queen, 1, 2, 0),  // 0x03
    mc(Role::Pawn, 1, 0, 1),   // 0x04
    mc(Role::Queen, 0, 0, 1),  // 0x05
    mc(Role::Pawn, 3, 7, 1),   // 0x06
    mc(Role::Queen, 2, 7, 0),  // 0x07
    mc(Role::Queen, 1, 4, 0),  // 0x08
    mc(Role::Bishop, 1, 6, 6), // 0x09
    mc(Role::King, 0, 0, 7),   // 0x0a
    mc(Role::Rook, 2, 7, 0),   // 0x0b
    mc(Role::Pawn, 0, 7, 1),   // 0x0c
    mc(Role::Bishop, 0, 3, 3), // 0x0d
    mc(Role::Rook, 1, 3, 0),   // 0x0e
    mc(Role::Knight, 0, 6, 7), // 0x0f
    mc(Role::Rook, 2, 0, 2),   // 0x10
    None,                      // 0x11
    mc(Role::Bishop, 0, 7, 7), // 0x12
    mc(Role::King, 0, 0, 1),   // 0x13
    mc(Role::Pawn, 7, 1, 1),   // 0x14
    mc(Role::Bishop, 0, 5, 5), // 0x15
    mc(Role::Bishop, 2, 6, 6), // 0x16
    mc(Role::Queen, 2, 4, 0),  // 0x17
    mc(Role::Pawn, 6, 0, 1),   // 0x18
    mc(Role::Knight, 2, 6, 1), // 0x19
    mc(Role::Queen, 1, 0, 6),  // 0x1a
    mc(Role::Bishop, 0, 7, 1), // 0x1b
    None,                      // 0x1c
    mc(Role::Bishop, 1, 7, 7), // 0x1d
    mc(Role::Queen, 2, 1, 7),  // 0x1e
    None,                      // 0x1f
    None,                      // 0x20
    mc(Role::Rook, 1, 7, 0),   // 0x21
    mc(Role::Bishop, 1, 6, 2), // 0x22
    mc(Role::Queen, 1, 6, 6),  // 0x23
    mc(Role::Pawn, 7, 7, 1),   // 0x24
    mc(Role::Queen, 2, 1, 1),  // 0x25
    mc(Role::Bishop, 0, 1, 7), // 0x26
    mc(Role::Pawn, 2, 7, 1),   // 0x27
    mc(Role::Queen, 0, 5, 5),  // 0x28
    mc(Role::Queen, 0, 6, 0),  // 0x29
    mc(Role::Knight, 1, 1, 6), // 0x2a
    mc(Role::Knight, 2, 7, 2), // 0x2b
    mc(Role::Queen, 2, 3, 5),  // 0x2c
    mc(Role::Pawn, 5, 1, 1),   // 0x2d
    mc(Role::Bishop, 0, 1, 1), // 0x2e
    mc(Role::Queen, 0, 1, 0),  // 0x2f
    mc(Role::Knight, 1, 7, 6), // 0x30
    mc(Role::Queen, 0, 3, 0),  // 0x31
    mc(Role::Bishop, 1, 5, 5), // 0x32
    mc(Role::Rook, 2, 4, 0),   // 0x33
    mc(Role::Knight, 0, 1, 2), // 0x34
    mc(Role::Queen, 2, 4, 4),  // 0x35
    mc(Role::Knight, 0, 2, 1), // 0x36
    mc(Role::Queen, 0, 0, 4),  // 0x37
    mc(Role::Queen, 1, 4, 4),  // 0x38
    mc(Role::Queen, 0, 5, 0),  // 0x39
    mc(Role::Bishop, 0, 6, 6), // 0x3a
    mc(Role::Queen, 1, 3, 5),  // 0x3b
    mc(Role::Bishop, 0, 3, 5), // 0x3c
    mc(Role::Knight, 2, 6, 7), // 0x3d
    mc(Role::Bishop, 2, 5, 5), // 0x3e
    mc(Role::Knight, 2, 2, 1), // 0x3f
    mc(Role::Rook, 2, 2, 0),   // 0x40
    mc(Role::Queen, 1, 5, 5),  // 0x41
    mc(Role::Queen, 0, 1, 7),  // 0x42
    mc(Role::Knight, 2, 2, 7), // 0x43
    mc(Role::King, 0, 1, 7),   // 0x44
    mc(Role::Queen, 0, 3, 3),  // 0x45
    mc(Role::Queen, 2, 5, 5),  // 0x46
    None,                      // 0x47
    None,                      // 0x48
    None,                      // 0x49
    mc(Role::Pawn, 7, 0, 2),   // 0x4a
    mc(Role::Queen, 0, 3, 5),  // 0x4b
    mc(Role::Knight, 1, 1, 2), // 0x4c
    mc(Role::Queen, 1, 0, 1),  // 0x4d
    mc(Role::Queen, 2, 6, 6),  // 0x4e
    mc(Role::Bishop, 2, 7, 7), // 0x4f
    mc(Role::Rook, 0, 0, 6),   // 0x50
    mc(Role::Bishop, 2, 1, 7), // 0x51
    mc(Role::Rook, 0, 6, 0),   // 0x52
    None,                      // 0x53
    mc(Role::Bishop, 1, 7, 1), // 0x54
    mc(Role::Pawn, 2, 0, 1),   // 0x55
    None,                      // 0x56
    mc(Role::Queen, 2, 0, 6),  // 0x57
    None,                      // 0x58
    mc(Role::Queen, 2, 0, 1),  // 0x59
    None,                      // 0x5a
    None,                      // 0x5b
    mc(Role::Pawn, 6, 1, 1),   // 0x5c
    mc(Role::Rook, 2, 3, 0),   // 0x5d
    mc(Role::Rook, 2, 0, 3),   // 0x5e
    mc(Role::Pawn, 4, 0, 2),   // 0x5f
    mc(Role::Knight, 2, 1, 2), // 0x60
    mc(Role::Queen, 0, 6, 6),  // 0x61
    mc(Role::Pawn, 1, 0, 2),   // 0x62
    mc(Role::Queen, 1, 1, 7),  // 0x63
    mc(Role::Queen, 2, 1, 0),  // 0x64
    mc(Role::Queen, 2, 0, 2),  // 0x65
    mc(Role::Bishop, 0, 5, 3), // 0x66
    mc(Role::King, 0, 1, 1),   // 0x67
    mc(Role::Bishop, 2, 4, 4), // 0x68
    mc(Role::Rook, 1, 0, 7),   // 0x69
    mc(Role::Bishop, 0, 4, 4), // 0x6a
    mc(Role::King, 0, 2, 0),   // 0x6b
    mc(Role::Queen, 2, 2, 6),  // 0x6c
    mc(Role::Bishop, 2, 2, 2), // 0x6d
    mc(Role::Rook, 0, 5, 0),   // 0x6e
    mc(Role::Queen, 1, 7, 7),  // 0x6f
    mc(Role::Queen, 2, 5, 3),  // 0x70
    mc(Role::Queen, 2, 0, 3),  // 0x71
    mc(Role::Bishop, 1, 1, 7), // 0x72
    mc(Role::Bishop, 2, 1, 1), // 0x73
    mc(Role::Queen, 0, 2, 0),  // 0x74
    mc(Role::Queen, 2, 6, 2),  // 0x75
    mc(Role::Queen, 2, 0, 5),  // 0x76
    mc(Role::Queen, 2, 5, 0),  // 0x77
    None,                      // 0x78
    mc(Role::Bishop, 1, 2, 6), // 0x79
    mc(Role::Rook, 0, 0, 3),   // 0x7a
    mc(Role::Rook, 1, 0, 6),   // 0x7b
    mc(Role::Pawn, 2, 1, 1),   // 0x7c
    mc(Role::Rook, 1, 0, 1),   // 0x7d
    mc(Role::Queen, 0, 5, 3),  // 0x7e
    mc(Role::Rook, 0, 1, 0),   // 0x7f
    mc(Role::Queen, 0, 2, 6),  // 0x80
    mc(Role::Rook, 0, 0, 1),   // 0x81
    mc(Role::Pawn, 5, 7, 1),   // 0x82
    mc(Role::Rook, 2, 5, 0),   // 0x83
    None,                      // 0x84
    mc(Role::Knight, 0, 7, 2), // 0x85
    mc(Role::Rook, 0, 7, 0),   // 0x86
    mc(Role::Rook, 0, 0, 5),   // 0x87
    None,                      // 0x88
    mc(Role::Knight, 2, 1, 6), // 0x89
    mc(Role::Knight, 0, 1, 6), // 0x8a
    mc(Role::Pawn, 0, 1, 1),   // 0x8b
    mc(Role::King, 0, 7, 7),   // 0x8c
    None,                      // 0x8d
    mc(Role::Queen, 1, 6, 2),  // 0x8e
    mc(Role::Queen, 0, 7, 0),  // 0x8f
    mc(Role::Queen, 2, 6, 0),  // 0x90
    None,                      // 0x91
    mc(Role::Queen, 1, 1, 1),  // 0x92
    mc(Role::Bishop, 2, 6, 2), // 0x93
    mc(Role::Queen, 0, 0, 3),  // 0x94
    mc(Role::Rook, 2, 0, 4),   // 0x95
    mc(Role::Pawn, 1, 1, 1),   // 0x96
    mc(Role::King, 0, 7, 0),   // 0x97
    mc(Role::Rook, 0, 3, 0),   // 0x98
    mc(Role::Rook, 0, 0, 4),   // 0x99
    mc(Role::Queen, 0, 0, 6),  // 0x9a
    mc(Role::Pawn, 2, 0, 2),   // 0x9b
    mc(Role::Rook, 2, 0, 5),   // 0x9c
    mc(Role::Queen, 0, 0, 2),  // 0x9d
    mc(Role::Queen, 2, 3, 0),  // 0x9e
    mc(Role::Bishop, 1, 4, 4), // 0x9f
    mc(Role::Queen, 1, 0, 3),  // 0xa0
    mc(Role::Bishop, 2, 7, 1), // 0xa1
    mc(Role::Queen, 0, 2, 2),  // 0xa2
    mc(Role::Pawn, 7, 0, 1),   // 0xa3
    None,                      // 0xa4
    mc(Role::Rook, 1, 0, 5),   // 0xa5
    None,                      // 0xa6
    None,                      // 0xa7
    mc(Role::Rook, 2, 0, 1),   // 0xa8
    mc(Role::Rook, 1, 2, 0),   // 0xa9
    None,                      // 0xaa
    mc(Role::Queen, 1, 2, 6),  // 0xab
    mc(Role::Queen, 2, 7, 7),  // 0xac
    mc(Role::Rook, 1, 4, 0),   // 0xad
    mc(Role::Queen, 1, 3, 3),  // 0xae
    None,                      // 0xaf
    mc(Role::Queen, 1, 0, 4),  // 0xb0
    mc(Role::Pawn, 5, 0, 2),   // 0xb1
    mc(Role::Bishop, 0, 2, 6), // 0xb2
    None,                      // 0xb3
    mc(Role::Knight, 2, 7, 6), // 0xb4
    mc(Role::Rook, 1, 5, 0),   // 0xb5
    None,                      // 0xb6
    mc(Role::Queen, 0, 0, 5),  // 0xb7
    mc(Role::Bishop, 2, 3, 5), // 0xb8
    mc(Role::Bishop, 1, 3, 3), // 0xb9
    mc(Role::Queen, 2, 2, 2),  // 0xba
    mc(Role::Pawn, 4, 0, 1),   // 0xbb
    mc(Role::Queen, 1, 5, 0),  // 0xbc
    mc(Role::Queen, 1, 0, 2),  // 0xbd
    mc(Role::King, 0, 1, 0),   // 0xbe
    mc(Role::Rook, 2, 6, 0),   // 0xbf
    mc(Role::Rook, 2, 0, 6),   // 0xc0
    mc(Role::Bishop, 0, 2, 2), // 0xc1
    mc(Role::Bishop, 1, 2, 2), // 0xc2
    mc(Role::Bishop, 0, 6, 2), // 0xc3
    mc(Role::Rook, 1, 1, 0),   // 0xc4
    mc(Role::Rook, 1, 0, 4),   // 0xc5
    mc(Role::Queen, 1, 0, 5),  // 0xc6
    mc(Role::Pawn, 6, 7, 1),   // 0xc7
    mc(Role::Pawn, 6, 0, 2),   // 0xc8
    mc(Role::Queen, 1, 0, 7),  // 0xc9
    mc(Role::Bishop, 1, 5, 3), // 0xca
    mc(Role::Pawn, 5, 0, 1),   // 0xcb
    mc(Role::Bishop, 1, 3, 5), // 0xcc
    mc(Role::Rook, 0, 2, 0),   // 0xcd
    mc(Role::Queen, 2, 0, 7),  // 0xce
    mc(Role::Pawn, 3, 0, 1),   // 0xcf
    None,                      // 0xd0
    mc(Role::Pawn, 1, 7, 1),   // 0xd1
    mc(Role::Knight, 1, 2, 1), // 0xd2
    mc(Role::Knight, 1, 6, 1), // 0xd3
    mc(Role::Queen, 2, 2, 0),  // 0xd4
    mc(Role::Queen, 2, 7, 1),  // 0xd5
    mc(Role::Rook, 2, 0, 7),   // 0xd6
    mc(Role::Queen, 0, 7, 1),  // 0xd7
    mc(Role::Rook, 1, 6, 0),   // 0xd8
    mc(Role::Queen, 0, 6, 2),  // 0xd9
    mc(Role::Knight, 0, 7, 6), // 0xda
    mc(Role::Pawn, 0, 0, 2),   // 0xdb
    mc(Role::Queen, 2, 3, 3),  // 0xdc
    None,                      // 0xdd
    mc(Role::Pawn, 4, 7, 1),   // 0xde
    mc(Role::King, 0, 7, 1),   // 0xdf
    mc(Role::Knight, 1, 2, 7), // 0xe0
    mc(Role::Rook, 0, 0, 7),   // 0xe1
    mc(Role::Bishop, 2, 5, 3), // 0xe2
    mc(Role::Rook, 1, 0, 3),   // 0xe3
    mc(Role::Bishop, 2, 2, 6), // 0xe4
    mc(Role::Queen, 0, 4, 0),  // 0xe5
    mc(Role::Pawn, 3, 0, 2),   // 0xe6
    mc(Role::Queen, 0, 4, 4),  // 0xe7
    mc(Role::Rook, 0, 0, 2),   // 0xe8
    mc(Role::Knight, 0, 2, 7), // 0xe9
    mc(Role::Queen, 2, 0, 4),  // 0xea
    mc(Role::Pawn, 3, 1, 1),   // 0xeb
    mc(Role::Pawn, 0, 0, 1),   // 0xec
    mc(Role::Queen, 0, 7, 7),  // 0xed
    mc(Role::Queen, 1, 7, 1),  // 0xee
    mc(Role::Rook, 0, 4, 0),   // 0xef
    mc(Role::Queen, 1, 7, 0),  // 0xf0
    mc(Role::Queen, 0, 1, 1),  // 0xf1
    mc(Role::Rook, 2, 1, 0),   // 0xf2
    mc(Role::Knight, 1, 7, 2), // 0xf3
    mc(Role::Rook, 1, 0, 2),   // 0xf4
    mc(Role::Bishop, 1, 1, 1), // 0xf5
    mc(Role::King, 0, 6, 0),   // 0xf6
    mc(Role::Knight, 0, 6, 1), // 0xf7
    mc(Role::Queen, 1, 1, 0),  // 0xf8
    mc(Role::Queen, 1, 6, 0),  // 0xf9
    mc(Role::Queen, 1, 3, 0),  // 0xfa
    mc(Role::Queen, 1, 2, 2),  // 0xfb
    mc(Role::Bishop, 2, 3, 3), // 0xfc
    mc(Role::Queen, 0, 0, 7),  // 0xfd
    mc(Role::Queen, 1, 5, 3),  // 0xfe
    None,                      // 0xff
];

const HASH_TABLE: [u32; 64] = [
    0x3100d2bf, 0x3118e3de, 0x34ab1372, 0x2807a847, 0x1633f566, 0x2143b359, 0x26d56488, 0x3b9e6f59,
    0x37755656, 0x3089ca7b, 0x18e92d85, 0x0cd0e9d8, 0x1a9e3b54, 0x3eaa902f, 0x0d9bfaae, 0x2f32b45b,
    0x31ed6102, 0x3d3c8398, 0x146660e3, 0x0f8d4b76, 0x02c77a5f, 0x146c8799, 0x1c47f51f, 0x249f8f36,
    0x24772043, 0x1fbc1e4d, 0x1e86b3fa, 0x37df36a6, 0x16ed30e4, 0x02c3148e, 0x216e5929, 0x0636b34e,
    0x317f9f56, 0x15f09d70, 0x131026fb, 0x38c784b1, 0x29ac3305, 0x2b485dc5, 0x3c049ddc, 0x35a9fbcd,
    0x31d5373b, 0x2b246799, 0x0a2923d3, 0x08a96e9d, 0x30031a9f, 0x08f525b5, 0x33611c06, 0x2409db98,
    0x0ca4feb2, 0x1000b71e, 0x30566e32, 0x39447d31, 0x194e3752, 0x08233a95, 0x0f38fe36, 0x29c7cd57,
    0x0f7b3a39, 0x328e8a16, 0x1e7d1388, 0x0fba78f5, 0x274c7e7c, 0x1e8be65c, 0x2fa0b0bb, 0x1eb6c371,
];

/// Returns the hash of an encoded CTG position.
pub fn key_hash(key: &[u8]) -> u32 {
    let mut state = 0usize;
    let mut hash = 0u32;

    for &byte in key {
        for nibble in [byte & 0x0f, byte >> 4] {
            state = (state + usize::from(0x0f - nibble) * 4 + 1) & 0x3f;
            hash = hash.wrapping_add(HASH_TABLE[state]);
        }
    }

    hash
}

/// Transforms of a position into its stored form.
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq)]
pub struct Transform {
    /// Colours swapped and ranks reversed, Black is to move.
    pub flipped: bool,
    /// Files reversed.
    pub mirrored: bool,
    /// Ranks reversed, pawnless positions only.
    pub rank_reflected: bool,
    /// Files and ranks transposed, pawnless positions only.
    pub transposed: bool,
}

impl Transform {
    /// Returns the real square of a stored square index.
    pub fn real_square(&self, index: usize) -> Square {
        let (mut file, mut rank) = (index % 8, index / 8);
        if self.transposed {
            std::mem::swap(&mut file, &mut rank);
        }
        if self.rank_reflected {
            rank = 7 - rank;
        }
        if self.mirrored {
            file = 7 - file;
        }
        if self.flipped {
            rank = 7 - rank;
        }
        Square::from_coords(File::new(file as u32), Rank::new(rank as u32))
    }
}

/// An encoded CTG position.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct CtgKey {
    bytes: [u8; CTG_MAX_KEY_SIZE],
    len: usize,
}

impl CtgKey {
    /// Returns the bytes of the key.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

struct BitWriter {
    bytes: [u8; CTG_MAX_KEY_SIZE],
    pos: usize,
}

impl BitWriter {
    fn push(&mut self, bits: u8, len: u8) -> Option<()> {
        for i in (0..len).rev() {
            let byte = self.bytes.get_mut(self.pos / 8)?;
            if (bits >> i) & 1 == 1 {
                *byte |= 1 << (7 - self.pos % 8);
            }
            self.pos += 1;
        }
        Some(())
    }
}

/// A position as stored in a CTG book, with White to move.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct StoredPosition {
    /// Pieces indexed by `rank * 8 + file`.
    pub squares: [Option<Piece>; 64],
    /// Castling rights.
    pub castling: u8,
    /// En passant file.
    pub ep_file: Option<u8>,
    /// Transforms of the real position.
    pub transform: Transform,
}

impl StoredPosition {
    /// Returns the stored forms of a position, the preferred one first.
    pub fn candidates(position: &Chess) -> impl Iterator<Item = Self> {
        let base = Self::normalized(position);
        let preferred = base.pawnless_transform();
        let first = preferred.unwrap_or(0);

        [first, 0, 1, 2, 3, 4, 5, 6, 7]
            .into_iter()
            .enumerate()
            .filter(move |&(i, bits)| {
                i == 0 || (preferred.is_some() && bits != first && (i == 1 || bits != 0))
            })
            .map(move |(_, bits)| base.transformed(bits))
    }

    fn normalized(position: &Chess) -> Self {
        let turn = position.turn();
        let board = position.board();
        let castles = position.castles();
        let flipped = turn == Color::Black;

        let mut castling = 0;
        for (color, king_side, queen_side) in [
            (turn, CASTLE_WHITE_KING, CASTLE_WHITE_QUEEN),
            (!turn, CASTLE_BLACK_KING, CASTLE_BLACK_QUEEN),
        ] {
            if castles.has(color, CastlingSide::KingSide) {
                castling |= king_side;
            }
            if castles.has(color, CastlingSide::QueenSide) {
                castling |= queen_side;
            }
        }

        let mirrored = castling == 0
            && board
                .king_of(turn)
                .map(|square| u32::from(square.file()) < 4)
                .unwrap_or(false);

        let mut squares = [None; 64];
        for (square, piece) in board.clone() {
            let mut file = u32::from(square.file()) as usize;
            let mut rank = u32::from(square.rank()) as usize;
            if flipped {
                rank = 7 - rank;
            }
            if mirrored {
                file = 7 - file;
            }
            squares[rank * 8 + file] = Some(Piece {
                color: if piece.color == turn {
                    Color::White
                } else {
                    Color::Black
                },
                role: piece.role,
            });
        }

        // The en passant file is stored only if a pawn can capture.
        let ep_file = position.maybe_ep_square().and_then(|ep| {
            let file = u32::from(ep.file());
            let rank = if turn == Color::White {
                Rank::Fifth
            } else {
                Rank::Fourth
            };
            let pawn = Piece {
                color: turn,
                role: Role::Pawn,
            };
            [file.checked_sub(1), Some(file + 1).filter(|&file| file < 8)]
                .into_iter()
                .flatten()
                .any(|file| {
                    board.piece_at(Square::from_coords(File::new(file), rank)) == Some(pawn)
                })
                .then_some(if mirrored { 7 - file } else { file } as u8)
        });

        Self {
            squares,
            castling,
            ep_file,
            transform: Transform {
                flipped,
                mirrored,
                rank_reflected: false,
                transposed: false,
            },
        }
    }

    // Bit 0 reflects files, bit 1 reflects ranks and bit 2 transposes.
    fn pawnless_transform(&self) -> Option<u8> {
        if self.castling != 0
            || self
                .squares
                .iter()
                .flatten()
                .any(|piece| piece.role == Role::Pawn)
        {
            return None;
        }

        let king_of = |color| {
            self.squares.iter().position(|square| {
                *square
                    == Some(Piece {
                        color,
                        role: Role::King,
                    })
            })
        };
        let king = king_of(Color::White)?;
        let other = king_of(Color::Black)?;

        let reflect = king / 8 >= 4;
        let mask = if reflect { 56 } else { 0 };
        let (king, other) = (king ^ mask, other ^ mask);
        let sum = king % 8 + king / 8;
        let transpose = sum < 7 || (sum == 7 && other % 8 + other / 8 < 7);

        Some(if reflect { 2 } else { 0 } | if transpose { 4 } else { 0 })
    }

    fn transformed(&self, bits: u8) -> Self {
        if bits == 0 {
            return *self;
        }

        let mut squares = [None; 64];
        for (i, piece) in self.squares.iter().enumerate() {
            let mut j = i;
            if bits & 1 != 0 {
                j ^= 7;
            }
            if bits & 2 != 0 {
                j ^= 56;
            }
            if bits & 4 != 0 {
                j = (j % 8) * 8 + j / 8;
            }
            squares[j] = *piece;
        }

        Self {
            squares,
            castling: self.castling,
            ep_file: self.ep_file,
            transform: Transform {
                flipped: self.transform.flipped,
                mirrored: self.transform.mirrored ^ (bits & 1 != 0),
                rank_reflected: bits & 2 != 0,
                transposed: bits & 4 != 0,
            },
        }
    }

    /// Encodes the position into a CTG key, `None` if it is too long.
    pub fn encode(&self) -> Option<CtgKey> {
        let mut writer = BitWriter {
            bytes: [0; CTG_MAX_KEY_SIZE],
            pos: 8,
        };

        for file in 0..8 {
            for rank in 0..8 {
                let (bits, len) = match self.squares[rank * 8 + file] {
                    None => (0b0, 1),
                    Some(piece) => {
                        let color = u8::from(piece.color == Color::Black);
                        match piece.role {
                            Role::Pawn => (0b110 | color, 3),
                            Role::Knight => (0b10010 | color, 5),
                            Role::Bishop => (0b10100 | color, 5),
                            Role::Rook => (0b10110 | color, 5),
                            Role::King => (0b100000 | color, 6),
                            Role::Queen => (0b100010 | color, 6),
                        }
                    }
                };
                writer.push(bits, len)?;
            }
        }

        // Keys without flags ending on a byte boundary get a whole padding byte.
        let ep_bits = if self.ep_file.is_some() { 3 } else { 0 };
        let castling_bits = if self.castling != 0 { 4 } else { 0 };
        writer.pos += match (writer.pos + ep_bits + castling_bits) % 8 {
            0 if ep_bits == 0 && castling_bits == 0 => 8,
            0 => 0,
            rem => 8 - rem,
        };

        if let Some(file) = self.ep_file {
            writer.push(file & 7, 3)?;
        }
        if self.castling != 0 {
            let has = |right: u8| u8::from(self.castling & right != 0);
            writer.push(
                (has(CASTLE_BLACK_KING) << 3)
                    | (has(CASTLE_BLACK_QUEEN) << 2)
                    | (has(CASTLE_WHITE_KING) << 1)
                    | has(CASTLE_WHITE_QUEEN),
                4,
            )?;
        }

        let len = writer.pos / 8;
        if len > CTG_MAX_KEY_SIZE {
            return None;
        }

        let mut header = len as u8;
        if self.castling != 0 {
            header |= KEY_FLAG_CASTLING;
        }
        if self.ep_file.is_some() {
            header |= KEY_FLAG_EN_PASSANT;
        }
        writer.bytes[0] = header;

        Some(CtgKey {
            bytes: writer.bytes,
            len,
        })
    }

    /// Returns the square index of the nth white piece of the given role.
    pub fn nth_piece(&self, role: Role, ordinal: u8) -> Option<usize> {
        let wanted = Some(Piece {
            color: Color::White,
            role,
        });
        (0..8)
            .flat_map(|file| (0..8).map(move |rank| rank * 8 + file))
            .filter(|&index| self.squares[index] == wanted)
            .nth(usize::from(ordinal))
    }

    /// Returns the real origin and target squares of a move code.
    pub fn move_squares(&self, code: &MoveCode) -> Option<(Square, Square)> {
        let from = self.nth_piece(code.role, code.ordinal)?;
        let (file, rank) = (from % 8, from / 8);
        let to = ((rank + usize::from(code.rank_delta)) % 8) * 8
            + (file + usize::from(code.file_delta)) % 8;
        Some((
            self.transform.real_square(from),
            self.transform.real_square(to),
        ))
    }
}

#[cfg(test)]
mod tests {
    use shakmaty::{fen::Fen, CastlingMode};

    use super::*;

    fn position(fen: &str) -> Chess {
        Fen::from_ascii(fen.as_bytes())
            .expect("valid FEN")
            .into_position(CastlingMode::Standard)
            .expect("legal FEN")
    }

    const ROOT_KEY: [u8; 22] = [
        0x56, 0xb6, 0x0f, 0x79, 0x60, 0xf3, 0xa6, 0x0f, 0x58, 0xb0, 0x78, 0xe0, 0xc1, 0xe1, 0xa6,
        0x0f, 0x59, 0x60, 0xf3, 0xb6, 0x0f, 0x7f,
    ];

    #[test]
    fn test_ctg_root_key() {
        let forms: Vec<_> = StoredPosition::candidates(&Chess::default()).collect();
        assert_eq!(forms.len(), 1);
        assert_eq!(forms[0].transform, Transform::default());
        assert_eq!(forms[0].encode().unwrap().as_bytes(), &ROOT_KEY);
    }

    #[test]
    fn test_ctg_black_to_move_is_flipped() {
        let black = position("rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2");
        let white = position("rnbqkb1r/pppp1ppp/5n2/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 2 3");
        let black = StoredPosition::candidates(&black).next().unwrap();
        let white = StoredPosition::candidates(&white).next().unwrap();
        assert!(black.transform.flipped);
        assert!(!white.transform.flipped);
        assert_eq!(black.encode(), white.encode());
    }

    #[test]
    fn test_ctg_mirror_without_castling_rights() {
        let pos = position("4k3/8/8/8/8/8/P7/2K5 w - - 0 1");
        let stored = StoredPosition::candidates(&pos).next().unwrap();
        assert!(stored.transform.mirrored);
        let king = stored.nth_piece(Role::King, 0).unwrap();
        assert_eq!(king, 5);
        assert_eq!(stored.transform.real_square(king), Square::C1);
        let pawn = stored.nth_piece(Role::Pawn, 0).unwrap();
        assert_eq!(stored.transform.real_square(pawn), Square::A2);

        let pos = position("r3k3/8/8/8/8/8/8/R3K3 w Qq - 0 1");
        assert!(
            !StoredPosition::candidates(&pos)
                .next()
                .unwrap()
                .transform
                .mirrored
        );
    }

    #[test]
    fn test_ctg_en_passant_only_if_capturable() {
        let pos = position("rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3");
        let stored = StoredPosition::candidates(&pos).next().unwrap();
        assert_eq!(stored.ep_file, Some(3));
        assert_eq!(stored.encode().unwrap().as_bytes()[0] & 0x60, 0x60);

        let pos = position("rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 2");
        assert_eq!(
            StoredPosition::candidates(&pos).next().unwrap().ep_file,
            None
        );
    }

    #[test]
    fn test_ctg_flagless_aligned_key_gets_a_padding_byte() {
        let pos = position("4k3/8/8/8/8/8/PPP5/4K3 w - - 0 1");
        let key = StoredPosition::candidates(&pos)
            .next()
            .unwrap()
            .encode()
            .unwrap();
        assert_eq!(key.as_bytes().len(), 12);
        assert_eq!(key.as_bytes()[0], 12);
        assert_eq!(key.as_bytes()[11], 0);
    }

    #[test]
    fn test_ctg_pawnless_candidates() {
        let pos = position("8/8/8/3k4/8/8/1Q6/K7 w - - 0 1");
        let forms: Vec<_> = StoredPosition::candidates(&pos).collect();
        assert_eq!(forms.len(), 8);
        for form in &forms {
            let queen = form.nth_piece(Role::Queen, 0).unwrap();
            assert_eq!(form.transform.real_square(queen), Square::B2);
            let king = form.nth_piece(Role::King, 0).unwrap();
            assert_eq!(form.transform.real_square(king), Square::A1);
        }
    }

    #[test]
    fn test_ctg_move_table() {
        let codes: Vec<MoveCode> = (0..=255u8).filter_map(move_code).collect();
        assert_eq!(codes.len(), 228);
        for (i, code) in codes.iter().enumerate() {
            assert!(!codes[i + 1..].contains(code), "{code:?} appears twice");
        }
        assert_eq!(move_code(CTG_MOVE_OVERFLOW), None);

        let root = [
            0x04, 0x18, 0x34, 0x4a, 0x4c, 0x55, 0x5f, 0x62, 0x85, 0x9b, 0xa3, 0xb1, 0xbb, 0xc8,
            0xcb, 0xcf, 0xdb, 0xe6, 0xec, 0xf3,
        ];
        let stored = StoredPosition::candidates(&Chess::default())
            .next()
            .unwrap();
        let mut moves: Vec<String> = root
            .iter()
            .map(|&byte| {
                let (from, to) = stored.move_squares(&move_code(byte).unwrap()).unwrap();
                format!("{from}{to}")
            })
            .collect();
        moves.sort();
        let mut legal: Vec<String> = Chess::default()
            .legal_moves()
            .iter()
            .map(|m| UciMove::from_standard(*m).to_string())
            .collect();
        legal.sort();
        assert_eq!(moves, legal);
    }

    #[test]
    fn test_ctg_key_hash() {
        assert_eq!(key_hash(&[]), 0);
        assert_eq!(key_hash(&[0xff]), HASH_TABLE[1].wrapping_add(HASH_TABLE[2]));
        assert_eq!(
            key_hash(&[0x00]),
            HASH_TABLE[61].wrapping_add(HASH_TABLE[58])
        );
    }

    #[test]
    fn test_ctg_stats() {
        let mut bytes = [0u8; CTG_STATS_SIZE];
        bytes[0..3].copy_from_slice(&[0x01, 0x02, 0x03]);
        bytes[3..6].copy_from_slice(&[0x00, 0x10, 0x00]);
        bytes[6..9].copy_from_slice(&[0x00, 0x08, 0x00]);
        bytes[9..12].copy_from_slice(&[0x00, 0x20, 0x00]);
        bytes[16..19].copy_from_slice(&[0x00, 0x00, 0x64]);
        bytes[19..23].copy_from_slice(&250_000u32.to_be_bytes());
        bytes[23..26].copy_from_slice(&[0x00, 0x00, 0x32]);
        bytes[26..30].copy_from_slice(&120_000u32.to_be_bytes());
        bytes[30..33].copy_from_slice(&[0x80, 0x00, 0x0e]);
        let stats = CtgStats::parse(&bytes).unwrap();
        assert_eq!(
            (stats.games, stats.wins, stats.losses, stats.draws),
            (0x01_0203, 0x1000, 0x0800, 0x2000)
        );
        assert_eq!((stats.rated_games, stats.rating_sum), (100, 250_000));
        assert_eq!(
            (stats.opponent_rated_games, stats.opponent_rating_sum),
            (50, 120_000)
        );
        assert_eq!(
            (stats.recommendation, stats.evaluation),
            (CTG_MAIN_MOVE, 14)
        );
        assert!(CtgStats::parse(&bytes[..CTG_STATS_SIZE - 1]).is_none());
    }

    #[test]
    fn test_ctg_colors() {
        assert_eq!(
            CtgColor::new(Some(Nag::Good), CTG_MAIN_MOVE),
            CtgColor::Green
        );
        assert_eq!(CtgColor::new(None, CTG_MAIN_MOVE), CtgColor::Green);
        assert_eq!(
            CtgColor::new(Some(Nag::Interesting), CTG_MAIN_MOVE),
            CtgColor::Blue
        );
        assert_eq!(
            CtgColor::new(Some(Nag::Mistake), CTG_DONT_PLAY),
            CtgColor::Red
        );
        assert_eq!(CtgColor::new(Some(Nag::Blunder), 0), CtgColor::Blue);
        assert_eq!(CtgColor::new(Some(Nag::Mistake), 0), CtgColor::Blue);
        assert_eq!(CtgColor::new(None, CTG_DONT_PLAY), CtgColor::Red);
        assert_eq!(CtgColor::new(Some(Nag::Good), 0), CtgColor::None);
        assert_eq!(CtgColor::new(Some(Nag::Hard), 0), CtgColor::None);
    }

    #[test]
    fn test_ctg_evaluation() {
        assert_eq!(ctg_evaluation(15, true), Some(Nag::SlightEdgeWhite));
        assert_eq!(ctg_evaluation(19, true), Some(Nag::DecisiveAdvantageWhite));
        assert_eq!(ctg_evaluation(17, false), Some(Nag::ModerateAdvantageBlack));
        assert_eq!(ctg_evaluation(13, true), Some(Nag::Unclear));
        assert_eq!(ctg_evaluation(146, true), Some(Nag::Novelty));
        assert_eq!(ctg_evaluation(0, true), None);
    }
}
