#[derive(Copy, Clone, Debug)]
pub enum MicrowaveOperation {
	Identity,
	Append(u32),
	Multiply(u32),
	Divide(u32),
	Replace { old: u32, new: u32 },
	Octal,
	ShiftRight,
}

impl std::fmt::Display for MicrowaveOperation {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Identity => f.write_str("[-]"),
			Self::Append(n) => write!(f, "[{}]", n),
			Self::Multiply(n) => write!(f, "[*{}]", n),
			Self::Divide(n) => write!(f, "[/{}]", n),
			Self::Replace { old, new } => write!(f, "[{}->{}]", old, new),
			Self::Octal => f.write_str("[oct]"),
			Self::ShiftRight => f.write_str("[bksp]"),
		}
	}
}

impl MicrowaveOperation {
	pub fn apply(&self, to: u32) -> u32 {
		match self {
			Self::Identity => to,
			Self::Append(n) => to * 10 + n,
			Self::Multiply(n) => to * n,
			Self::Divide(n) => to / n,
			Self::Replace { old, new } => replace_digits(to, *old, *new),
			Self::Octal => to_octal(to),
			Self::ShiftRight => to / 10,
		}
	}
}

fn replace_digits(mut to: u32, old: u32, new: u32) -> u32 {
	let mut result = 0;
	let mut base = 1;
	while {
		let current = to % 10;
		to /= 10;
		result += if current == old { new } else { current } * base;
		base *= 10;
		to > 0
	} {}

	result
}

fn to_octal(mut n: u32) -> u32 {
	let mut result = 0;
	let mut base = 1;
	while n > 0 {
		result += (n % 8) * base;
		base *= 10;
		n /= 8;
	}
	result
}

impl std::str::FromStr for MicrowaveOperation {
	type Err = String;

	fn from_str(input: &str) -> Result<Self, Self::Err> {
		let input = input
			.strip_prefix('[')
			.ok_or("open bracket missing")?
			.strip_suffix(']')
			.ok_or("closing bracket missing")?;
		if input == "oct" {
			Ok(Self::Octal)
		} else if input == "bksp" {
			Ok(Self::ShiftRight)
		} else if let Some(number_text) = input.strip_prefix('*') {
			let number = number_text.parse::<u32>().map_err(|e| e.to_string())?;
			Ok(Self::Multiply(number))
		} else if let Some(number_text) = input.strip_prefix('/') {
			let number = number_text.parse::<u32>().map_err(|e| e.to_string())?;
			Ok(Self::Divide(number))
		} else if let Some((lhs, rhs)) = input.split_once("->") {
			let (lhs, rhs) = (
				lhs.parse::<u32>().map_err(|e| e.to_string())?,
				rhs.parse::<u32>().map_err(|e| e.to_string())?,
			);
			assert!(lhs < 10);
			assert!(rhs < 10);
			Ok(Self::Replace { old: lhs, new: rhs })
		} else if let Ok(number) = input.parse::<u32>() {
			assert!(number < 10);
			Ok(Self::Append(number))
		} else {
			Err(format!("`{}` operation is not supported", input))
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{replace_digits, to_octal};

	#[test]
	fn test_to_octal() {
		assert_eq!(to_octal(0), 0);
		assert_eq!(to_octal(1), 1);
		assert_eq!(to_octal(7), 7);
		assert_eq!(to_octal(8), 10);
		assert_eq!(to_octal(9), 11);
		assert_eq!(to_octal(10), 12);
		assert_eq!(to_octal(123), 173);
		assert_eq!(to_octal(173), 255);
	}

	#[test]
	fn test_replace_digits() {
		assert_eq!(replace_digits(808, 8, 1), 101);
		assert_eq!(replace_digits(808, 1, 4), 808);
		assert_eq!(replace_digits(134583, 3, 9), 194589);
		assert_eq!(replace_digits(104083, 0, 5), 154583);
	}

	#[test]
	fn test_replace_digits_screen_is_zero() {
		assert_eq!(replace_digits(0, 0, 5), 5);
		assert_eq!(replace_digits(0, 0, 6), 6);
		assert_eq!(replace_digits(0, 0, 7), 7);
		assert_eq!(replace_digits(0, 0, 8), 8);
	}
}
