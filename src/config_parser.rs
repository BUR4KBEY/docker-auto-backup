use std::io::ErrorKind;

use serde::{Deserialize, Deserializer, de::Error};

#[derive(Debug, Deserialize)]
pub struct Config {
    pub containers: Vec<ContainerConfig>,
}

#[derive(Debug, Deserialize)]
pub struct ContainerConfig {
    pub name: String,

    #[serde(deserialize_with = "deserialize_file_config")]
    pub files: Vec<BackupFile>,

    #[serde(default, deserialize_with = "deserialize_script")]
    pub pre_build_script: Option<Vec<String>>,

    #[serde(default, deserialize_with = "deserialize_script")]
    pub post_build_script: Option<Vec<String>>,
}

#[derive(Debug, PartialEq)]
pub struct BackupFile(pub String, pub String);

impl std::str::FromStr for BackupFile {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.split_once(':') {
            Some((target, backup))
                if !target.is_empty() && !backup.is_empty() && !backup.contains(':') =>
            {
                Ok(BackupFile(target.to_string(), backup.to_string()))
            }
            _ => Err(format!(
                "invalid file entry \"{}\", expected \"<container path>:<local path>\"",
                s
            )),
        }
    }
}

/// Returns `Ok(None)` when there is no `config.yml`.
pub fn get_config() -> Result<Option<Config>, String> {
    let contents = match std::fs::read_to_string("config.yml") {
        Ok(contents) => contents,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("failed to read config.yml: {}", e)),
    };

    serde_saphyr::from_str(&contents)
        .map(Some)
        .map_err(|e| format!("error parsing config: {}", e))
}

fn deserialize_file_config<'de, D>(deserializer: D) -> Result<Vec<BackupFile>, D::Error>
where
    D: Deserializer<'de>,
{
    let s: Vec<String> = Deserialize::deserialize(deserializer)?;

    s.iter()
        .map(|item| item.parse().map_err(D::Error::custom))
        .collect()
}

fn deserialize_script<'de, D>(deserializer: D) -> Result<Option<Vec<String>>, D::Error>
where
    D: Deserializer<'de>,
{
    let script: Option<String> = Option::deserialize(deserializer)?;

    Ok(script.map(|script| {
        script
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(String::from)
            .collect()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_config() {
        let config: Config = serde_saphyr::from_str(
            "containers:\n  - name: db\n    files:\n      - /data/.:/backup/db\n    pre_build_script: |\n      echo a\n\n      echo b\n",
        )
        .unwrap();

        let container = &config.containers[0];
        assert_eq!(
            container.files,
            vec![BackupFile("/data/.".into(), "/backup/db".into())]
        );
        assert_eq!(
            container.pre_build_script,
            Some(vec!["echo a".into(), "echo b".into()])
        );
        assert_eq!(container.post_build_script, None);
    }

    #[test]
    fn rejects_invalid_file_entries() {
        for entry in ["/data", "/data:", ":/backup", "/data:/backup:/extra"] {
            let yaml = format!(
                "containers:\n  - name: db\n    files:\n      - \"{}\"\n",
                entry
            );
            assert!(
                serde_saphyr::from_str::<Config>(&yaml).is_err(),
                "{} was accepted",
                entry
            );
        }
    }
}
