use actix_web::{get, web, Responder, HttpResponse};
use serde::{Serialize, Deserialize};
use rand::Rng;
use std::fs::read_to_string;

#[derive(Serialize)]
struct FactResponse {
    count: i32,
    facts: Vec<String>
}

#[derive(Deserialize)]
struct FactQueryParams {
    count: Option<i32>,
}

fn get_facts(count: i32) -> Vec<String> {
    let mut rng = rand::rng();
    let facts_list: Vec<String> = read_to_string("assets/facts.txt") 
        .unwrap()
        .lines()
        .map(String::from)
        .collect();

    let mut ret: Vec<String> = Vec::new();
    for _ in 1..count {
        ret.push(facts_list[rng.random_range(0..facts_list.len())].to_string());
    }
    return ret;
}

#[get("/facts")]
pub async fn facts(query: web::Query<FactQueryParams>) -> impl Responder {
    let count: i32 = query.count.unwrap_or(1);
    let response = FactResponse {
        count: count,
        facts: get_facts(count)
    };
    HttpResponse::Ok().json(response)
}