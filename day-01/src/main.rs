fn main() -> aoc_utils::Result<()> {
	let ids = parse_ids()?;
	eprintln!("{:?}", ids);

	let mut frequencies = group_by_frequencies(ids);
	eprintln!("{:?}", frequencies);
	frequencies.sort_by(|lhs, rhs| rhs.1.cmp(&lhs.1).then_with(|| lhs.0.cmp(&rhs.0)));
	eprintln!("{:?}", frequencies);

	let product = frequencies[..3].iter().map(|f| f.0).product::<u32>();
	println!("Part 1: {}", aoc_utils::output::highlight(product));

	let product = frequencies[frequencies.len() - 3..].iter().map(|f| f.0).product::<u32>();
	println!("Part 2: {}", aoc_utils::output::highlight(product));

	Ok(())
}

fn parse_ids() -> aoc_utils::Result<Vec<u32>> {
	aoc_utils::input::read_lines()?
		.map(|line| Ok::<u32, Box<dyn std::error::Error>>(line?.parse::<u32>()?))
		.collect::<Result<Vec<_>, _>>()
}

fn group_by_frequencies(mut ids: Vec<u32>) -> Vec<(u32, usize)> {
	ids.sort_unstable();

	let mut frequencies = Vec::new();
	for id in ids {
		if frequencies.is_empty() {
			frequencies.push((id, 1));
		} else {
			let last_frequency = frequencies.last_mut().unwrap();
			if last_frequency.0 == id {
				last_frequency.1 += 1;
			} else {
				frequencies.push((id, 1));
			}
		}
	}

	frequencies
}
