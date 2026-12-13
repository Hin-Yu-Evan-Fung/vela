use crate::{Bitboard, Colour, Direction, Square};

#[inline(always)]
pub const fn pawn_atk(c: Colour, sq: Square) -> Bitboard {
    PAWN_ATK[c.idx()][sq.idx()]
}

#[inline(always)]
pub const fn knight_atk(sq: Square) -> Bitboard {
    KNIGHT_ATK[sq.idx()]
}

#[inline(always)]
pub const fn king_atk(sq: Square) -> Bitboard {
    KING_ATK[sq.idx()]
}

/******************************************\
|                  Attacks                 |
\******************************************/

#[rustfmt::skip]
const fn init_pawn_atk(bb: Bitboard, col: Colour) -> Bitboard {
    use Direction::*;
    match col {
        Colour::White => Bitboard(bb.shift(NW).0 | bb.shift(NE).0),
        Colour::Black => Bitboard(bb.shift(SW).0 | bb.shift(SE).0),
    }
}

#[rustfmt::skip]
const fn init_knight_atk(bb: Bitboard) -> Bitboard {
    use Direction::*;
    Bitboard(
          Bitboard(bb.shift(NW).0 | bb.shift(NE).0).shift(N).0 
        | Bitboard(bb.shift(SW).0 | bb.shift(SE).0).shift(S).0
        | Bitboard(bb.shift(NE).0 | bb.shift(SE).0).shift(E).0
        | Bitboard(bb.shift(NW).0 | bb.shift(SW).0).shift(W).0
    )
}

#[rustfmt::skip]
const fn init_king_atk(bb: Bitboard) -> Bitboard {
    use Direction::*;
    Bitboard(
        bb.shift(N).0  | bb.shift(E).0
      | bb.shift(S).0  | bb.shift(W).0
      | bb.shift(NE).0 | bb.shift(NW).0
      | bb.shift(SE).0 | bb.shift(SW).0,
    )
}

/******************************************\
|                  Tables                  |
\******************************************/

const PAWN_ATK: [[Bitboard; Square::N]; Colour::N] = {
    let mut table = [[Bitboard::EMPTY; Square::N]; Colour::N];
    let mut i = 0;
    while i < Square::N {
        let bb = Square::ALL[i].bb();
        table[Colour::White as usize][i] = init_pawn_atk(bb, Colour::White);
        table[Colour::Black as usize][i] = init_pawn_atk(bb, Colour::Black);
        i += 1;
    }
    table
};

const KNIGHT_ATK: [Bitboard; Square::N] = {
    let mut table = [Bitboard::EMPTY; Square::N];
    let mut i = 0;
    while i < Square::N {
        let bb = Square::ALL[i].bb();
        table[i] = init_knight_atk(bb);
        i += 1;
    }
    table
};

const KING_ATK: [Bitboard; Square::N] = {
    let mut table = [Bitboard::EMPTY; Square::N];
    let mut i = 0;
    while i < Square::N {
        let bb = Square::ALL[i].bb();
        table[i] = init_king_atk(bb);
        i += 1;
    }
    table
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pawn_attacks() {
        // Pawn attacks: center vs edges
        assert_eq!(
            pawn_atk(Colour::White, Square::E4),
            Square::D5.bb() | Square::F5.bb()
        );
        assert_eq!(
            pawn_atk(Colour::Black, Square::E4),
            Square::D3.bb() | Square::F3.bb()
        );
        // No horizontal wrapping on A-file / H-file
        assert_eq!(pawn_atk(Colour::White, Square::A2), Square::B3.bb());
        assert_eq!(pawn_atk(Colour::Black, Square::H7), Square::G6.bb());
        // Rank 8 white pawns / Rank 1 black pawns have 0 forward attacks
        assert_eq!(pawn_atk(Colour::White, Square::D8), Bitboard::EMPTY);
        assert_eq!(pawn_atk(Colour::Black, Square::D1), Bitboard::EMPTY);
    }

    #[test]
    fn knight_attacks() {
        assert_eq!(knight_atk(Square::D4).count(), 8);
        assert_eq!(knight_atk(Square::A1), Square::B3.bb() | Square::C2.bb());
        assert_eq!(knight_atk(Square::H8), Square::F7.bb() | Square::G6.bb());
    }

    #[test]
    fn king_attacks() {
        assert_eq!(king_atk(Square::E4).count(), 8);
        assert_eq!(
            king_atk(Square::A1),
            Square::A2.bb() | Square::B1.bb() | Square::B2.bb()
        );
    }
}
