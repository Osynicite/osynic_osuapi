// Client Credentials Grant and Get Peppy's User Info
use osynic_osuapi::error::Result;
use osynic_osuapi::v2::client::request::client::OsynicOsuApiV2Client;
use osynic_osuapi::v2::interface::oauth::IOauth;
use osynic_osuapi::v2::interface::users::IUsers;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    let client_id = std::env::var("CLIENT_ID").expect("CLIENT_ID not set");
    let client_secret = std::env::var("CLIENT_SECRET").expect("CLIENT_SECRET not set");
    let client = OsynicOsuApiV2Client::default();
    let token = client
        .oauth
        .get_token_without_code(client_id.parse()?, &client_secret)
        .await?;
    println!(
        "token_type: {}, expires_in: {}",
        token.token_type, token.expires_in
    );

    let peppy = client
        .users
        .get_user_by_username("peppy", None, None)
        .await?;
    println!("{:?}", peppy);
    println!("osu_account_id: {}", peppy.id);
    println!("username: {}", peppy.username);
    println!("join_date: {}", peppy.join_date.unwrap_or_default());
    println!(
        "country_code: {}",
        peppy
            .country
            .as_ref()
            .map_or("None".to_string(), |c| c.code.clone())
    );
    println!(
        "country_name: {}",
        peppy
            .country
            .as_ref()
            .map_or("None".to_string(), |c| c.name.clone())
    );
    println!("cover_url: {}", peppy.cover_url.unwrap_or_default());

    Ok(())
}
