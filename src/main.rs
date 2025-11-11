// Import from the library
use rust_code_organizing::{
    // Direct imports from re-exports
    User, Post, create_user,
    public_function, PublicStruct,
    // Re-exported with different names (example - commented out as unused)
    // UserModel,  // Can be used as: use rust_code_organizing::UserModel;
    // Direct module imports
    models::UserRole,
    utils::{format_name, format_name_proper, is_valid_name},
    api::{
        public::PublicType,
        internal::InternalHelper,
    },
};

fn main() {
    println!("=== Rust Code Organizing Examples ===\n");

    // === 1. Using Modules ===
    println!("1. Using Modules:");
    
    // Create a user using the public function
    let user = create_user(1, "Alice".to_string(), "alice@example.com".to_string());
    println!("   Created user: {:?}", user);
    println!("   User name: {}", user.name);
    println!("   User email (via method): {}", user.get_email());
    println!("   Is valid: {}", user.is_valid());
    
    // Create a post
    let post = Post::new(
        1,
        "My First Post".to_string(),
        "This is the content".to_string(),
        1,
    );
    println!("   Created post: {:?}", post);

    // Use public enum
    let role = UserRole::Admin;
    println!("   User role: {:?}\n", role);

    // === 2. Using Re-exported Items ===
    println!("2. Using Re-exported Items:");
    
    // These are imported directly from the library root (re-exports)
    let user2 = User::new(2, "Bob".to_string(), "bob@example.com".to_string());
    println!("   User from re-export: {:?}", user2);
    
    let api_result = public_function();
    println!("   API function result: {}", api_result);
    
    let pub_struct = PublicStruct::new("Hello".to_string());
    println!("   Public struct: {:?}\n", pub_struct);

    // === 3. Privacy Examples ===
    println!("3. Privacy Examples:");
    
    // Public fields can be accessed
    println!("   User ID (public): {}", user.id);
    println!("   User name (public): {}", user.name);
    
    
    // But we can access it through a public method
    println!("   User email (via public method): {}", user.get_email());
    
    // Public functions can be called
    println!("   Is valid name: {}", is_valid_name("John Doe"));
    println!("   Is valid name (empty): {}", is_valid_name(""));
    println!();

    // === 4. Using Utils Module ===
    println!("4. Using Utils Module:");
    
    let formatted = format_name("john", "doe");
    println!("   Formatted name: {}", formatted);
    
    let formatted_proper = format_name_proper("john", "doe");
    println!("   Formatted name (proper case): {}", formatted_proper);
    println!();

    // === 5. Using Nested Modules ===
    println!("5. Using Nested Modules (API):");
    
    let public_type = PublicType::new("Public data".to_string());
    println!("   Public type: {:?}", public_type);
    println!("   Public type data: {}", public_type.get_data());
    
    let helper = InternalHelper::new("Helper data".to_string());
    println!("   Internal helper: {:?}", helper);
    println!("   Processed helper: {}", helper.get_processed());
    
    // Using re-exported items from lib.rs
    use rust_code_organizing::PublicType as ReExportedType;
    let re_exported = ReExportedType::new("Re-exported data".to_string());
    println!("   Re-exported type: {:?}\n", re_exported);

    // === 6. Module Organization Summary ===
    println!("6. Module Organization Summary:");
    println!("   ✓ Modules organized in separate files");
    println!("   ✓ Nested modules (api/public, api/internal)");
    println!("   ✓ Public items accessible from outside");
    println!("   ✓ Private items only accessible within module");
    println!("   ✓ Re-exports for convenient API");
    println!("   ✓ Library structure (lib.rs)");
}
