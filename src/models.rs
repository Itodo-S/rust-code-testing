
// Public struct - can be accessed from outside the module
#[derive(Debug, Clone)]
pub struct User {
    pub id: u32,           // Public field
    pub name: String,      // Public field
    email: String,         // Private field - cannot be accessed from outside
}

// Private struct - can only be used within this module
#[allow(dead_code)]  // Example of private item - intentionally not used
struct InternalUserData {
    password_hash: String,
    created_at: u64,
}

// Public implementation block
impl User {
    // Public constructor - can be called from outside
    pub fn new(id: u32, name: String, email: String) -> Self {
        User {
            id,
            name,
            email,
        }
    }

    // Public method - can be called from outside
    pub fn get_email(&self) -> &str {
        &self.email
    }

    // Private method - can only be called from within this module
    fn validate_email(&self) -> bool {
        self.email.contains('@')
    }

    // Public method that uses private method
    pub fn is_valid(&self) -> bool {
        self.validate_email()
    }
}

// Public function - can be called from outside
pub fn create_user(id: u32, name: String, email: String) -> User {
    User::new(id, name, email)
}

// Private function - can only be called from within this module
#[allow(dead_code)]  // Example of private item - intentionally not used
fn generate_internal_data() -> InternalUserData {
    InternalUserData {
        password_hash: String::new(),
        created_at: 0,
    }
}

// Public struct with public fields
#[derive(Debug)]
pub struct Post {
    pub id: u32,
    pub title: String,
    pub content: String,
    pub author_id: u32,
}

impl Post {
    pub fn new(id: u32, title: String, content: String, author_id: u32) -> Self {
        Post {
            id,
            title,
            content,
            author_id,
        }
    }
}

// Public enum
#[derive(Debug, Clone, Copy)]
pub enum UserRole {
    Admin,
    Moderator,
    User,
}

// Private enum - can only be used within this module
#[allow(dead_code)]  // Example of private item - intentionally not used
enum InternalStatus {
    Active,
    Suspended,
    Deleted,
}

#[cfg(test)]
mod tests {
	use super::*;

	// basic unit test: user constructor and getters
	#[test]
	fn test_user_new_and_get_email() {
		let u = User::new(1, "Alice".to_string(), "alice@example.com".to_string());
		assert_eq!(u.id, 1);
		assert_eq!(u.name, "Alice");
		assert_eq!(u.get_email(), "alice@example.com");
		assert!(u.is_valid());
	}

	// unit test: invalid email should fail validation
	#[test]
	fn test_user_invalid_email() {
		let u = User::new(2, "Bob".to_string(), "invalid".to_string());
		assert!(!u.is_valid());
	}

	// unit test: post constructor
	#[test]
	fn test_post_new() {
		let p = Post::new(10, "T".to_string(), "C".to_string(), 1);
		assert_eq!(p.id, 10);
		assert_eq!(p.title, "T");
		assert_eq!(p.content, "C");
		assert_eq!(p.author_id, 1);
	}
}

