//! Minimal project identity; analytical services are not implemented.

pub const NAME: &str = "Mnemosyne";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_identity() {
        assert_eq!(NAME, "Mnemosyne");
        assert!(!VERSION.is_empty());
    }
}
