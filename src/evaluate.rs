use crate::board::Board;
use crate::pgn::StyleBook;

use crate::attack::attack_score;
use crate::center::center_control_score;

use chess::{Color, Piece, Square};

pub const MATE_SCORE: i32 = 30_000;

const PAWN: i32 = 100;
const KNIGHT: i32 = 320;
const BISHOP: i32 = 330;
const ROOK: i32 = 500;
const QUEEN: i32 = 900;

const MAX_PHASE: i32 = 24;

const PASSED_MG: [i32; 8] =
    [0, 5, 10, 20, 35, 60, 100, 0];

const PASSED_EG: [i32; 8] =
    [0, 10, 20, 35, 60, 100, 170, 0];

const DOUBLED_PAWN: i32 = 12;
const ISOLATED_PAWN: i32 = 15;

const BISHOP_PAIR_MG: i32 = 30;
const BISHOP_PAIR_EG: i32 = 45;

const ATTACK_WEIGHT_MG: i32 = 100;
const ATTACK_WEIGHT_EG: i32 = 75;

const CENTER_WEIGHT_MG: i32 = 100;
const CENTER_WEIGHT_EG: i32 = 50;

#[derive(Clone, Copy, Default)]
struct EvalScore {
    mg: i32,
    eg: i32,
}

impl EvalScore {
    #[inline]
    fn new(mg: i32, eg: i32) -> Self {
        Self { mg, eg }
    }

    #[inline]
    fn add(&mut self, mg: i32, eg: i32) {
        self.mg += mg;
        self.eg += eg;
    }
}

pub fn evaluate(
    board: &Board,
    style: &StyleBook,
) -> i32 {

    let _ = style;

    match board.status() {
        chess::BoardStatus::Checkmate => {
            return -MATE_SCORE;
        }

        chess::BoardStatus::Stalemate => {
            return 0;
        }

        chess::BoardStatus::Ongoing => {}
    }

    let mut white = EvalScore::default();
    let mut black = EvalScore::default();

    let mut phase = 0;

    let mut white_pawns = [0u8; 8];
    let mut black_pawns = [0u8; 8];

    let mut white_pawn_ranks = [0u8; 8];
    let mut black_pawn_ranks = [0u8; 8];

    let mut white_bishops = 0;
    let mut black_bishops = 0;

    for index in 0..64 {

        let square = square_from_index(index);

        let Some((color, piece)) = board.piece_at(square)
        else {
            continue;
        };

        let file = square.get_file().to_index();
        let rank = square.get_rank().to_index();

        let relative_rank = if color == Color::White {
            rank
        } else {
            7 - rank
        };

        let target = if color == Color::White {
            &mut white
        } else {
            &mut black
        };

        // Valeur materielle.

        let value = piece_value(piece);

        target.add(value, value);

        // Phase de la partie.

        phase += phase_value(piece);

        // Piece Square Tables.

        let pst = piece_square(
            piece,
            file,
            relative_rank,
        );

        target.add(pst.mg, pst.eg);

        match piece {

            Piece::Pawn => {

                if color == Color::White {

                    white_pawns[file] += 1;

                    white_pawn_ranks[file] |=
                        1u8 << rank;

                } else {

                    black_pawns[file] += 1;

                    black_pawn_ranks[file] |=
                        1u8 << rank;
                }
            }

            Piece::Bishop => {

                if color == Color::White {
                    white_bishops += 1;
                } else {
                    black_bishops += 1;
                }
            }

            _ => {}
        }
    }

    // ========================================================
    // STRUCTURE DES PIONS
    // ========================================================

    let wp = pawn_structure(
        Color::White,
        &white_pawns,
        &white_pawn_ranks,
        &black_pawn_ranks,
    );

    let bp = pawn_structure(
        Color::Black,
        &black_pawns,
        &black_pawn_ranks,
        &white_pawn_ranks,
    );

    white.add(wp.mg, wp.eg);
    black.add(bp.mg, bp.eg);

    // ========================================================
    // PAIRE DE FOUS
    // ========================================================

    if white_bishops >= 2 {

        white.add(
            BISHOP_PAIR_MG,
            BISHOP_PAIR_EG,
        );
    }

    if black_bishops >= 2 {

        black.add(
            BISHOP_PAIR_MG,
            BISHOP_PAIR_EG,
        );
    }

    // ========================================================
    // SECURITE DU ROI
    // ========================================================

    let wk = king_safety(
        board,
        Color::White,
        &white_pawns,
        &white_pawn_ranks,
    );

    let bk = king_safety(
        board,
        Color::Black,
        &black_pawns,
        &black_pawn_ranks,
    );

    white.add(wk.mg, wk.eg);
    black.add(bk.mg, bk.eg);

    // ========================================================
    // ACTIVITE DES TOURS
    // ========================================================

    let wr = rook_activity(
        board,
        Color::White,
        &white_pawns,
        &black_pawns,
    );

    let br = rook_activity(
        board,
        Color::Black,
        &black_pawns,
        &white_pawns,
    );

    white.add(wr.mg, wr.eg);
    black.add(br.mg, br.eg);

    // ========================================================
    // NOUVEAU : PRESSION SUR LES PIECES
    // Module externe : attack.rs
    // ========================================================

    // attack_score retourne un score du point de vue
    // des Blancs.
    //
    // Positif = avantage blanc.
    // Negatif = avantage noir.

    let attack = attack_score(board);

    white.add(
        attack * ATTACK_WEIGHT_MG / 100,
        attack * ATTACK_WEIGHT_EG / 100,
    );

    // ========================================================
    // NOUVEAU : CONTROLE DU CENTRE
    // Module externe : center.rs
    // ========================================================

    // Controle de D4, E4, D5 et E5.
    //
    // Le score est egalement exprime
    // du point de vue des Blancs.

    let center = center_control_score(board);

    white.add(
        center * CENTER_WEIGHT_MG / 100,
        center * CENTER_WEIGHT_EG / 100,
    );

    // ========================================================
    // TAPERED EVALUATION
    // ========================================================

    // Limitation de la phase pour gerer
    // les promotions et le materiel supplementaire.

    let phase = phase.min(MAX_PHASE);

    let mg = white.mg - black.mg;
    let eg = white.eg - black.eg;

    let score = (
        mg * phase
        + eg * (MAX_PHASE - phase)
    ) / MAX_PHASE;

    // ========================================================
    // PROTECTION DES SCORES DE MAT
    // ========================================================

    let score = score.clamp(
        -MATE_SCORE + 256,
        MATE_SCORE - 256,
    );

    // ========================================================
    // NEGAMAX
    // ========================================================

    // Le moteur attend un score du point de vue
    // du joueur au trait.

    if board.side_to_move() == Color::White {
        score
    } else {
        -score
    }
}

// ============================================================
// VALEUR DES PIECES
// ============================================================

#[inline]
fn piece_value(piece: Piece) -> i32 {

    match piece {
        Piece::Pawn => PAWN,
        Piece::Knight => KNIGHT,
        Piece::Bishop => BISHOP,
        Piece::Rook => ROOK,
        Piece::Queen => QUEEN,
        Piece::King => 0,
    }
}

// ============================================================
// PHASE DE LA PARTIE
// ============================================================

#[inline]
fn phase_value(piece: Piece) -> i32 {

    match piece {
        Piece::Pawn => 0,
        Piece::Knight => 1,
        Piece::Bishop => 1,
        Piece::Rook => 2,
        Piece::Queen => 4,
        Piece::King => 0,
    }
}

// ============================================================
// PIECE SQUARE TABLES
// ============================================================

// Tables symetriques gauche/droite.
//
// Les lignes vont de la premiere a la huitieme
// rangee du point de vue du joueur.

// ============================================================
// PIONS
// ============================================================

const PAWN_MG: [[i32; 4]; 8] = [
    [  0,   0,   0,   0],
    [  0,   5,   5, -10],
    [ -5,   0,   5,  10],
    [  0,   5,  15,  25],
    [  5,  10,  20,  30],
    [ 10,  15,  25,  35],
    [ 35,  40,  45,  50],
    [  0,   0,   0,   0],
];

const PAWN_EG: [[i32; 4]; 8] = [
    [  0,   0,   0,   0],
    [  5,   5,   5,   5],
    [ 10,  10,  10,  10],
    [ 15,  15,  20,  20],
    [ 25,  25,  30,  30],
    [ 45,  45,  50,  50],
    [ 80,  80,  85,  85],
    [  0,   0,   0,   0],
];

// ============================================================
// CAVALIERS
// ============================================================

const KNIGHT_MG: [[i32; 4]; 8] = [
    [-50, -35, -25, -25],
    [-35, -15,   0,   0],
    [-25,   0,  10,  15],
    [-25,   5,  15,  20],
    [-25,   0,  15,  20],
    [-25,   5,  10,  15],
    [-35, -15,   0,   5],
    [-50, -35, -25, -25],
];

const KNIGHT_EG: [[i32; 4]; 8] = [
    [-40, -25, -20, -15],
    [-25, -10,   0,   5],
    [-20,   0,  10,  15],
    [-15,   5,  15,  20],
    [-15,   5,  15,  20],
    [-20,   0,  10,  15],
    [-25, -10,   0,   5],
    [-40, -25, -20, -15],
];

// ============================================================
// FOUS
// ============================================================

const BISHOP_MG: [[i32; 4]; 8] = [
    [-20, -10, -10, -10],
    [-10,   5,   0,   0],
    [-10,  10,  10,  10],
    [-10,   0,  10,  15],
    [-10,   5,  10,  15],
    [-10,   5,  10,  10],
    [-10,   0,   5,   0],
    [-20, -10, -10, -10],
];

const BISHOP_EG: [[i32; 4]; 8] = [
    [-15, -10, -10, -10],
    [-10,   0,   0,   0],
    [-10,   0,   5,   5],
    [-10,   5,   5,  10],
    [-10,   5,  10,  10],
    [-10,   5,   5,  10],
    [-10,   0,   5,   0],
    [-15, -10, -10, -10],
];

// ============================================================
// TOURS
// ============================================================

const ROOK_MG: [[i32; 4]; 8] = [
    [  0,   0,   0,   5],
    [ -5,   0,   0,   0],
    [ -5,   0,   0,   0],
    [ -5,   0,   0,   0],
    [ -5,   0,   0,   0],
    [ -5,   0,   0,   0],
    [ 15,  20,  20,  20],
    [  0,   0,   0,   5],
];

const ROOK_EG: [[i32; 4]; 8] = [
    [  0,   0,   5,   5],
    [  0,   5,   5,   5],
    [  0,   5,   5,   5],
    [  0,   5,   5,  10],
    [  0,   5,  10,  10],
    [  5,  10,  10,  15],
    [ 20,  25,  25,  25],
    [  5,   5,   5,   5],
];

// ============================================================
// DAMES
// ============================================================

const QUEEN_MG: [[i32; 4]; 8] = [
    [-15, -10, -10,  -5],
    [-10,  -5,   0,   0],
    [-10,   0,   5,   5],
    [ -5,   0,   5,   5],
    [  0,   0,   5,   5],
    [ -5,   5,   5,   5],
    [-10,   0,   5,   0],
    [-15, -10, -10,  -5],
];

const QUEEN_EG: [[i32; 4]; 8] = [
    [-20, -10,  -5,   0],
    [-10,   0,   5,   5],
    [ -5,   5,  10,  10],
    [  0,   5,  10,  15],
    [  0,   5,  10,  15],
    [ -5,   5,  10,  10],
    [-10,   0,   5,   5],
    [-20, -10,  -5,   0],
];

// ============================================================
// ROIS
// ============================================================

const KING_MG: [[i32; 4]; 8] = [
    [ 20,  30,  10, -20],
    [ 10,  10, -10, -30],
    [-10, -15, -25, -40],
    [-20, -30, -40, -50],
    [-30, -40, -50, -60],
    [-35, -45, -55, -65],
    [-40, -50, -60, -70],
    [-45, -55, -65, -75],
];

const KING_EG: [[i32; 4]; 8] = [
    [-50, -30, -20, -10],
    [-30, -10,   0,   5],
    [-20,   0,  15,  20],
    [-10,   5,  20,  30],
    [-10,   5,  20,  30],
    [-20,   0,  15,  20],
    [-30, -10,   0,   5],
    [-50, -30, -20, -10],
];

// ============================================================
// RECUPERATION DES SCORES PST
// ============================================================

#[inline]
fn piece_square(
    piece: Piece,
    file: usize,
    rank: usize,
) -> EvalScore {

    let f = file.min(7 - file);

    let (mg, eg) = match piece {

        Piece::Pawn => (
            &PAWN_MG,
            &PAWN_EG,
        ),

        Piece::Knight => (
            &KNIGHT_MG,
            &KNIGHT_EG,
        ),

        Piece::Bishop => (
            &BISHOP_MG,
            &BISHOP_EG,
        ),

        Piece::Rook => (
            &ROOK_MG,
            &ROOK_EG,
        ),

        Piece::Queen => (
            &QUEEN_MG,
            &QUEEN_EG,
        ),

        Piece::King => (
            &KING_MG,
            &KING_EG,
        ),
    };

    EvalScore::new(
        mg[rank][f],
        eg[rank][f],
    )
}

// ============================================================
// STRUCTURE DES PIONS
// ============================================================

fn pawn_structure(
    color: Color,
    pawns: &[u8; 8],
    own_ranks: &[u8; 8],
    enemy_ranks: &[u8; 8],
) -> EvalScore {

    let mut score = EvalScore::default();

    for file in 0..8 {

        let count = pawns[file];

        if count == 0 {
            continue;
        }

        // ====================================================
        // PIONS DOUBLES
        // ====================================================

        if count > 1 {

            let penalty =
                (count as i32 - 1) * DOUBLED_PAWN;

            score.add(-penalty, -penalty);
        }

        // ====================================================
        // PIONS ISOLES
        // ====================================================

        let left = file > 0
            && pawns[file - 1] > 0;

        let right = file < 7
            && pawns[file + 1] > 0;

        if !left && !right {

            let penalty =
                ISOLATED_PAWN * count as i32;

            score.add(-penalty, -penalty);
        }

        // ====================================================
        // PIONS PASSES
        // ====================================================

        let mut ranks = own_ranks[file];

        while ranks != 0 {

            let rank = ranks.trailing_zeros() as usize;

            ranks &= ranks - 1;

            let relative_rank = if color == Color::White {
                rank
            } else {
                7 - rank
            };

            // Masque des rangees devant le pion.

            let ahead: u8 = if color == Color::White {

                if rank == 7 {
                    0
                } else {
                    u8::MAX << (rank + 1)
                }

            } else {

                if rank == 0 {
                    0
                } else {
                    (1u8 << rank) - 1
                }
            };

            let mut enemy = enemy_ranks[file];

            if file > 0 {
                enemy |= enemy_ranks[file - 1];
            }

            if file < 7 {
                enemy |= enemy_ranks[file + 1];
            }

            // Aucun pion adverse devant le pion
            // sur sa colonne ou les colonnes voisines.

            if enemy & ahead == 0 {

                score.add(
                    PASSED_MG[relative_rank],
                    PASSED_EG[relative_rank],
                );
            }
        }
    }

    score
}

// ============================================================
// SECURITE DU ROI
// ============================================================

fn king_safety(
    board: &Board,
    color: Color,
    pawns: &[u8; 8],
    pawn_ranks: &[u8; 8],
) -> EvalScore {

    let king = board.king_square(color);

    let file = king.get_file().to_index() as i32;
    let rank = king.get_rank().to_index() as i32;

    let relative_rank = if color == Color::White {
        rank
    } else {
        7 - rank
    };

    let forward = if color == Color::White {
        1
    } else {
        -1
    };

    let mut score = EvalScore::default();

    // ========================================================
    // PROTECTION PAR LES PIONS
    // ========================================================

    for df in -1..=1 {

        let f = file + df;

        if !(0..8).contains(&f) {
            continue;
        }

        let r = rank + forward;

        if (0..8).contains(&r) {

            let mask = 1u8 << r;

            if pawn_ranks[f as usize] & mask != 0 {

                score.mg += 12;

            } else {

                score.mg -= 8;
            }
        }

        // Colonne sans pion allie pres du roi.

        if pawns[f as usize] == 0 {

            score.mg -= 10;
        }
    }

    // ========================================================
    // ROI AU CENTRE
    // ========================================================

    if relative_rank <= 1
        && (file == 3 || file == 4)
    {
        score.mg -= 20;
    }

    // ========================================================
    // ROI SUR UNE AILE
    // ========================================================

    if relative_rank <= 1
        && (file <= 2 || file >= 5)
    {
        score.mg += 10;
    }

    score
}

// ============================================================
// ACTIVITE DES TOURS
// ============================================================

fn rook_activity(
    board: &Board,
    color: Color,
    own_pawns: &[u8; 8],
    enemy_pawns: &[u8; 8],
) -> EvalScore {

    let mut score = EvalScore::default();

    for index in 0..64 {

        let square = square_from_index(index);

        if board.piece_at(square)
            != Some((color, Piece::Rook))
        {
            continue;
        }

        let file = square.get_file().to_index();
        let rank = square.get_rank().to_index();

        let relative_rank = if color == Color::White {
            rank
        } else {
            7 - rank
        };

        // ====================================================
        // COLONNE OUVERTE
        // ====================================================

        if own_pawns[file] == 0
            && enemy_pawns[file] == 0
        {
            score.add(22, 15);
        }

        // ====================================================
        // COLONNE SEMI-OUVERTE
        // ====================================================

        else if own_pawns[file] == 0 {

            score.add(12, 8);
        }

        // ====================================================
        // TOUR SUR LA SEPTIEME RANGEE
        // ====================================================

        if relative_rank == 6 {

            score.add(20, 30);
        }
    }

    score
}

// ============================================================
// UTILITAIRES
// ============================================================

#[inline]
fn square_from_index(index: usize) -> Square {

    Square::make_square(
        chess::Rank::from_index(index / 8),
        chess::File::from_index(index % 8),
    )
}