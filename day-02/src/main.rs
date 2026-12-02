fn main() -> aoc_utils::Result<()> {
	let program = aoc_utils::input::read_lines()?
		.next()
		.ok_or("no first line")??;
	eprintln!("Program: {}", aoc_utils::output::highlight_soft(&program));
	let program = Waypoint::new_with_program(&program);

	let distance = Waypoint::distance(&program);
	println!(
		"Part 1: robot travels {}",
		aoc_utils::output::highlight(distance)
	);

	let (rearranged, rearranged_distance) = Waypoint::rearrange(program);
	eprintln!("\nrearranged: {:?}", rearranged);
	println!(
		"Part 2: robot travels {}",
		aoc_utils::output::highlight(rearranged_distance)
	);

	Ok(())
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum Waypoint {
	Red,
	Orange,
	Yellow,
	Green,
	Blue,
	Violet,
}

impl From<char> for Waypoint {
	fn from(letter: char) -> Self {
		match letter {
			'r' => Self::Red,
			'o' => Self::Orange,
			'y' => Self::Yellow,
			'g' => Self::Green,
			'b' => Self::Blue,
			'v' => Self::Violet,
			_ => panic!(),
		}
	}
}

impl Waypoint {
	fn new_with_program(program: &str) -> Vec<Self> {
		program.chars().map(Self::from).collect()
	}

	fn distance(program: &[Self]) -> u32 {
		if program.is_empty() {
			return 0;
		}
		Self::distance_between(Self::Red, program[0])
			+ program
				.windows(2)
				.map(|w| Self::distance_between(w[0], w[1]))
				.sum::<u32>()
	}

	fn distance_between(start: Self, end: Self) -> u32 {
		let waypoints = [
			Self::Red,
			Self::Orange,
			Self::Yellow,
			Self::Green,
			Self::Blue,
			Self::Violet,
			Self::Red,
			Self::Orange,
			Self::Yellow,
			Self::Green,
			Self::Blue,
			Self::Violet,
		];
		let first_position = waypoints.iter().position(|w| w == &start).unwrap();
		let remaining = &waypoints[first_position + 1..];
		remaining.iter().position(|w| w == &end).unwrap() as u32 + 1
	}

	fn rearrange(mut program: Vec<Self>) -> (Vec<Self>, u32) {
		let mut rearranged = Vec::new();
		let mut total = 0;

		let mut current = Self::Red;
		while !program.is_empty() {
			let mut max_d = 0;
			let mut to_remove = 0;
			for (i, step) in program.iter().enumerate() {
				let distance = Self::distance_between(current, *step);
				if distance > max_d {
					max_d = distance;
					to_remove = i;
				}
				if distance > 5 {
					break;
				}
			}

			let new_waypoint = program.remove(to_remove);
			current = new_waypoint;
			rearranged.push(new_waypoint);

			total += max_d;
		}

		(rearranged, total)
	}
}

#[cfg(test)]
mod tests {
	use super::Waypoint;

	#[test]
	fn waypoint_distance() {
		assert_eq!(Waypoint::distance(&Waypoint::new_with_program("obbvb")), 16);
		assert_eq!(
			Waypoint::distance(&Waypoint::new_with_program("roygbv")),
			11
		);
		assert_eq!(
			Waypoint::distance(&Waypoint::new_with_program("vbgyor")),
			30
		);
		assert_eq!(
			Waypoint::distance(&Waypoint::new_with_program("vvvvvv")),
			35
		);
	}

	#[test]
	fn rearrange() {
		assert_eq!(
			Waypoint::rearrange(Waypoint::new_with_program("rybryb")),
			(Waypoint::new_with_program("rrbbyy"), 32)
		);
		assert_eq!(
			Waypoint::rearrange(Waypoint::new_with_program("vrvbvg")),
			(Waypoint::new_with_program("rvvvbg"), 33)
		);
		assert_eq!(
			Waypoint::rearrange(Waypoint::new_with_program("groovyyoyo")).1,
			55
		);
		assert_eq!(
			Waypoint::rearrange(Waypoint::new_with_program("roygbvroygbvroygbv")).1,
			103
		);
	}
}
