use crate::board::Board;

use chess::{
    get_bishop_moves,
    get_rook_moves,
    get_knight_moves,
    get_king_moves,
    get_pawn_attacks,
    BitBoard,
    Color,
    Piece,
    Square,
    EMPTY,
};

const CENTER: [Square; 4] = [
    Square::D4,
    Square::E4,
    Square::D5,
    Square::E5,
];

#[inline]
fn color_index(color: Color) -> usize {
    match color {
        Color::White => 0,
        Color::Black => 1,
    }
}

pub fn center_control_score(board: &Board) -> i32 {
    let mut scores = [0i32; 2];

    let inner = board.inner();
    let occupied = *inner.combined();

    let mut center = EMPTY;

    for square in CENTER {
        center |= BitBoard::from_square(square);
    }

    for color in [Color::White, Color::Black] {
        let ci = color_index(color);
        let own = *inner.color_combined(color);

        for piece in [
            Piece::Pawn,
            Piece::Knight,
            Piece::Bishop,
            Piece::Rook,
            Piece::Queen,
            Piece::King,
        ] {
            let pieces = *inner.pieces(piece) & own;

            for square in pieces {
                let attacks = match piece {
                    Piece::Pawn => {
                        get_pawn_attacks(
                            square,
                            color,
                            occupied,
                        )
                    }

                    Piece::Knight => {
                        get_knight_moves(square)
                    }

                    Piece::Bishop => {
                        get_bishop_moves(square, occupied)
                    }

                    Piece::Rook => {
                        get_rook_moves(square, occupied)
                    }

                    Piece::Queen => {
                        get_bishop_moves(square, occupied)
                            | get_rook_moves(square, occupied)
                    }

                    Piece::King => {
                        get_king_moves(square)
                    }
                };

                // Controle des cases centrales.
                let controlled = attacks & center;

                scores[ci] += controlled.popcnt() as i32 * 4;

                // Bonus d'occupation du centre.
                if BitBoard::from_square(square) & center
                    != EMPTY
                {
                    scores[ci] += match piece {
                        Piece::Pawn => 16,
                        Piece::Knight => 9,
                        Piece::Bishop => 5,
                        Piece::Queen => 2,
                        _ => 0,
                    };
                }
            }
        }
    }

    (scores[0] - scores[1]).clamp(-100, 100)
}