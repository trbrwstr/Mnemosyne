//! Project identity and shared policy domain.

pub use mnemosyne_aegis as aegis;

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
