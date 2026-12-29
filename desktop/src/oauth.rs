//! Public identifier for Pixel Studio for GitHub. Device Flow needs no client secret.
const OFFICIAL_CLIENT_ID: &str = "Ov23liBLIwvTtSJfHkco";

pub fn client_id(configured: Option<String>) -> String {
    match configured.as_deref().map(str::trim) {
        None | Some("" | "replace-with-your-github-oauth-app-client-id") => {
            OFFICIAL_CLIENT_ID.to_owned()
        }
        Some(value) => value.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_installs_use_the_registered_app() {
        assert_eq!(client_id(None), "Ov23liBLIwvTtSJfHkco");
    }

    #[test]
    fn example_or_blank_config_does_not_break_login() {
        for value in ["  ", "replace-with-your-github-oauth-app-client-id"] {
            assert_eq!(client_id(Some(value.into())), OFFICIAL_CLIENT_ID);
        }
    }

    #[test]
    fn custom_app_takes_precedence() {
        assert_eq!(client_id(Some("  custom-id  ".into())), "custom-id");
    }
}
