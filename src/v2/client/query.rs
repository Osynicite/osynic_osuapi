//! Query-string builders shared by the native (`reqwest`) and WASM (`gloo-net`) clients.
//!
//! Keeping parameter names in one place stops the two transports from drifting apart.
//! Every function returns ordered `(key, value)` pairs; `None` values are omitted so
//! optional parameters are never serialized as empty strings.

use serde_json::{Map, Value};

use crate::v2::model::mode::enums::mode::Mode;

/// Ordered query parameters ready to be passed to `reqwest` or `serde_urlencoded`.
pub type QueryParams = Vec<(String, String)>;

fn push(params: &mut QueryParams, key: &str, value: impl Into<String>) {
    params.push((key.to_owned(), value.into()));
}

fn push_opt(params: &mut QueryParams, key: &str, value: Option<String>) {
    if let Some(value) = value {
        push(params, key, value);
    }
}

fn push_display<T: ToString>(params: &mut QueryParams, key: &str, value: Option<T>) {
    if let Some(value) = value {
        push(params, key, value.to_string());
    }
}

fn push_multi(params: &mut QueryParams, key: &str, values: Option<Vec<String>>) {
    if let Some(values) = values {
        for value in values {
            push(params, key, value);
        }
    }
}

/// `GET /beatmaps/packs`
pub fn beatmap_packs(pack_type: Option<String>, cursor_string: Option<String>) -> QueryParams {
    let mut params = QueryParams::new();
    push_opt(&mut params, "type", pack_type);
    push_opt(&mut params, "cursor_string", cursor_string);
    params
}

/// `GET /beatmaps/packs/{pack}`
pub fn beatmap_pack(legacy_only: Option<u32>) -> QueryParams {
    let mut params = QueryParams::new();
    push_display(&mut params, "legacy_only", legacy_only);
    params
}

/// `GET /beatmaps/lookup`
pub fn lookup_beatmap(
    checksum: Option<String>,
    filename: Option<String>,
    id: Option<String>,
) -> QueryParams {
    let mut params = QueryParams::new();
    push_opt(&mut params, "checksum", checksum);
    push_opt(&mut params, "filename", filename);
    push_opt(&mut params, "id", id);
    params
}

/// `GET /beatmaps/{beatmap}/scores/users/{user}`
pub fn beatmap_user_score(
    legacy_only: Option<u32>,
    mode: Option<Mode>,
    mods: Option<String>,
) -> QueryParams {
    let mut params = QueryParams::new();
    push_display(&mut params, "legacy_only", legacy_only);
    push_opt(&mut params, "mode", mode.map(|mode| mode.to_ruleset()));
    push_opt(&mut params, "mods", mods);
    params
}

/// `GET /beatmaps/{beatmap}/scores/users/{user}/all`
pub fn beatmap_user_scores(
    legacy_only: Option<u32>,
    mode: Option<Mode>,
    ruleset: Option<Mode>,
) -> QueryParams {
    let mut params = QueryParams::new();
    push_display(&mut params, "legacy_only", legacy_only);
    push_opt(&mut params, "mode", mode.map(|mode| mode.to_ruleset()));
    push_opt(
        &mut params,
        "ruleset",
        ruleset.map(|ruleset| ruleset.to_ruleset()),
    );
    params
}

/// `GET /beatmaps/{beatmap}/scores`
pub fn beatmap_scores(
    legacy_only: Option<u32>,
    mode: Option<Mode>,
    mods: Option<String>,
    ranking_type: Option<String>,
) -> QueryParams {
    let mut params = QueryParams::new();
    push_display(&mut params, "legacy_only", legacy_only);
    push_opt(&mut params, "mode", mode.map(|mode| mode.to_ruleset()));
    push_opt(&mut params, "mods", mods);
    push_opt(&mut params, "type", ranking_type);
    params
}

/// `GET /beatmaps/{beatmap}/solo-scores`
pub fn solo_scores(
    mode: Option<Mode>,
    mods: Option<String>,
    ranking_type: Option<String>,
) -> QueryParams {
    let mut params = QueryParams::new();
    push_opt(&mut params, "mode", mode.map(|mode| mode.to_ruleset()));
    push_opt(&mut params, "mods", mods);
    push_opt(&mut params, "type", ranking_type);
    params
}

/// JSON body of `POST /beatmaps/{beatmap}/attributes`.
///
/// Unset fields are omitted instead of being sent as `null`.
pub fn beatmap_attributes_body(
    mods: Option<Vec<String>>,
    ruleset: Option<Mode>,
    ruleset_id: Option<i32>,
) -> Value {
    let mut body = Map::new();
    if let Some(mods) = mods {
        body.insert("mods".to_owned(), Value::from(mods));
    }
    if let Some(ruleset) = ruleset {
        body.insert("ruleset".to_owned(), Value::String(ruleset.to_ruleset()));
    }
    if let Some(ruleset_id) = ruleset_id {
        body.insert("ruleset_id".to_owned(), Value::from(ruleset_id));
    }
    Value::Object(body)
}

/// Repeated `ids[]` entries for `GET /beatmaps`; the API accepts at most 50 ids.
pub fn beatmap_ids(ids: &[u32]) -> QueryParams {
    ids.iter()
        .take(50)
        .map(|id| ("ids[]".to_owned(), id.to_string()))
        .collect()
}

/// `GET /users`
pub fn users(ids: &[u32], include_variant_statistics: Option<bool>) -> QueryParams {
    let mut params = beatmap_ids(ids);
    push_display(
        &mut params,
        "include_variant_statistics",
        include_variant_statistics,
    );
    params
}

/// `GET /scores`
pub fn scores(ruleset: Option<Mode>, cursor_string: Option<String>) -> QueryParams {
    let mut params = QueryParams::new();
    push_opt(
        &mut params,
        "ruleset",
        ruleset.map(|ruleset| ruleset.to_ruleset()),
    );
    push_opt(&mut params, "cursor_string", cursor_string);
    params
}

/// `GET /events`
pub fn events(sort: Option<String>, cursor_string: Option<String>) -> QueryParams {
    let mut params = QueryParams::new();
    push_opt(&mut params, "sort", sort);
    push_opt(&mut params, "cursor_string", cursor_string);
    params
}

/// `GET /matches`
pub fn matches_listing(
    limit: Option<u32>,
    sort: Option<String>,
    cursor_string: Option<String>,
) -> QueryParams {
    let mut params = QueryParams::new();
    push_display(&mut params, "limit", limit);
    push_opt(&mut params, "sort", sort);
    push_opt(&mut params, "cursor_string", cursor_string);
    params
}

/// `GET /matches/{match}`
pub fn match_lookup(before: Option<u64>, after: Option<u64>, limit: Option<u32>) -> QueryParams {
    let mut params = QueryParams::new();
    push_display(&mut params, "before", before);
    push_display(&mut params, "after", after);
    push_display(&mut params, "limit", limit);
    params
}

/// `GET /rooms/{room}/playlist/{playlist}/scores`
pub fn multiplayer_scores(
    limit: Option<u32>,
    sort: Option<String>,
    cursor_string: Option<String>,
) -> QueryParams {
    let mut params = QueryParams::new();
    push_display(&mut params, "limit", limit);
    push_opt(&mut params, "sort", sort);
    push_opt(&mut params, "cursor_string", cursor_string);
    params
}

/// `GET /news`
pub fn news_listing(
    limit: Option<u32>,
    year: Option<u32>,
    cursor_string: Option<String>,
) -> QueryParams {
    let mut params = QueryParams::new();
    push_display(&mut params, "limit", limit);
    push_display(&mut params, "year", year);
    push_opt(&mut params, "cursor_string", cursor_string);
    params
}

/// `GET /chat/updates`
pub fn chat_updates(
    history_since: Option<u64>,
    includes: Option<Vec<String>>,
    since: Option<u64>,
) -> QueryParams {
    let mut params = QueryParams::new();
    push_display(&mut params, "history_since", history_since);
    push_multi(&mut params, "includes[]", includes);
    push_display(&mut params, "since", since);
    params
}

/// `GET /changelog`
pub fn changelog_listing(
    from: Option<String>,
    max_id: Option<u32>,
    stream: Option<String>,
    to: Option<String>,
    message_formats: Option<Vec<String>>,
) -> QueryParams {
    let mut params = QueryParams::new();
    push_opt(&mut params, "from", from);
    push_display(&mut params, "max_id", max_id);
    push_opt(&mut params, "stream", stream);
    push_opt(&mut params, "to", to);
    push_multi(&mut params, "message_formats[]", message_formats);
    params
}

/// `GET /changelog/{changelog}`
pub fn changelog_lookup(key: Option<String>, message_formats: Option<Vec<String>>) -> QueryParams {
    let mut params = QueryParams::new();
    push_opt(&mut params, "key", key);
    push_multi(&mut params, "message_formats[]", message_formats);
    params
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(params: &QueryParams) -> Vec<(&str, &str)> {
        params
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
            .collect()
    }

    #[test]
    fn optional_values_are_omitted() {
        assert!(beatmap_user_score(None, None, None).is_empty());
        assert!(beatmap_scores(None, None, None, None).is_empty());
        assert!(scores(None, None).is_empty());
        assert!(chat_updates(None, None, None).is_empty());
        assert!(changelog_listing(None, None, None, None, None).is_empty());
    }

    #[test]
    fn beatmap_scores_use_documented_parameter_names() {
        assert_eq!(
            pairs(&beatmap_scores(
                Some(1),
                Some(Mode::Catch),
                Some("HD".to_owned()),
                Some("friend".to_owned())
            )),
            vec![
                ("legacy_only", "1"),
                ("mode", "fruits"),
                ("mods", "HD"),
                ("type", "friend"),
            ]
        );
    }

    #[test]
    fn beatmap_user_scores_use_ruleset_names() {
        assert_eq!(
            pairs(&beatmap_user_scores(
                Some(0),
                Some(Mode::Mania),
                Some(Mode::Taiko)
            )),
            vec![
                ("legacy_only", "0"),
                ("mode", "mania"),
                ("ruleset", "taiko")
            ]
        );
    }

    #[test]
    fn beatmap_packs_pagination_uses_cursor_string() {
        assert_eq!(
            pairs(&beatmap_packs(
                Some("favourite".to_owned()),
                Some("next-page".to_owned())
            )),
            vec![("type", "favourite"), ("cursor_string", "next-page")]
        );
    }

    #[test]
    fn listing_endpoints_use_cursor_string() {
        assert_eq!(
            pairs(&events(Some("id_asc".to_owned()), Some("c1".to_owned()))),
            vec![("sort", "id_asc"), ("cursor_string", "c1")]
        );
        assert_eq!(
            pairs(&matches_listing(
                Some(10),
                Some("id_asc".to_owned()),
                Some("c2".to_owned())
            )),
            vec![("limit", "10"), ("sort", "id_asc"), ("cursor_string", "c2")]
        );
        assert_eq!(
            pairs(&multiplayer_scores(
                Some(5),
                Some("score_asc".to_owned()),
                Some("c3".to_owned())
            )),
            vec![
                ("limit", "5"),
                ("sort", "score_asc"),
                ("cursor_string", "c3")
            ]
        );
        assert_eq!(
            pairs(&news_listing(Some(4), Some(2026), Some("c4".to_owned()))),
            vec![("limit", "4"), ("year", "2026"), ("cursor_string", "c4")]
        );
        assert_eq!(
            pairs(&scores(Some(Mode::Osu), Some("c5".to_owned()))),
            vec![("ruleset", "osu"), ("cursor_string", "c5")]
        );
    }

    #[test]
    fn match_lookup_keeps_documented_parameter_names() {
        assert_eq!(
            pairs(&match_lookup(Some(1), Some(2), Some(3))),
            vec![("before", "1"), ("after", "2"), ("limit", "3")]
        );
    }

    #[test]
    fn includes_and_message_formats_are_repeated_array_parameters() {
        assert_eq!(
            pairs(&chat_updates(
                Some(10),
                Some(vec!["presence".to_owned(), "recent_events".to_owned()]),
                Some(20)
            )),
            vec![
                ("history_since", "10"),
                ("includes[]", "presence"),
                ("includes[]", "recent_events"),
                ("since", "20"),
            ]
        );

        let listing = changelog_listing(
            None,
            None,
            None,
            None,
            Some(vec!["html".to_owned(), "markdown".to_owned()]),
        );
        assert_eq!(
            pairs(&listing),
            vec![
                ("message_formats[]", "html"),
                ("message_formats[]", "markdown")
            ]
        );
        assert_eq!(
            pairs(&changelog_lookup(
                Some("key".to_owned()),
                Some(vec!["html".to_owned()])
            )),
            vec![("key", "key"), ("message_formats[]", "html")]
        );
    }

    #[cfg(feature = "wasm")]
    #[test]
    fn bracket_keys_are_percent_encoded_by_serde_urlencoded() {
        let encoded = serde_urlencoded::to_string(chat_updates(
            None,
            Some(vec!["presence".to_owned()]),
            None,
        ))
        .expect("query serialization");
        assert_eq!(encoded, "includes%5B%5D=presence");

        let encoded = serde_urlencoded::to_string(changelog_listing(
            None,
            None,
            None,
            None,
            Some(vec!["markdown".to_owned()]),
        ))
        .expect("query serialization");
        assert_eq!(encoded, "message_formats%5B%5D=markdown");
    }

    #[test]
    fn ids_are_repeated_and_capped_at_fifty() {
        let ids: Vec<u32> = (1..=60).collect();
        let params = beatmap_ids(&ids);
        assert_eq!(params.len(), 50);
        assert_eq!(params[0], ("ids[]".to_owned(), "1".to_owned()));
        assert_eq!(params[49], ("ids[]".to_owned(), "50".to_owned()));
        assert!(params.iter().all(|(key, _)| key == "ids[]"));
    }

    #[test]
    fn users_adds_include_variant_statistics() {
        let params = users(&[2, 3], Some(true));
        assert_eq!(
            pairs(&params),
            vec![
                ("ids[]", "2"),
                ("ids[]", "3"),
                ("include_variant_statistics", "true")
            ]
        );
    }

    #[test]
    fn beatmap_attributes_body_is_json_and_omits_none() {
        let body = beatmap_attributes_body(
            Some(vec!["HD".to_owned(), "DT".to_owned()]),
            Some(Mode::Catch),
            None,
        );
        assert_eq!(body["mods"], serde_json::json!(["HD", "DT"]));
        assert_eq!(body["ruleset"], serde_json::json!("fruits"));
        assert!(body.get("ruleset_id").is_none());

        let empty = beatmap_attributes_body(None, None, None);
        assert_eq!(empty, serde_json::json!({}));
    }
}
