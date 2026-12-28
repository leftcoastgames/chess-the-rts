//! tables.rs
//! Produces: the unit roster, terrain rules, cohesion bands, scenarios and the
//! chess muster — verbatim ports of the JS prototype's 02_data.js tables. Consumes: nothing (pure data).

/// One chess-piece unit type (light / heavy variants of each piece, plus the
/// light and heavy generals).  `speed` = walking pace px/s; `range` doubles as
/// the melee contact radius for melee units and the max shot range for
/// bishops.  Combat stats are combat system v2's ladder (plan 03 §1 / plan 04
/// §2); the movement stats carry the port verbatim.
#[derive(Clone, Copy, Debug)]
pub struct UnitType {
    pub key: &'static str,
    pub name: &'static str,
    pub glyph: char,
    /// v2 attack (the u8 ladder, 1–256; +1 floor at use)
    pub attack: u8,
    /// v2 defense (the u8 ladder)
    pub defense: u8,
    pub speed: f64,
    pub range: f64,
    pub spacing: f64,
    /// the body radius — fixed at the historical values; the pitch above is
    /// a formation default the baseline stretch may scale in flight
    pub body_r: f64,
    pub weight: f64,
    pub melee: bool,
    pub ranged: bool,
    pub cavalry: bool,
    pub general: bool,
    /// anti-cav: this unit's cohesion bonus DOUBLES against kind==cav targets
    /// (plan 03 §3 — the pike wall is conditional on formation coherence)
    pub anti_cav: bool,
}

/// The Chess RTS roster.  pawns: numerous filler · bishops: ranged · knights:
/// cavalry shock · rooks: the grinding anvil · king: worth 25 army morale ·
/// queen: a combat general.
pub const TYPES: &[UnitType] = &[
    UnitType {
        key: "pawnL",
        name: "Pawns (light)",
        glyph: '♙',
        attack: 50,
        defense: 50,
        speed: 34.0,
        range: 26.0,
        spacing: 14.0,
        body_r: 5.460,
        weight: 1.0,
        melee: true,
        ranged: false,
        cavalry: false,
        general: false,
        anti_cav: false,
    },
    UnitType {
        key: "pawnH",
        name: "Pawns (heavy)",
        glyph: '♟',
        attack: 100,
        defense: 100,
        speed: 31.0,
        range: 26.0,
        spacing: 14.0,
        body_r: 5.460,
        weight: 1.15,
        melee: true,
        ranged: false,
        cavalry: false,
        general: false,
        anti_cav: false,
    },
    UnitType {
        key: "bishopL",
        name: "Bishops (light)",
        glyph: '♗',
        attack: 50,
        defense: 50,
        speed: 34.0,
        range: 250.0,
        spacing: 17.0,
        body_r: 6.720,
        weight: 0.6,
        melee: false,
        ranged: true,
        cavalry: false,
        general: false,
        anti_cav: false,
    },
    UnitType {
        key: "bishopH",
        name: "Bishops (heavy)",
        glyph: '♝',
        attack: 100,
        defense: 100,
        speed: 30.0,
        range: 185.0,
        spacing: 17.0,
        body_r: 6.720,
        weight: 0.8,
        melee: false,
        ranged: true,
        cavalry: false,
        general: false,
        anti_cav: false,
    },
    UnitType {
        key: "knightL",
        name: "Knights (light)",
        glyph: '♘',
        attack: 100,
        defense: 75,
        speed: 82.0,
        range: 34.0,
        spacing: 20.0,
        body_r: 7.980,
        weight: 1.0,
        melee: true,
        ranged: false,
        cavalry: true,
        general: false,
        anti_cav: false,
    },
    UnitType {
        key: "knightH",
        name: "Knights (heavy)",
        glyph: '♞',
        attack: 150,
        defense: 150,
        speed: 88.0,
        range: 36.0,
        spacing: 22.0,
        body_r: 8.820,
        weight: 1.5,
        melee: true,
        ranged: false,
        cavalry: true,
        general: false,
        anti_cav: false,
    },
    UnitType {
        key: "rookL",
        name: "Rooks (light)",
        glyph: '♖',
        attack: 150,
        defense: 125,
        speed: 30.0,
        range: 30.0,
        spacing: 15.0,
        body_r: 5.880,
        weight: 1.3,
        melee: true,
        ranged: false,
        cavalry: false,
        general: false,
        anti_cav: true,
    },
    UnitType {
        key: "rookH",
        name: "Rooks (heavy)",
        glyph: '♜',
        attack: 200,
        defense: 200,
        speed: 27.0,
        range: 30.0,
        spacing: 15.0,
        body_r: 5.880,
        weight: 1.6,
        melee: true,
        ranged: false,
        cavalry: false,
        general: false,
        anti_cav: true,
    },
    UnitType {
        key: "kingL",
        name: "King (light)",
        glyph: '♔',
        attack: 100,
        defense: 75,
        speed: 24.0,
        range: 28.0,
        spacing: 16.0,
        body_r: 6.300,
        weight: 1.2,
        melee: true,
        ranged: false,
        cavalry: false,
        general: true,
        anti_cav: false,
    },
    UnitType {
        key: "kingH",
        name: "King (heavy)",
        glyph: '♚',
        attack: 150,
        defense: 150,
        speed: 22.0,
        range: 28.0,
        spacing: 16.0,
        body_r: 6.300,
        weight: 1.35,
        melee: true,
        ranged: false,
        cavalry: false,
        general: true,
        anti_cav: false,
    },
    UnitType {
        key: "queenL",
        name: "Queen (light)",
        glyph: '♕',
        attack: 150,
        defense: 125,
        speed: 84.0,
        range: 34.0,
        spacing: 21.0,
        body_r: 8.400,
        weight: 1.5,
        melee: true,
        ranged: false,
        cavalry: true,
        general: true,
        anti_cav: false,
    },
    UnitType {
        key: "queenH",
        name: "Queen (heavy)",
        glyph: '♛',
        attack: 200,
        defense: 175,
        speed: 88.0,
        range: 34.0,
        spacing: 21.0,
        body_r: 8.400,
        weight: 1.65,
        melee: true,
        ranged: false,
        cavalry: true,
        general: true,
        anti_cav: false,
    },
];

/// The v2 kind of a unit — the modifier clubs and the anti-cav rule read it
/// (plan 03 §3: cohesion is the foot/bishop club, momentum the cav club).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitKind {
    Foot,
    Bishop,
    Cav,
}

/// The kind of a roster type (cavalry flag, else ranged ⇒ bishop, else foot).
pub fn kind_of(t: &UnitType) -> UnitKind {
    if t.cavalry {
        UnitKind::Cav
    } else if t.ranged {
        UnitKind::Bishop
    } else {
        UnitKind::Foot
    }
}

/// The unit type by roster key.
pub fn unit(key: &str) -> &'static UnitType {
    TYPES
        .iter()
        .find(|t| t.key == key)
        .expect("unknown unit key")
}

#[derive(Clone, Copy, Debug)]
/// One terrain kind: pass/speed/cost and its glyph.
pub struct TerrainType {
    pub id: u8,
    pub glyph: char,
    pub name: &'static str,
    pub speed: f64,
    pub passable: bool,
}

pub const TERRAIN: &[TerrainType] = &[
    TerrainType {
        id: 0,
        glyph: '·',
        name: "plains",
        speed: 1.0,
        passable: true,
    },
    TerrainType {
        id: 1,
        glyph: '♣',
        name: "forest",
        speed: 0.6,
        passable: true,
    },
    TerrainType {
        id: 2,
        glyph: '△',
        name: "hill",
        speed: 0.85,
        passable: true,
    },
    TerrainType {
        id: 3,
        glyph: '▲',
        name: "rock",
        speed: 1.0,
        passable: false,
    },
    TerrainType {
        id: 4,
        glyph: '≈',
        name: "water",
        speed: 1.0,
        passable: false,
    },
];

/// Cohesion bands -> attack & defense multipliers (Total-War style bands).
#[derive(Clone, Copy, Debug)]
pub struct CohBand {
    pub min: f64,
    pub mul: f64,
    pub label: &'static str,
}

pub const COH_BANDS: &[CohBand] = &[
    CohBand {
        min: 75.0,
        mul: 1.25,
        label: "Ordered",
    },
    CohBand {
        min: 50.0,
        mul: 1.10,
        label: "Close",
    },
    CohBand {
        min: 25.0,
        mul: 0.90,
        label: "Loose",
    },
    CohBand {
        min: 0.0,
        mul: 0.75,
        label: "Disordered",
    },
];

/// The cohesion band's attack/defense multiplier (U.cohMul).
pub fn coh_mul(cohesion: f64) -> f64 {
    COH_BANDS
        .iter()
        .find(|b| cohesion >= b.min)
        .map_or(0.75, |b| b.mul)
}

#[derive(Clone, Copy, Debug)]
/// One scenario: seed, map size, the muster sizes for the FIELD battles.
pub struct Scenario {
    pub key: &'static str,
    pub name: &'static str,
    pub sub: &'static str,
    pub seed: u32,
    pub map_cols: u32,
    pub map_rows: u32,
    /// soldiers per cohort (equal cohorts)
    pub men: u32,
}

/// Red (player) musters in the west, Blue (AI) in the east; every level fights
/// the same chess board at its own scale.  D23: the cohort sizes are ours —
/// 40 / 80 (the canonical cohort) / 160 / 320.
pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        key: "1",
        name: "I · SKIRMISH",
        sub: "~1,280 soldiers — chess armies",
        seed: 20261205,
        map_cols: 75,
        map_rows: 50,
        men: 40,
    },
    Scenario {
        key: "2",
        name: "II · BATTLE",
        sub: "~2,560 soldiers — chess armies",
        seed: 77,
        map_cols: 75,
        map_rows: 75,
        men: 80,
    },
    Scenario {
        key: "3",
        name: "III · CARNAGE",
        sub: "~5,120 soldiers — chess armies",
        seed: 4242,
        map_cols: 144,
        map_rows: 100,
        men: 160,
    },
    Scenario {
        key: "4",
        name: "IV · HOST",
        sub: "~10,240 soldiers — chess armies, stress test",
        seed: 112358,
        map_cols: 144,
        map_rows: 100,
        men: 320,
    },
    Scenario {
        key: "5",
        name: "V · THE WIDE FIELD",
        sub: "~2,560 soldiers — chess armies, room to maneuver (the battle scenarios, D45)",
        seed: 31415926,
        map_cols: 110,
        map_rows: 110,
        men: 80,
    },
];

/// The fields' terrain density (D44): the wide field runs OPEN — no central water, the scatter thinned — while the prototype scenarios keep their canon layout at 1.0.  Keys on the field size (the wide field is 110×110).
pub fn terrain_density(cols: u32, rows: u32) -> f64 {
    if cols == 110 && rows == 110 { 0.3 } else { 1.0 }
}

/// One muster line: a cohort of `men` soldiers of `type_key`, called `name`.
#[derive(Clone, Copy, Debug)]
pub struct SideEntry {
    pub type_key: &'static str,
    pub men: u32,
    pub name: &'static str,
}

/// The Chess RTS muster.  Each side fields one chess army: 8 pawn cohorts in the
/// front rank, rooks, knights, bishops, king and queen in the back — 16 equal
/// cohorts.  Light variants hold the queenside wing, heavy the kingside; Blue's
/// list runs mirrored so the armies are point-symmetric (kings face kings).
pub fn chess_sides(men: u32) -> (Vec<SideEntry>, Vec<SideEntry>) {
    let q = men;
    let red = vec![
        // back rank, a-file → h-file (north → south)
        SideEntry {
            type_key: "rookL",
            men: q,
            name: "Queen's Rook",
        },
        SideEntry {
            type_key: "knightL",
            men: q,
            name: "Queen's Knight",
        },
        SideEntry {
            type_key: "bishopL",
            men: q,
            name: "Queen's Bishop",
        },
        SideEntry {
            type_key: "queenL",
            men: q,
            name: "The Queen",
        },
        SideEntry {
            type_key: "kingH",
            men: q,
            name: "The King",
        },
        SideEntry {
            type_key: "bishopH",
            men: q,
            name: "King's Bishop",
        },
        SideEntry {
            type_key: "knightH",
            men: q,
            name: "King's Knight",
        },
        SideEntry {
            type_key: "rookH",
            men: q,
            name: "King's Rook",
        },
        // front rank of pawns, a → h
        SideEntry {
            type_key: "pawnL",
            men: q,
            name: "Queen's Rook's Pawns",
        },
        SideEntry {
            type_key: "pawnL",
            men: q,
            name: "Queen's Knight's Pawns",
        },
        SideEntry {
            type_key: "pawnL",
            men: q,
            name: "Queen's Bishop's Pawns",
        },
        SideEntry {
            type_key: "pawnL",
            men: q,
            name: "Queen's Pawns",
        },
        SideEntry {
            type_key: "pawnH",
            men: q,
            name: "King's Pawns",
        },
        SideEntry {
            type_key: "pawnH",
            men: q,
            name: "King's Bishop's Pawns",
        },
        SideEntry {
            type_key: "pawnH",
            men: q,
            name: "King's Knight's Pawns",
        },
        SideEntry {
            type_key: "pawnH",
            men: q,
            name: "King's Rook's Pawns",
        },
    ];
    let blue = vec![
        // same file order as red, variants point-symmetric: blue's queenside is heavy
        SideEntry {
            type_key: "rookH",
            men: q,
            name: "Queen's Rook",
        },
        SideEntry {
            type_key: "knightH",
            men: q,
            name: "Queen's Knight",
        },
        SideEntry {
            type_key: "bishopH",
            men: q,
            name: "Queen's Bishop",
        },
        SideEntry {
            type_key: "queenL",
            men: q,
            name: "The Queen",
        },
        SideEntry {
            type_key: "kingH",
            men: q,
            name: "The King",
        },
        SideEntry {
            type_key: "bishopL",
            men: q,
            name: "King's Bishop",
        },
        SideEntry {
            type_key: "knightL",
            men: q,
            name: "King's Knight",
        },
        SideEntry {
            type_key: "rookL",
            men: q,
            name: "King's Rook",
        },
        SideEntry {
            type_key: "pawnH",
            men: q,
            name: "Queen's Rook's Pawns",
        },
        SideEntry {
            type_key: "pawnH",
            men: q,
            name: "Queen's Knight's Pawns",
        },
        SideEntry {
            type_key: "pawnH",
            men: q,
            name: "Queen's Bishop's Pawns",
        },
        SideEntry {
            type_key: "pawnH",
            men: q,
            name: "Queen's Pawns",
        },
        SideEntry {
            type_key: "pawnL",
            men: q,
            name: "King's Pawns",
        },
        SideEntry {
            type_key: "pawnL",
            men: q,
            name: "King's Bishop's Pawns",
        },
        SideEntry {
            type_key: "pawnL",
            men: q,
            name: "King's Knight's Pawns",
        },
        SideEntry {
            type_key: "pawnL",
            men: q,
            name: "King's Rook's Pawns",
        },
    ];
    (red, blue)
}

#[cfg(test)]
mod tests {
    /// The v2 table spot-checks — plan 04 §2 (the movement stats stay the
    /// port's law; the combat stats are the v2 ladder; kings/queens split).
    #[test]
    fn v2_roster_spot_checks() {
        use super::*;
        // movement stats carry the port verbatim
        assert_eq!(unit("pawnL").speed, 34.0);
        assert_eq!(unit("knightH").speed, 88.0);
        assert!(unit("knightH").cavalry);
        assert!(unit("bishopL").ranged && !unit("bishopL").melee);
        assert_eq!(unit("bishopL").range, 250.0);
        assert_eq!(unit("bishopH").range, 185.0);
        assert_eq!(unit("pawnH").spacing, 14.0);
        assert_eq!(unit("rookH").body_r, 5.880);
        // the v2 ladder (plan 03 §1)
        assert_eq!(unit("pawnL").attack, 50);
        assert_eq!(unit("pawnL").defense, 50);
        assert_eq!(unit("knightL").attack, 100);
        assert_eq!(unit("knightL").defense, 75);
        assert_eq!(unit("rookH").attack, 200);
        assert_eq!(unit("rookH").defense, 200);
        assert!(unit("rookL").anti_cav && unit("rookH").anti_cav);
        assert!(!unit("pawnH").anti_cav);
        // the generals split light/heavy; the queen is cav, the king foot (pins 1–2)
        assert!(unit("kingL").general && !unit("kingL").cavalry);
        assert!(unit("kingH").general && !unit("kingH").cavalry);
        assert!(unit("queenL").general && unit("queenL").cavalry);
        assert!(unit("queenH").general && unit("queenH").cavalry);
        assert_eq!(unit("kingH").attack, 150);
        assert_eq!(unit("queenL").attack, 150);
        assert_eq!(unit("queenH").attack, 200);
        assert_eq!(unit("kingH").speed, 22.0);
        assert_eq!(unit("queenH").speed, 88.0);
        assert_eq!(TYPES.len(), 12);

        let s1 = &SCENARIOS[0];
        assert_eq!(s1.seed, 20261205);
        assert_eq!((s1.map_cols, s1.map_rows), (75, 50));
        // D23: the cohort sizes are ours — 40 / 80 / 160 / 320 (the canonical cohort is 80)
        assert_eq!(s1.men, 40);
        let s2 = &SCENARIOS[1];
        assert_eq!(s2.men, 80);
        let s3 = &SCENARIOS[2];
        assert_eq!((s3.map_cols, s3.map_rows), (144, 100));
        assert_eq!(s3.men, 160);
        let s4 = &SCENARIOS[3];
        assert_eq!(s4.men, 320);
        assert_eq!((s4.map_cols, s4.map_rows), (144, 100));
        let wide = &SCENARIOS[4];
        assert_eq!((wide.map_cols, wide.map_rows), (110, 110));
        assert_eq!(wide.seed, 31415926);

        let (red, blue) = chess_sides(19);
        assert_eq!(red.len(), 16);
        assert_eq!(blue.len(), 16);
        // kings face kings on the e-file; both sides field heavy king + light queen (pin 2)
        assert_eq!(red[4].type_key, "kingH");
        assert_eq!(blue[4].type_key, "kingH");
        assert_eq!(red[3].type_key, "queenL");
        assert_eq!(blue[3].type_key, "queenL");
        // red's queenside wing is light, blue's heavy (point symmetry)
        assert_eq!(red[0].type_key, "rookL");
        assert_eq!(blue[0].type_key, "rookH");
    }
}
