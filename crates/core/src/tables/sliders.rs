use std::sync::LazyLock;

use crate::{Bitboard, Direction, File, Rank, Square, tables::rays};

#[inline(always)]
pub fn rook_atk(sq: Square, occ: Bitboard) -> Bitboard {
    let m = ROOK_ENTRIES[sq.idx()];
    ROOK_TABLE[m.offset + m.index(occ)]
}

#[inline(always)]
pub fn bishop_atk(sq: Square, occ: Bitboard) -> Bitboard {
    let m = BISHOP_ENTRIES[sq.idx()];
    BISHOP_TABLE[m.offset + m.index(occ)]
}

#[inline(always)]
pub fn queen_atk(sq: Square, occ: Bitboard) -> Bitboard {
    rook_atk(sq, occ) | bishop_atk(sq, occ)
}

pub fn init() {
    LazyLock::force(&ROOK_TABLE);
    LazyLock::force(&BISHOP_TABLE);
}

static ROOK_TABLE: LazyLock<Box<[Bitboard; ROOK_TABLE_SIZE]>> =
    LazyLock::new(|| init_table(&ROOK_ENTRIES, &Direction::ORTHO));
static BISHOP_TABLE: LazyLock<Box<[Bitboard; BISHOP_TABLE_SIZE]>> =
    LazyLock::new(|| init_table(&BISHOP_ENTRIES, &Direction::DIAG));

/******************************************\
|                  Magics                  |
\******************************************/

#[derive(Copy, Clone)]
pub struct Magic {
    pub mask: u64,
    pub magic: u64,
    pub shift: u8,
    pub offset: usize,
}

impl Magic {
    pub const EMPTY: Magic = Magic {
        mask: 0,
        magic: 0,
        shift: 0,
        offset: 0,
    };

    #[inline(always)]
    pub const fn index(self, occ: Bitboard) -> usize {
        ((occ.0 | self.mask).wrapping_mul(self.magic) >> self.shift) as usize
    }
}

#[rustfmt::skip]
const ROOK_MAGICS: [u64; Square::N] = [
   0x8080004000802010, 0x0440002004100040, 0x1200108200064020, 0x0A00084200112004, 0x4500080101039001, 0x0700182211000400, 0x0080010002000080, 0x0100008022004100, 
   0x0A00800020804004, 0x0100804000802001, 0x4085002002430110, 0x1105001000250008, 0x0001000411000802, 0x5103002804010002, 0x2002000804018200, 0x0145000040810002, 
   0x0080014000200040, 0x8920024000100148, 0x0000828020001000, 0x0002420012200A00, 0x0308008008820400, 0x2102808004000200, 0x4000040082011008, 0x00004A0000804514, 
   0x0000109080004008, 0x8000200240005000, 0x0000200080100080, 0x0000100280080080, 0x0000100500080100, 0x0240040080020080, 0x1082012C00100608, 0x0105040600089441, 
   0x0080204000800080, 0x00C0100040402004, 0x04C0200080801004, 0x0000100080800800, 0x0C05001005000802, 0x8114000480800200, 0x2100020104001008, 0x4000800040800100, 
   0x2080800040088024, 0x0040008041090020, 0x0400108200420020, 0x0000211001030008, 0x0000080005010011, 0x4800010004010008, 0x2000020004010100, 0x040A185100820014, 
   0x4100182442010200, 0x4000400220008180, 0x0080802000900280, 0x00000500E0100500, 0x31002002080C0600, 0x0408201040040801, 0x0020720810088400, 0x4000041041008200, 
   0x5100512900800041, 0x0000084180142082, 0x00010C3041006001, 0x0002100001000863, 0x0044300100080005, 0x00E2000804811002, 0x2100013002080084, 0x0A04808024010042, 
];

#[rustfmt::skip]
const BISHOP_MAGICS: [u64; Square::N] = [
    0x0008018528050100, 0x002100A122008360, 0x0009420212010500, 0x00082A00A0020006, 0x80A2021000040012, 0x8041010840020000, 0x0009009030A80032, 0x0000403444200090, 
    0x8002400424241840, 0x0510041000620080, 0x0040210104088800, 0x0400040410800000, 0x0080020210A00000, 0x1000008210401020, 0x0101008404024080, 0x8002042202422000, 
    0x00401008C9280030, 0x4808440290010200, 0x1840804400208500, 0x302C80080201C400, 0x0001021820400A00, 0x8106008C40300400, 0x90052A0401091008, 0x4000800024040244, 
    0x0024202030210140, 0x00042120100A0481, 0x000818000C002022, 0x00044800008200C0, 0x0103009005014008, 0x0010004000241002, 0x0003050804048818, 0x0014208000208400, 
    0x810200C200A00800, 0x2001104810020811, 0x00820090000E00A1, 0x1600020084080080, 0x80400180A0160020, 0x0001003E02810108, 0x0001280890320204, 0x0002020248202400, 
    0x0142300220004800, 0x0000820150822040, 0x0641008041001008, 0x2010414208020080, 0x0802102012000110, 0x0001200091000082, 0x8290120834480100, 0x1282208401000080, 
    0x9208180548084101, 0x04D0004206206102, 0x0300001201100140, 0x0004610042020400, 0x00A0C00410440100, 0x0008850408020080, 0x00101010050640C0, 0x0020280200882048, 
    0x500AA02824042000, 0x0001002114026082, 0x0448000382280808, 0x0100004708420200, 0x1010000810320220, 0x8204006450220600, 0x0000405082108102, 0x40A0002C41042600, 
];

const ROOK_TABLE_SIZE: usize = 102400;
const BISHOP_TABLE_SIZE: usize = 5248;

const ROOK_ENTRIES: [Magic; Square::N] = init_magics(&ROOK_MAGICS, &Direction::ORTHO);
const BISHOP_ENTRIES: [Magic; Square::N] = init_magics(&BISHOP_MAGICS, &Direction::DIAG);

/******************************************\
|            Generation helpers            |
\******************************************/

const fn edge_mask(sq: Square) -> Bitboard {
    let rank_edges = (Rank::R1.bb().0 | Rank::R8.bb().0) & !sq.rank().bb().0;
    let file_edges = (File::A.bb().0 | File::H.bb().0) & !sq.file().bb().0;

    Bitboard(rank_edges | file_edges)
}

#[doc(hidden)]
pub const fn blocker_mask(sq: Square, dirs: &[Direction]) -> Bitboard {
    Bitboard(rays(sq, dirs, Bitboard::EMPTY).0 & !edge_mask(sq).0)
}

/******************************************\
|             Table generation             |
\******************************************/

const fn init_magics(magics: &[u64; Square::N], dirs: &[Direction]) -> [Magic; Square::N] {
    let mut entries = [Magic::EMPTY; Square::N];
    let mut offset = 0usize;
    let mut i = 0;

    while i < Square::N {
        let mask = blocker_mask(Square::ALL[i], dirs);
        let bits = mask.count() as u8;
        entries[i] = Magic {
            mask: !mask.0,
            magic: magics[i],
            shift: 64 - bits,
            offset,
        };
        offset += 1usize << bits;
        i += 1;
    }

    entries
}

fn init_table<const N: usize>(magics: &[Magic; 64], dirs: &[Direction]) -> Box<[Bitboard; N]> {
    let mut table = vec![Bitboard::EMPTY; N].into_boxed_slice();

    for sq in Square::ALL {
        let m = magics[sq.idx()];
        let mask = !m.mask;

        let mut subset = 0u64;
        loop {
            let subset_bb = Bitboard(subset);
            table[m.offset + m.index(subset_bb)] = rays(sq, dirs, subset_bb);

            subset = subset.wrapping_sub(mask) & mask;
            if subset == 0 {
                break;
            }
        }
    }

    table.try_into().unwrap()
}

#[cfg(test)]
mod tests {
    use crate::PRNG;

    use super::*;

    #[test]
    fn slider_magics_match_on_the_fly_rays() {
        let mut rng = PRNG::new(0);

        for sq in Square::ALL {
            // Empty & full board boundaries
            assert_eq!(
                rook_atk(sq, Bitboard::EMPTY),
                rays(sq, &Direction::ORTHO, Bitboard::EMPTY)
            );
            assert_eq!(
                bishop_atk(sq, Bitboard::EMPTY),
                rays(sq, &Direction::DIAG, Bitboard::EMPTY)
            );
            assert_eq!(
                rook_atk(sq, Bitboard::FULL),
                rays(sq, &Direction::ORTHO, Bitboard::FULL)
            );
            assert_eq!(
                bishop_atk(sq, Bitboard::FULL),
                rays(sq, &Direction::DIAG, Bitboard::FULL)
            );

            // Random sparse & dense occupancies
            for _ in 0..128 {
                let occ = Bitboard(rng.random_u64() & rng.random_u64());
                let exp_rook = rays(sq, &Direction::ORTHO, occ);
                let exp_bishop = rays(sq, &Direction::DIAG, occ);

                assert_eq!(rook_atk(sq, occ), exp_rook, "Rook mismatch at {sq:?}");
                assert_eq!(bishop_atk(sq, occ), exp_bishop, "Bishop mismatch at {sq:?}");
                assert_eq!(queen_atk(sq, occ), exp_rook | exp_bishop);
            }
        }
    }
}
