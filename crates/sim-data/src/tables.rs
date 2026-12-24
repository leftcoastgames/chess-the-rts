//! tables.rs
//! Produces: the unit roster, terrain rules, cohesion bands, scenarios and the
//! chess muster — verbatim ports of the JS prototype's 02_data.js tables. Consumes: config.rs (the D44 cadence bases — cadence is derived now).

use crate::config::cfg;

/// One chess-piece unit type (light / heavy variants of each piece, plus the
/// king and queen generals).  `speed` = walking pace px/s; `range` doubles as
/// the melee contact radius for melee units.  Under D40 `hp` is the
/// per-man pressure capacity and `dmg` the pressure a hit applies (hits do
/// not decrement hp — kills roll separately); `interval` is retired (D44 —
/// `cadence` derives it).
#[derive(Clone, Copy, Debug)]
pub struct UnitType {
    pub key: &'static str,
    pub name: &'static str,
    pub glyph: char,
    pub hp: u8,
    pub speed: f64,
    pub range: f64,
    pub dmg: u8,
    pub acc: f64,
    pub morale_base: f64,
    pub spacing: f64,
    /// the body radius — fixed at the historical values; the pitch above is
    /// a formation default the baseline stretch may scale in flight
    pub body_r: f64,
    pub weight: f64,
    pub melee: bool,
    pub ranged: bool,
    pub cavalry: bool,
    pub general: bool,
}

/// The Chess RTS roster.  pawns: numerous filler · bishops: ranged · knights:
/// cavalry shock · rooks: the grinding anvil · king: worth 25 army morale ·
/// queen: a combat general.
pub const TYPES: &[UnitType] = &[
    UnitType {
        key: "pawnL",
        name: "Pawns (light)",
        glyph: '♙',
        hp: 2,
        speed: 34.0,
        range: 26.0,
        dmg: 1,
        acc: 0.50,
        morale_base: 55.0,
        spacing: 14.0,
        body_r: 5.460,
        weight: 1.0,
        melee: true,
        ranged: false,
        cavalry: false,
        general: false,
    },
    UnitType {
        key: "pawnH",
        name: "Pawns (heavy)",
        glyph: '♟',
        hp: 3,
        speed: 31.0,
        range: 26.0,
        dmg: 1,
        acc: 0.55,
        morale_base: 65.0,
        spacing: 14.0,
        body_r: 5.460,
        weight: 1.15,
        melee: true,
        ranged: false,
        cavalry: false,
        general: false,
    },
    UnitType {
        key: "bishopL",
        name: "Bishops (light)",
        glyph: '♗',
        hp: 2,
        speed: 34.0,
        range: 250.0,
        dmg: 1,
        acc: 0.48,
        morale_base: 60.0,
        spacing: 17.0,
        body_r: 6.720,
        weight: 0.6,
        melee: false,
        ranged: true,
        cavalry: false,
        general: false,
    },
    UnitType {
        key: "bishopH",
        name: "Bishops (heavy)",
        glyph: '♝',
        hp: 3,
        speed: 30.0,
        range: 185.0,
        dmg: 2,
        acc: 0.55,
        morale_base: 70.0,
        spacing: 17.0,
        body_r: 6.720,
        weight: 0.8,
        melee: false,
        ranged: true,
        cavalry: false,
        general: false,
    },
    UnitType {
        key: "knightL",
        name: "Knights (light)",
        glyph: '♘',
        hp: 3,
        speed: 82.0,
        range: 34.0,
        dmg: 1,
        acc: 0.60,
        morale_base: 60.0,
        spacing: 20.0,
        body_r: 7.980,
        weight: 1.0,
        melee: true,
        ranged: false,
        cavalry: true,
        general: false,
    },
    UnitType {
        key: "knightH",
        name: "Knights (heavy)",
        glyph: '♞',
        hp: 4,
        speed: 88.0,
        range: 36.0,
        dmg: 2,
        acc: 0.65,
        morale_base: 80.0,
        spacing: 22.0,
        body_r: 8.820,
        weight: 1.5,
        melee: true,
        ranged: false,
        cavalry: true,
        general: false,
    },
    UnitType {
        key: "rookL",
        name: "Rooks (light)",
        glyph: '♖',
        hp: 4,
        speed: 30.0,
        range: 30.0,
        dmg: 1,
        acc: 0.62,
        morale_base: 80.0,
        spacing: 15.0,
        body_r: 5.880,
        weight: 1.3,
        melee: true,
        ranged: false,
        cavalry: false,
        general: false,
    },
    UnitType {
        key: "rookH",
        name: "Rooks (heavy)",
        glyph: '♜',
        hp: 6,
        speed: 27.0,
        range: 30.0,
        dmg: 2,
        acc: 0.66,
        morale_base: 92.0,
        spacing: 15.0,
        body_r: 5.880,
        weight: 1.6,
        melee: true,
        ranged: false,
        cavalry: false,
        general: false,
    },
    UnitType {
        key: "king",
        name: "King",
        glyph: '♔',
        hp: 4,
        speed: 24.0,
        range: 28.0,
        dmg: 1,
        acc: 0.50,
        morale_base: 95.0,
        spacing: 16.0,
        body_r: 6.300,
        weight: 1.2,
        melee: true,
        ranged: false,
        cavalry: false,
        general: true,
    },
    UnitType {
        key: "queen",
        name: "Queen",
        glyph: '♛',
        hp: 4,
        speed: 84.0,
        range: 34.0,
        dmg: 2,
        acc: 0.65,
        morale_base: 90.0,
        spacing: 21.0,
        body_r: 8.400,
        weight: 1.5,
        melee: true,
        ranged: false,
        cavalry: true,
        general: true,
    },
];

/// The unit type by roster key.
pub fn unit(key: &str) -> &'static UnitType {
    TYPES
        .iter()
        .find(|t| t.key == key)
        .expect("unknown unit key")
}

/// D44: the attack cadence — weight and weapon derived, the design ladders
/// (01 §1) the guideline: interval = CLASS_BASE × weight.  The roster's
/// weights order every ladder the notes list (pawnL < pawnH < rookL <
/// rookH, knightL < knightH, bishopL < bishopH; the king sits between the
/// heavy pawns and the light rooks where his weight places him); the queen
/// ties knightH until the fairy variants land (D42).
pub fn cadence(t: &UnitType) -> f64 {
    let base = if t.cavalry {
        cfg::CAD_CAVALRY
    } else if t.ranged {
        cfg::CAD_RANGED
    } else {
        cfg::CAD_MELEE
    };
    base * t.weight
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
];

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
            type_key: "queen",
            men: q,
            name: "The Queen",
        },
        SideEntry {
            type_key: "king",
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
            type_key: "queen",
            men: q,
            name: "The Queen",
        },
        SideEntry {
            type_key: "king",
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
    /// The port must be byte-faithful to 02_data.js.
    #[test]
    fn js_parity_spot_checks() {
        use super::*;
        assert_eq!(unit("pawnL").speed, 34.0);
        assert_eq!(unit("knightH").speed, 88.0);
        assert!(unit("knightH").cavalry);
        assert!(unit("bishopL").ranged && !unit("bishopL").melee);
        assert_eq!(unit("bishopL").range, 250.0);
        assert!(unit("king").general && !unit("king").cavalry);
        assert!(unit("queen").general && unit("queen").cavalry);
        assert_eq!(unit("rookH").hp, 6);
        assert_eq!(coh_mul(80.0), 1.25);
        assert_eq!(coh_mul(60.0), 1.10);
        assert_eq!(coh_mul(10.0), 0.75);
        assert_eq!(TERRAIN[3].name, "rock");
        assert!(!TERRAIN[4].passable);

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

        let (red, blue) = chess_sides(19);
        assert_eq!(red.len(), 16);
        assert_eq!(blue.len(), 16);
        // kings face each other on the e-file (index 4), queens on the d-file
        assert_eq!(red[4].type_key, "king");
        assert_eq!(blue[4].type_key, "king");
        assert_eq!(red[3].type_key, "queen");
        assert_eq!(blue[3].type_key, "queen");
        // red's queenside wing is light, blue's heavy (point symmetry)
        assert_eq!(red[0].type_key, "rookL");
        assert_eq!(blue[0].type_key, "rookH");
    }

    /// D44: the derived cadence follows the design ladders (01 §1)
    #[test]
    fn cadence_follows_the_ladders() {
        use super::*;
        let c = |k: &str| cadence(unit(k));
        assert!(c("pawnL") < c("pawnH"), "light pawns act before heavy");
        assert!(c("pawnH") < c("king"), "heavy pawns before the king");
        assert!(c("king") < c("rookL"), "the king before light rooks");
        assert!(c("rookL") < c("rookH"), "light rooks before heavy");
        assert!(c("knightL") < c("knightH"), "light cavalry before heavy");
        assert_eq!(
            c("queen"),
            c("knightH"),
            "the queen ties knightH (the fairy variants are D42-deferred)"
        );
        assert!(c("bishopL") < c("bishopH"), "light bishops before heavy");
        // the anchors: pawnL and knightL keep the ported values
        assert!((c("pawnL") - 1.2).abs() < 1e-9);
        assert!((c("knightL") - 0.9).abs() < 1e-9);
    }
}
