// Create new PM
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
    // 给SisypheOVO(35628968)发私信，内容为"Ciallo～(∠・ω< )⌒★"
    let pm = client
        .chat
        .create_new_pm(35628968, "Ciallo～(∠・ω< )⌒★".to_string(), false, None)
        .await?;
    println!("{:?}", pm);
    Ok(())
}
