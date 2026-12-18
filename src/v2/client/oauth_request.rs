//! Shared `application/x-www-form-urlencoded` payload for osu! OAuth token requests.
//!
//! The native and WASM clients both send the same fields. Centralising the payload keeps
//! the two transports consistent and makes it impossible for `Debug` output to leak the
//! client secret, authorization code, or refresh token.

use serde::Serialize;

use crate::v2::model::oauth::enums::scope::Scope;

/// Payload for `POST https://osu.ppy.sh/oauth/token`.
#[derive(Serialize)]
pub(crate) struct TokenRequest {
    client_id: u64,
    client_secret: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<String>,
    grant_type: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    redirect_uri: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    refresh_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    scope: Option<String>,
}

impl TokenRequest {
    fn base(client_id: u64, client_secret: &str, grant_type: &'static str) -> Self {
        Self {
            client_id,
            client_secret: client_secret.to_owned(),
            code: None,
            grant_type,
            redirect_uri: None,
            refresh_token: None,
            scope: None,
        }
    }

    /// Authorization Code Grant.
    pub(crate) fn authorization_code(
        client_id: u64,
        client_secret: &str,
        code: &str,
        redirect_uri: &str,
    ) -> Self {
        let mut request = Self::base(client_id, client_secret, "authorization_code");
        request.code = Some(code.to_owned());
        request.redirect_uri = Some(redirect_uri.to_owned());
        request
    }

    /// Client Credentials Grant; requests the `public` scope like the osu! documentation.
    pub(crate) fn client_credentials(client_id: u64, client_secret: &str) -> Self {
        let mut request = Self::base(client_id, client_secret, "client_credentials");
        request.scope = Some(Scope::default().to_string());
        request
    }

    /// Refresh Token Grant. Scopes are space separated as required by OAuth 2.0.
    pub(crate) fn refresh_token(
        client_id: u64,
        client_secret: &str,
        refresh_token: &str,
        scope: Option<&[Scope]>,
    ) -> Self {
        let mut request = Self::base(client_id, client_secret, "refresh_token");
        request.refresh_token = Some(refresh_token.to_owned());
        request.scope = scope.map(|scopes| {
            scopes
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        });
        request
    }

    /// Encode the payload as `application/x-www-form-urlencoded`.
    #[cfg(feature = "wasm")]
    pub(crate) fn encoded(&self) -> Result<String, serde_urlencoded::ser::Error> {
        serde_urlencoded::to_string(self)
    }
}

impl std::fmt::Debug for TokenRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TokenRequest")
            .field("client_id", &self.client_id)
            .field("client_secret", &"<redacted>")
            .field("code", &self.code.as_ref().map(|_| "<redacted>"))
            .field("grant_type", &self.grant_type)
            .field("redirect_uri", &self.redirect_uri)
            .field(
                "refresh_token",
                &self.refresh_token.as_ref().map(|_| "<redacted>"),
            )
            .field("scope", &self.scope)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_output_redacts_secrets() {
        let request = TokenRequest::authorization_code(
            42,
            "s3cr&t=+ /?",
            "the-code&x=1",
            "https://example.com/callback?x=1&y=2",
        );
        let rendered = format!("{request:?}");
        assert!(!rendered.contains("s3cr"));
        assert!(!rendered.contains("the-code"));
        assert!(rendered.contains("<redacted>"));
        assert!(rendered.contains("authorization_code"));
    }

    #[test]
    fn refresh_debug_redacts_refresh_token() {
        let request = TokenRequest::refresh_token(
            7,
            "top-secret",
            "refresh-me",
            Some(&[Scope::Identify, Scope::Public]),
        );
        let rendered = format!("{request:?}");
        assert!(!rendered.contains("top-secret"));
        assert!(!rendered.contains("refresh-me"));
        assert!(rendered.contains("identify public"));
    }

    #[test]
    fn scopes_are_space_separated() {
        let request = TokenRequest::refresh_token(
            1,
            "secret",
            "refresh",
            Some(&[Scope::Identify, Scope::ChatRead]),
        );
        assert_eq!(request.scope.as_deref(), Some("identify chat.read"));
    }

    #[test]
    fn refresh_without_scope_omits_the_field() {
        let request = TokenRequest::refresh_token(1, "secret", "refresh", None);
        assert!(request.scope.is_none());
        assert_eq!(request.grant_type, "refresh_token");
    }

    #[test]
    fn client_credentials_requests_public_scope() {
        let request = TokenRequest::client_credentials(1, "secret");
        assert_eq!(request.scope.as_deref(), Some("public"));
        assert_eq!(request.grant_type, "client_credentials");
    }

    #[cfg(feature = "wasm")]
    #[test]
    fn form_encoding_roundtrips_special_characters() {
        use std::collections::HashMap;

        let request = TokenRequest::authorization_code(
            42,
            "s&cret=+ /?",
            "co&de=+/?",
            "https://example.com/cb?x=1&y=2",
        );
        let encoded = request.encoded().expect("form encoding");
        let decoded: HashMap<String, String> =
            serde_urlencoded::from_str(&encoded).expect("form decoding");

        assert_eq!(decoded["client_id"], "42");
        assert_eq!(decoded["client_secret"], "s&cret=+ /?");
        assert_eq!(decoded["code"], "co&de=+/?");
        assert_eq!(decoded["redirect_uri"], "https://example.com/cb?x=1&y=2");
        assert_eq!(decoded["grant_type"], "authorization_code");
    }
}
