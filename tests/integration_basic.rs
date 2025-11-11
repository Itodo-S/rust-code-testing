// integration test: uses public API from the crate
use rust_code_organizing::{
	User, Post, create_user,
	api::{public_function, PublicType},
	utils::{format_name, format_name_proper, is_valid_name},
};

#[test]
fn integration_create_user_and_post() {
	let u = create_user(100, "Zed".into(), "zed@example.com".into());
	assert_eq!(u.id, 100);
	assert!(u.is_valid());

	let p = Post::new(1, "Hello".into(), "World".into(), u.id);
	assert_eq!(p.author_id, u.id);
}

#[test]
fn integration_utils_and_api() {
	assert_eq!(format_name("john", "doe"), "john doe");
	assert_eq!(format_name_proper("john", "doe"), "John Doe");
	assert!(is_valid_name("Jane"));

	assert_eq!(public_function(), "This is a public API function");
	let t = PublicType::new("data".into());
	assert_eq!(t.get_data(), "data");
}


