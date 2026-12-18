use crate::error::Result;
use crate::v2::client::oauth_request::TokenRequest;
use crate::v2::client::request::check::check_res;
use crate::v2::interface::oauth::IOauth;
use crate::v2::model::oauth::enums::scope::Scope;
use crate::v2::model::oauth::structs::o_token::OToken;

use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Deserialize, Debug)]
struct GetTokenResponse {
    token_type: String,
    expires_in: u32,
    access_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    refresh_token: Option<String>,
}

#[derive(Clone)]
pub struct ReqwestOauth {
    pub client: reqwest::Client,
    pub o_token: Arc<RwLock<OToken>>,
}

impl IOauth for ReqwestOauth {
    async fn get_token_with_code(
        &self,
        client_id: u64,
        client_secret: &str,
        code: &str,
        redirect_uri: &str,
    ) -> Result<OToken> {
        println!("ReqwestOauth get_token_with_code");

        let request =
            TokenRequest::authorization_code(client_id, client_secret, code, redirect_uri);

        // let params = [
        //     ("client_id", client_id.to_string()),
        //     ("client_secret", client_secret.to_string()),
        //     ("code", code.to_string()),
        //     ("grant_type", "authorization_code".to_string()),
        //     ("redirect_uri", redirect_uri.to_string()),
        // ];

        // println!("{:?}", params);

        let res = self
            .client
            .post("https://osu.ppy.sh/oauth/token")
            .header("Accept", "application/json")
            .header("Content-Type", "application/x-www-form-urlencoded")
            .form(&request)
            .send()
            .await?;

        let response = check_res(res)?;

        // 解析响应
        let token_response: GetTokenResponse = response.json().await?;

        // 将 GetTokenResponse 转换为 OToken
        let o_token = OToken {
            token_type: token_response.token_type,
            expires_in: token_response.expires_in,
            access_token: token_response.access_token,
            refresh_token: token_response.refresh_token,
        };

        {
            let mut token = self.o_token.write().await;
            *token = o_token.clone();
        }

        Ok(o_token)
    }

    async fn get_token_without_code(&self, client_id: u64, client_secret: &str) -> Result<OToken> {
        println!("ReqwestOauth get_token_without_code");

        let request = TokenRequest::client_credentials(client_id, client_secret);

        let res = self
            .client
            .post("https://osu.ppy.sh/oauth/token")
            .header("Accept", "application/json")
            .header("Content-Type", "application/x-www-form-urlencoded")
            .form(&request)
            .send()
            .await?;

        let response = check_res(res)?;

        let token_response: GetTokenResponse = response.json().await?;

        let o_token = OToken {
            token_type: token_response.token_type,
            expires_in: token_response.expires_in,
            access_token: token_response.access_token,
            refresh_token: token_response.refresh_token,
        };

        {
            let mut token = self.o_token.write().await;
            *token = o_token.clone();
        }

        Ok(o_token)
    }

    async fn refresh_token(
        &self,
        client_id: u64,
        client_secret: &str,
        scope: Option<Vec<Scope>>,
    ) -> Result<OToken> {
        println!("ReqwestOauth refresh_token");

        let refresh_token = {
            let token = self.o_token.read().await;
            token.refresh_token.clone()
        };

        let Some(refresh_token) = refresh_token else {
            return Err("No refresh token, Please check your authorization type."
                .to_string()
                .into());
        };

        let request =
            TokenRequest::refresh_token(client_id, client_secret, &refresh_token, scope.as_deref());

        let res = self
            .client
            .post("https://osu.ppy.sh/oauth/token")
            .header("Accept", "application/json")
            .form(&request)
            .send()
            .await?;

        let response = check_res(res)?;

        let token_response: GetTokenResponse = response.json().await?;

        let o_token = OToken {
            token_type: token_response.token_type,
            expires_in: token_response.expires_in,
            access_token: token_response.access_token,
            refresh_token: token_response.refresh_token,
        };

        {
            let mut token = self.o_token.write().await;
            *token = o_token.clone();
        }

        Ok(o_token)
    }

    async fn revoke_current_token(&self) -> Result<()> {
        println!("ReqwestOauth revoke_current_token");

        let access_token = &self.o_token.read().await.access_token;

        // 创建 DELETE 请求
        let response = self
            .client
            .delete("https://osu.ppy.sh/api/v2/oauth/tokens/current")
            .header("Accept", "application/json")
            .header("Content-Type", "application/json")
            .header("Authorization", format!("Bearer {}", access_token))
            .send()
            .await?;

        // 检查响应状态码
        if response.status() == reqwest::StatusCode::NO_CONTENT {
            Ok(())
        } else {
            // 如果状态码不是 204，返回错误
            Err("Failed to revoke current token".to_string().into())
        }
    }
}
