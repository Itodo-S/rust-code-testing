// Declare submodules
pub mod public;
pub mod internal;

// Public function in the api module
pub fn public_function() -> String {
    String::from("This is a public API function")
}

// Public struct in the api module
#[derive(Debug)]
pub struct PublicStruct {
    pub value: String,
}

impl PublicStruct {
    pub fn new(value: String) -> Self {
        PublicStruct { value }
    }
}

// Re-export items from submodules
pub use public::PublicType;
pub use internal::InternalHelper;

#[cfg(test)]
mod tests {
	use super::*;

	// basic unit test: public_function returns expected text
	#[test]
	fn test_public_function() {
		assert_eq!(public_function(), "This is a public API function");
	}

	// unit test: PublicStruct constructor
	#[test]
	fn test_public_struct_new() {
		let s = PublicStruct::new("value".into());
		assert_eq!(s.value, "value");
	}
}

