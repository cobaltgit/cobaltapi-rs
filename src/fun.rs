use actix_web::{get, web, Responder, HttpResponse};
use serde::{Serialize, Deserialize};
use rand::Rng;

#[derive(Serialize)]
struct EightBallResponse {
    question: String,
    response: String,
}

#[derive(Deserialize)]
struct EightBallQueryParams {
    question: Option<String>,
}

const EIGHTBALL_POSSIBLE_RESPONSES: [&str; 20] = [
    "It is certain",
    "It is decidedly so",
    "Without a doubt",
    "Yes, definitely",
    "You may rely on it",
    "As I see it, yes",
    "Most likely",
    "Outlook good",
    "Yes",
    "Signs point to yes",
    "Reply hazy, try again",
    "Ask again later",
    "Better not tell you now",
    "Cannot predict now",
    "Concentrate and ask again",
    "Don't count on it",
    "My reply is no",
    "My sources say no",
    "Outlook not so good",
    "Very doubtful"
];

#[get("/8ball")]
pub async fn eight_ball(query: web::Query<EightBallQueryParams>) -> impl Responder {
    let mut rng = rand::rng();
    let response = EightBallResponse {
        question: query.question.as_deref().unwrap_or("whatever the fuck this is").to_string(), 
        response: EIGHTBALL_POSSIBLE_RESPONSES[rng.random_range(0..EIGHTBALL_POSSIBLE_RESPONSES.len())].to_string()
    };
    HttpResponse::Ok().json(response)
}