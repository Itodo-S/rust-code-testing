
// Public utility function
pub fn format_name(first: &str, last: &str) -> String {
    format!("{} {}", first, last)
}

// Private helper function - can only be used within this module
fn capitalize_first_letter(s: &str) -> String {
    if s.is_empty() {
        return String::new();
    }
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

// Public function that uses private helper
pub fn format_name_proper(first: &str, last: &str) -> String {
    format!("{} {}", capitalize_first_letter(first), capitalize_first_letter(last))
}

// Private constant - can only be used within this module
const MAX_NAME_LENGTH: usize = 100;

// Public constant
pub const DEFAULT_NAME: &str = "Anonymous";

// Public function that uses private constant
pub fn validate_name_length(name: &str) -> bool {
    name.len() <= MAX_NAME_LENGTH
}

// Private struct - can only be used within this module
struct NameValidator {
    max_length: usize,
}

impl NameValidator {
    fn new() -> Self {
        NameValidator {
            max_length: MAX_NAME_LENGTH,
        }
    }
}

// Public function that uses private struct
pub fn is_valid_name(name: &str) -> bool {
    let validator = NameValidator::new();
    name.len() <= validator.max_length && !name.is_empty()
}

#[cfg(test)]
mod tests {
	use super::*;

	// basic unit test: checks simple formatting
	#[test]
	fn test_format_name() {
		assert_eq!(format_name("john", "doe"), "john doe");
	}

	// unit test: proper case formatting
	#[test]
	fn test_format_name_proper() {
		assert_eq!(format_name_proper("john", "doe"), "John Doe");
	}

	// unit test: name length validation
	#[test]
	fn test_validate_name_length() {
		assert!(validate_name_length("short"));
		assert!(!validate_name_length(&"x".repeat(101)));
	}

	// panic test: deliberately causes a panic
	#[test]
	#[should_panic(expected = "intentional panic")]
	fn test_should_panic_example() {
		panic!("intentional panic");
	}
}

