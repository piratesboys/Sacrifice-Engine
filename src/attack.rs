use crate::board::Board;
use chess::{
    get_bishop_moves,
    get_rook_moves,
    get_knight_moves,
    get_king_moves,
    get_pawn_attacks,
    BitBoard, Color, Piece, Square,
};

#[inline(always)]
fn piece_value(piece: Piece) -> i32 {
    match piece {
        Piece::Pawn => 100,
        Piece::Knight => 320,
        Piece::Bishop => 335,
        Piece::Rook => 500,
        Piece::Queen => 900,
        Piece::King => 20_000,
    }
}

#[inline(always)]
fn color_index(color: Color) -> usize {
    match color {
        Color::White => 0,
        Color::Black => 1,
    }
}

#[inline(always)]
fn piece_attacks(
    piece: Piece,
    square: Square,
    color: Color,
    occupied: BitBoard,
) -> BitBoard {
    match piece {
        Piece::Pawn => get_pawn_attacks(square, color, occupied),

        Piece::Knight => get_knight_moves(square),

        Piece::Bishop => get_bishop_moves(square, occupied),

        Piece::Rook => get_rook_moves(square, occupied),

        Piece::Queen => {
            get_bishop_moves(square, occupied)
                | get_rook_moves(square, occupied)
        }

        Piece::King => get_king_moves(square),
    }
}

pub fn attack_score(board: &Board) -> i32 {
    let mut pressure = [0i32; 2];
    let mut attackers = [[0u8; 64]; 2];

    let mut occupied = BitBoard(0);
    let mut pieces = [[BitBoard(0); 6]; 2];

    // Récupère les pièces avec ton propre Board.
    for index in 0..64 {
        let square = Square::make_square(
            chess::Rank::from_index(index / 8),
            chess::File::from_index(index % 8),
        );

        let Some((color, piece)) = board.piece_at(square) else {
            continue;
        };

        let ci = color_index(color);
        let pi = piece.to_index();

        let bit = BitBoard::from_square(square);

        occupied |= bit;
        pieces[ci][pi] |= bit;
    }

    // Calcule les attaques des deux couleurs.
    for color in [Color::White, Color::Black] {
        let ci = color_index(color);

        for piece in [
            Piece::Pawn,
            Piece::Knight,
            Piece::Bishop,
            Piece::Rook,
            Piece::Queen,
            Piece::King,
        ] {
            let bb = pieces[ci][piece.to_index()];

            for square in bb {
                let attacks = piece_attacks(
                    piece,
                    square,
                    color,
                    occupied,
                );

                for target in attacks & occupied {
                    attackers[ci][target.to_index()] += 1;
                }
            }
        }
    }

    for victim_color in [Color::White, Color::Black] {
        let own_index = color_index(victim_color);
        let enemy_index = color_index(!victim_color);

        for piece in [
            Piece::Pawn,
            Piece::Knight,
            Piece::Bishop,
            Piece::Rook,
            Piece::Queen,
        ] {
            let victims = pieces[own_index][piece.to_index()];
            let value = piece_value(piece);

            for square in victims {
                let index = square.to_index();

                let enemy_attackers =
                    attackers[enemy_index][index];

                if enemy_attackers == 0 {
                    continue;
                }

                let defenders = attackers[own_index][index];

                let fraction = if defenders == 0 {
                    12
                } else if enemy_attackers > defenders {
                    8
                } else {
                    3
                };

                pressure[enemy_index] +=
                    value * fraction / 100;
            }
        }
    }

    (pressure[0] - pressure[1]).clamp(-180, 180)
}