use chrono::Local;
use uuid::Uuid;

/// Expands SuperiorMac snippet placeholders (`{{date}}`, `{{time}}`, `{{datetime}}`, `{{uuid}}`, `{{weekday}}`, `{{year}}`, `{{clipboard}}`).
pub fn expand_snippet_template(body: &str, clipboard: Option<&str>) -> String {
    let now = Local::now();
    let mut out = body.to_string();
    out = out.replace("{{date}}", &now.format("%Y-%m-%d").to_string());
    out = out.replace("{{time}}", &now.format("%H:%M").to_string());
    out = out.replace("{{datetime}}", &now.format("%Y-%m-%d %H:%M").to_string());
    out = out.replace("{{weekday}}", &now.format("%A").to_string());
    out = out.replace("{{year}}", &now.format("%Y").to_string());
    if out.contains("{{uuid}}") {
        out = out.replace("{{uuid}}", &Uuid::new_v4().to_string());
    }
    if out.contains("{{clipboard}}") {
        let clip = clipboard
            .map(str::to_string)
            .or_else(|| sm_macos::clipboard::get_clipboard_text().ok())
            .unwrap_or_default();
        out = out.replace("{{clipboard}}", &clip);
    }
    out
}

pub fn seed_default_snippets(storage: &sm_storage::Storage) {
    if let Ok(existing) = storage.list_snippets() {
        if !existing.is_empty() {
            return;
        }
    }
    let defaults = [
        (";date", "Current ISO Date", "{{date}}", "Dates"),
        (";now", "Date & Time", "{{datetime}}", "Dates"),
        (";uuid", "Random UUID v4", "{{uuid}}", "Dev"),
        (
            ";pr",
            "PR Summary Template",
            "## Summary\n- \n\n## Verification\n- [ ] Tested locally ({{date}})\n",
            "Dev",
        ),
        (";shrug", "Shrug", "¯\\_(ツ)_/¯", "General"),
    ];
    for (kw, title, body, folder) in defaults {
        let _ = storage.upsert_snippet(None, kw, title, body, folder);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_variables() {
        let expanded = expand_snippet_template("Clip={{clipboard}} ID={{uuid}}", Some("rust"));
        assert!(expanded.starts_with("Clip=rust ID="));
        assert!(!expanded.contains("{{uuid}}"));
    }
}
