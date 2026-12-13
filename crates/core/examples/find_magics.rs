use core::{
    Bitboard, Direction, PRNG, Square,
    tables::{Magic, blocker_mask, rays},
};

fn find_black_magic(sq: Square, dirs: &[Direction], offset: usize, rng: &mut PRNG) -> Magic {
    let mask = blocker_mask(sq, dirs);
    let not_mask = !mask.0;
    let bits = mask.count() as u8;
    let shift = 64 - bits;
    let table_size = 1usize << bits;

    // Precompute all (subset, true_attack) pairs using Carry-Rippler
    let mut pairs = Vec::with_capacity(table_size);
    let mut subset = 0u64;
    loop {
        let subset_bb = Bitboard(subset);
        pairs.push((subset_bb, rays(sq, dirs, subset_bb)));
        subset = subset.wrapping_sub(mask.0) & mask.0;
        if subset == 0 {
            break;
        }
    }

    let mut used = vec![None; table_size];

    loop {
        let mut m = Magic {
            mask: not_mask,
            magic: 0u64,
            shift,
            offset,
        };

        // Reject candidates that don't scatter enough bits into the top byte
        while (mask.0.wrapping_mul(m.magic) >> 56).count_ones() < 6 {
            m.magic = rng.random_sparse_u64();
        }

        used.fill(None);
        let mut ok = true;

        for &(occ, atk) in &pairs {
            let idx = m.index(occ);
            match used[idx] {
                None => used[idx] = Some(atk),
                Some(prev) if prev == atk => {} // Constructive collision is fine
                Some(_) => {
                    ok = false;
                    break;
                }
            }
        }

        if ok {
            return m;
        }
    }
}

fn main() {
    let mut rng = PRNG::new(0);
    let mut magics = Vec::with_capacity(Square::N);

    for (name, dirs) in [
        ("ROOK", &Direction::ORTHO[..]),
        ("BISHOP", &Direction::DIAG[..]),
    ] {
        let mut offset = 0usize;
        for sq in Square::ALL {
            let m = find_black_magic(sq, dirs, offset, &mut rng);
            let size = 1usize << (64 - m.shift);
            magics.push(m);
            offset += size;
        }

        println!("const {name}_MAGICS: [u64; Square::N] = [");
        for rank in 0..8 {
            print!("   ");
            for file in 0..8 {
                let m = magics[rank * 8 + file];
                print!("{:#018X}, ", m.magic);
            }
            println!();
        }

        println!("];\nconst {name}_TABLE_SIZE: usize = {offset};\n");

        magics.clear();
    }
}
