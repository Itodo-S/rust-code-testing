//! # Public API Submodule
//! 
//! This module contains public-facing API items.

// Public type
#[derive(Debug, Clone)]
pub struct PublicType {
    pub data: String,
}

impl PublicType {
    pub fn new(data: String) -> Self {
        PublicType { data }
    }

    pub fn get_data(&self) -> &str {
        &self.data
    }
}

// Public function
pub fn create_public_type(data: String) -> PublicType {
    PublicType::new(data)
}

#[cfg(test)]
mod tests {
	use super::*;

	// basic unit test: PublicType getters
	#[test]
	fn test_public_type() {
		let p = PublicType::new("abc".into());
		assert_eq!(p.get_data(), "abc");
	}

	// unit test: create_public_type helper
	#[test]
	fn test_create_public_type() {
		let p = create_public_type("xyz".into());
		assert_eq!(p.get_data(), "xyz");
	}
}

