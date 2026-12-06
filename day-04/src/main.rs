fn main() -> aoc_utils::Result<()> {
	let lines = aoc_utils::input::read_lines()?;
	let mut long_barcode = String::new();
	let mut sum = 0;
	for line in lines {
		let barcode = line?;
		long_barcode += &barcode;
		let minimum = get_minimum_instructions_count(&barcode);
		eprintln!(
			"{}: {}",
			barcode,
			aoc_utils::output::highlight_soft(minimum)
		);
		sum += minimum;
	}

	println!("Part 1: {}", aoc_utils::output::highlight(sum));

	let minimum = get_minimum_instructions_count(&long_barcode);
	println!("Part 2: {}", aoc_utils::output::highlight(minimum));

	Ok(())
}

fn get_minimum_instructions_count(barcode: &str) -> usize {
	if barcode.is_empty() {
		return 0;
	}
	let barcode = barcode.chars().collect::<Vec<_>>();
	for length in 1..barcode.len() {
		if could_construct_barcode_with_length(&barcode, length) {
			return length;
		}
	}
	barcode.len()
}

fn could_construct_barcode_with_length(barcode: &[char], length: usize) -> bool {
	for offset in 0..length {
		let letters = (0..usize::MAX).map_while(|i| barcode.get(i * length + offset).copied());
		if !sequence_of_letters_match(letters) {
			return false;
		}
	}
	true
}

fn sequence_of_letters_match<Chars>(letters: Chars) -> bool
where
	Chars: std::iter::IntoIterator<Item = char>,
{
	letters
		.into_iter()
		.try_fold('?', |previous, new| match (previous, new) {
			('?', _) => Ok(new),
			(_, '?') => Ok(previous),
			(_, _) if previous == new => Ok(new),
			_ => Err((previous, new)),
		})
		.is_ok()
}

#[cfg(test)]
mod tests {
	use super::get_minimum_instructions_count;

	#[test]
	fn test_minimum_instructions_count() {
		assert_eq!(get_minimum_instructions_count("rgbrgbrgbr"), 3);
		assert_eq!(get_minimum_instructions_count("?rv"), 2);
		assert_eq!(get_minimum_instructions_count("o??v???y"), 5);
		assert_eq!(get_minimum_instructions_count("??bg?v??"), 4);
		assert_eq!(get_minimum_instructions_count("??b?????"), 1);
		assert_eq!(get_minimum_instructions_count("???"), 1);
	}

	#[test]
	fn test_minimum_instructions_count_for_long_barcode() {
		assert_eq!(
			get_minimum_instructions_count(
				"rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
			),
			16
		);
	}
}
