use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub struct Blocklist {
    domains: HashSet<String>,
}

impl Blocklist {
    pub fn load_from_file(path: &str) -> std::io::Result<Self> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let mut domains = HashSet::new();

        for line in reader.lines() {
            let line = line?;
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let normalized = trimmed.trim_end_matches('.').to_ascii_lowercase();
            if !normalized.is_empty() {
                domains.insert(normalized);
            }
        }

        Ok(
            Self { domains }
        )
    }

    pub fn len(&self) -> usize {
        self.domains.len()
    }

    pub fn is_blocked(&self, domain: &str) -> bool {
        let normalized = domain.trim_end_matches('.').to_ascii_lowercase();
        if normalized.is_empty() {
            return false;
        }

        if self.domains.contains(&normalized) {
            return true;
        }

        let mut current = normalized.as_str();
        while let Some(idx) = current.find('.') {
            current = &current[idx + 1..];
            if self.domains.contains(current) {
                return true;
            }
        }

        false
    }
}