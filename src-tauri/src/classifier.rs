use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Code,
    Web,
    Communication,
    Inactive,
    Other,
}

impl Category {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Web => "web",
            Self::Communication => "communication",
            Self::Inactive => "inactive",
            Self::Other => "other",
        }
    }
}

pub fn classify_app(app_name: Option<&str>) -> Category {
    let Some(app_name) = app_name else {
        return Category::Inactive;
    };
    let normalized = app_name.trim().to_lowercase();
    if normalized.is_empty() {
        return Category::Inactive;
    }

    for (category, patterns) in rules() {
        if patterns.iter().any(|pattern| normalized.contains(pattern)) {
            return category;
        }
    }

    Category::Other
}

fn rules() -> [(Category, &'static [&'static str]); 3] {
    [
        (
            Category::Code,
            &[
                "code", "cursor", "zed", "intellij", "webstorm", "vim", "neovim", "terminal",
                "iterm", "warp", "ghostty", "xcode",
            ],
        ),
        (
            Category::Web,
            &["chrome", "firefox", "safari", "arc", "brave", "edge", "zen"],
        ),
        (
            Category::Communication,
            &[
                "slack", "discord", "teams", "zoom", "mail", "outlook", "messages", "telegram",
                "signal",
            ],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::{classify_app, Category};

    #[test]
    fn classifies_empty_window_as_inactive() {
        assert_eq!(classify_app(None), Category::Inactive);
        assert_eq!(classify_app(Some("   ")), Category::Inactive);
    }

    #[test]
    fn classifies_known_app_patterns_by_priority() {
        assert_eq!(classify_app(Some("Visual Studio Code")), Category::Code);
        assert_eq!(classify_app(Some("Google Chrome")), Category::Web);
        assert_eq!(classify_app(Some("Slack")), Category::Communication);
        assert_eq!(classify_app(Some("Code - Chrome docs")), Category::Code);
    }

    #[test]
    fn falls_back_to_other_for_unknown_apps() {
        assert_eq!(classify_app(Some("Figma")), Category::Other);
    }
}
