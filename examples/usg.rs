// Get users information by ids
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
    let users = client.users.get_users(vec![2, 31175842], None).await?;

    for user in users.users {
        println!("{:?}", user);
        println!("osu_account_id: {}", user.id);
        println!("username: {}", user.username);
        println!("join_date: {}", user.join_date.unwrap_or_default());
        println!(
            "country_code: {}",
            user.country
                .as_ref()
                .map_or("None".to_string(), |c| c.code.clone())
        );
        println!(
            "country_name: {}",
            user.country
                .as_ref()
                .map_or("None".to_string(), |c| c.name.clone())
        );
        println!("cover_url: {}", user.cover_url.unwrap_or_default());
    }
    Ok(())
}
