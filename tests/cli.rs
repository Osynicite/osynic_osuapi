use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

static NEXT_TEMP_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let id = NEXT_TEMP_DIR.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "osynic-osuapi-cli-test-{}-{id}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create CLI test directory");
        Self(path)
    }

    fn json_file(&self, name: &str, value: &Value) -> PathBuf {
        let path = self.0.join(name);
        let bytes = serde_json::to_vec(value).expect("serialize CLI fixture");
        fs::write(&path, bytes).expect("write CLI test fixture");
        path
    }

    fn text_file(&self, name: &str, text: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, text).expect("write CLI test fixture");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_osynic-osuapi-cli"))
        .args(args)
        .env_remove("ACCESS_TOKEN")
        .env_remove("API_KEY")
        .output()
        .expect("run CLI binary")
}

fn path_arg(path: &Path) -> &str {
    path.to_str().expect("test path is UTF-8")
}

fn stdout_text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr_text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn json_output(output: &Output) -> Value {
    assert!(
        output.status.success(),
        "CLI failed: {}",
        stderr_text(output)
    );
    assert!(
        output.stderr.is_empty(),
        "successful --json run wrote to stderr: {}",
        stderr_text(output)
    );
    serde_json::from_slice(&output.stdout).expect("stdout is exactly one JSON value")
}

fn user_fixture() -> Value {
    json!({
        "avatar_url": "https://example.invalid/avatar.png",
        "country_code": "XX",
        "id": 12345,
        "is_active": true,
        "is_bot": false,
        "is_deleted": false,
        "is_online": false,
        "is_supporter": true,
        "pm_friends_only": false,
        "username": "synthetic-user",
        "playmode": "osu",
        "join_date": "2020-01-02T03:04:05+00:00",
        "statistics": {
            "count_100": 1,
            "count_300": 2,
            "count_50": 3,
            "count_miss": 4,
            "level": { "current": 42, "progress": 10 },
            "global_rank": 100,
            "country_rank": 7,
            "pp": 1234.5,
            "ranked_score": 10,
            "hit_accuracy": 98.5,
            "play_count": 11,
            "play_time": 12,
            "total_score": 13,
            "total_hits": 14,
            "maximum_combo": 15,
            "replays_watched_by_others": 0,
            "is_ranked": true,
            "grade_counts": { "ss": 0, "ssh": 0, "s": 0, "sh": 0, "a": 1 }
        }
    })
}

fn beatmap_fixture() -> Value {
    json!({
        "beatmapset_id": 999,
        "difficulty_rating": 5.25,
        "id": 75,
        "mode": "osu",
        "status": "ranked",
        "total_length": 120,
        "user_id": 2,
        "version": "Synthetic [Hard]",
        "accuracy": 8.0,
        "ar": 9.0,
        "bpm": 180.0,
        "convert": false,
        "count_circles": 10,
        "count_sliders": 20,
        "count_spinners": 1,
        "cs": 4.0,
        "drain": 5.0,
        "hit_length": 110,
        "is_scoreable": true,
        "last_updated": "2024-01-01T00:00:00+00:00",
        "mode_int": 0,
        "passcount": 1000,
        "playcount": 5000,
        "ranked": 1,
        "url": "https://osu.ppy.sh/b/75",
        "checksum": "0123456789abcdef0123456789abcdef"
    })
}

fn best_scores_fixture() -> Value {
    let score = |beatmap: &str, score_id: &str, pp: &str| {
        json!({
            "beatmap_id": beatmap,
            "score_id": score_id,
            "score": "1000",
            "maxcombo": "50",
            "count50": "1",
            "count100": "2",
            "count300": "3",
            "countmiss": "4",
            "countkatu": "5",
            "countgeki": "6",
            "perfect": "1",
            "enabled_mods": "8",
            "user_id": "42",
            "date": "2024-01-01 00:00:00",
            "rank": "A",
            "pp": pp,
            "replay_available": "1"
        })
    };
    json!([
        score("101", "1", "10.5"),
        score("102", "2", "20.5"),
        score("103", "3", "30.5")
    ])
}

fn recent_plays_fixture() -> Value {
    let play = |beatmap: &str| {
        json!({
            "beatmap_id": beatmap,
            "score": "2000",
            "maxcombo": "60",
            "count50": "1",
            "count100": "2",
            "count300": "3",
            "countmiss": "4",
            "countkatu": "5",
            "countgeki": "6",
            "perfect": "1",
            "enabled_mods": "0",
            "user_id": "42",
            "date": "2024-01-02 00:00:00",
            "rank": "S"
        })
    };
    json!([play("201"), play("202")])
}

#[test]
fn help_and_version_describe_the_cli() {
    let help = run(&["--help"]);
    assert!(help.status.success());
    let stdout = stdout_text(&help);
    for command in ["user", "beatmap", "user-best", "user-recent", "interactive"] {
        assert!(
            stdout.contains(command),
            "help is missing {command}: {stdout}"
        );
    }
    assert!(stdout.contains("--json"));
    assert!(stdout.contains("--from-json"));

    let version = run(&["--version"]);
    assert!(version.status.success());
    let stdout = stdout_text(&version);
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")), "{stdout}");
}

#[test]
fn user_json_and_human_output_come_from_the_library_model() {
    let dir = TempDir::new();
    let fixture = dir.json_file("user.json", &user_fixture());

    let output = run(&[
        "--json",
        "user",
        "ignored-user",
        "--from-json",
        path_arg(&fixture),
    ]);
    let value = json_output(&output);
    assert_eq!(value["id"], 12345);
    assert_eq!(value["username"], "synthetic-user");
    assert_eq!(value["country_code"], "XX");
    assert_eq!(value["is_active"], true);
    assert_eq!(value["is_supporter"], true);
    assert_eq!(value["playmode"], "osu");
    assert_eq!(value["pp"], 1234.5);
    assert_eq!(value["global_rank"], 100);
    assert_eq!(value["country_rank"], 7);
    assert_eq!(value["level"], 42);
    assert!(value.get("missing_key").is_none());

    let human = run(&["user", "ignored-user", "--from-json", path_arg(&fixture)]);
    assert!(human.status.success());
    let stdout = stdout_text(&human);
    assert!(stdout.contains("username: synthetic-user"), "{stdout}");
    assert!(stdout.contains("pp: 1234.50"), "{stdout}");
    assert!(stdout.contains("global_rank: 100"), "{stdout}");
    assert!(stdout.contains("level: 42"), "{stdout}");
    assert!(human.stderr.is_empty());
}

#[test]
fn user_json_keeps_null_keys_for_missing_optional_data() {
    let dir = TempDir::new();
    let mut minimal = user_fixture();
    let object = minimal.as_object_mut().expect("fixture is an object");
    object.remove("statistics");
    object.remove("playmode");
    object.remove("join_date");
    let fixture = dir.json_file("minimal-user.json", &minimal);

    let output = run(&[
        "--json",
        "user",
        "ignored-user",
        "--from-json",
        path_arg(&fixture),
    ]);
    let value = json_output(&output);
    for key in [
        "pp",
        "global_rank",
        "country_rank",
        "level",
        "playmode",
        "join_date",
    ] {
        assert!(
            value.as_object().expect("object").contains_key(key),
            "key {key} must be present"
        );
        assert!(value[key].is_null(), "key {key} must be null: {value}");
    }
}

#[test]
fn beatmap_json_exposes_the_summary_contract() {
    let dir = TempDir::new();
    let fixture = dir.json_file("beatmap.json", &beatmap_fixture());

    let output = run(&["--json", "beatmap", "75", "--from-json", path_arg(&fixture)]);
    let value = json_output(&output);
    assert_eq!(value["id"], 75);
    assert_eq!(value["beatmapset_id"], 999);
    assert_eq!(value["mode"], "osu");
    assert_eq!(value["status"], "ranked");
    assert_eq!(value["difficulty_rating"], 5.25);
    assert_eq!(value["cs"], 4.0);
    assert_eq!(value["ar"], 9.0);
    assert_eq!(value["od"], 8.0);
    assert_eq!(value["hp"], 5.0);
    assert_eq!(value["bpm"], 180.0);
    assert_eq!(value["total_length"], 120);
    assert_eq!(value["version"], "Synthetic [Hard]");
    assert_eq!(value["checksum"], "0123456789abcdef0123456789abcdef");

    let human = run(&["beatmap", "75", "--from-json", path_arg(&fixture)]);
    assert!(human.status.success());
    let stdout = stdout_text(&human);
    assert!(stdout.contains("version: Synthetic [Hard]"), "{stdout}");
    assert!(stdout.contains("difficulty_rating: 5.25"), "{stdout}");
    assert!(stdout.contains("mode: osu"), "{stdout}");
    assert!(human.stderr.is_empty());
}

#[test]
fn user_best_json_paginates_and_wraps_out_of_range_offsets() {
    let dir = TempDir::new();
    let fixture = dir.json_file("best.json", &best_scores_fixture());

    let output = run(&[
        "--json",
        "user-best",
        "someone",
        "--from-json",
        path_arg(&fixture),
        "--limit",
        "2",
        "--offset",
        "1",
    ]);
    let value = json_output(&output);
    assert_eq!(value["kind"], "user_best");
    assert_eq!(value["user"], "someone");
    assert_eq!(value["total"], 3);
    assert_eq!(value["api_limit"], 100);
    assert_eq!(value["offset"], 1);
    assert_eq!(value["limit"], 2);
    assert_eq!(value["returned"], 2);
    assert!(value["mode"].is_null());
    let items = value["items"].as_array().expect("items array");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["index"], 1);
    assert_eq!(items[0]["beatmap_id"], "102");
    assert_eq!(items[0]["pp"], "20.5");
    assert_eq!(items[1]["index"], 2);
    assert_eq!(items[1]["beatmap_id"], "103");

    let all = json_output(&run(&[
        "--json",
        "user-best",
        "someone",
        "--from-json",
        path_arg(&fixture),
        "--limit",
        "0",
    ]));
    assert_eq!(all["returned"], 3);
    assert_eq!(all["offset"], 0);

    let past_end = json_output(&run(&[
        "--json",
        "user-best",
        "someone",
        "--from-json",
        path_arg(&fixture),
        "--offset",
        "99",
    ]));
    assert_eq!(past_end["total"], 3);
    assert_eq!(past_end["offset"], 3);
    assert_eq!(past_end["returned"], 0);
    assert_eq!(past_end["items"], json!([]));
}

#[test]
fn mode_aliases_are_normalized_for_v1_lists() {
    let dir = TempDir::new();
    let fixture = dir.json_file("best.json", &best_scores_fixture());

    let catch = json_output(&run(&[
        "--json",
        "user-best",
        "someone",
        "--from-json",
        path_arg(&fixture),
        "--mode",
        "catch",
        "--limit",
        "1",
    ]));
    assert_eq!(catch["mode"], "fruits");

    let fruits = json_output(&run(&[
        "--json",
        "user-best",
        "someone",
        "--from-json",
        path_arg(&fixture),
        "--mode",
        "fruits",
        "--limit",
        "1",
    ]));
    assert_eq!(fruits["mode"], "fruits");

    let standard = json_output(&run(&[
        "--json",
        "user-best",
        "someone",
        "--from-json",
        path_arg(&fixture),
        "--mode",
        "standard",
        "--limit",
        "1",
    ]));
    assert_eq!(standard["mode"], "osu");
}

#[test]
fn user_recent_json_paginates_and_human_output_is_readable() {
    let dir = TempDir::new();
    let fixture = dir.json_file("recent.json", &recent_plays_fixture());

    let value = json_output(&run(&[
        "--json",
        "user-recent",
        "someone",
        "--from-json",
        path_arg(&fixture),
        "--limit",
        "1",
        "--offset",
        "1",
    ]));
    assert_eq!(value["kind"], "user_recent");
    assert_eq!(value["total"], 2);
    assert_eq!(value["api_limit"], 50);
    assert_eq!(value["offset"], 1);
    assert_eq!(value["returned"], 1);
    assert_eq!(value["items"][0]["index"], 1);
    assert_eq!(value["items"][0]["beatmap_id"], "202");
    assert_eq!(value["items"][0]["rank"], "S");

    let human = run(&[
        "user-recent",
        "someone",
        "--from-json",
        path_arg(&fixture),
        "--limit",
        "1",
    ]);
    assert!(human.status.success());
    let stdout = stdout_text(&human);
    assert!(stdout.contains("#0 beatmap=201"), "{stdout}");
    assert!(stdout.contains("total 2"), "{stdout}");
}

#[test]
fn missing_credentials_fail_on_stderr_without_stdout_json() {
    let user = run(&["--json", "user", "someone"]);
    assert_eq!(user.status.code(), Some(1));
    assert!(
        user.stdout.is_empty(),
        "stdout must stay clean: {}",
        stdout_text(&user)
    );
    assert!(stderr_text(&user).contains("ACCESS_TOKEN is not set"));

    let best = run(&["--json", "user-best", "someone"]);
    assert_eq!(best.status.code(), Some(1));
    assert!(best.stdout.is_empty());
    assert!(stderr_text(&best).contains("API_KEY is not set"));

    let recent = run(&["--json", "user-recent", "someone"]);
    assert_eq!(recent.status.code(), Some(1));
    assert!(recent.stdout.is_empty());
    assert!(stderr_text(&recent).contains("API_KEY is not set"));

    let beatmap = run(&["--json", "beatmap", "75"]);
    assert_eq!(beatmap.status.code(), Some(1));
    assert!(beatmap.stdout.is_empty());
    assert!(stderr_text(&beatmap).contains("ACCESS_TOKEN is not set"));
}

#[test]
fn bad_saved_responses_and_paths_exit_1_without_polluting_stdout() {
    let dir = TempDir::new();
    let missing = dir.0.join("does-not-exist.json");
    let missing_output = run(&[
        "--json",
        "user",
        "someone",
        "--from-json",
        path_arg(&missing),
    ]);
    assert_eq!(missing_output.status.code(), Some(1));
    assert!(missing_output.stdout.is_empty());
    assert!(stderr_text(&missing_output).contains("failed to read"));

    let broken = dir.text_file("broken.json", "{ not json");
    let broken_output = run(&[
        "--json",
        "user",
        "someone",
        "--from-json",
        path_arg(&broken),
    ]);
    assert_eq!(broken_output.status.code(), Some(1));
    assert!(broken_output.stdout.is_empty());
    assert!(stderr_text(&broken_output).contains("failed to parse"));

    let wrong_shape = dir.json_file("wrong.json", &json!({"unexpected": true}));
    let wrong_output = run(&[
        "--json",
        "user",
        "someone",
        "--from-json",
        path_arg(&wrong_shape),
    ]);
    assert_eq!(wrong_output.status.code(), Some(1));
    assert!(wrong_output.stdout.is_empty());
    assert!(stderr_text(&wrong_output).contains("failed to parse"));
}

#[test]
fn clap_usage_errors_exit_2() {
    let no_args = run(&[]);
    assert_eq!(no_args.status.code(), Some(2));
    assert!(stderr_text(&no_args).contains("Usage:"));
    assert!(no_args.stdout.is_empty());

    let unknown_command = run(&["nonsense"]);
    assert_eq!(unknown_command.status.code(), Some(2));
    assert!(!unknown_command.stderr.is_empty());

    let dir = TempDir::new();
    let fixture = dir.json_file("best.json", &best_scores_fixture());
    let bad_mode = run(&[
        "--json",
        "user-best",
        "someone",
        "--from-json",
        path_arg(&fixture),
        "--mode",
        "not-a-mode",
    ]);
    assert_eq!(bad_mode.status.code(), Some(2));
    assert!(stdout_text(&bad_mode).is_empty());
    assert!(stderr_text(&bad_mode).contains("not-a-mode"));
}

#[test]
fn scripts_never_block_on_no_arguments_or_interactive_mode() {
    let no_args = run(&[]);
    assert_eq!(
        no_args.status.code(),
        Some(2),
        "piped no-args must be a usage error"
    );

    let interactive = run(&["interactive"]);
    assert_eq!(interactive.status.code(), Some(1));
    assert!(interactive.stdout.is_empty());
    assert!(stderr_text(&interactive).contains("interactive mode requires a terminal"));

    let json_interactive = run(&["--json", "interactive"]);
    assert_eq!(json_interactive.status.code(), Some(1));
    assert!(json_interactive.stdout.is_empty());
    assert!(stderr_text(&json_interactive).contains("interactive mode is for humans"));
}

#[test]
fn global_json_flag_works_after_the_subcommand() {
    let dir = TempDir::new();
    let fixture = dir.json_file("user.json", &user_fixture());
    let output = run(&[
        "user",
        "someone",
        "--from-json",
        path_arg(&fixture),
        "--json",
    ]);
    let value = json_output(&output);
    assert_eq!(value["username"], "synthetic-user");
}
