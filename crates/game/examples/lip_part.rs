//! The lip part test's commands (`kjk_game::lip_part`).

fn main() {
    kjk_game::lip_part::cli(std::env::args().skip(1).collect());
}
