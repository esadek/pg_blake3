use blake3::hash;
use pgrx::prelude::*;

::pgrx::pg_module_magic!(name, version);

/// Computes the BLAKE3 hash of the binary string.
#[pg_extern]
fn blake3(input: &[u8]) -> String {
    hash(input).to_string()
}

#[cfg(any(test, feature = "pg_test"))]
#[pg_schema]
mod tests {
    use pgrx::prelude::*;

    #[pg_test]
    fn test_blake3() {
        assert_eq!(
            "c09afee0c9f361fb61e5ff28a7739893de766fb470c5fa82b4e5e31de27fbad4",
            crate::blake3(b"foobarbaz")
        );
    }
}

/// This module is required by `cargo pgrx test` invocations.
/// It must be visible at the root of your extension crate.
#[cfg(test)]
pub mod pg_test {
    pub fn setup(_options: Vec<&str>) {
        // perform one-off initialization when the pg_test framework starts
    }

    #[must_use]
    pub fn postgresql_conf_options() -> Vec<&'static str> {
        // return any postgresql.conf settings that are required for your tests
        vec![]
    }
}
