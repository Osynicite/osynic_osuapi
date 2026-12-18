use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};
use osynic_osuapi::v1::client::request::client::OsynicOsuApiV1Client;
use osynic_osuapi::v1::interface::user::IUser;
use osynic_osuapi::v1::model::best::{BestScore, GetUserBestParams};
use osynic_osuapi::v1::model::recent::{GetUserRecentParams, RecentPlay};
use osynic_osuapi::v2::client::request::client::OsynicOsuApiV2Client;
use osynic_osuapi::v2::interface::beatmaps::IBeatmaps;
use osynic_osuapi::v2::interface::users::IUsers;
use osynic_osuapi::v2::model::beatmap::structs::beatmap::Beatmap;
use osynic_osuapi::v2::model::mode::enums::mode::Mode;
use osynic_osuapi::v2::model::oauth::structs::o_token::OToken;
use osynic_osuapi::v2::model::user::structs::user::User;
use serde_json::{Value, json};

const V1_BEST_FETCH_LIMIT: u32 = 100;
const V1_RECENT_FETCH_LIMIT: u32 = 50;

#[derive(Parser, Debug)]
#[command(
    name = "osynic-osuapi-cli",
    version,
    about = "Read-only command line access to the osu! API v1 and v2",
    long_about = "Read-only command line access to the osu! API v1 and v2 through the osynic_osuapi library.\n\nV2 commands read ACCESS_TOKEN; V1 commands read API_KEY. --json prints exactly one JSON value on stdout and all errors go to stderr. Exit codes: 0 success, 1 request/input error, 2 usage error. Every command accepts --from-json FILE to render a saved API response without network access. Run without arguments in a terminal, or use the interactive subcommand, for a guided menu; commands with arguments never prompt."
)]
struct Cli {
    /// Emit machine-readable JSON on stdout instead of human-readable text.
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Look up an osu! user by id or username (API v2, needs ACCESS_TOKEN).
    User(UserArgs),
    /// Look up a beatmap by id (API v2, needs ACCESS_TOKEN).
    Beatmap(BeatmapArgs),
    /// List a user's best scores (API v1, needs API_KEY).
    UserBest(UserBestArgs),
    /// List a user's recent plays (API v1, needs API_KEY).
    UserRecent(UserRecentArgs),
    /// Launch a guided interactive menu for humans (requires a terminal).
    Interactive,
}

#[derive(Args, Debug)]
struct UserArgs {
    /// User id (numeric) or username.
    user: String,

    /// Ruleset for mode-specific statistics.
    #[arg(long, value_enum)]
    mode: Option<CliMode>,

    /// Read a saved API JSON response from this file instead of calling osu!.
    #[arg(long, value_name = "FILE")]
    from_json: Option<PathBuf>,
}

#[derive(Args, Debug)]
struct BeatmapArgs {
    /// Beatmap id.
    id: u32,

    /// Read a saved API JSON response from this file instead of calling osu!.
    #[arg(long, value_name = "FILE")]
    from_json: Option<PathBuf>,
}

#[derive(Args, Debug)]
struct UserBestArgs {
    /// User id or username.
    user: String,

    /// Game mode (v1: osu, taiko, catch, mania).
    #[arg(long, value_enum)]
    mode: Option<CliMode>,

    /// Maximum entries to print; 0 means all entries the API returns (at most 100).
    #[arg(long, default_value_t = 20)]
    limit: usize,

    /// Number of entries to skip after fetching the API window.
    #[arg(long, default_value_t = 0)]
    offset: usize,

    /// Read a saved API JSON response from this file instead of calling osu!.
    #[arg(long, value_name = "FILE")]
    from_json: Option<PathBuf>,
}

#[derive(Args, Debug)]
struct UserRecentArgs {
    /// User id or username.
    user: String,

    /// Game mode (v1: osu, taiko, catch, mania).
    #[arg(long, value_enum)]
    mode: Option<CliMode>,

    /// Maximum entries to print; 0 means all entries the API returns (at most 50).
    #[arg(long, default_value_t = 20)]
    limit: usize,

    /// Number of entries to skip after fetching the API window.
    #[arg(long, default_value_t = 0)]
    offset: usize,

    /// Read a saved API JSON response from this file instead of calling osu!.
    #[arg(long, value_name = "FILE")]
    from_json: Option<PathBuf>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
enum CliMode {
    #[value(alias = "standard")]
    Osu,
    Taiko,
    #[value(alias = "fruits")]
    Catch,
    Mania,
}

impl CliMode {
    fn to_mode(self) -> Mode {
        match self {
            CliMode::Osu => Mode::Osu,
            CliMode::Taiko => Mode::Taiko,
            CliMode::Catch => Mode::Catch,
            CliMode::Mania => Mode::Mania,
        }
    }

    fn v1_mode(self) -> u8 {
        match self {
            CliMode::Osu => 0,
            CliMode::Taiko => 1,
            CliMode::Catch => 2,
            CliMode::Mania => 3,
        }
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let raw_args: Vec<_> = std::env::args_os().collect();
    if raw_args.len() == 1 && io::stdin().is_terminal() && io::stdout().is_terminal() {
        return finish(interactive_session(false).await);
    }

    let cli = Cli::parse();
    finish(run_command(cli.command, cli.json).await)
}

fn finish(result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(1)
        }
    }
}

async fn run_command(command: Command, json_output: bool) -> Result<(), String> {
    match command {
        Command::User(args) => run_user(&args, json_output).await,
        Command::Beatmap(args) => run_beatmap(&args, json_output).await,
        Command::UserBest(args) => run_user_best(&args, json_output).await,
        Command::UserRecent(args) => run_user_recent(&args, json_output).await,
        Command::Interactive => interactive_session(json_output).await,
    }
}

fn env_value(name: &str) -> Result<String, String> {
    let value = std::env::var(name)
        .map_err(|_| format!("{name} is not set; export a valid osu! API credential"))?;
    let value = value.trim();
    if value.is_empty() {
        return Err(format!(
            "{name} is empty; export a valid osu! API credential"
        ));
    }
    Ok(value.to_string())
}

fn v2_token(access_token: String) -> OToken {
    OToken {
        access_token,
        expires_in: 0,
        refresh_token: None,
        token_type: "Bearer".to_string(),
    }
}

fn read_model<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let bytes = std::fs::read(path)
        .map_err(|error| format!("failed to read {}: {error}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|error| {
        format!(
            "failed to parse {} as the expected osu! API response: {error}",
            path.display()
        )
    })
}

async fn run_user(args: &UserArgs, json_output: bool) -> Result<(), String> {
    let user: User = match &args.from_json {
        Some(path) => read_model(path)?,
        None => {
            let client = OsynicOsuApiV2Client::new(v2_token(env_value("ACCESS_TOKEN")?));
            let mode = args.mode.map(CliMode::to_mode);
            let result = match args.user.parse::<u32>() {
                Ok(id) => client.users.get_user(id, mode, None).await,
                Err(_) => {
                    client
                        .users
                        .get_user_by_username(&args.user, mode, None)
                        .await
                }
            };
            result.map_err(|error| format!("osu! API request failed: {error}"))?
        }
    };

    if json_output {
        write_json(&user_json(&user))
    } else {
        print_user(&user);
        Ok(())
    }
}

async fn run_beatmap(args: &BeatmapArgs, json_output: bool) -> Result<(), String> {
    let beatmap: Beatmap = match &args.from_json {
        Some(path) => read_model(path)?,
        None => {
            let client = OsynicOsuApiV2Client::new(v2_token(env_value("ACCESS_TOKEN")?));
            client
                .beatmaps
                .get_beatmap(args.id)
                .await
                .map_err(|error| format!("osu! API request failed: {error}"))?
        }
    };

    if json_output {
        write_json(&beatmap_json(&beatmap))
    } else {
        print_beatmap(&beatmap);
        Ok(())
    }
}

async fn run_user_best(args: &UserBestArgs, json_output: bool) -> Result<(), String> {
    let scores: Vec<BestScore> = match &args.from_json {
        Some(path) => read_model(path)?,
        None => {
            let api_key = env_value("API_KEY")?;
            let client = OsynicOsuApiV1Client::new(api_key);
            let mut params = GetUserBestParams::default()
                .user(args.user.clone())
                .limit(V1_BEST_FETCH_LIMIT);
            if let Some(mode) = args.mode {
                params = params.mode(mode.v1_mode());
            }
            client
                .user
                .get_user_best(params)
                .await
                .map_err(|error| format!("osu! API request failed: {error}"))?
        }
    };

    let total = scores.len();
    let (start, end) = page_bounds(total, args.offset, args.limit);
    let page = &scores[start..end];

    if json_output {
        let items: Vec<Value> = page
            .iter()
            .enumerate()
            .map(|(index, score)| best_score_json(start + index, score))
            .collect();
        let payload = json!({
            "kind": "user_best",
            "user": args.user.as_str(),
            "mode": args.mode.map(|mode| mode.to_mode().to_ruleset()),
            "total": total,
            "api_limit": V1_BEST_FETCH_LIMIT,
            "offset": start,
            "limit": args.limit,
            "returned": items.len(),
            "items": items,
        });
        write_json(&payload)
    } else {
        println!(
            "user best scores for {} (total {total}, showing {}..{}):",
            args.user,
            start,
            if end > start { end - 1 } else { start }
        );
        if page.is_empty() {
            println!("no entries");
        } else {
            for (index, score) in page.iter().enumerate() {
                print_best_score(start + index, score);
            }
        }
        Ok(())
    }
}

async fn run_user_recent(args: &UserRecentArgs, json_output: bool) -> Result<(), String> {
    let plays: Vec<RecentPlay> = match &args.from_json {
        Some(path) => read_model(path)?,
        None => {
            let api_key = env_value("API_KEY")?;
            let client = OsynicOsuApiV1Client::new(api_key);
            let mut params = GetUserRecentParams::default()
                .user(args.user.clone())
                .limit(V1_RECENT_FETCH_LIMIT);
            if let Some(mode) = args.mode {
                params = params.mode(mode.v1_mode());
            }
            client
                .user
                .get_user_recent(params)
                .await
                .map_err(|error| format!("osu! API request failed: {error}"))?
        }
    };

    let total = plays.len();
    let (start, end) = page_bounds(total, args.offset, args.limit);
    let page = &plays[start..end];

    if json_output {
        let items: Vec<Value> = page
            .iter()
            .enumerate()
            .map(|(index, play)| recent_play_json(start + index, play))
            .collect();
        let payload = json!({
            "kind": "user_recent",
            "user": args.user.as_str(),
            "mode": args.mode.map(|mode| mode.to_mode().to_ruleset()),
            "total": total,
            "api_limit": V1_RECENT_FETCH_LIMIT,
            "offset": start,
            "limit": args.limit,
            "returned": items.len(),
            "items": items,
        });
        write_json(&payload)
    } else {
        println!(
            "user recent plays for {} (total {total}, showing {}..{}):",
            args.user,
            start,
            if end > start { end - 1 } else { start }
        );
        if page.is_empty() {
            println!("no entries");
        } else {
            for (index, play) in page.iter().enumerate() {
                print_recent_play(start + index, play);
            }
        }
        Ok(())
    }
}

fn page_bounds(total: usize, offset: usize, limit: usize) -> (usize, usize) {
    let start = offset.min(total);
    let end = if limit == 0 {
        total
    } else {
        start.saturating_add(limit).min(total)
    };
    (start, end)
}

fn write_json(value: &Value) -> Result<(), String> {
    let text = serde_json::to_string(value).map_err(|error| format!("JSON error: {error}"))?;
    println!("{text}");
    Ok(())
}

fn format_float(value: f64) -> String {
    let value = if value == 0.0 { 0.0 } else { value };
    format!("{value:.2}")
}

fn optional_text<T: ToString>(value: Option<T>) -> String {
    value.map_or_else(|| "-".to_string(), |value| value.to_string())
}

fn user_json(user: &User) -> Value {
    let stats = user.statistics.as_ref();
    json!({
        "id": user.id,
        "username": user.username.as_str(),
        "country_code": user.country_code.as_str(),
        "is_active": user.is_active,
        "is_supporter": user.is_supporter,
        "playmode": user.playmode.as_deref(),
        "join_date": user.join_date.as_deref(),
        "pp": stats.map(|stats| stats.pp),
        "global_rank": stats.and_then(|stats| stats.global_rank),
        "country_rank": stats.and_then(|stats| stats.country_rank),
        "level": stats.map(|stats| stats.level.current),
        "avatar_url": user.avatar_url.as_str(),
    })
}

fn print_user(user: &User) {
    println!("id: {}", user.id);
    println!("username: {}", user.username);
    println!("country_code: {}", user.country_code);
    println!("active: {}", user.is_active);
    println!("supporter: {}", user.is_supporter);
    println!("playmode: {}", user.playmode.as_deref().unwrap_or("-"));
    println!("join_date: {}", user.join_date.as_deref().unwrap_or("-"));

    match user.statistics.as_ref() {
        Some(stats) => {
            println!("pp: {}", format_float(stats.pp));
            println!("global_rank: {}", optional_text(stats.global_rank));
            println!("country_rank: {}", optional_text(stats.country_rank));
            println!("level: {}", stats.level.current);
        }
        None => {
            println!("pp: -");
            println!("global_rank: -");
            println!("country_rank: -");
            println!("level: -");
        }
    }

    println!("avatar_url: {}", user.avatar_url);
}

fn beatmap_json(beatmap: &Beatmap) -> Value {
    json!({
        "id": beatmap.id,
        "beatmapset_id": beatmap.beatmapset_id,
        "mode": beatmap.mode.to_ruleset(),
        "status": beatmap.status,
        "difficulty_rating": beatmap.difficulty_rating,
        "cs": beatmap.cs,
        "ar": beatmap.ar,
        "od": beatmap.accuracy,
        "hp": beatmap.drain,
        "bpm": beatmap.bpm,
        "total_length": beatmap.total_length,
        "version": beatmap.version.as_str(),
        "url": beatmap.url.as_str(),
        "checksum": beatmap.checksum.as_str(),
        "playcount": beatmap.playcount,
        "passcount": beatmap.passcount,
    })
}

fn print_beatmap(beatmap: &Beatmap) {
    println!("id: {}", beatmap.id);
    println!("beatmapset_id: {}", beatmap.beatmapset_id);
    println!("version: {}", beatmap.version);
    println!("mode: {}", beatmap.mode.to_ruleset());
    println!(
        "status: {}",
        serde_json::to_value(beatmap.status)
            .ok()
            .and_then(|value| value.as_str().map(str::to_string))
            .unwrap_or_else(|| "-".to_string())
    );
    println!(
        "difficulty_rating: {}",
        format_float(f64::from(beatmap.difficulty_rating))
    );
    println!("cs: {}", format_float(f64::from(beatmap.cs)));
    println!("ar: {}", format_float(f64::from(beatmap.ar)));
    println!("od: {}", format_float(f64::from(beatmap.accuracy)));
    println!("hp: {}", format_float(f64::from(beatmap.drain)));
    println!("bpm: {}", format_float(f64::from(beatmap.bpm)));
    println!("total_length: {}", beatmap.total_length);
    println!("playcount: {}", beatmap.playcount);
    println!("passcount: {}", beatmap.passcount);
    println!("url: {}", beatmap.url);
    println!("checksum: {}", beatmap.checksum);
}

fn best_score_json(index: usize, score: &BestScore) -> Value {
    json!({
        "index": index,
        "beatmap_id": score.beatmap_id.as_str(),
        "score_id": score.score_id.as_str(),
        "score": score.score.as_str(),
        "maxcombo": score.maxcombo.as_str(),
        "count300": score.count300.as_str(),
        "count100": score.count100.as_str(),
        "count50": score.count50.as_str(),
        "countmiss": score.countmiss.as_str(),
        "countkatu": score.countkatu.as_str(),
        "countgeki": score.countgeki.as_str(),
        "perfect": score.perfect.as_str(),
        "enabled_mods": score.enabled_mods.as_str(),
        "rank": score.rank.as_str(),
        "pp": score.pp.as_str(),
        "date": score.date.as_str(),
        "replay_available": score.replay_available.as_str(),
        "user_id": score.user_id.as_str(),
    })
}

fn print_best_score(index: usize, score: &BestScore) {
    println!(
        "#{index} beatmap={} score={} pp={} rank={} maxcombo={} mods={} date={}",
        score.beatmap_id,
        score.score,
        score.pp,
        score.rank,
        score.maxcombo,
        score.enabled_mods,
        score.date
    );
}

fn recent_play_json(index: usize, play: &RecentPlay) -> Value {
    json!({
        "index": index,
        "beatmap_id": play.beatmap_id.as_str(),
        "score": play.score.as_str(),
        "maxcombo": play.maxcombo.as_str(),
        "count300": play.count300.as_str(),
        "count100": play.count100.as_str(),
        "count50": play.count50.as_str(),
        "countmiss": play.countmiss.as_str(),
        "countkatu": play.countkatu.as_str(),
        "countgeki": play.countgeki.as_str(),
        "perfect": play.perfect.as_str(),
        "enabled_mods": play.enabled_mods.as_str(),
        "rank": play.rank.as_str(),
        "date": play.date.as_str(),
        "user_id": play.user_id.as_str(),
    })
}

fn print_recent_play(index: usize, play: &RecentPlay) {
    println!(
        "#{index} beatmap={} score={} rank={} maxcombo={} mods={} date={}",
        play.beatmap_id, play.score, play.rank, play.maxcombo, play.enabled_mods, play.date
    );
}

fn ask(prompt: &str) -> Result<Option<String>, String> {
    print!("{prompt}");
    io::stdout()
        .flush()
        .map_err(|error| format!("failed to flush stdout: {error}"))?;
    let mut line = String::new();
    let read = io::stdin()
        .lock()
        .read_line(&mut line)
        .map_err(|error| format!("failed to read stdin: {error}"))?;
    if read == 0 {
        println!();
        return Ok(None);
    }
    Ok(Some(line.trim().to_string()))
}

fn parse_interactive_mode(input: &str) -> Result<Option<CliMode>, String> {
    let text = input.trim().to_ascii_lowercase();
    if text.is_empty() || text == "any" {
        return Ok(None);
    }
    CliMode::from_str(&text, true)
        .map(Some)
        .map_err(|_| format!("unknown mode \"{input}\"; use any, osu, taiko, catch, or mania"))
}

fn optional_path(input: String) -> Option<PathBuf> {
    let text = input.trim();
    if text.is_empty() {
        None
    } else {
        Some(PathBuf::from(text))
    }
}

async fn interactive_user() -> Result<(), String> {
    let Some(input) = ask("Username or id [peppy]: ")? else {
        return Ok(());
    };
    let user = if input.trim().is_empty() {
        "peppy".to_string()
    } else {
        input.trim().to_string()
    };
    let Some(mode_input) = ask("Mode [any/osu/taiko/catch/mania] (empty = any): ")? else {
        return Ok(());
    };
    let mode = parse_interactive_mode(&mode_input)?;
    let Some(response) = ask("Saved response JSON path (empty = live API): ")? else {
        return Ok(());
    };
    run_user(
        &UserArgs {
            user,
            mode,
            from_json: optional_path(response),
        },
        false,
    )
    .await
}

async fn interactive_beatmap() -> Result<(), String> {
    let Some(input) = ask("Beatmap id [75]: ")? else {
        return Ok(());
    };
    let id_text = if input.trim().is_empty() {
        "75".to_string()
    } else {
        input.trim().to_string()
    };
    let id: u32 = id_text
        .parse()
        .map_err(|_| format!("invalid beatmap id \"{id_text}\"; expected an unsigned integer"))?;
    let Some(response) = ask("Saved response JSON path (empty = live API): ")? else {
        return Ok(());
    };
    run_beatmap(
        &BeatmapArgs {
            id,
            from_json: optional_path(response),
        },
        false,
    )
    .await
}

async fn interactive_user_best() -> Result<(), String> {
    let Some(input) = ask("Username or id [peppy]: ")? else {
        return Ok(());
    };
    let user = if input.trim().is_empty() {
        "peppy".to_string()
    } else {
        input.trim().to_string()
    };
    let Some(mode_input) = ask("Mode [any/osu/taiko/catch/mania] (empty = any): ")? else {
        return Ok(());
    };
    let mode = parse_interactive_mode(&mode_input)?;
    let Some(limit_input) = ask("Limit [20] (0 = all): ")? else {
        return Ok(());
    };
    let limit = if limit_input.trim().is_empty() {
        20
    } else {
        limit_input.trim().parse::<usize>().map_err(|_| {
            format!("invalid limit \"{limit_input}\"; expected a non-negative integer")
        })?
    };
    let Some(response) = ask("Saved response JSON path (empty = live API): ")? else {
        return Ok(());
    };
    run_user_best(
        &UserBestArgs {
            user,
            mode,
            limit,
            offset: 0,
            from_json: optional_path(response),
        },
        false,
    )
    .await
}

async fn interactive_user_recent() -> Result<(), String> {
    let Some(input) = ask("Username or id [peppy]: ")? else {
        return Ok(());
    };
    let user = if input.trim().is_empty() {
        "peppy".to_string()
    } else {
        input.trim().to_string()
    };
    let Some(mode_input) = ask("Mode [any/osu/taiko/catch/mania] (empty = any): ")? else {
        return Ok(());
    };
    let mode = parse_interactive_mode(&mode_input)?;
    let Some(limit_input) = ask("Limit [20] (0 = all): ")? else {
        return Ok(());
    };
    let limit = if limit_input.trim().is_empty() {
        20
    } else {
        limit_input.trim().parse::<usize>().map_err(|_| {
            format!("invalid limit \"{limit_input}\"; expected a non-negative integer")
        })?
    };
    let Some(response) = ask("Saved response JSON path (empty = live API): ")? else {
        return Ok(());
    };
    run_user_recent(
        &UserRecentArgs {
            user,
            mode,
            limit,
            offset: 0,
            from_json: optional_path(response),
        },
        false,
    )
    .await
}

async fn interactive_session(json_output: bool) -> Result<(), String> {
    if json_output {
        return Err(
            "interactive mode is for humans; pass --json with a non-interactive subcommand instead"
                .to_string(),
        );
    }
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(
            "interactive mode requires a terminal; pass a subcommand with arguments for non-interactive use"
                .to_string(),
        );
    }

    println!("osynic-osuapi-cli interactive");
    println!("Read-only helper for the osu! API. Nothing is written to your account.");

    loop {
        println!();
        println!("What would you like to do?");
        println!("  1) Look up a user (API v2, needs ACCESS_TOKEN)");
        println!("  2) Look up a beatmap (API v2, needs ACCESS_TOKEN)");
        println!("  3) List a user's best scores (API v1, needs API_KEY)");
        println!("  4) List a user's recent plays (API v1, needs API_KEY)");
        println!("  0) Quit");

        let Some(choice) = ask("> ")? else {
            return Ok(());
        };
        let outcome = match choice.trim() {
            "0" | "q" | "quit" => {
                println!("Bye.");
                return Ok(());
            }
            "1" => interactive_user().await,
            "2" => interactive_beatmap().await,
            "3" => interactive_user_best().await,
            "4" => interactive_user_recent().await,
            _ => {
                println!("unknown choice; enter the number in front of a menu item");
                continue;
            }
        };
        if let Err(message) = outcome {
            eprintln!("error: {message}");
        }
    }
}
