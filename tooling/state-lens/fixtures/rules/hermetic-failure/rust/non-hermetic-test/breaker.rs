use std::{env, path::PathBuf};

fn scratch_directory() -> PathBuf {
    env::temp_dir().join("reports")
}

pub fn report_path(name: &str) -> PathBuf {
    scratch_directory().join(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_lives_in_scratch_directory() {
        assert!(report_path("daily.csv").ends_with("reports/daily.csv"));
    }
}
