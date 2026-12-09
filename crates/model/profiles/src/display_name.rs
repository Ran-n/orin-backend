// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 22:38:41.207694
//+ Revised: 	2026/11/29 22:38:41.207694
// -----------------------------------------------------------------------------

//! The name an account shows instead of its username.

/// 1 to 40 characters after trimming, with no control characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayName(String);

const LONGEST: usize = 40;

/// Why a display name was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A display name is 1 to 40 characters, with no control characters.")]
pub struct BadDisplayName;

impl DisplayName {
    pub fn parse(raw: &str) -> Result<Self, BadDisplayName> {
        let name = raw.trim();
        let length = name.chars().count();
        if (1..=LONGEST).contains(&length) && !name.chars().any(char::is_control) {
            Ok(Self(name.to_owned()))
        } else {
            Err(BadDisplayName)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_a_display_name_is_trimmed_and_1_to_40_characters() {
        assert_eq!(DisplayName::parse("  Ran  ").unwrap().as_str(), "Ran");
        assert!(DisplayName::parse("   ").is_err());
        assert!(DisplayName::parse(&"é".repeat(40)).is_ok());
        assert!(DisplayName::parse(&"é".repeat(41)).is_err());
        assert!(DisplayName::parse("Ran\nHash").is_err());
    }
}
