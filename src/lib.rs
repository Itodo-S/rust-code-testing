// Declare modules
pub mod models;
pub mod utils;
pub mod api;

// Re-export commonly used items from modules for convenience
// This allows users to import directly from the library root
pub use models::{User, Post, create_user};
pub use api::{public_function, PublicStruct};

// Re-export nested items
pub use api::public::PublicType;
pub use api::internal::InternalHelper;

// You can also re-export with different names using 'as'
pub use models::User as UserModel;
pub use api::public::PublicType as ApiPublicType;

