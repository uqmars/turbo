use chrono::{Datelike, prelude::Utc};
use serde::Deserialize;
use serenity::model::id::UserId;
use std::collections::HashMap;
use std::u8;

use crate::utilities::{Context, Error};

mod api;
pub mod db;
mod text_formatting;

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct Star {
    star_index: u16,
    get_star_ts: u64,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct Member {
    name: Option<String>,
    id: u64,
    local_score: u64,
    last_star_ts: u64,
    stars: u8,
    completion_day_level: HashMap<u8, HashMap<u8, Star>>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct Leaderboard {
    owner_id: u64,
    day1_ts: u64,
    event: String,
    num_days: u8,
    members: HashMap<String, Member>,
}

/// Actions the Advent of Code command
#[poise::command(
    slash_command,
    prefix_command,
    subcommands("register", "unregister", "reg_check", "leaderboard")
)]
pub async fn aoc(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// Actions the Advent of Code command
#[poise::command(slash_command, prefix_command, ephemeral)]
pub async fn register(
    ctx: Context<'_>,
    username: Option<String>,
    id: Option<u64>,
) -> Result<(), Error> {
    if username == None && id == None {
        println!("Registration attempted with no details");
        ctx.say("You must provide at least one of your Advent of Code username or id number")
            .await?;
        return Ok(());
    }
    let id_str = id.unwrap_or(0).to_string();
    let aoc_name = match username {
        Some(x) => Some(x),
        None => match api::retrieve_lb(None).await {
            Some(x) => match x.members.get(&id_str) {
                Some(y) => match y.name.clone() {
                    Some(z) => Some(z.clone()),
                    None => {
                        println!("Id {} is an anonymous member", &id_str);
                        None
                    }
                },
                None => {
                    println!(
                        "AoC user with ID {} can't be found in the leaderboard",
                        &id_str
                    );
                    ctx.say(format!(
                        "No name could be found in the AoC leaderboard with ID {}",
                        &id_str
                    ))
                    .await?;
                    return Ok(());
                }
            },
            None => {
                println!("No name could be found for AoC member with ID {}", &id_str);
                ctx.say(format!(
                    "No name could be found in the AoC leaderboard with ID {}",
                    &id_str
                ))
                .await?;
                return Ok(());
            }
        },
    };
    let aoc_id = match id {
        Some(x) => x,
        None => match api::retrieve_lb(None).await {
            Some(x) => {
                match x.members.iter().find(|(_, v)| {
                    let name = v.name.clone();
                    name == aoc_name
                }) {
                    Some(y) => y.1.id,
                    None => {
                        println!(
                            "No member could be found for AoC username {}",
                            aoc_name.clone().unwrap_or(String::new())
                        );
                        ctx.say(format!(
                            "No member could be found in the AoC leaderboard with name {}",
                            aoc_name.clone().unwrap_or(String::new())
                        ))
                        .await?;
                        return Ok(());
                    }
                }
            }
            None => {
                println!(
                    "No ID could be found for AoC member with name {}",
                    aoc_name.clone().unwrap_or(String::new())
                );
                ctx.say(format!(
                    "No ID could be found in the AoC leaderboard with name {}",
                    aoc_name.unwrap_or(String::new())
                ))
                .await?;
                return Ok(());
            }
        },
    };
    let _ = db::insert_registration_db(ctx.author().id.get(), &aoc_name, aoc_id);
    ctx.say(format!(
        "Your account has been registered with {} <{}>",
        aoc_name.unwrap_or(String::new()),
        aoc_id
    ))
    .await?;
    Ok(())
}

/// Actions the Advent of Code command
#[poise::command(slash_command, prefix_command, ephemeral)]
pub async fn unregister(ctx: Context<'_>) -> Result<(), Error> {
    let disc_id = ctx.author().id.get();
    let _ = db::remove_registration_db(disc_id);
    ctx.say(format!(
        "Your account (id {}) has been unregistered",
        disc_id
    ))
    .await?;
    Ok(())
}

/// Actions the Advent of Code command
#[poise::command(slash_command, prefix_command, ephemeral)]
pub async fn reg_check(ctx: Context<'_>) -> Result<(), Error> {
    let response = match db::get_aoc_from_discord(ctx.author().id.get()) {
        Ok(x) => match x {
            Some(y) => format!(
                "Your account is registered as being linked to the AOC user {}",
                y
            ),
            None => String::from("You don't have any aoc account on record"),
        },
        Err(_) => String::from("An error occurred"),
    };
    ctx.say(response).await?;
    Ok(())
}

/// Actions the Advent of Code command
#[poise::command(slash_command, prefix_command)]
pub async fn leaderboard(
    ctx: Context<'_>,
    _day: Option<u8>,
    year: Option<u16>,
) -> Result<(), Error> {
    let leaderboard: Leaderboard = match api::retrieve_lb(year).await {
        Some(x) => x,
        None => {
            println!("Leaderboard could not be found for year {}", year.unwrap());
            ctx.say("Couldn't find that leaderboard").await?;
            return Ok(());
        }
    };
    let rendered_lb = text_formatting::render_lb(leaderboard, 10, |x| match x {
        Some(y) => match ctx.cache().user(UserId::from(y)) {
            Some(z) => Some(String::from(z.display_name())),
            None => None,
        },
        None => None,
    });
    let msg = match rendered_lb {
        Some(x) => format!("```ansi\r\n{}\r\n```", x),
        None => format!(
            "There is currently no leaderboard for {}",
            year.unwrap_or(Utc::now().year() as u16)
        ),
    };
    ctx.say(msg).await?;
    Ok(())
}
