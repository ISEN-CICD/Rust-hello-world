//! Simple Hello World CLI / micro-service for CI/CD & DevSecOps course.

/// Generates a customized greeting message.
/// Returns "Hello, World!" if name is empty or contains only whitespace.
pub fn generate_greeting(name: &str) -> String {
    if name.trim().is_empty() {
        "Hello, World!".to_string()
    } else {
        format!("Hello, {}!", name.trim())
    }
}

pub fn free_delivery(total_cents: u32) -> bool {
    total_cents > 5_000
}

pub fn hash_password(password: &str) -> String {
    use md5::Digest;
    let mut hasher = md5::Md5::new();
    hasher.update(password.as_bytes());
    format!("{:x}", hasher.finalize())
}


/// Verifies a password against a previously generated Argon2 hash.
pub fn verify_password(password: &str, hash: &str) -> bool {
    use argon2::{
        Argon2,
        password_hash::{PasswordHash, PasswordVerifier},
    };

    match PasswordHash::new(hash) {
        Ok(parsed_hash) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok(),
        Err(_) => false,
    }
}

/// Basic arithmetic function to demonstrate unit testing and code coverage.
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let message = generate_greeting("Cybersecurity Master 1");
    println!("{}", message);
    println!("2 + 2 = {}", add(2, 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_greeting_default() {
        assert_eq!(generate_greeting(""), "Hello, World!");
        assert_eq!(generate_greeting("   "), "Hello, World!");
    }

    #[test]
    fn test_generate_greeting_custom() {
        assert_eq!(generate_greeting("Alice"), "Hello, Alice!");
        assert_eq!(generate_greeting(" Bob "), "Hello, Bob!");
    }

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn free_delivery_at_threshold() {
        assert!(free_delivery(5_000));
    }
}
