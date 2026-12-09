// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 16:33:02.467054
//+ Revised: 	2026/11/29 16:33:02.467054
// -----------------------------------------------------------------------------

//! The service's settings, from `ORIN_BACKEND_*` environment variables. A bad value stops the start
//! with a sentence naming the variable.

use std::net::SocketAddr;

pub const DATABASE_URL: &str = "ORIN_BACKEND_DATABASE_URL";
pub const LISTEN: &str = "ORIN_BACKEND_LISTEN";
pub const MAX_ACCOUNTS: &str = "ORIN_BACKEND_MAX_ACCOUNTS";
pub const LOG: &str = "ORIN_BACKEND_LOG";

const DEFAULT_LISTEN: &str = "127.0.0.1:8090";
const DEFAULT_MAX_ACCOUNTS: i64 = 1_000;
const DEFAULT_LOG: &str = "info";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub database_url: String,
    pub listen: SocketAddr,
    pub max_accounts: i64,
    pub log: String,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    #[error("{DATABASE_URL} is not set; set it to the PostgreSQL URL, as in .env.example.")]
    MissingDatabase,
    #[error("{LISTEN} must be an address and port such as 127.0.0.1:8090, not {0:?}.")]
    BadListen(String),
    #[error("{MAX_ACCOUNTS} must be a whole number of at least 0, not {0:?}.")]
    BadMaxAccounts(String),
}

impl Config {
    /// Reads the settings through `variable`, which returns a variable's value if it is set.
    pub fn read(variable: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let database_url = variable(DATABASE_URL)
            .filter(|url| !url.trim().is_empty())
            .ok_or(ConfigError::MissingDatabase)?;
        let listen = variable(LISTEN).unwrap_or_else(|| DEFAULT_LISTEN.into());
        let listen = listen.parse().map_err(|_| ConfigError::BadListen(listen))?;
        let max_accounts = match variable(MAX_ACCOUNTS) {
            None => DEFAULT_MAX_ACCOUNTS,
            Some(text) => text
                .parse()
                .ok()
                .filter(|count| *count >= 0)
                .ok_or(ConfigError::BadMaxAccounts(text))?,
        };
        let log = variable(LOG).unwrap_or_else(|| DEFAULT_LOG.into());
        Ok(Self {
            database_url,
            listen,
            max_accounts,
            log,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn read(pairs: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).into(), (*v).into()))
            .collect();
        Config::read(|name| map.get(name).cloned())
    }

    #[test]
    fn unit_defaults_fill_everything_but_the_database() {
        let config = read(&[(DATABASE_URL, "postgres://x")]).unwrap();
        assert_eq!(config.listen, "127.0.0.1:8090".parse().unwrap());
        assert_eq!(config.max_accounts, 1_000);
        assert_eq!(config.log, "info");
    }

    #[test]
    fn unit_each_bad_variable_stops_the_start_with_its_name() {
        assert_eq!(read(&[]), Err(ConfigError::MissingDatabase));
        let listen = read(&[(DATABASE_URL, "postgres://x"), (LISTEN, "here")]).unwrap_err();
        assert!(listen.to_string().contains(LISTEN));
        let max = read(&[(DATABASE_URL, "postgres://x"), (MAX_ACCOUNTS, "-1")]).unwrap_err();
        assert!(max.to_string().contains(MAX_ACCOUNTS));
        assert!(read(&[(DATABASE_URL, "postgres://x"), (MAX_ACCOUNTS, "many")]).is_err());
    }
}
