use path_finding::map_2d::{Map, ParseTileError, Point};

#[derive(Copy, Clone)]
pub enum Tile {
	Tree,
	Empty,
}

impl TryFrom<char> for Tile {
	type Error = ParseTileError;

	fn try_from(letter: char) -> Result<Self, Self::Error> {
		match letter {
			'#' => Ok(Self::Tree),
			'.' => Ok(Self::Empty),
			_ => Err(ParseTileError::UnknownTileCharacter(letter)),
		}
	}
}

impl std::fmt::Display for Tile {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Tree => f.write_str("#"),
			Self::Empty => f.write_str("."),
		}
	}
}

pub fn compute_map_squares_count(map: &Map<Tile>) -> usize {
	fn compute_squares_for_starting_corner(
		map: &Map<Tile>,
		position: Point<usize>,
		tile: Tile,
	) -> usize {
		match tile {
			Tile::Empty => 0,
			Tile::Tree => {
				let max_width = map.width() - position.x;
				let max_height = map.height() - position.y;
				let max_square_side = max_width.min(max_height);
				if max_square_side < 2 {
					return 0;
				}
				let mut count = 0;
				for square_side in 2..=max_square_side {
					if matches!(
						map[Point::new(position.x + square_side - 1, position.y)],
						Tile::Tree
					) && matches!(
						map[Point::new(position.x + square_side - 1, position.y + square_side - 1)],
						Tile::Tree
					) && matches!(
						map[Point::new(position.x, position.y + square_side - 1)],
						Tile::Tree
					) {
						count += 1;
					}
				}
				count
			}
		}
	}

	map.enumerated_tiles()
		.map(|positionned_tile| {
			compute_squares_for_starting_corner(
				map,
				positionned_tile.position,
				*positionned_tile.tile,
			)
		})
		.sum::<usize>()
}

pub fn compute_map_rotated_squares_count(map: &Map<Tile>) -> usize {
	fn compute_squares_for_starting_corner(
		map: &Map<Tile>,
		position: Point<usize>,
		tile: Tile,
	) -> usize {
		match tile {
			Tile::Empty => 0,
			Tile::Tree => {
				let max_width = map.width() - position.x;
				let max_height = map.height() - position.y;
				let mut count = 0;
				for offset_y in 1..max_height {
					for offset_x in 0..max_width {
						let get_positions = [
							get_position_top_right,
							get_position_bottom_right,
							get_position_bottom_left,
						];
						let is_square = get_positions.into_iter().all(|getter| {
							let corner = getter(position, offset_x, offset_y);
							corner
								.filter(|p| {
									p.x < map.width()
										&& p.y < map.height()
										&& matches!(map[*p], Tile::Tree)
								})
								.is_some()
						});
						if is_square {
							count += 1;
						}
					}
				}
				count
			}
		}
	}

	fn get_position_top_right(
		previous: Point<usize>,
		offset_x: usize,
		offset_y: usize,
	) -> Option<Point<usize>> {
		let x = previous.x + offset_x;
		let y = previous.y + offset_y;
		Some(Point::new(x, y))
	}

	fn get_position_bottom_right(
		previous: Point<usize>,
		offset_x: usize,
		offset_y: usize,
	) -> Option<Point<usize>> {
		let x = (previous.x + offset_x).checked_sub(offset_y)?;
		let y = previous.y + offset_y + offset_x;
		Some(Point::new(x, y))
	}

	fn get_position_bottom_left(
		previous: Point<usize>,
		offset_x: usize,
		offset_y: usize,
	) -> Option<Point<usize>> {
		let x = previous.x.checked_sub(offset_y)?;
		let y = previous.y + offset_x;
		Some(Point::new(x, y))
	}

	map.enumerated_tiles()
		.map(|positionned_tile| {
			compute_squares_for_starting_corner(
				map,
				positionned_tile.position,
				*positionned_tile.tile,
			)
		})
		.sum::<usize>()
}

#[cfg(test)]
mod tests {
	use super::{Map, Tile, compute_map_rotated_squares_count, compute_map_squares_count};

	fn parse_lines_and_compute_squares_count(lines: aoc_utils::Lines) -> aoc_utils::Result<usize> {
		let map_text = lines.collect::<Result<Vec<String>, _>>()?.join("\n");
		let map = Map::try_from_string_with_default(map_text.trim(), Tile::Empty)?;
		Ok(compute_map_squares_count(&map))
	}

	fn parse_lines_and_compute_rotated_squares_count(
		lines: aoc_utils::Lines,
	) -> aoc_utils::Result<usize> {
		let map_text = lines.collect::<Result<Vec<String>, _>>()?.join("\n");
		let map = Map::try_from_string_with_default(map_text.trim(), Tile::Empty)?;
		Ok(compute_map_rotated_squares_count(&map))
	}

	#[test]
	fn test_squares_count() {
		for (puzzle_path, expected_squares_count) in [
			("puzzle/example_1_square_1.txt", 1),
			("puzzle/example_1_square_2.txt", 1),
			("puzzle/example_1_square_3.txt", 1),
			("puzzle/example_1_square_4.txt", 1),
			("puzzle/example_2_squares_1.txt", 2),
			("puzzle/example_2_squares_2.txt", 2),
			("puzzle/example_2_squares_3.txt", 2),
			("puzzle/example_2_squares_4.txt", 2),
			("puzzle/example_5_squares.txt", 5),
			("puzzle/example_30_squares.txt", 30),
		] {
			aoc_utils::test::assert_solution_from_example(
				parse_lines_and_compute_squares_count,
				aoc_utils::test::ExampleInputFilePath::Custom(puzzle_path.into()),
				expected_squares_count,
			)
			.unwrap_or_else(|_| panic!("could not solve puzzle for path `{}`", puzzle_path));
		}
	}

	#[test]
	fn test_rotated_squares_count() {
		for (puzzle_path, expected_squares_count) in [
			("puzzle/example_rotated_1_square_1.txt", 1),
			("puzzle/example_rotated_1_square_2.txt", 1),
			("puzzle/example_rotated_1_square_3.txt", 1),
			("puzzle/example_rotated_1_square_4.txt", 1),
			("puzzle/example_rotated_6_squares_1.txt", 6),
			("puzzle/example_rotated_6_squares_2.txt", 6),
			("puzzle/example_rotated_5_squares.txt", 5),
			("puzzle/example_rotated_196_squares.txt", 196),
		] {
			aoc_utils::test::assert_solution_from_example(
				parse_lines_and_compute_rotated_squares_count,
				aoc_utils::test::ExampleInputFilePath::Custom(puzzle_path.into()),
				expected_squares_count,
			)
			.unwrap_or_else(|_| panic!("could not solve puzzle for path `{}`", puzzle_path));
		}
	}
}
