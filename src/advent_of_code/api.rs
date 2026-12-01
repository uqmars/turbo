use cached::proc_macro::cached;
use chrono::{Datelike, prelude::Utc};
use reqwest::Client;
use serde_json::Value;
use std::env;

use super::Leaderboard;

async fn retrieve_json(year: Option<u16>) -> Option<Value> {
    let year = year.unwrap_or(Utc::now().year() as u16);

    let session_cookie = match env::var("AOC_COOKIE") {
        Ok(x) => x,
        Err(_) => {
            println!("Expected an advent of code session cookie in the environment");
            return None;
        }
    };
    let aoc_leaderboard = match env::var("AOC_LEADERBOARD") {
        Ok(x) => x,
        Err(_) => {
            println!("Expected an advent of code leaderboard code in the environment");
            return None;
        }
    };
    let leaderboard_url = aoc_leaderboard.split('-').next().unwrap();
    let url = format!(
        "https://adventofcode.com/{}/leaderboard/private/view/{}.json",
        year, leaderboard_url
    );

    println!("Call made to AoC API for year {}", year);
    let response = match Client::new()
        .get(&url)
        .header("Cookie", format!("session={}", session_cookie))
        .send()
        .await
    {
        Ok(x) => x,
        Err(x) => {
            println!("Error occured in AoC API call:\r\n{}", x);
            return None;
        }
    };

    let json;
    if response.status().is_success() {
        json = match response.json().await {
            Ok(x) => x,
            Err(x) => {
                println!(
                    "An error has occured in parsing the AoC leaderboard JSON:\r\n{}",
                    x
                );
                return None;
            }
        }
    } else {
        json = Value::Null;
        println!("Failed to fetch leaderboard: {}", response.status());
    }

    Some(json)
}

fn parse_lb_json(lb: Value) -> Option<Leaderboard> {
    match serde_json::from_value(lb) {
        Ok(x) => Some(x),
        Err(x) => {
            println!(
                "Error parsing AoC JSON value into Leaderboard struct:\r\n{}",
                x
            );
            None
        }
    }
}

#[cached(max_size = 20, ttl_secs = 900)]
pub async fn retrieve_lb(year: Option<u16>) -> Option<Leaderboard> {
    let json: Value = match retrieve_json(year).await {
        Some(x) => x,
        None => Value::Null,
    };
    parse_lb_json(json)
}
