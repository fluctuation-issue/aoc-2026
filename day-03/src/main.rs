use path_finding::map_2d::Map;

use day_03::{Tile, compute_map_rotated_squares_count, compute_map_squares_count};

fn main() -> aoc_utils::Result<()> {
	let map = std::fs::read_to_string(aoc_utils::input::input_file_path())?;
	let map = Map::try_from_string_with_default(map.trim(), Tile::Empty)?;
	part_1(&map);
	part_2(&map);

	Ok(())
}

fn part_1(map: &Map<Tile>) {
	eprintln!("Dimensions: {}x{}", map.width(), map.height());
	eprintln!("Map\n{}", map);

	let squares_count = compute_map_squares_count(map);
	println!("Part 1: {}", aoc_utils::output::highlight(squares_count));
}

fn part_2(map: &Map<Tile>) {
	eprintln!();
	let squares_count = compute_map_rotated_squares_count(map);
	println!("Part 2: {}", aoc_utils::output::highlight(squares_count));
}
