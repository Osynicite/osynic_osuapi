// Get forums
use osynic_osuapi::error::Result;
use osynic_osuapi::v2::client::request::client::OsynicOsuApiV2Client;
use osynic_osuapi::v2::interface::forum::IForum;
use osynic_osuapi::v2::model::forum::dtos::request::CreateTopicParams;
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

    let params = CreateTopicParams::default()
        .title("Ciallo～(∠・ω< )⌒★".to_string())
        .body("Ciallo～(∠・ω< )⌒★".to_string())
        .forum_id(10);

    let topic = client.forum.create_topic(params).await?;
    println!("{:?}", topic);
    Ok(())
}
