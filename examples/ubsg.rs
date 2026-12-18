// Get user information by id or username
use osynic_osuapi::error::Result;
use osynic_osuapi::v2::client::request::client::OsynicOsuApiV2Client;
use osynic_osuapi::v2::interface::users::IUsers;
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

    let favourites = client
        .users
        .get_user_beatmaps(31175842, "favourite".to_string(), None, None)
        .await?;
    println!("{:?}", favourites);

    let most_playeds = client
        .users
        .get_user_beatmaps_most_played(31175842, None, None)
        .await?;

    println!("{:?}", most_playeds);

    Ok(())
}
