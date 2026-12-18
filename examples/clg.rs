// Get changelog listing
use osynic_osuapi::error::Result;
use osynic_osuapi::v2::client::request::client::OsynicOsuApiV2Client;
use osynic_osuapi::v2::interface::changelog::IChangelog;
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
    let changelog_listing = client
        .changelog
        .get_changelog_listing(None, None, None, None, None)
        .await?;
    for (i, stream) in changelog_listing.streams.iter().enumerate().take(5) {
        println!("{} Streams: {:?}", i + 1, stream);
    }

    for (i, build) in changelog_listing.builds.iter().enumerate().take(5) {
        println!("{} Builds: {:?}", i + 1, build);
    }

    println!("Search: {:?}", changelog_listing.search);

    Ok(())
}
