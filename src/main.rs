use core::error;
use std::collections::HashMap;
use std::str::FromStr;

use warp::Filter;
use warp::reject::Reject;
use warp::reject::Rejection;

use crate::dto::Question::Question;
use crate::dto::Question::QuestionId;

mod dto;
mod repository;

#[derive(Debug)]
struct InvalidId;
impl Reject for InvalidId {}
async fn get_question(
    params: HashMap<String, String>,
    store: repository::inmemStore::Store,
) -> Result<impl warp::Reply, warp::Rejection> {
    if !params.is_empty() {
        let pagination = extract_pagination(params)?;
        let res : Vec<Question> = store.questions.read().await.values().cloned().collect();
        let res = &res[pagination.start..pagination.end];
        Ok(warp::reply::json(&res))
    }else{
        let res : Vec<Question> = store.questions.read().await.values().cloned().collect();
        Ok(warp::reply::json(&res))
    }
}

async fn return_error(r: Rejection) -> Result<impl warp::Reply, warp::Rejection> {
    if let Some(error) = r.find::<Error>() {
        Ok(warp::reply::with_status(error.to_string(), warp::http::StatusCode::RANGE_NOT_SATISFIABLE))
    }else if let Some(error) = r.find::<warp::cors::CorsForbidden>() {
        Ok(warp::reply::with_status(
            error.to_string(),
            warp::http::StatusCode::FORBIDDEN,
        ))
    } else {
        Ok(warp::reply::with_status(
            "Route not found".to_string(),
            warp::http::StatusCode::NOT_FOUND,
        ))
    }
}

#[tokio::main]
async fn main() {
    let store = repository::inmemStore::Store::new();
    let store_filter = warp::any().map(move || store.clone());
    let cors = warp::cors()
        .allow_any_origin()
        .allow_header("content-type")
        .allow_methods(&[
            warp::http::Method::PUT,
            warp::http::Method::POST,
            warp::http::Method::GET,
            warp::http::Method::DELETE,
        ]);
    let get_questions = warp::get()
        .and(warp::path("questions"))
        .and(warp::path::end())
        .and(warp::query())
        .and(store_filter)
        .and_then(get_question)
        .recover(return_error);
    let routes = get_questions.with(cors);
    warp::serve(routes).run(([127, 0, 0, 1], 3030)).await
}

//错误定义
#[derive(Debug)]
enum Error {
    ParseError(std::num::ParseIntError),
    MissingParameters,
}

//Error Display方法
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Error::ParseError(ref err) => {
                write!(f, "Cannot parse parameter: {}", err)
            }
            Error::MissingParameters => write!(f, "Missing parameter"),
        }
    }
}

impl Reject for Error {}

//分页结构
#[derive(Debug)]
struct Pagination {
    start: usize,
    end: usize,
}

//查询结构
fn extract_pagination(params: HashMap<String, String>) -> Result<Pagination, Error> {
    if params.contains_key("start") && params.contains_key("end") {
        return Ok(Pagination {
            start: params
                .get("start")
                .unwrap()
                .parse::<usize>()
                .map_err(Error::ParseError)?,
            end: params
                .get("end")
                .unwrap()
                .parse::<usize>()
                .map_err(Error::ParseError)?,
        });
    }
    Err(Error::MissingParameters)
}
