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
    total_cents >= 5_000
}

/// Hashes a user password before storing it.
/// Uses Argon2id with a random per-password salt, as recommended by OWASP
/// for password storage (unlike generic hashes such as MD5 or SHA-256,
/// which are fast and unsalted, making them unsuitable for passwords).
pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    use argon2::{
        password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
        Argon2,
    };

    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default().hash_password(password.as_bytes(), &salt)?;
    Ok(hash.to_string())
}

/// Verifies a password against a previously generated Argon2 hash.
pub fn verify_password(password: &str, hash: &str) -> bool {
    use argon2::{
        password_hash::{PasswordHash, PasswordVerifier},
        Argon2,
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
