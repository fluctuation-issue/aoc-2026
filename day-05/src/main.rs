use std::collections::HashSet;
use std::str::FromStr;

use day_05::MicrowaveOperation;

fn main() -> aoc_utils::Result<()> {
	let buttons_line = aoc_utils::input::read_single_line()?.ok_or("first line is missing")?;
	let buttons = buttons_line.split_whitespace().collect::<Vec<_>>();
	let mut operations = buttons
		.into_iter()
		.map(MicrowaveOperation::from_str)
		.collect::<Result<Vec<_>, _>>()?;
	operations.push(MicrowaveOperation::Identity);
	let operations = operations;
	eprintln!(
		"n operations: {}",
		aoc_utils::output::highlight_soft(operations.len())
	);
	eprintln!("{:?}", operations);

	let mut result = HashSet::new();
	compute_combinaisons(&mut result, &operations, 0, 3);

	let sum = result.iter().sum::<u32>();
	println!("Part 1: {}", aoc_utils::output::highlight(sum));
	eprintln!();

	let result = compute_combinaisons_any(&operations);
	let sum = result.iter().sum::<u32>();
	println!("Part 2: {}", aoc_utils::output::highlight(sum));

	Ok(())
}

fn compute_combinaisons(
	numbers: &mut HashSet<u32>,
	operations: &[MicrowaveOperation],
	current: u32,
	depth: usize,
) {
	if depth == 0 {
		numbers.insert(current);
	} else {
		for operation in operations {
			compute_combinaisons(numbers, operations, operation.apply(current), depth - 1);
		}
	}
}

fn compute_combinaisons_any(operations: &[MicrowaveOperation]) -> HashSet<u32> {
	let mut numbers = HashSet::new();
	let mut to_compute = HashSet::new();
	to_compute.insert(0);

	while !to_compute.is_empty() {
		let mut new = HashSet::new();

		for current in to_compute {
			numbers.insert(current);

			for operation in operations {
				let new_number = operation.apply(current);
				if new_number < 10_000 && !numbers.contains(&new_number) {
					new.insert(new_number);
				}
			}
		}

		to_compute = new;
	}
	numbers
}
