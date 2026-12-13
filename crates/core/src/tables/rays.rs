use crate::{Bitboard, Direction, Square};

#[inline(always)]
pub fn between_bb(sq1: Square, sq2: Square) -> Bitboard {
    BETWEEN[sq1.idx()][sq2.idx()]
}

#[inline(always)]
pub fn line_bb(sq1: Square, sq2: Square) -> Bitboard {
    LINE[sq1.idx()][sq2.idx()]
}

type RayTable = [[Bitboard; Square::N]; Square::N];

static RAYS: (RayTable, RayTable) = init_rays();
static BETWEEN: RayTable = RAYS.0;
static LINE: RayTable = RAYS.1;

/******************************************\
|                Ray helpers               |
\******************************************/

// Slider attacking ray in one direction
const fn ray(sq: Square, dir: Direction, occ: Bitboard) -> Bitboard {
    let mut attacks = 0u64;
    let mut cur = sq.bb();
    loop {
        cur = cur.shift(dir);
        attacks |= cur.0;
        if (cur.0 & !occ.0) == 0 {
            break;
        }
    }
    Bitboard(attacks)
}

// Slider attacking rays in multiple directions
#[doc(hidden)]
pub const fn rays(sq: Square, dirs: &[Direction], occ: Bitboard) -> Bitboard {
    let mut all_attacks = Bitboard::EMPTY;
    let mut d = 0;
    while d < dirs.len() {
        all_attacks = Bitboard(all_attacks.0 | ray(sq, dirs[d], occ).0);
        d += 1;
    }
    all_attacks
}

/******************************************\
|              Table generation            |
\******************************************/

const fn init_rays() -> (RayTable, RayTable) {
    let mut between = [[Bitboard::EMPTY; Square::N]; Square::N];
    let mut line = [[Bitboard::EMPTY; Square::N]; Square::N];

    let mut i = 0;
    while i < Square::N {
        let sq1 = Square::ALL[i];

        let mut j = 0;
        while j < Square::N {
            let sq2 = Square::ALL[j];

            let df = sq1.file().abs_diff(sq2.file());
            let dr = sq1.rank().abs_diff(sq2.rank());

            if i != j && (df == 0 || dr == 0 || df == dr) {
                let dirs = if df == dr {
                    &Direction::DIAG
                } else {
                    &Direction::ORTHO
                };

                let from_sq1 = rays(sq1, dirs, sq2.bb()).0;
                let from_sq2 = rays(sq2, dirs, sq1.bb()).0;
                between[i][j] = Bitboard(from_sq1 & from_sq2);
                let full_sq1 = rays(sq1, dirs, Bitboard::EMPTY).0 | sq1.bb().0;
                let full_sq2 = rays(sq2, dirs, Bitboard::EMPTY).0 | sq2.bb().0;
                line[i][j] = Bitboard(full_sq1 & full_sq2);
            }

            j += 1;
        }
        i += 1;
    }

    (between, line)
}

#[cfg(test)]
mod tests {
    use crate::{File, Rank};

    use super::*;

    #[test]
    fn file_and_rank_lines() {
        assert_eq!(line_bb(Square::A1, Square::A8), File::A.bb());
        assert_eq!(line_bb(Square::B4, Square::G4), Rank::R4.bb());
    }

    #[test]
    fn diagonal_alignment() {
        let b_diag = between_bb(Square::A1, Square::H8);
        assert_eq!(b_diag.count(), 6);
        assert!(b_diag.contains(Square::E5));
        let l_diag = line_bb(Square::C1, Square::H6);
        assert!(l_diag.contains(Square::C1));
        assert!(l_diag.contains(Square::H6));
        assert!(l_diag.contains(Square::E3));
    }

    #[test]
    fn between_exclude_endpoints() {
        let b_file = between_bb(Square::A1, Square::A8);
        assert_eq!(b_file.count(), 6);
        assert!(!b_file.contains(Square::A1));
        assert!(!b_file.contains(Square::A8));
        assert!(b_file.contains(Square::A5));
        assert_eq!(between_bb(Square::D4, Square::D5), Bitboard::EMPTY);
    }

    #[test]
    fn between_and_line_tables() {
        // Exhaustive invariants across all 64 x 64 pairs
        for sq1 in Square::ALL {
            // Same square: both must be empty
            assert_eq!(between_bb(sq1, sq1), Bitboard::EMPTY);
            assert_eq!(line_bb(sq1, sq1), Bitboard::EMPTY);

            for sq2 in Square::ALL {
                // Symmetry
                assert_eq!(between_bb(sq1, sq2), between_bb(sq2, sq1));
                assert_eq!(line_bb(sq1, sq2), line_bb(sq2, sq1));

                let b = between_bb(sq1, sq2);
                let l = line_bb(sq1, sq2);

                if sq1 != sq2 && !l.is_empty() {
                    // Line always includes both endpoints and every square strictly between
                    assert!(l.contains(sq1));
                    assert!(l.contains(sq2));
                    assert_eq!(b & l, b);
                    assert!(!b.contains(sq1));
                    assert!(!b.contains(sq2));
                } else {
                    assert_eq!(b, Bitboard::EMPTY);
                }
            }
        }
    }
}
