use std::str::FromStr;

use warp::reject::Reject;
use warp::reject::Rejection;
use warp::Filter;

use crate::dto::Question::Question;
use crate::dto::Question::QuestionId;

mod dto;

#[derive(Debug)]
struct InvalidId;
impl Reject for InvalidId  {}
async fn get_question() -> Result<impl warp::Reply , warp::Rejection> {
    let question = Question::new(
        QuestionId::from_str("1").expect("No id provided"),
        "First Question".to_string(),
        "Content of question".to_string(),
        Some(vec!["faq".to_string()]),
    );
    match  question.id.0.parse::<i32>() {
        Err(_) => Err(warp::reject::custom(InvalidId)),
        Ok(_) => Ok(warp::reply::json(&question))
    }
}

async fn return_error(r: Rejection) -> Result<impl warp::Reply , warp::Rejection>{
    if let Some(_InvalidId) = r.find::<InvalidId>() {
        Ok(warp::reply::with_status(
            "No valid ID presented",
            warp::http::StatusCode::UNPROCESSABLE_ENTITY, 
        ))
    }else {
        Ok(warp::reply::with_status(
            "Route not found", 
            warp::http::StatusCode::NOT_FOUND))
    }
}

#[tokio::main]
async fn main(){
    let cors = warp::cors()
        .allow_any_origin()
        .allow_header("content-type")
        .allow_methods(&[
            warp::http::Method::PUT,
            warp::http::Method::POST,
            warp::http::Method::GET,
            warp::http::Method::DELETE
        ]);
    let get_items = warp::get()
                .and(warp::path("questions"))
                .and(warp::path::end())
                .and_then(get_question)
                .recover(return_error);
    let routes = get_items.with(cors);
    warp::serve(routes)
        .run(([127,0,0,1],3030))
        .await
}
