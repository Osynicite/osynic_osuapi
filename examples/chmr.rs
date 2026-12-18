// Mark channel as read
use osynic_osuapi::error::Result;
use osynic_osuapi::v2::client::request::client::OsynicOsuApiV2Client;
use osynic_osuapi::v2::interface::chat::IChat;
use osynic_osuapi::v2::model::oauth::structs::o_token::OToken;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    let access_token = std::env::var("ACCESS_TOKEN").expect(
        "Please set the ACCESS_TOKEN environment variable to a valid osu! API v2 access token",
    );
    let client = OsynicOsuApiV2Client::new(OToken {
        access_token,
        refresh_token: None,
        expires_in: 86400,
        token_type: "Bearer".to_string(),
    });
    client
        .chat
        .mark_channel_as_read(
            "Ciallo".to_string(),
            "Ciallo～(∠・ω< )⌒★".to_string(),
            "114514".to_string(),
            "1919810".to_string(),
        )
        .await?;
    println!("channel marked as read");
    Ok(())
}
