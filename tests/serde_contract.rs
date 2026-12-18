//! Offline wire-format regression tests for public serde types.
//!
//! Fixtures are synthetic and intentionally small; no network, environment variables, or
//! real player data are involved.
#![cfg(feature = "v2")]

use osynic_osuapi::v2::model::beatmap::structs::difficulty_attributes::Attributes;
use osynic_osuapi::v2::model::mode::enums::mode::Mode;
use osynic_osuapi::v2::model::oauth::enums::scope::Scope;
use osynic_osuapi::v2::model::oauth::structs::o_token::OToken;
use osynic_osuapi::v2::model::ranking::enums::ranking_type::RankingType;
use osynic_osuapi::v2::model::score::enums::score_type::ScoreType;
use osynic_osuapi::v2::model::wiki::WikiPage;

#[test]
fn mode_uses_ruleset_wire_names() {
    for (mode, wire) in [
        (Mode::Osu, "osu"),
        (Mode::Taiko, "taiko"),
        (Mode::Mania, "mania"),
        (Mode::Catch, "fruits"),
    ] {
        assert_eq!(serde_json::to_string(&mode).unwrap(), format!("\"{wire}\""));
        assert_eq!(
            serde_json::from_str::<Mode>(&format!("\"{wire}\"")).unwrap(),
            mode
        );
        // The query-string helper must agree with the serde wire value.
        assert_eq!(mode.to_ruleset(), wire);
    }
    assert!(serde_json::from_str::<Mode>("\"not-a-ruleset\"").is_err());
}

#[test]
fn ranking_and_score_type_wire_names_are_lowercase() {
    for (ranking, wire) in [
        (RankingType::Charts, "charts"),
        (RankingType::Country, "country"),
        (RankingType::Performance, "performance"),
        (RankingType::Score, "score"),
    ] {
        assert_eq!(
            serde_json::to_string(&ranking).unwrap(),
            format!("\"{wire}\"")
        );
        assert_eq!(
            serde_json::from_str::<RankingType>(&format!("\"{wire}\"")).unwrap(),
            ranking
        );
        assert_eq!(ranking.to_ranking_type(), wire);
    }

    for (score_type, wire) in [
        (ScoreType::Best, "best"),
        (ScoreType::First, "first"),
        (ScoreType::Recent, "recent"),
    ] {
        assert_eq!(
            serde_json::to_string(&score_type).unwrap(),
            format!("\"{wire}\"")
        );
        assert_eq!(
            serde_json::from_str::<ScoreType>(&format!("\"{wire}\"")).unwrap(),
            score_type
        );
        assert_eq!(score_type.to_param(), wire);
    }

    assert!(serde_json::from_str::<ScoreType>("\"unknown\"").is_err());
}

#[test]
fn scope_display_matches_the_oauth_scope_strings() {
    for (scope, wire) in [
        (Scope::ChatRead, "chat.read"),
        (Scope::ChatWrite, "chat.write"),
        (Scope::ChatWriteMessage, "chat.write.message"),
        (Scope::Delegrate, "delegate"),
        (Scope::ForumWrite, "forum.write"),
        (Scope::FriendRead, "friend.read"),
        (Scope::Identify, "identify"),
        (Scope::Public, "public"),
    ] {
        assert_eq!(scope.to_string(), wire);
        assert_eq!(scope.to_param(), wire);
        assert_eq!(scope.as_str(), wire);
    }
    assert_eq!(Scope::default(), Scope::Public);
}

#[test]
fn o_token_roundtrips_with_and_without_refresh_token() {
    let without: OToken = serde_json::from_str(
        r#"{"access_token":"synthetic-access","expires_in":3600,"token_type":"Bearer"}"#,
    )
    .unwrap();
    assert_eq!(without.access_token, "synthetic-access");
    assert_eq!(without.expires_in, 3600);
    assert_eq!(without.refresh_token, None);
    let serialized = serde_json::to_value(&without).unwrap();
    assert!(serialized.get("refresh_token").is_none());

    let with: OToken = serde_json::from_str(
        r#"{"access_token":"synthetic-access","expires_in":3600,"refresh_token":"synthetic-refresh","token_type":"Bearer"}"#,
    )
    .unwrap();
    assert_eq!(with.refresh_token.as_deref(), Some("synthetic-refresh"));
    assert_eq!(
        serde_json::from_str::<OToken>(&serde_json::to_string(&with).unwrap()).unwrap(),
        with
    );

    assert!(serde_json::from_str::<OToken>(r#"{"access_token":"only"}"#).is_err());
}

#[test]
fn difficulty_attributes_fixture_deserializes() {
    let attributes: Attributes =
        serde_json::from_str(r#"{"attributes":{"max_combo":1234,"star_rating":5.25}}"#).unwrap();
    assert_eq!(attributes.attributes.max_combo, 1234);
    assert!((attributes.attributes.star_rating - 5.25).abs() < f32::EPSILON);
    assert_eq!(
        serde_json::to_value(&attributes).unwrap(),
        serde_json::json!({"attributes":{"max_combo":1234,"star_rating":5.25}})
    );

    // Missing required data must be an error, not a defaulted object.
    assert!(serde_json::from_str::<Attributes>(r#"{"attributes":{}}"#).is_err());
}

#[test]
fn wiki_page_handles_null_and_missing_optional_subtitle() {
    let with_null = r##"{
        "available_locales": ["en", "zh"],
        "layout": "markdown",
        "locale": "en",
        "markdown": "# Synthetic page",
        "path": "Synthetic_page/en",
        "subtitle": null,
        "tags": ["synthetic"],
        "title": "Synthetic page"
    }"##;
    let page: WikiPage = serde_json::from_str(with_null).unwrap();
    assert_eq!(page.subtitle, None);
    assert_eq!(page.available_locales, vec!["en", "zh"]);
    assert_eq!(page.title, "Synthetic page");

    let without_subtitle = r##"{
        "available_locales": [],
        "layout": "markdown",
        "locale": "en",
        "markdown": "",
        "path": "Synthetic_page/en",
        "tags": [],
        "title": "Synthetic page"
    }"##;
    let page: WikiPage = serde_json::from_str(without_subtitle).unwrap();
    assert_eq!(page.subtitle, None);

    assert!(serde_json::from_str::<WikiPage>("{").is_err());
}
