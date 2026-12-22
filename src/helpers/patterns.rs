use std::fs;

fn wildcard_match(pattern: &str, text: &str) -> bool {
    let (mut p, mut t) = (0, 0);
    let (mut star, mut mark) = (None, 0);

    let pattern = pattern.as_bytes();
    let text = text.as_bytes();

    while t < text.len() {
        if p < pattern.len() && (pattern[p] == b'?' || pattern[p] == text[t]) {
            p += 1;
            t += 1;
        } else if p < pattern.len() && pattern[p] == b'*' {
            star = Some(p);
            p += 1;
            mark = t;
        } else if let Some(s) = star {
            p = s + 1;
            mark += 1;
            t = mark;
        } else {
            return false;
        }
    }

    while p < pattern.len() && pattern[p] == b'*' {
        p += 1;
    }

    p == pattern.len()
}

pub fn expand_patterns(patterns: &[String]) -> Vec<String> {
    let mut files = Vec::new();

    for pattern in patterns {
        if !pattern.contains('*') {
            files.push(pattern.clone());
            continue;
        }

        let path = std::path::Path::new(pattern);
        let parent = path.parent().unwrap_or(std::path::Path::new("."));

        let file_pattern = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");

        let Ok(entries) = fs::read_dir(parent) else {
            continue;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }

            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };

            if wildcard_match(file_pattern, name) {
                files.push(path.to_string_lossy().into_owned());
            }
        }
    }

    files
}
