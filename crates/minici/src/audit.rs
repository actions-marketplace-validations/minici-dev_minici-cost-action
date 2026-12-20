use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn simple_fnv_hash_hex(data: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in data.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", hash)
}

pub fn append_cli_audit_event(
    verb: &str,
    target_path: &Path,
    output_text: &str,
) {
    let audit_file = if let Ok(custom) = std::env::var("MINICI_AUDIT_FILE") {
        PathBuf::from(custom)
    } else if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home).join(".minici").join("audit.jsonl")
    } else {
        return;
    };

    if let Some(parent) = audit_file.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let actor = std::env::var("GITHUB_ACTOR").ok();
    let actor_json = match actor {
        Some(ref a) => format!("\"{}\"", a.replace('"', "\\\"")),
        None => "null".to_string(),
    };

    let hash = simple_fnv_hash_hex(output_text);
    let line = format!(
        "{{\"timestamp\":{},\"verb\":\"{}\",\"target_path\":\"{}\",\"actor\":{},\"output_hash\":\"{}\",\"minici_version\":\"{}\"}}\n",
        ts,
        verb.replace('"', "\\\""),
        target_path.display().to_string().replace('"', "\\\""),
        actor_json,
        hash,
        env!("CARGO_PKG_VERSION")
    );

    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&audit_file)
    {
        let _ = file.write_all(line.as_bytes());
    } else {
        eprintln!("Warning: could not append to MiniCI audit log at {}", audit_file.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_audit_log_append_only() {
        let tmp = std::env::temp_dir().join("minici_audit_test.jsonl");
        let _ = std::fs::remove_file(&tmp);
        std::env::set_var("MINICI_AUDIT_FILE", tmp.to_str().unwrap());

        append_cli_audit_event("breakdown", Path::new("."), "output 1");
        append_cli_audit_event("breakdown", Path::new("."), "output 2");

        let content = std::fs::read_to_string(&tmp).unwrap();
        let lines: Vec<&str> = content.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("\"verb\":\"breakdown\""));
        assert!(lines[1].contains("\"verb\":\"breakdown\""));

        let _ = std::fs::remove_file(&tmp);
        std::env::remove_var("MINICI_AUDIT_FILE");
    }
}
